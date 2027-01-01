//! Parity between `cairn check` and the commands that build on it: a source `check` rejects
//! builds nothing, and the build commands report `check`'s findings first and verbatim.
//! `cargo xtask lint parity-fixtures` holds the `…_FIXTURES` tables to the error codes of the
//! passes core's `raised_by` gives them.

use std::fs;
use std::path::{Path, PathBuf};

use tempfile::TempDir;

use crate::common::{
    BEDROCK_ONLY_THEME, Reported, cairn_argv, crn_examples, json_stream, reported, stderr_stream,
};

/// Shared prologue, so each fixture differs only in the construct that trips its diagnostic.
const PROLOGUE: &str = "@cairn 2026.06\n\
@requires version>=1.20\n\
\n\
theme t:\n\
\x20\x20slot floor -> @oak_planks\n\
\x20\x20slot wall  -> @cobblestone\n\
\n";

/// A fixture's source: a body after [`PROLOGUE`], or a whole file where a prologue cannot fit.
pub(crate) enum Source {
    WithPrologue(&'static str),
    Whole(&'static str),
}

impl Source {
    pub(crate) fn text(&self) -> String {
        match self {
            Self::WithPrologue(body) => format!("{PROLOGUE}{body}"),
            Self::Whole(text) => (*text).to_owned(),
        }
    }
}

/// A fixture's pin: flags under which `check` reports its code, none of them to spare.
pub(crate) type Pin = &'static [&'static str];

const UNPINNED: Pin = &[];
const JAVA: Pin = &["--edition", "java"];
const BEDROCK: Pin = &["--edition", "bedrock"];
const JAVA_LATEST: Pin = &["--edition", "java", "--target", "latest"];
const BEDROCK_1_21_40: Pin = &["--edition", "bedrock", "--target", "1.21.40"];

/// The parser's one code, which every command reports before any pass runs.
const PARSER_FIXTURES: &[(&str, Source)] = &[(
    "E_PARSE",
    Source::WithPrologue("struct s size=5x5\n  floor mat_slot=floor [\n"),
)];

/// A fixture for each `Error`-severity code the syntactic passes inside `check` emit.
const SYNTACTIC_FIXTURES: &[(&str, Source)] = &[
    (
        "E_DUPLICATE_SIZE",
        Source::WithPrologue("struct s size=5x5 size=6x6\n  floor mat_slot=floor\n"),
    ),
    (
        "E_DUPLICATE_SLOT",
        // Declares its own theme: the shared header binds each slot once.
        Source::WithPrologue(
            "theme dup:\n  slot wall -> @cobblestone\n  slot wall -> @stone_bricks\n\
             \nstruct s size=5x5\n  walls mat_slot=wall height=3\n",
        ),
    ),
    (
        // Whole, so the rows join the theme the struct binds; only the later `frame=` survives.
        "E_DUPLICATE_SELECTOR",
        Source::Whole(
            "@cairn 2026.06\n@requires version>=1.20\n\n\
             theme t:\n  slot wall -> @cobblestone\n  \
             window[class=small] -> frame=@spruce_wood\n  \
             window[class=small] -> frame=@dark_oak_wood\n\n\
             struct s size=5x5\n  \
             walls mat_slot=wall height=3\n  \
             window class=small side=front offset=1 y=1 size=1x1 mat_slot=wall\n",
        ),
    ),
    (
        "E_DUPLICATE_ARG",
        Source::WithPrologue("struct s size=5x5\n  floor id=a id=b mat_slot=floor\n"),
    ),
    (
        "E_DUPLICATE_CIRCUIT",
        Source::WithPrologue(
            "struct s size=5x5\n  floor mat_slot=floor\n  \
             circuit region=floor void=1\n  circuit region=floor void=2\n",
        ),
    ),
    (
        "E_DUPLICATE_ID",
        Source::WithPrologue(
            "struct s size=5x5\n  floor id=x mat_slot=floor\n\
             \x20\x20walls id=x class=outer mat_slot=wall height=3\n",
        ),
    ),
    (
        // The prologue already declares `theme t`.
        "E_DUPLICATE_ITEM",
        Source::WithPrologue(
            "theme t:\n  slot floor -> @stone\n\
             \nstruct s size=5x5\n  floor mat_slot=floor\n",
        ),
    ),
    (
        "E_DUPLICATE_HEADER",
        Source::Whole(
            "@cairn 2026.06\n@cairn 2026.07\n\
             \ntheme t:\n  slot floor -> @oak_planks\n\
             \nstruct s size=5x5\n  floor mat_slot=floor\n",
        ),
    ),
    (
        "E_EDIT_UNKNOWN_KEY",
        Source::WithPrologue(
            "struct s size=5x5\n  floor mat_slot=floor\n\
             \nedit floor[0] set height=3\n",
        ),
    ),
    (
        "E_EDIT_UNMATCHED",
        Source::WithPrologue(
            "struct s size=5x5\n  floor mat_slot=floor\n\
             \nedit floor[1] set mat_slot=wall\n",
        ),
    ),
    (
        "E_INVALID_REQUIRES",
        Source::Whole(
            "@requires version<1.20\n\
             \ntheme t:\n  slot floor -> @oak_planks\n\
             \nstruct s size=5x5\n  floor mat_slot=floor\n",
        ),
    ),
    (
        "E_INVALID_STRUCT_NAME",
        Source::WithPrologue("struct nul size=3x3\n  floor mat_slot=floor\n"),
    ),
    (
        "E_INVALID_SITE_NAME",
        Source::WithPrologue(
            "def hut size=3x3:\n  floor id=floor mat_slot=floor\n\n\
             site aux:\n  place id=a use=hut theme=t at=origin\n",
        ),
    ),
    (
        "E_MISSING_MATERIAL",
        Source::WithPrologue("struct s size=5x5\n  walls class=outer height=3\n"),
    ),
    (
        "E_SEMANTIC_IN_EDITION_GUARD",
        Source::WithPrologue(
            "struct s size=5x5\n  @edition java\n    walls class=outer mat_slot=wall height=3\n",
        ),
    ),
    (
        "E_NBT_OUTSIDE_EDITION_GUARD",
        Source::WithPrologue(
            "struct s size=5x5\n  walls class=outer mat_slot=wall height=3\n  \
             armor_stand at=2,1,2 nbt={Invisible:1b}\n",
        ),
    ),
    (
        "E_MISPLACED_BINDING",
        Source::WithPrologue(
            "struct s size=5x5\n  walls class=outer mat_slot=wall height=3 -> sig.w\n",
        ),
    ),
    (
        "E_MISPLACED_MEMBER",
        Source::WithPrologue(
            "def hut size=3x3:\n  floor id=floor mat_slot=floor\n\
             \nsite s:\n  place id=a use=hut theme=t at=origin\n\
             \x20\x20floor id=stray mat_slot=floor\n",
        ),
    ),
    (
        "E_UNKNOWN_KEYWORD",
        Source::WithPrologue("struct s size=5x5\n  torch mat_slot=wall\n"),
    ),
    (
        "E_UNKNOWN_ARGUMENT",
        Source::WithPrologue("struct s size=5x5\n  walls clas=outer mat_slot=wall height=3\n"),
    ),
    (
        // Whole, so the row joins the theme the struct binds; a theme binds `trim=` on `walls`.
        "E_UNKNOWN_ARGUMENT",
        Source::Whole(
            "@cairn 2026.06\n@requires version>=1.20\n\n\
             theme t:\n  slot wall -> @cobblestone\n  \
             window[class=small] -> trim=@spruce_log\n\n\
             struct s size=5x5\n  \
             walls mat_slot=wall height=3\n  \
             window class=small side=front offset=1 y=1 size=1x1 mat_slot=wall\n",
        ),
    ),
    (
        // A bare value beside the keys, which `spec/syntax` "Lexical" forbids.
        "E_UNEXPECTED_POSITIONAL",
        Source::WithPrologue(
            "struct s size=5x5\n  walls mat_slot=wall height=3\n  \
             window front side=front y=1 size=1x1 mat_slot=wall\n",
        ),
    ),
    (
        // The site half; core's suite covers the geometry half.
        "E_UNSUPPORTED_NESTING",
        Source::WithPrologue(
            "def hut size=3x3:\n  floor id=floor mat_slot=floor\n\
             \nsite s:\n  place id=a use=hut theme=t at=origin\n\
             \x20\x20\x20\x20place id=b use=hut theme=t east_of=a gap=4\n",
        ),
    ),
    (
        "E_TYPE_MISMATCH_LABEL",
        Source::WithPrologue("struct s size=5x5\n  floor id=1 mat_slot=floor\n"),
    ),
    (
        "E_TYPE_MISMATCH_SIZE",
        Source::WithPrologue("struct s size=abc\n  floor mat_slot=floor\n"),
    ),
    (
        "E_CONNECT_ARITY",
        Source::WithPrologue(
            "def hut size=3x3:\n  floor id=floor mat_slot=floor\n\
             \x20\x20walls id=w mat_slot=wall height=3\n\
             \x20\x20door id=entry side=front at=center\n\
             \nsite s:\n  place id=a use=hut theme=t at=origin\n\
             \x20\x20place id=b use=hut theme=t east_of=a gap=4\n\
             \x20\x20connect a.entry b.entry path=@gravel\n",
        ),
    ),
    (
        "E_TRUTH_TABLE_DUPLICATE_INPUT",
        Source::WithPrologue(
            "struct s size=5x5\n  floor mat_slot=floor\n\
             \x20\x20assert truth(sig.a, sig.a -> sig.o) { 00 -> 0; 11 -> 1 }\n",
        ),
    ),
    (
        "E_TRUTH_TABLE_EMPTY",
        Source::WithPrologue(
            "struct s size=5x5\n  floor mat_slot=floor\n\
             \x20\x20assert truth(sig.a, sig.b -> sig.o) { }\n",
        ),
    ),
    (
        // Every combination assigned, so the repeat is the only finding.
        "E_TRUTH_TABLE_CONFLICT",
        Source::WithPrologue(
            "struct s size=5x5\n  floor mat_slot=floor\n\
             \x20\x20assert truth(sig.a, sig.b -> sig.o) { 00->0; 00->1; 01->0; 10->0; 11->0 }\n",
        ),
    ),
];

/// Fixtures for the `@intended_targets` codes `check` merges in.
const INTENDED_TARGET_FIXTURES: &[(&str, Source)] = &[(
    // Whole, since an `@` header must precede the prologue's theme. Bedrock's table places `1.21`
    // as `1.21.0`, so a Bedrock build adds no `E_REQUIRES_UNORDERABLE`.
    "E_INTENDED_TARGET_CAP",
    Source::Whole(
        "@cairn 2026.06\n@requires version>=1.21\n@intended_targets [\"1.20.4\"]\n\
         \ntheme t:\n  slot floor -> @oak_planks\n\
         \nstruct s size=5x5\n  floor mat_slot=floor\n",
    ),
)];

/// Resolver-origin fixtures, which `check` already merges, each with its pin.
const RESOLVER_FIXTURES: &[(&str, Pin, Source)] = &[
    (
        "E_UNRESOLVED_THEME_REF",
        UNPINNED,
        Source::WithPrologue(
            "def hut size=3x3:\n  floor mat_slot=floor\n\
             \nsite s:\n  place id=a use=hut theme=nosuchtheme at=origin\n",
        ),
    ),
    (
        "E_DUPLICATE_PLACE_ID",
        UNPINNED,
        Source::WithPrologue(
            "def hut size=3x3:\n  floor mat_slot=floor\n\
             \nsite s:\n  place id=a use=hut theme=t at=origin\n\
             \x20\x20place id=a use=hut theme=t east_of=a gap=4\n",
        ),
    ),
    (
        "E_INVALID_PLACE_ORIGIN",
        UNPINNED,
        Source::WithPrologue(
            "def hut size=3x3:\n  floor mat_slot=floor\n\
             \nsite s:\n  place id=a use=hut theme=t\n",
        ),
    ),
    (
        "E_UNRESOLVED_PORT",
        UNPINNED,
        Source::WithPrologue(
            "def hut size=5x5:\n  walls mat_slot=wall height=3\n\
             \x20\x20door id=entry side=front at=center\n\
             \nsite s:\n  place id=a use=hut theme=t at=origin\n\
             \x20\x20place id=b use=hut theme=t east_of=a gap=4\n\
             \x20\x20connect a.nope to b.entry path=@gravel\n",
        ),
    ),
    (
        // An `id=` need only be unique within one body, so the two `entry` lines are no
        // `E_DUPLICATE_ID`.
        "E_AMBIGUOUS_PORT",
        UNPINNED,
        Source::WithPrologue(
            "def hut size=5x5:\n  walls mat_slot=wall height=3\n\
             \x20\x20door id=entry side=front at=center\n\
             \x20\x20door id=back side=back at=center\n\
             \x20\x20level y=0\n    door id=entry side=left at=center\n\
             \nsite s:\n  place id=a use=hut theme=t at=origin\n\
             \x20\x20place id=b use=hut theme=t east_of=a gap=4\n\
             \x20\x20connect a.entry to b.back path=@gravel\n",
        ),
    ),
    (
        "E_MISSING_PATH_MATERIAL",
        UNPINNED,
        Source::WithPrologue(
            "def hut size=5x5:\n  walls mat_slot=wall height=3\n\
             \x20\x20door id=entry side=front at=center\n\
             \nsite s:\n  place id=a use=hut theme=t at=origin\n\
             \x20\x20place id=b use=hut theme=t east_of=a gap=4\n\
             \x20\x20connect a.entry to b.entry\n",
        ),
    ),
    (
        // Whole, so the slot sits in the one theme the struct binds.
        "E_UNKNOWN_SLOT_TARGET",
        UNPINNED,
        Source::Whole(
            "@cairn 2026.06\n@requires version>=1.20\n\
             \ntheme t:\n  slot floor -> @oak_planks\n  slot bad -> oak_planks\n\
             \nstruct s size=5x5\n  floor mat_slot=floor\n",
        ),
    ),
    (
        "E_UNRESOLVED_PLACE_REF",
        UNPINNED,
        // Also emits `W_UNUSED_DEF`, a warning ahead of the error in span order.
        Source::WithPrologue(
            "def hut size=4x4:\n  floor mat_slot=floor\n\
             \nsite s:\n  place id=a use=nosuchdef theme=t at=origin\n",
        ),
    ),
    (
        "E_INCOMPLETE_PLACE",
        UNPINNED,
        Source::WithPrologue(
            "def hut size=3x3:\n  floor id=floor mat_slot=floor\n\
             \nsite s:\n  place id=a use=hut theme=t at=origin\n\
             \x20\x20place id=b theme=t east_of=a gap=4\n",
        ),
    ),
    (
        "E_UNRESOLVED_SLOT",
        UNPINNED,
        Source::WithPrologue("struct s size=5x5\n  floor mat_slot=nosuchslot\n"),
    ),
    (
        "E_INVALID_PLACE_ID",
        UNPINNED,
        Source::WithPrologue(
            "def hut size=3x3:\n  floor id=floor mat_slot=floor\n\
             \nsite s:\n  place id=\"home.1\" use=hut theme=t at=origin\n",
        ),
    ),
    (
        // A `struct hut` and a `place id=hut` both write `hut.nbt`.
        "E_OUTPUT_NAME_COLLISION",
        UNPINNED,
        Source::WithPrologue(
            "struct hut size=3x3\n  floor mat_slot=floor\n\
             \ndef house size=3x3:\n  floor mat_slot=floor\n\
             \nsite s:\n  place id=hut use=house theme=t at=origin\n",
        ),
    ),
    (
        "E_SELF_CONNECT",
        UNPINNED,
        Source::WithPrologue(
            "def hut size=3x3:\n  floor id=floor mat_slot=floor\n\
             \x20\x20walls id=w mat_slot=wall height=3\n\
             \x20\x20door id=entry side=front at=center\n\
             \nsite s:\n  place id=a use=hut theme=t at=origin\n\
             \x20\x20connect a.entry to a.entry path=@gravel\n",
        ),
    ),
    (
        // 240 bytes: one past what a 255-byte file name leaves before `.mcstructure.tmp`.
        "E_OUTPUT_NAME_TOO_LONG",
        UNPINNED,
        Source::WithPrologue(concat!(
            "struct ",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            " size=3x3\n  floor mat_slot=floor\n",
        )),
    ),
    (
        // Unpinned and on Bedrock, the theme's Bedrock variant binds.
        "E_THEME_VARIANT_MISSING",
        JAVA,
        Source::Whole(BEDROCK_ONLY_THEME),
    ),
];

/// A fixture for each `Error`-severity code only lowering raises, with a least pin under which
/// `check` raises it: none, an edition whose lowering alone raises it, or a target whose id table,
/// state map or token table it needs.
const LOWERING_FIXTURES: &[(&str, Pin, Source)] = &[
    (
        // Bedrock builds an item frame as a block of its cell, so two frames cannot share one.
        "E_FRAME_CELL_TAKEN",
        BEDROCK,
        Source::WithPrologue(
            "struct s size=5x5\n  walls mat_slot=wall height=3\n  \
             item_frame id=a at=2,1,2 facing=up\n  item_frame id=b at=2,1,2 facing=north\n",
        ),
    ),
    (
        "E_INCOMPATIBLE_MATERIAL",
        UNPINNED,
        Source::WithPrologue(
            "struct s size=5x5\n  walls mat_slot=wall height=3\n  \
             roof kind=shed slope_to=front mat_slot=wall\n",
        ),
    ),
    (
        "E_INVALID_MEMBER",
        UNPINNED,
        Source::WithPrologue(
            "struct s size=5x5\n  walls mat_slot=wall height=3\n  door side=front offset=9\n",
        ),
    ),
    (
        "E_PARITY_UNSUPPORTED",
        BEDROCK,
        Source::WithPrologue(
            "struct s size=5x5\n  walls mat_slot=wall height=3\n  \
             spawn at=2,1,2 type=text_display facing=north\n",
        ),
    ),
    (
        "E_PLACEMENT_OVERLAP",
        UNPINNED,
        Source::WithPrologue(
            "def hut size=3x3:\n  floor mat_slot=floor\n\
             \nsite s:\n  place id=a use=hut theme=t at=origin\n\
             \x20\x20place id=b use=hut theme=t at=origin\n",
        ),
    ),
    (
        "E_STATE_DOMAIN",
        JAVA_LATEST,
        Source::Whole(
            "@cairn 2026.06\n@requires version>=1.20\n\n\
             theme t:\n  slot floor -> @oak_log[axis=q]\n\n\
             struct s size=5x5\n  floor mat_slot=floor\n",
        ),
    ),
    (
        // Bedrock 1.21.40's palette has no form for cherry wood, which every other shipped version
        // maps.
        "E_STATE_UNMAPPED",
        BEDROCK_1_21_40,
        Source::Whole(
            "@cairn 2026.06\n@requires version>=1.20\n\n\
             theme t:\n  slot floor -> @cherry_wood[axis=x]\n\n\
             struct s size=5x5\n  floor mat_slot=floor\n",
        ),
    ),
    (
        "E_UNKNOWN_ABSTRACT_TOKEN",
        JAVA_LATEST,
        Source::Whole(
            "@cairn 2026.06\n@requires version>=1.20\n\n\
             theme t:\n  slot floor -> @floor.wood.broadlef\n\n\
             struct s size=5x5\n  floor mat_slot=floor\n",
        ),
    ),
    (
        "E_UNKNOWN_ID",
        JAVA_LATEST,
        Source::Whole(
            "@cairn 2026.06\n@requires version>=1.20\n\n\
             theme t:\n  slot floor -> @totally_not_a_block\n\n\
             struct s size=5x5\n  floor mat_slot=floor\n",
        ),
    ),
];

/// Every fixture, with the one code it names and its pin.
pub(crate) fn all_fixtures() -> impl Iterator<Item = (&'static str, Pin, &'static Source)> {
    fn unpinned(row: &'static (&'static str, Source)) -> (&'static str, Pin, &'static Source) {
        (row.0, UNPINNED, &row.1)
    }
    fn pinned(row: &'static (&'static str, Pin, Source)) -> (&'static str, Pin, &'static Source) {
        (row.0, row.1, &row.2)
    }
    PARSER_FIXTURES
        .iter()
        .map(unpinned)
        .chain(SYNTACTIC_FIXTURES.iter().map(unpinned))
        .chain(INTENDED_TARGET_FIXTURES.iter().map(unpinned))
        .chain(RESOLVER_FIXTURES.iter().map(pinned))
        .chain(LOWERING_FIXTURES.iter().map(pinned))
}

/// Write one fixture into its own directory, numbered so no path contains a code.
fn write_fixture(root: &Path, index: usize, source: &Source) -> PathBuf {
    let dir = root.join(format!("fixture_{index:02}"));
    fs::create_dir_all(&dir).expect("create fixture dir");
    let path = dir.join("fixture.crn");
    fs::write(&path, source.text()).expect("write fixture");
    path
}

fn exit_code(out: &std::process::Output) -> i32 {
    out.status.code().expect("process exited via a signal")
}

#[test]
fn every_java_pinned_command_refuses_a_theme_with_no_java_variant() {
    // `E_THEME_VARIANT_MISSING` needs a Java pin: unpinned and on Bedrock, `shop_bedrock` binds.
    let tmp = TempDir::new().expect("tempdir");
    let path = write_fixture(tmp.path(), 0, &Source::Whole(BEDROCK_ONLY_THEME));
    let source = path.to_str().unwrap();
    let checked = cairn_argv(&["check", source, "--edition", "java", "--format", "json"]);
    assert_eq!(exit_code(&checked), 1);
    let expected = reported(&[(3, 1, "error", "E_THEME_VARIANT_MISSING")]);
    assert_eq!(
        json_stream(&String::from_utf8(checked.stdout).expect("utf-8")),
        expected,
    );
    let out_dir = path.parent().expect("fixture dir").join("out");
    let out_dir = out_dir.to_str().unwrap();
    for argv in [
        &["lower", source, "--edition", "java"][..],
        &["info", source, "--editions", "java"],
        &["compile", source, "--edition", "java", "--out", out_dir],
    ] {
        let out = cairn_argv(argv);
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        assert_eq!(
            (
                exit_code(&out),
                out.stdout.as_slice(),
                stderr_stream(&stderr)
            ),
            (1, &b""[..], expected.clone()),
            "`cairn {}`; stderr:\n{stderr}",
            argv.join(" "),
        );
    }
    for argv in [
        &["lower", source, "--edition", "bedrock"][..],
        &["info", source, "--editions", "bedrock"],
        &["compile", source, "--edition", "bedrock", "--out", out_dir],
    ] {
        let out = cairn_argv(argv);
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        assert_eq!(
            (exit_code(&out), stderr_stream(&stderr)),
            (0, Vec::new()),
            "`cairn {}`; stderr:\n{stderr}",
            argv.join(" "),
        );
    }
}

#[test]
fn a_template_only_library_compiles_to_nothing_without_complaint() {
    let tmp = TempDir::new().expect("tempdir");
    let path = tmp.path().join("library.crn");
    fs::write(
        &path,
        "@cairn 2026.06\n\ntheme t:\n  slot wall -> @cobblestone\n\
         \ndef hut size=4x4:\n  walls class=outer mat_slot=wall height=3\n",
    )
    .expect("write library");
    let out_dir = tmp.path().join("out");

    let out = cairn_argv(&[
        "compile",
        path.to_str().unwrap(),
        "--edition",
        "java",
        "--out",
        out_dir.to_str().unwrap(),
    ]);
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(exit_code(&out), 0, "stderr={stderr}");
    assert!(
        !stderr.contains("E_PARTIAL_BUILD"),
        "a template library requests no scopes, so nothing was dropped; stderr={stderr}",
    );
    let reported = stderr_stream(&stderr);
    let unused: Vec<&Reported> = reported.iter().filter(|d| d.3 == "W_UNUSED_DEF").collect();
    assert_eq!(
        unused.len(),
        1,
        "expected one W_UNUSED_DEF, got {reported:?}"
    );
    assert!(
        path.with_extension("crn.lock").exists(),
        "a successful compile still writes its lockfile",
    );
}

#[test]
fn a_partially_lowered_source_is_not_certified() {
    let tmp = TempDir::new().expect("tempdir");
    let path = tmp.path().join("partial.crn");
    fs::write(
        &path,
        "@cairn 2026.06\n\ntheme t:\n  slot wall -> @cobblestone\n\
         \nstruct good size=4x4\n  walls class=outer mat_slot=wall height=3\n\
         \nstruct bad\n  walls class=outer mat_slot=wall height=3\n",
    )
    .expect("write partial source");
    let out_dir = tmp.path().join("out");

    let out = cairn_argv(&[
        "compile",
        path.to_str().unwrap(),
        "--edition",
        "java",
        "--out",
        out_dir.to_str().unwrap(),
    ]);
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(exit_code(&out), 1, "stderr={stderr}");
    assert!(
        stderr.contains("E_PARTIAL_BUILD") && stderr.contains("struct::bad"),
        "the refusal must name the scope that went missing; stderr={stderr}",
    );
}

#[test]
fn every_example_still_passes_all_four_commands() {
    let tmp = TempDir::new().expect("tempdir");
    for src in crn_examples() {
        let name = src.file_name().expect("file name").to_owned();
        // `compile` writes its lockfile next to the source, which must not be `examples/`.
        let work = tmp.path().join(&name);
        fs::copy(&src, &work).expect("copy example");
        let path = work.to_str().unwrap();

        let out = cairn_argv(&["check", path]);
        assert_eq!(
            exit_code(&out),
            0,
            "{name:?}: check regressed; stderr={}",
            String::from_utf8_lossy(&out.stderr),
        );
        let (_, expected) = check_stream(&work, UNPINNED);

        let out_dir = tmp.path().join(format!("out-{}", name.to_string_lossy()));
        for (cmd, args) in build_commands(path, out_dir.to_str().unwrap(), UNPINNED) {
            let argv: Vec<&str> = args.iter().map(String::as_str).collect();
            let out = cairn_argv(&argv);
            let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
            assert_eq!(
                exit_code(&out),
                0,
                "{name:?}: `{cmd}` regressed; stderr={stderr}",
            );
            assert!(
                stderr_stream(&stderr).starts_with(&expected),
                "{name:?}: `{cmd}` diverged from the check stream\n  \
                 expected prefix: {expected:?}\n  stderr:\n{stderr}",
            );
        }
    }
}

/// The error codes a check pinned to `edition` and `latest` reports for the fixture of `code`
/// and `pin`: no pin or a pin to `latest` reaches its code on either edition, an edition-only pin
/// on that edition alone, and a pin to another version on neither.
fn pinned_errors(code: &'static str, pin: Pin, edition: &str) -> Vec<&'static str> {
    match (code, pin, edition) {
        // `1.20.4` names no Bedrock release, so Bedrock warns of it and caps nothing.
        ("E_INTENDED_TARGET_CAP", _, "bedrock") => Vec::new(),
        (_, [] | [_, _, "--target", "latest"], _) => vec![code],
        (_, ["--edition", pinned], _) if *pinned == edition => vec![code],
        _ => Vec::new(),
    }
}

#[test]
fn a_pinned_check_reports_exactly_what_the_compile_reports() {
    // `--target latest` is `compile`'s default, and clears `PROLOGUE`'s only floor.
    let tmp = TempDir::new().expect("tempdir");
    for (index, (code, pin, body)) in all_fixtures().enumerate() {
        let path = write_fixture(tmp.path(), index, body);
        let source = path.to_str().unwrap();
        let out_dir = path.parent().expect("fixture dir").join("out");
        for edition in ["java", "bedrock"] {
            let checked = cairn_argv(&[
                "check",
                source,
                "--edition",
                edition,
                "--target",
                "latest",
                "--format",
                "json",
            ]);
            let checked_code = exit_code(&checked);
            let expected = json_stream(&String::from_utf8(checked.stdout).expect("utf-8"));
            let errors: Vec<&str> = expected
                .iter()
                .filter(|d| d.2 == "error")
                .map(|d| d.3.as_str())
                .collect();
            assert_eq!(
                errors,
                pinned_errors(code, pin, edition),
                "{code} on {edition}: the pinned check's errors"
            );

            let out = cairn_argv(&[
                "compile",
                source,
                "--edition",
                edition,
                "--out",
                out_dir.to_str().unwrap(),
            ]);
            let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
            assert_eq!(
                stderr_stream(&stderr),
                expected,
                "{code} on {edition}: the pinned check and the compile must report the same \
                 stream\n  check: {expected:?}\n  compile stderr:\n{stderr}",
            );
            assert_eq!(
                checked_code,
                exit_code(&out),
                "{code} on {edition}: and refuse the same source\n  compile stderr:\n{stderr}",
            );
        }
    }
}

/// `cairn check --format json` under `pin`: its exit code, and its diagnostics in emission order.
fn check_stream(path: &Path, pin: Pin) -> (i32, Vec<Reported>) {
    let mut argv = vec!["check", path.to_str().unwrap()];
    argv.extend_from_slice(pin);
    argv.extend(["--format", "json"]);
    let out = cairn_argv(&argv);
    let stream = json_stream(&String::from_utf8(out.stdout.clone()).expect("utf-8"));
    (exit_code(&out), stream)
}

/// The codes of `stream`'s errors.
fn error_codes(stream: &[Reported]) -> Vec<&str> {
    stream
        .iter()
        .filter(|d| d.2 == "error")
        .map(|d| d.3.as_str())
        .collect()
}

/// The pin one step looser than `pin`: its edition alone where it names a target, else none.
fn looser(pin: Pin) -> Pin {
    match pin {
        [edition_flag, edition, "--target", _] => match (*edition_flag, *edition) {
            ("--edition", "java") => JAVA,
            ("--edition", "bedrock") => BEDROCK,
            other => panic!("a pin names its edition first: {other:?}"),
        },
        _ => UNPINNED,
    }
}

/// The `--edition` and `--target` a `compile` reaching a fixture under `pin` takes: the pin's,
/// with Java where it names no edition, and `latest`, `compile`'s default, where it names no
/// target.
pub(crate) fn compile_target(pin: Pin) -> (&'static str, &'static str) {
    match pin {
        [] => ("java", "latest"),
        ["--edition", edition] => (edition, "latest"),
        ["--edition", edition, "--target", target] => (edition, target),
        other => panic!("a pin names its edition, then its target: {other:?}"),
    }
}

/// The build commands that reach a fixture under `pin`: `lower` with it; `info` where the pin
/// names no target, since `info` takes no `--target`, over the pin's edition or both; then
/// `compile` for its [`compile_target`].
fn build_commands(path: &str, out_dir: &str, pin: Pin) -> Vec<(&'static str, Vec<String>)> {
    let owned = |flags: &[&str]| {
        flags
            .iter()
            .map(|flag| (*flag).to_owned())
            .collect::<Vec<_>>()
    };
    let mut commands = vec![("lower", [owned(&["lower", path]), owned(pin)].concat())];
    match pin {
        [] => commands.push(("info", owned(&["info", path]))),
        ["--edition", edition] => {
            commands.push(("info", owned(&["info", path, "--editions", edition])));
        }
        _ => {}
    }
    let (edition, target) = compile_target(pin);
    commands.push((
        "compile",
        owned(&[
            "compile",
            path,
            "--edition",
            edition,
            "--target",
            target,
            "--out",
            out_dir,
        ]),
    ));
    commands
}

/// Reads the diagnostic stream `check --format json` prints; a run-level line on stderr, such as
/// `E_PARTIAL_BUILD`'s count of lost scopes, is no `DiagnosticCode` and is not compared.
#[test]
fn each_fixture_s_diagnostic_stream_holds_its_code_as_its_one_error_at_its_pin_and_none_looser() {
    let tmp = TempDir::new().expect("tempdir");
    for (index, (code, pin, source)) in all_fixtures().enumerate() {
        let path = write_fixture(tmp.path(), index, source);
        let (exit, stream) = check_stream(&path, pin);
        assert_eq!(
            (exit, error_codes(&stream)),
            (1, vec![code]),
            "{code}: `check {}` refuses it with that code alone",
            pin.join(" "),
        );
        if !pin.is_empty() {
            let looser = looser(pin);
            let (exit, stream) = check_stream(&path, looser);
            assert_eq!(
                (exit, error_codes(&stream)),
                (0, Vec::new()),
                "{code}: `check {}` accepts it, so the pin is the least that refuses it",
                looser.join(" "),
            );
        }
    }
}

#[test]
fn build_commands_refuse_each_fixture_replaying_its_check_first() {
    let tmp = TempDir::new().expect("tempdir");
    for (index, (code, pin, source)) in all_fixtures().enumerate() {
        let path = write_fixture(tmp.path(), index, source);
        let (_, expected) = check_stream(&path, pin);
        let out_dir = path.parent().expect("fixture dir").join("out");
        let commands = build_commands(path.to_str().unwrap(), out_dir.to_str().unwrap(), pin);
        for (name, args) in commands {
            let argv: Vec<&str> = args.iter().map(String::as_str).collect();
            let out = cairn_argv(&argv);
            let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
            let actual = stderr_stream(&stderr);
            // A redirect keeps whatever a refusing command wrote to stdout.
            assert_eq!(
                (exit_code(&out), out.stdout.len()),
                (1, 0),
                "{code}: `{}` refuses it and writes nothing to stdout\n  stderr:\n{stderr}",
                argv.join(" "),
            );
            // A check pinned to a target lowers there as the build does, so nothing follows.
            if let [_, _, "--target", _] = pin {
                assert_eq!(
                    actual,
                    expected,
                    "{code}: `{}` must report the check stream alone\n  stderr:\n{stderr}",
                    argv.join(" "),
                );
                continue;
            }
            assert!(
                actual.starts_with(&expected),
                "{code}: `{}` must replay the check stream first\n  \
                 expected prefix: {expected:?}\n  actual: {actual:?}\n  stderr:\n{stderr}",
                argv.join(" "),
            );
            // Under an edition, `info` goes on to report each of its versions that refuses.
            if name == "info" && !pin.is_empty() {
                continue;
            }
            for diagnostic in &expected {
                let seen = actual.iter().filter(|d| *d == diagnostic).count();
                assert_eq!(
                    seen,
                    1,
                    "{code}: `{}` reported {diagnostic:?} {seen} times\n  \
                     actual: {actual:?}\n  stderr:\n{stderr}",
                    argv.join(" "),
                );
            }
        }
    }
}

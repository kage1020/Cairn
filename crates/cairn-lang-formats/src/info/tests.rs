use std::path::{Path, PathBuf};

use cairn_lang_core::lock::{
    HashHex, LOCK_SCHEMA_VERSION, LockInputs, LockTarget, Lockfile, hash_source,
};
use cairn_lang_core::resolve::{UnsupportedEntry, UnsupportedReason};
use cairn_lang_core::{CAIRN_VERSION, Edition, UnknownEdition};
use serde_json::json;

use super::*;
use crate::write_path::scratch_paths;

/// A source two editions lower apart: Bedrock's theme variant leaves a slot unbound.
const EDITION_SPECIFIC: &str = "@cairn 2026.06\n\n\
     theme shop_java:\n\
     \x20\x20slot wall           -> @wall.stone.cobble\n\
     \x20\x20slot floating_text  -> @sign.oak\n\n\
     theme shop_bedrock:\n\
     \x20\x20slot wall           -> @wall.stone.cobble\n\n\
     struct shop size=5x5\n\
     \x20\x20walls  class=outer mat_slot=wall height=3\n\
     \x20\x20window class=display side=front offset=2 y=2 size=1x1 mat_slot=floating_text\n";

const HUT: &str = "theme t:\n  slot a -> @cobblestone\n\nstruct hut size=3x3\n  floor mat_slot=a\n";

/// [`HUT`] with walls and a window whose `shape=` is no identifier, so its one finding is a warning.
const WARNED: &str = "theme t:\n  slot a -> @cobblestone\n\nstruct hut size=3x3\n  floor \
                      mat_slot=a\n  walls mat_slot=a height=3\n  window side=front offset=1 y=1 \
                      size=1x1 mat_slot=a shape=1\n";

const LOCK: &str = "no/such/dir/probe.crn.lock";

/// `info` on `source` at `probe.crn` with the lock `--lock` names, with what it sent its sink.
fn run_with(
    source: &str,
    lock: Option<&Path>,
    format: ReportFormat,
) -> (Result<InfoDocument, Refusal>, Vec<String>) {
    run_for(source, &RequestedEditions::default(), lock, format)
}

/// `info` on `source` at `probe.crn` for `editions`, as [`run_with`] gives it.
fn run_for(
    source: &str,
    editions: &RequestedEditions,
    lock: Option<&Path>,
    format: ReportFormat,
) -> (Result<InfoDocument, Refusal>, Vec<String>) {
    let request = InfoRequest {
        file: Path::new("probe.crn"),
        source,
        editions,
        lock,
        format,
    };
    let mut sink = Recorded::default();
    let result = info(&request, &mut sink);
    (result, sink.0)
}

/// `info` on `source` at `probe.crn` with `--lock` [`LOCK`], with what it sent its sink.
fn run(source: &str, format: ReportFormat) -> (Result<InfoDocument, Refusal>, Vec<String>) {
    run_with(source, Some(Path::new(LOCK)), format)
}

fn codes(found: &[Found]) -> Vec<&'static str> {
    found
        .iter()
        .map(|found| match found {
            Found::Core(d) => d.code.as_str(),
            Found::Circuit(d) => d.code.as_str(),
        })
        .collect()
}

#[test]
fn an_editions_list_keeps_each_edition_once_in_the_order_it_first_names_it() {
    let names = ["bedrock", "java", "bedrock"].map(str::to_owned);
    assert_eq!(
        requested_editions(&names).map(|asked| asked.as_slice().to_vec()),
        Ok(vec![Edition::Bedrock, Edition::Java]),
    );
    assert_eq!(
        RequestedEditions::default().as_slice(),
        [Edition::Java, Edition::Bedrock],
    );
}

#[test]
fn an_editions_list_naming_nothing_to_report_on_is_refused() {
    assert_eq!(requested_editions(&[]), Err(EditionsRefused::Empty));
    assert_eq!(
        requested_editions(&["java".to_owned(), " ".to_owned()]),
        Err(EditionsRefused::EmptyEntry),
    );
    assert_eq!(
        requested_editions(&["java".to_owned(), "pocket".to_owned()]),
        Err(EditionsRefused::Unknown(UnknownEdition {
            input: "pocket".to_owned()
        })),
    );
}

#[test]
fn a_source_that_does_not_parse_is_refused_with_the_parse_finding_alone() {
    let (result, sent) = run("struct\n", ReportFormat::Json);
    let refused = result.expect_err("an unparsable source has no report");
    assert_eq!(codes(&refused.findings), ["E_PARSE"]);
    assert_eq!(refused.palettes, [] as [String; 0]);
    assert_eq!(sent, [] as [String; 0]);
}

#[test]
fn a_report_carries_the_lock_it_read_and_sends_the_note_explaining_it() {
    let (result, sent) = run(HUT, ReportFormat::Json);
    let document = result.expect("a clean source is reported on");
    let value = serde_json::to_value(&document).expect("the document serialises");
    assert_eq!(
        value["verified_target"],
        json!({ "path": LOCK, "status": "missing" }),
    );
    // Sorted, since the key order follows whether `preserve_order` is unified into the build.
    let mut keys: Vec<&str> = value
        .as_object()
        .expect("the report is an object")
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "buildable_targets",
            "edition_portability",
            "inferred_range",
            "intended_targets",
            "recommended_test_targets",
            "registry_compat",
            "respelled",
            "semantic_sensitive",
            "verified_target",
        ],
        "the axes sit beside the row, one key for each: {value}",
    );
    assert_eq!(
        sent,
        [
            format!("note: no lockfile at {LOCK}, so no target is verified"),
            format!(
                "note: `cairn compile` refuses `--lock {LOCK}`, whose directory no/such/dir does \
                 not exist; create no/such/dir, or give `--lock` a path in a directory that \
                 exists, or leave it out to read probe.crn.lock"
            ),
        ],
    );
}

#[test]
fn the_declared_rows_carry_the_floor_and_the_targets_as_written_beside_the_versions_that_build() {
    let source = format!(
        "@requires version>=1.21\n@intended_targets [\"1.21.40\", \"1.21.4\", \"1.21.4\"]\n\n{HUT}"
    );
    let (result, _) = run(&source, ReportFormat::Json);
    let value = serde_json::to_value(result.expect("a clean source is reported on"))
        .expect("the document serialises");
    assert_eq!(
        (
            &value["registry_compat"],
            &value["buildable_targets"],
            &value["intended_targets"],
        ),
        (
            &json!({ "min": "1.21", "max": "latest" }),
            &json!([
                {
                    "edition": "java",
                    "buildable": ["1.21", "1.21.4", "26.3", "26.4.1"],
                    "considered": ["1.20.4", "1.21", "1.21.4", "26.3", "26.4.1"],
                },
                {
                    "edition": "bedrock",
                    "buildable": ["1.21.0", "1.21.40", "1.21.60", "1.26.60", "1.26.70"],
                    "considered": ["1.21.0", "1.21.40", "1.21.60", "1.26.60", "1.26.70"],
                },
            ]),
            &json!(["1.21.40", "1.21.4", "1.21.4"]),
        ),
    );
}

#[test]
fn a_lock_named_at_the_default_path_is_still_the_one_compile_is_told_to_write() {
    let lock = default_lock_path(Path::new("probe.crn"));
    let note = |compile: &str| {
        format!(
            "note: no lockfile at {}, so no target is verified; {compile} writes one",
            lock.display()
        )
    };
    let (beside, sent) = run_with(HUT, None, ReportFormat::Json);
    assert_eq!(
        beside
            .expect("a clean source is reported on")
            .verified_target
            .path,
        lock.display().to_string(),
    );
    assert_eq!(sent, [note("`cairn compile`")]);
    let (_, sent) = run_with(HUT, Some(&lock), ReportFormat::Json);
    assert_eq!(
        sent,
        [note(&format!("`cairn compile --lock {}`", lock.display()))]
    );
}

#[test]
fn a_lock_path_in_a_command_is_quoted_as_the_shell_reads_it_back() {
    let commands = if cfg!(windows) {
        [
            r#"`cairn compile --lock "my hut.lock"`"#,
            r#"`cairn compile --lock "it's.lock"`"#,
            r"`cairn compile --lock .\-x.lock`",
            "`cairn compile` with that lock path as `--lock`",
        ]
    } else {
        [
            "`cairn compile --lock 'my hut.lock'`",
            r"`cairn compile --lock 'it'\''s.lock'`",
            "`cairn compile --lock ./-x.lock`",
            r#""cairn compile --lock 'a`b.lock'""#,
        ]
    };
    for (lock, command) in ["my hut.lock", "it's.lock", "-x.lock", "a`b.lock"]
        .into_iter()
        .zip(commands)
    {
        let (_, sent) = run_with(HUT, Some(Path::new(lock)), ReportFormat::Json);
        assert_eq!(
            sent,
            [format!(
                "note: no lockfile at {lock}, so no target is verified; {command} writes one"
            )],
        );
    }
}

#[test]
fn a_warning_is_sent_to_the_sink_and_the_source_is_still_reported_on() {
    for format in [ReportFormat::Text, ReportFormat::Json] {
        let (result, sent) = run(WARNED, format);
        result.expect("a warning does not refuse the run");
        assert_eq!(
            sent.first().map(String::as_str),
            Some("finding W_IGNORED_ARGUMENT"),
            "{format:?}: {sent:?}",
        );
    }
}

#[test]
fn an_edition_error_is_held_for_the_document_or_sent_under_its_edition() {
    let (held, sent) = run(EDITION_SPECIFIC, ReportFormat::Json);
    assert_eq!(
        codes(
            &held
                .expect_err("the bedrock lowering refuses the run")
                .findings
        ),
        ["E_UNRESOLVED_SLOT"],
    );
    assert!(
        !sent.iter().any(|line| line.contains("--editions bedrock")),
        "no header over an edition whose only finding went to the document: {sent:?}",
    );

    let (reported, sent) = run(EDITION_SPECIFIC, ReportFormat::Text);
    assert_eq!(
        codes(
            &reported
                .expect_err("the bedrock lowering refuses the run")
                .findings
        ),
        [] as [&str; 0],
    );
    let header = sent
        .iter()
        .position(|line| line == "note: reported for --editions bedrock")
        .unwrap_or_else(|| panic!("the header naming the edition: {sent:?}"));
    assert_eq!(sent[header + 1], "finding E_UNRESOLVED_SLOT");
}

#[test]
fn an_unknown_painting_is_refused_in_the_name_of_an_edition_the_report_is_about() {
    let source = "theme t:\n  slot a -> @cobblestone\n\nstruct hut size=5x5\n  walls mat_slot=a \
                  height=3\n  painting variant=nosuch at=1,1,1 facing=north\n";
    for (editions, named) in [
        (&["bedrock"][..], "bedrock"),
        (&["java"], "java"),
        (&["java", "bedrock"], "java"),
    ] {
        let names: Vec<String> = editions.iter().map(|&name| name.to_owned()).collect();
        let asked = requested_editions(&names).expect("the editions are known");
        let (result, _) = run_for(source, &asked, None, ReportFormat::Json);
        let refusal = result.expect_err("no edition has the painting");
        let primaries: Vec<&str> = refusal
            .findings
            .iter()
            .map(|found| match found {
                Found::Core(d) => d.primary.as_str(),
                Found::Circuit(d) => d.primary.as_str(),
            })
            .collect();
        assert_eq!(
            primaries,
            [format!(
                "painting `variant=nosuch` is no painting `{named}` has"
            )],
            "{editions:?}",
        );
    }
}

#[test]
fn a_refused_palette_refuses_the_run_with_the_lines_it_sent_and_no_finding() {
    let source = "theme t:\n  slot step -> @oak_stairs[facing=up]\n\nstruct s size=3x3\n  floor \
                  mat_slot=step\n";
    let (result, sent) = run(source, ReportFormat::Json);
    let refused = result.expect_err("a palette the pack refuses has no report");
    assert_eq!(codes(&refused.findings), [] as [&str; 0]);
    assert_eq!(
        refused.palettes.first().map(String::as_str),
        Some(
            "error: the bedrock palette carries blockstates a registry pack is expected to \
             refuse, so this edition gets no portability figure:"
        ),
    );
    let at = sent
        .iter()
        .position(|line| *line == refused.palettes[0])
        .unwrap_or_else(|| panic!("the sink got the palette lines: {sent:?}"));
    assert_eq!(sent[at..at + refused.palettes.len()], refused.palettes[..]);
}

#[test]
fn a_failure_document_renders_each_finding_it_refuses() {
    let (result, _) = run("struct\n", ReportFormat::Json);
    let refused = result.expect_err("an unparsable source has no report");
    let document = refused.document("struct\n");
    let value = serde_json::to_value(&document).expect("the document serialises");
    let rendered: Vec<&str> = value["diagnostics"]
        .as_array()
        .expect("a diagnostics array")
        .iter()
        .filter_map(|d| d["code"].as_str())
        .collect();
    assert_eq!(rendered, ["E_PARSE"]);
}

/// A directory holding [`HUT`] as `hut.crn`, removed when the test ends.
fn hut_on_disk() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().expect("temp dir");
    let file = dir.path().join("hut.crn");
    std::fs::write(&file, HUT).expect("write source");
    (dir, file)
}

/// `info` on [`HUT`] at `file` with `--lock lock`, with what it sent its sink.
fn run_at(file: &Path, lock: &Path) -> (InfoDocument, Vec<String>) {
    run_on_disk(file, Some(lock))
}

/// `info` on [`HUT`] at `file`, with `--lock` when `lock` is given, and what it sent its sink.
fn run_on_disk(file: &Path, lock: Option<&Path>) -> (InfoDocument, Vec<String>) {
    let editions = RequestedEditions::default();
    let request = InfoRequest {
        file,
        source: HUT,
        editions: &editions,
        lock,
        format: ReportFormat::Json,
    };
    let mut sink = Recorded::default();
    let document = info(&request, &mut sink).expect("a clean source is reported on");
    (document, sink.0)
}

#[test]
fn a_lock_flag_whose_scratch_file_is_the_source_gives_the_fix_rather_than_a_compile() {
    let dir = tempfile::tempdir().expect("temp dir");
    let file = dir.path().join("notes.tmp");
    std::fs::write(&file, HUT).expect("write source");
    let lock = dir.path().join("notes");

    let (document, sent) = run_at(&file, &lock);

    assert_eq!(document.verified_target.reading, LockReading::Missing);
    let (file, lock) = (file.display(), lock.display());
    assert_eq!(
        sent,
        [
            format!("note: no lockfile at {lock}, so no target is verified"),
            format!(
                "note: `cairn compile` refuses `--lock {lock}`, whose scratch file {file} names \
                 {file}, the source; give `--lock` a `.lock` path, or leave it out to read \
                 {file}.lock"
            ),
        ],
    );
}

#[test]
fn a_taken_scratch_path_names_the_entry_to_move_aside_rather_than_a_compile() {
    let (dir, file) = hut_on_disk();
    let lock = dir.path().join("hut.crn.lock");
    let [staged, backup] = scratch_paths(&lock);
    std::fs::write(&staged, "").expect("write scratch");
    std::fs::write(&backup, "").expect("write scratch");
    let missing = format!(
        "note: no lockfile at {}, so no target is verified",
        lock.display()
    );
    let refused = |asked: &str, scratch: &Path| {
        format!(
            "note: `cairn compile` refuses {asked}, whose scratch path {0} already holds an \
             entry; move {0} aside",
            scratch.display(),
        )
    };

    for (flag, asked) in [
        (None, format!("to write {}", lock.display())),
        (Some(lock.as_path()), format!("`--lock {}`", lock.display())),
    ] {
        assert_eq!(
            run_on_disk(&file, flag).1,
            [
                missing.clone(),
                refused(&asked, &staged),
                refused(&asked, &backup),
            ],
        );
    }
}

#[test]
fn a_lock_flag_naming_a_directory_gives_a_file_in_it_rather_than_a_compile() {
    let (dir, file) = hut_on_disk();
    let locks = dir.path().join("locks");
    std::fs::create_dir(&locks).expect("make directory");
    let unread = |path: &Path| {
        format!(
            "note: {}: the lockfile could not be read (lockfile I/O: a directory, not a file)",
            path.display(),
        )
    };

    assert_eq!(
        run_at(&file, &locks).1,
        [
            unread(&locks),
            format!(
                "note: `cairn compile` refuses `--lock {}`, which is a directory; give `--lock` a \
                 `.lock` path, such as `{}`, or leave it out to read {}.lock",
                locks.display(),
                locks.join("hut.crn.lock").display(),
                file.display(),
            ),
        ],
    );

    let default = dir.path().join("hut.crn.lock");
    std::fs::create_dir(&default).expect("make directory");
    assert_eq!(
        run_on_disk(&file, None).1,
        [
            unread(&default),
            format!(
                "note: `cairn compile` refuses to write {0}, which is a directory; move {0} \
                 aside, or give `--lock` a `.lock` path elsewhere",
                default.display(),
            ),
        ],
    );
}

#[test]
fn a_lock_flag_naming_the_source_gives_the_fix_rather_than_a_compile() {
    let (_dir, file) = hut_on_disk();

    let (document, sent) = run_at(&file, &file);

    let LockReading::Unreadable {
        kind: UnreadableKind::Invalid,
        error,
    } = &document.verified_target.reading
    else {
        panic!("the source is no lock: {:?}", document.verified_target);
    };
    let file = file.display();
    assert_eq!(
        sent,
        [
            format!("note: {file}: the lockfile could not be read ({error})"),
            format!(
                "note: `cairn compile` refuses `--lock {file}`, which names {file}, the source; \
                 give `--lock` a `.lock` path, or leave it out to read {file}.lock"
            ),
        ],
    );
}

#[test]
fn a_lock_flag_ending_in_crn_gives_the_fix_rather_than_a_compile() {
    let (dir, file) = hut_on_disk();
    let lock = dir.path().join("other.crn");
    let fix = format!(
        "note: `cairn compile` refuses `--lock {lock}`, which ends in `.crn` as a source does; \
         give `--lock` a `.lock` path, such as `{lock}.lock`, or leave it out to read {file}.lock",
        lock = lock.display(),
        file = file.display(),
    );

    let (_, sent) = run_at(&file, &lock);
    assert_eq!(
        sent,
        [
            format!(
                "note: no lockfile at {}, so no target is verified",
                lock.display()
            ),
            fix.clone(),
        ],
    );

    Lockfile {
        lock_schema_version: LOCK_SCHEMA_VERSION,
        source_hash: hash_source("an earlier revision"),
        cairn_version: CAIRN_VERSION.to_owned(),
        target: LockTarget {
            edition: Edition::Java,
            mc_version: "1.21.4".to_owned(),
            data_version: 4189,
        },
        inputs: LockInputs::zero(),
        resolved_ir_hash: HashHex::zero(),
        verified: true,
        member_version_sensitivity: Vec::new(),
        placements: Vec::new(),
        walkways: Vec::new(),
    }
    .write_to_path(&lock)
    .expect("the lock is written");
    let (_, sent) = run_at(&file, &lock);
    assert_eq!(
        sent,
        [
            format!(
                "note: {} has changed since {} was written, so its target was verified for \
                 another revision of the file",
                file.display(),
                lock.display(),
            ),
            fix,
        ],
    );
}

#[test]
fn a_default_lock_linked_to_the_source_gives_the_link_fix_rather_than_a_compile() {
    let (dir, file) = hut_on_disk();
    let scratch = dir.path().join("hut.crn.lock.tmp");
    std::fs::hard_link(&file, &scratch).expect("hard link");

    let (document, sent) = run_on_disk(&file, None);

    assert_eq!(document.verified_target.reading, LockReading::Missing);
    let (file, scratch) = (file.display(), scratch.display());
    assert_eq!(
        sent,
        [
            format!("note: no lockfile at {file}.lock, so no target is verified"),
            format!(
                "note: `cairn compile` refuses to write {file}.lock, whose scratch file {scratch} \
                 names {file}, the source; a link makes them one file, so give `--lock` a `.lock` \
                 path elsewhere"
            ),
        ],
    );
}

#[test]
fn a_lock_flag_linked_to_the_source_gives_the_link_fix_and_offers_the_default_only_when_free() {
    let (dir, file) = hut_on_disk();
    let hard = dir.path().join("hard.lock");
    std::fs::hard_link(&file, &hard).expect("hard link");
    let refused = |lock: &Path, leave_out: &str| {
        let (document, sent) = run_at(&file, lock);
        let LockReading::Unreadable {
            kind: UnreadableKind::Invalid,
            error,
        } = &document.verified_target.reading
        else {
            panic!("the source is no lock: {:?}", document.verified_target);
        };
        let (shown, file) = (lock.display(), file.display());
        assert_eq!(
            sent,
            [
                format!("note: {shown}: the lockfile could not be read ({error})"),
                format!(
                    "note: `cairn compile` refuses `--lock {shown}`, which names {file}, the \
                     source; a link makes them one file, so give `--lock` a `.lock` path \
                     elsewhere{leave_out}"
                ),
            ],
            "--lock {shown}",
        );
    };

    refused(
        &hard,
        &format!(", or leave it out to read {}.lock", file.display()),
    );
    let default = default_lock_path(&file);
    std::fs::hard_link(&file, &default).expect("hard link");
    refused(&default, "");
}

#[cfg(unix)]
#[test]
fn a_lock_path_the_file_system_cannot_answer_for_names_no_compile() {
    let (dir, file) = hut_on_disk();
    let lock = dir.path().join("notes");
    let looped = dir.path().join("notes.tmp");
    std::os::unix::fs::symlink(&looped, &looped).expect("symlink to itself");
    let error = std::fs::metadata(&looped).expect_err("a loop reaches no file");

    let (document, sent) = run_at(&file, &lock);

    assert_eq!(document.verified_target.reading, LockReading::Missing);
    let (file, lock, looped) = (file.display(), lock.display(), looped.display());
    assert_eq!(
        sent,
        [
            format!("note: no lockfile at {lock}, so no target is verified"),
            format!(
                "note: `cairn compile` refuses to write {lock}, since it cannot tell {looped} \
                 from {file}, the source ({error}); check that {looped} can be read, or give \
                 `--lock` a `.lock` path elsewhere, or leave it out to read {file}.lock"
            ),
        ],
    );
}

#[test]
fn a_lock_path_too_long_for_the_file_system_is_to_be_given_a_shorter_one() {
    let (dir, hut) = hut_on_disk();
    // The lock's own name fits, and its `.tmp` scratch path does not.
    let file = dir.path().join(format!("{}.crn", "b".repeat(243)));
    std::fs::write(&file, HUT).expect("write source");
    let lock = default_lock_path(&file);
    let [staged, _] = scratch_paths(&lock);
    let error = std::fs::metadata(&staged).expect_err("the name is too long");
    let refused = |(document, sent): (InfoDocument, Vec<String>), leave_out: &str| {
        assert_eq!(document.verified_target.reading, LockReading::Missing);
        let (lock, staged) = (lock.display(), staged.display());
        assert_eq!(
            sent,
            [
                format!("note: no lockfile at {lock}, so no target is verified"),
                format!(
                    "note: `cairn compile` refuses to write {lock}, since the file system does \
                     not take {staged} ({error}); give `--lock` a `.lock` path it takes, such as \
                     a shorter one{leave_out}"
                ),
            ],
        );
    };

    refused(run_on_disk(&file, None), "");
    refused(run_at(&file, &lock), "");
    refused(
        run_at(&hut, &lock),
        &format!(", or leave it out to read {}.lock", hut.display()),
    );
}

#[test]
fn a_raw_bedrock_id_built_for_java_is_reported_with_the_java_blocks_the_state_map_writes_as_it() {
    let source = "struct s size=3x3\n  \
                  raw_block mat=minecraft:unlit_redstone_torch at=1,0,1\n  \
                  raw_block mat=minecraft:unlit_redstone_torch[facing=north] at=0,0,1\n";
    let (result, sent) = run(source, ReportFormat::Text);
    let document = result.expect("info reports on the source");
    let java = &document.axes.edition_portability[0];
    assert_eq!(java.edition, Edition::Java);
    let entry = |states: &str, mapped: &[&str]| UnsupportedEntry {
        id: "minecraft:unlit_redstone_torch".to_owned(),
        states: states.to_owned(),
        reason: UnsupportedReason::AbsentFromEdition {
            suggestion: None,
            aliases: Vec::new(),
            mapped: mapped.iter().map(|&block| block.to_owned()).collect(),
            shared: Vec::new(),
        },
    };
    assert_eq!(
        java.unsupported_entries,
        [
            entry(
                "",
                &[
                    "minecraft:redstone_torch[lit=false]",
                    "minecraft:redstone_wall_torch[lit=false]",
                ],
            ),
            entry(
                "facing=north",
                &["minecraft:redstone_wall_torch[facing=north,lit=false]"],
            ),
        ],
    );
    assert_eq!(
        sent[..3],
        [
            "note: what `unsupported: 2` counts on java:",
            "  note: `minecraft:unlit_redstone_torch` — no supported version of this edition \
             declares that id; it spells the block `minecraft:redstone_torch[lit=false]`, \
             `minecraft:redstone_wall_torch[lit=false]`, per the Bedrock state map",
            "  note: `minecraft:unlit_redstone_torch[facing=north]` — no \
             supported version of this edition declares that id; it spells the block \
             `minecraft:redstone_wall_torch[facing=north,lit=false]`, per the Bedrock state map",
        ],
    );
}

//! `cairn lower <file>` end to end: the IR in each format, and the findings on stderr.

use std::collections::BTreeSet;
use std::fs;
use tempfile::TempDir;

use crate::common::{
    Run, WALL_LEVER, assert_stream, cairn, crn_examples, examples_dir, write_source,
};

#[test]
fn cottage_exits_zero_and_names_the_struct() {
    let path = examples_dir().join("cottage.crn");
    let out = cairn("lower", &[path.to_str().unwrap()]);
    assert!(
        out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr),
    );
    let stdout = String::from_utf8(out.stdout).expect("utf-8");
    assert!(
        stdout.contains("struct::cottage"),
        "expected scope key in stdout, got: {stdout}",
    );
    assert!(
        stdout.contains("dims=11x10x9"),
        "expected dims line, got: {stdout}",
    );
}

#[test]
fn json_format_round_trips_as_block_array_ir() {
    let path = examples_dir().join("cottage.crn");
    let out = cairn("lower", &[path.to_str().unwrap(), "--format", "json"]);
    assert!(out.status.success());
    let stdout = String::from_utf8(out.stdout).expect("utf-8");
    let parsed: serde_json::Value = serde_json::from_str(&stdout).expect("valid JSON");
    let cottage = &parsed["structures"]["struct::cottage"];
    assert_eq!(cottage["dims"]["x"], 11);
    assert_eq!(cottage["dims"]["y"], 10);
    assert_eq!(cottage["dims"]["z"], 9);
    let palette = cottage["palette"].as_array().expect("palette is an array");
    let ids: Vec<&str> = palette
        .iter()
        .map(|p| p["id"].as_str().expect("id is a string"))
        .collect();
    assert!(ids.contains(&"minecraft:air"));
    assert!(ids.contains(&"minecraft:cobblestone"));
    assert!(ids.contains(&"minecraft:oak_planks"));
    assert!(ids.contains(&"minecraft:spruce_stairs"));
    assert!(ids.contains(&"minecraft:glass_pane"));
}

#[test]
fn members_under_edition_guards_are_left_out_and_counted_in_a_note() {
    let path = examples_dir().join("edition-fallback.crn");
    let out = cairn("lower", &[path.to_str().unwrap(), "--format", "json"]);
    let stderr = String::from_utf8(out.stderr).expect("utf-8");
    assert_eq!(out.status.code(), Some(0), "stderr={stderr}");
    assert_eq!(
        stderr,
        "note: no edition is pinned here, so the 2 members under `@edition` guards are left out; \
         `cairn lower --edition E` lowers the ones E's guards hold\n",
    );
    let parsed: serde_json::Value = serde_json::from_slice(&out.stdout).expect("valid JSON");
    let palette = parsed["structures"]["struct::shop"]["palette"]
        .as_array()
        .expect("palette is an array");
    let mut ids: Vec<&str> = palette
        .iter()
        .map(|p| p["id"].as_str().expect("id is a string"))
        .collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(
        ids,
        [
            "minecraft:air",
            "minecraft:cobblestone",
            "minecraft:oak_door",
            "minecraft:oak_sign",
            "minecraft:stone_bricks",
        ],
    );
}

/// The distinct block ids of the struct `key` in the JSON IR `stdout`, sorted.
fn palette_ids(stdout: &str, key: &str) -> Vec<String> {
    let parsed: serde_json::Value = serde_json::from_str(stdout).expect("valid JSON");
    let ids: BTreeSet<String> = parsed["structures"][key]["palette"]
        .as_array()
        .expect("palette is an array")
        .iter()
        .map(|p| p["id"].as_str().expect("id is a string").to_owned())
        .collect();
    ids.into_iter().collect()
}

#[test]
fn an_edition_pin_lowers_the_members_its_guards_hold() {
    let path = examples_dir().join("edition-fallback.crn");
    let run = Run::from(cairn(
        "lower",
        &[
            path.to_str().unwrap(),
            "--edition",
            "bedrock",
            "--format",
            "json",
        ],
    ));
    assert_eq!(run.code, Some(0), "stderr={}", run.stderr);
    assert_eq!(run.stderr, "");
    assert_eq!(
        palette_ids(&run.stdout, "struct::shop"),
        [
            "minecraft:air",
            "minecraft:cobblestone",
            "minecraft:light_block_15",
            "minecraft:stone_bricks",
            "minecraft:wall_sign",
            "minecraft:wooden_door",
        ],
    );
}

#[test]
fn a_struct_rises_over_its_circuit_only_where_an_edition_is_pinned() {
    let path = examples_dir().join("redstone-door.crn");
    let file = path.to_str().unwrap();
    let dims = |stdout: &str| {
        let parsed: serde_json::Value = serde_json::from_str(stdout).expect("valid JSON");
        parsed["structures"]["struct::gatehouse"]["dims"].clone()
    };
    let unpinned = Run::from(cairn("lower", &[file, "--format", "json"]));
    assert_eq!(unpinned.code, Some(0), "stderr={}", unpinned.stderr);
    assert_eq!(
        unpinned.stderr,
        "note: no edition is pinned here, so the circuit of the scope with a `circuit` line is \
         left out; `cairn lower --edition E` lays the ones E builds\n",
    );
    assert_eq!(
        dims(&unpinned.stdout),
        serde_json::json!({"x": 9, "y": 5, "z": 7})
    );
    for edition in ["java", "bedrock"] {
        let pinned = Run::from(cairn(
            "lower",
            &[file, "--edition", edition, "--format", "json"],
        ));
        assert_eq!(pinned.code, Some(0), "{edition}: stderr={}", pinned.stderr);
        assert_eq!(pinned.stderr, "", "{edition}");
        assert_eq!(
            dims(&pinned.stdout),
            serde_json::json!({"x": 9, "y": 8, "z": 7}),
            "{edition}"
        );
        let parsed: serde_json::Value = serde_json::from_str(&pinned.stdout).expect("valid JSON");
        assert_eq!(
            parsed["members"]["struct::gatehouse"][0]["role"], "circuit",
            "{edition}"
        );
    }
}

#[test]
fn a_circuit_finding_fails_a_lower_pinned_to_an_edition() {
    let tmp = TempDir::new().expect("tempdir");
    let file = write_source(tmp.path(), "wall-lever.crn", WALL_LEVER);
    let file = file.to_str().unwrap();
    let pinned = Run::from(cairn("lower", &[file, "--edition", "java"]));
    assert_eq!(pinned.code, Some(1), "stderr={}", pinned.stderr);
    assert_stream(
        &pinned.stderr,
        &[(8, 3, "error", "E_ROUTE_UNREACHABLE_COMPONENT")],
    );
    assert_eq!(pinned.stdout, "");
    let unpinned = Run::from(cairn("lower", &[file]));
    assert_eq!(unpinned.code, Some(0), "stderr={}", unpinned.stderr);
    assert_stream(&unpinned.stderr, &[]);
}

#[test]
fn the_note_counts_the_members_under_guards_and_not_the_guards() {
    let source = "struct s size=5x5\n  raw_block mat=minecraft:dirt at=1,0,1\n  @edition java\n    \
                  raw_block mat=minecraft:stone at=2,0,2\n    raw_block mat=minecraft:stone at=3,0,3\n";
    let tmp = TempDir::new().expect("tempdir");
    let src_path = write_source(tmp.path(), "guarded.crn", source);
    let run = Run::from(cairn("lower", &[src_path.to_str().unwrap()]));
    assert_eq!(run.code, Some(0), "stderr={}", run.stderr);
    assert_eq!(
        run.stderr,
        "note: no edition is pinned here, so the 2 members under `@edition` guards are left out; \
         `cairn lower --edition E` lowers the ones E's guards hold\n",
    );
}

#[test]
fn a_guarded_line_check_refuses_fails_the_lowering_that_leaves_it_out() {
    let source = "struct s size=5x5\n  @edition java\n    raw_block mat=minecraft:stone at=2,4,2\n  \
                  raw_block mat=minecraft:dirt at=1,0,1\n";
    let tmp = TempDir::new().expect("tempdir");
    let src_path = write_source(tmp.path(), "guarded.crn", source);
    let run = Run::from(cairn("lower", &[src_path.to_str().unwrap()]));
    assert_eq!(run.code, Some(1), "stderr={}", run.stderr);
    assert_stream(&run.stderr, &[(3, 5, "error", "E_INVALID_MEMBER")]);
    assert_eq!(run.stdout, "");
}

#[test]
fn an_id_only_bedrock_can_have_is_lowered_with_no_edition_and_refused_for_java() {
    let tmp = TempDir::new().expect("tempdir");
    let src = write_source(
        tmp.path(),
        "golem.crn",
        "struct s size=5x5\n  raw_block mat=minecraft:dirt at=2,0,2\n  \
         spawn at=1,0,1 type=mymod:Golem\n",
    );
    let file = src.to_str().unwrap();
    let unpinned = Run::from(cairn("lower", &[file, "--format", "json"]));
    assert_eq!(unpinned.code, Some(0), "stderr={}", unpinned.stderr);
    assert_stream(&unpinned.stderr, &[]);
    let ir: serde_json::Value = serde_json::from_str(&unpinned.stdout).expect("valid JSON");
    assert_eq!(
        ir["structures"]["struct::s"]["entities"][0]["id"],
        "mymod:Golem"
    );
    let java = Run::from(cairn("lower", &[file, "--edition", "java"]));
    assert_eq!(java.code, Some(1), "stderr={}", java.stderr);
    assert_stream(&java.stderr, &[(3, 3, "error", "E_INVALID_MEMBER")]);
}

#[test]
fn the_ascii_dump_lists_each_member_that_built_a_cell_by_its_address() {
    let source = concat!(
        "theme t:\n",
        "  slot wall -> @cobblestone\n",
        "\n",
        "struct s size=3x3\n",
        "  level y=2\n",
        "    walls mat_slot=wall height=1\n",
        "  walls id=shell mat_slot=wall height=1\n",
    );
    let tmp = TempDir::new().expect("tempdir");
    let path = write_source(tmp.path(), "members.crn", source);
    let run = Run::from(cairn("lower", &[path.to_str().unwrap()]));
    assert_eq!(run.code, Some(0), "stderr={}", run.stderr);
    let listing: Vec<&str> = run
        .stdout
        .lines()
        .skip_while(|line| *line != "  members:")
        .take_while(|line| !line.starts_with("  y="))
        .collect();
    assert_eq!(
        listing,
        [
            "  members:",
            "    walls[0]  id=shell",
            "    level[0].walls[0]"
        ],
    );
}

/// `count` distinct block ids, each a colour of a dyed block.
fn dyed_blocks(count: usize) -> Vec<String> {
    const COLOURS: [&str; 16] = [
        "white",
        "orange",
        "magenta",
        "light_blue",
        "yellow",
        "lime",
        "pink",
        "gray",
        "light_gray",
        "cyan",
        "purple",
        "blue",
        "brown",
        "green",
        "red",
        "black",
    ];
    const KINDS: [&str; 7] = [
        "wool",
        "concrete",
        "terracotta",
        "glazed_terracotta",
        "concrete_powder",
        "stained_glass",
        "carpet",
    ];
    let ids: Vec<String> = KINDS
        .iter()
        .flat_map(|kind| {
            COLOURS
                .iter()
                .map(move |colour| format!("minecraft:{colour}_{kind}"))
        })
        .take(count)
        .collect();
    assert_eq!(
        ids.len(),
        count,
        "only {} dyed blocks",
        COLOURS.len() * KINDS.len()
    );
    ids
}

/// How many characters a cell takes in the one-row `y=0` slice `cairn lower` draws for a struct
/// of a row of `blocks` and one cell of air past them, and each cell's block, read back through
/// the palette listing.
fn slice_read_back(blocks: &[String]) -> (usize, Vec<String>) {
    use std::fmt::Write as _;
    let mut source = format!("@cairn 2026.06\nstruct s size={}x1\n", blocks.len() + 1);
    for (x, id) in blocks.iter().enumerate() {
        let _ = writeln!(source, "  raw_block mat={id} at={x},0,0 origin=imported");
    }
    let tmp = TempDir::new().expect("tempdir");
    let path = write_source(tmp.path(), "row.crn", &source);
    let run = Run::from(cairn("lower", &[path.to_str().unwrap()]));
    assert_eq!(run.code, Some(0), "stderr={}", run.stderr);
    let lines: Vec<&str> = run.stdout.lines().collect();
    let glyphs: Vec<(&str, &str)> = lines
        .iter()
        .skip_while(|line| **line != "  palette:")
        .skip(1)
        .take_while(|line| line.starts_with("    ["))
        .map(|line| {
            let (_, entry) = line.split_once("] ").expect("an index column");
            entry.split_once("  ").expect("glyph and id")
        })
        .collect();
    assert_eq!(glyphs.len(), blocks.len() + 1, "{}", run.stdout);
    let width = glyphs[0].0.len();
    assert!(
        glyphs.iter().all(|(glyph, _)| glyph.len() == width),
        "{glyphs:?}"
    );
    let distinct: BTreeSet<&str> = glyphs.iter().map(|(glyph, _)| *glyph).collect();
    assert_eq!(distinct.len(), glyphs.len(), "{glyphs:?}");
    let row = lines
        .iter()
        .skip_while(|line| **line != "  y=0")
        .nth(1)
        .expect("the slice's one row")
        .strip_prefix("    ")
        .expect("indented");
    assert_eq!(row.len(), (blocks.len() + 1) * width, "{row}");
    let cells = (0..=blocks.len())
        .map(|x| {
            let cell = &row[x * width..(x + 1) * width];
            let (_, id) = glyphs
                .iter()
                .find(|(glyph, _)| *glyph == cell)
                .unwrap_or_else(|| panic!("`{cell}` is no palette entry's glyph"));
            (*id).to_owned()
        })
        .collect();
    (width, cells)
}

#[test]
fn the_ascii_slice_draws_each_of_92_blocks_with_a_character_of_its_own() {
    let blocks = dyed_blocks(92);
    let mut expected = blocks.clone();
    expected.push("minecraft:air".to_owned());
    assert_eq!(slice_read_back(&blocks), (1, expected));
}

#[test]
fn past_92_blocks_the_ascii_slice_widens_every_cell_to_keep_each_glyph_its_own() {
    let blocks = dyed_blocks(93);
    let mut expected = blocks.clone();
    expected.push("minecraft:air".to_owned());
    assert_eq!(slice_read_back(&blocks), (2, expected));
}

#[test]
fn deferred_member_warnings_print_to_stderr() {
    // A struct has one roof, so the one over the lower storey defers.
    let source = concat!(
        "theme t:\n",
        "  slot floor -> @spruce_planks\n",
        "\n",
        "struct s size=2x2\n",
        "  roof kind=flat\n",
        "  level y=1\n",
        "    roof kind=flat\n",
    );
    let tmp = TempDir::new().expect("tempdir");
    let src_path = tmp.path().join("level-roof.crn");
    fs::write(&src_path, source).expect("write source");
    let out = cairn("lower", &[src_path.to_str().unwrap()]);
    let stderr = String::from_utf8(out.stderr).expect("utf-8");
    assert_eq!(out.status.code(), Some(0), "stderr={stderr}");
    assert_stream(&stderr, &[(7, 5, "warning", "W_DEFERRED_MEMBER")]);
    assert!(
        stderr.contains("a `roof` over a lower storey is not yet supported"),
        "the deferred primary should name what is not lowered, stderr={stderr}",
    );
}

/// An abstract token no target has, on line 2, which `check` passes and only lowering looks up.
const TOKEN_TYPO: &str = concat!(
    "theme t:\n",
    "  slot floor -> @floor.wood.broadlef\n",
    "\n",
    "struct s size=2x2\n",
    "  floor mat_slot=floor\n",
);

#[test]
fn a_lowering_stage_error_exits_one() {
    let tmp = TempDir::new().expect("tempdir");
    let src_path = write_source(tmp.path(), "token-typo.crn", TOKEN_TYPO);
    let run = Run::from(cairn("lower", &[src_path.to_str().unwrap()]));
    assert_eq!(run.code, Some(1), "stderr={}", run.stderr);
    assert_stream(&run.stderr, &[(2, 17, "error", "E_UNKNOWN_ABSTRACT_TOKEN")]);
    assert_eq!(run.stdout, "");
}

/// A block Java first declares at 1.21.4, on line 2.
const PALE_OAK_SHED: &str = concat!(
    "struct shed size=3x3\n",
    "  raw_block mat=minecraft:pale_oak_planks at=1,0,1\n",
);

#[test]
fn a_target_checks_block_ids_against_its_version() {
    let tmp = TempDir::new().expect("tempdir");
    let path = write_source(tmp.path(), "shed.crn", PALE_OAK_SHED);
    let path = path.to_str().unwrap();

    let before = Run::from(cairn(
        "lower",
        &[path, "--edition", "java", "--target", "1.20.4"],
    ));
    assert_eq!(before.code, Some(1), "stderr={}", before.stderr);
    assert_stream(&before.stderr, &[(2, 17, "error", "E_UNKNOWN_ID")]);
    assert_eq!(before.stdout, "");

    let unpinned = Run::from(cairn("lower", &[path, "--edition", "java"]));
    assert_eq!(unpinned.code, Some(0), "stderr={}", unpinned.stderr);
    let since = Run::from(cairn(
        "lower",
        &[
            path,
            "--edition",
            "java",
            "--target",
            "1.21.4",
            "--format",
            "json",
        ],
    ));
    assert_eq!(since.code, Some(0), "stderr={}", since.stderr);
    assert_eq!(
        palette_ids(&since.stdout, "struct::shed"),
        ["minecraft:air", "minecraft:pale_oak_planks"],
    );
}

/// Asserts `stderr` ends in the one line refusing Java `9.9.9`.
fn assert_ends_in_the_unshipped_refusal(stderr: &str) {
    let last = stderr.lines().last().unwrap_or_default();
    assert!(
        last.starts_with("error: unsupported java target `9.9.9`. supported targets: "),
        "stderr={stderr}",
    );
}

#[test]
fn a_target_the_edition_does_not_ship_is_refused_after_the_source_is_lowered() {
    let tmp = TempDir::new().expect("tempdir");
    let path = write_source(tmp.path(), "token-typo.crn", TOKEN_TYPO);
    let run = Run::from(cairn(
        "lower",
        &[
            path.to_str().unwrap(),
            "--edition",
            "java",
            "--target",
            "9.9.9",
        ],
    ));
    assert_eq!(run.code, Some(1), "stderr={}", run.stderr);
    assert_stream(&run.stderr, &[(2, 17, "error", "E_UNKNOWN_ABSTRACT_TOKEN")]);
    assert_ends_in_the_unshipped_refusal(&run.stderr);
    assert_eq!(run.stdout, "");
}

#[test]
fn the_json_report_of_an_unshipped_target_is_the_source_findings() {
    let tmp = TempDir::new().expect("tempdir");
    for (name, source, codes) in [
        (
            "token-typo.crn",
            TOKEN_TYPO,
            &["E_UNKNOWN_ABSTRACT_TOKEN"][..],
        ),
        ("shed.crn", PALE_OAK_SHED, &[]),
    ] {
        let path = write_source(tmp.path(), name, source);
        let run = Run::from(cairn(
            "lower",
            &[
                path.to_str().unwrap(),
                "--edition",
                "java",
                "--target",
                "9.9.9",
                "--format",
                "json",
            ],
        ));
        assert_eq!(run.code, Some(1), "{name}: stderr={}", run.stderr);
        let document: serde_json::Value =
            serde_json::from_str(&run.stdout).expect("one JSON document");
        let reported: Vec<&str> = document["diagnostics"]
            .as_array()
            .expect("the failure document")
            .iter()
            .map(|d| d["code"].as_str().expect("a code"))
            .collect();
        assert_eq!(reported, codes, "{name}");
        assert_eq!(
            run.stderr.lines().count(),
            1,
            "{name}: stderr={}",
            run.stderr
        );
        assert_ends_in_the_unshipped_refusal(&run.stderr);
    }
}

#[test]
fn a_target_without_an_edition_is_a_usage_error() {
    let path = examples_dir().join("cottage.crn");
    let run = Run::from(cairn(
        "lower",
        &[path.to_str().unwrap(), "--target", "1.21.4"],
    ));
    assert_eq!(run.code, Some(2), "stderr={}", run.stderr);
    assert_eq!(run.stdout, "");
}

#[test]
fn all_examples_exit_zero() {
    for path in crn_examples() {
        let out = cairn("lower", &[path.to_str().unwrap()]);
        assert!(
            out.status.success(),
            "{} should exit 0, stderr={}",
            path.display(),
            String::from_utf8_lossy(&out.stderr),
        );
    }
}

#[test]
fn a_note_that_points_at_a_second_line_is_printed_with_its_position() {
    let dir = TempDir::new().expect("tempdir");
    let path = dir.path().join("conflict.crn");
    fs::write(
        &path,
        concat!(
            "theme t:\n",
            "  slot wall -> @cobblestone\n",
            "  slot glass -> @glass_pane\n",
            "\n",
            "struct t size=7x5\n",
            "  walls mat_slot=wall height=3\n",
            "  door side=front at=center\n",
            "  window side=front y=1 offset=3 size=1x2 mat_slot=glass\n",
        ),
    )
    .expect("write source");

    let out = cairn("lower", &[path.to_str().unwrap()]);
    assert!(
        out.status.success(),
        "a warning must not fail the lower, stderr={}",
        String::from_utf8_lossy(&out.stderr),
    );
    let stderr = String::from_utf8(out.stderr).expect("utf-8");
    assert!(
        stderr.contains(":8:3: warning[W_PHASE_CONFLICT]"),
        "the finding anchors at the `window` on line 8, got: {stderr}",
    );
    assert!(
        stderr.contains(":7:3:   note: overwritten member declared here"),
        "the note must carry the `door` line's position, got: {stderr}",
    );
    assert!(
        stderr.contains(
            "
  note: If the override is deliberate"
        ),
        "a span-less note keeps the bare `  note:` form, got: {stderr}",
    );
}

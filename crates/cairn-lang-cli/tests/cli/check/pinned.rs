//! `cairn check --edition E --target V`: the check gate runs the lowering pass `compile` runs,
//! against the same id table, writing nothing.

use std::path::PathBuf;

use crate::common::{assert_stream, cairn, compile, crn_examples, examples_dir};

/// A theme slot bound to a block no version has.
const UNKNOWN_ID: &str =
    "theme t:\n  slot floor -> @totally_not_a_block\nstruct s size=2x2\n  floor mat_slot=floor\n";

/// A slot bound to an id Bedrock writes only from 1.21.60: 1.21.0 writes every head as `skull`.
const RENAMED_ID: &str =
    "theme t:\n  slot floor -> @skeleton_skull\nstruct s size=2x2\n  floor mat_slot=floor\n";

/// A typo'd abstract token, a lowering-stage error needing no id table, in a struct whose walls
/// still paint, so it is not a lost scope.
const ABSTRACT_TOKEN_TYPO: &str = concat!(
    "@cairn 2026.06\n\n",
    "theme t:\n",
    "  slot floor -> @floor.wood.broadlef\n",
    "  slot wall -> @cobblestone\n\n",
    "struct s size=3x3\n",
    "  floor mat_slot=floor\n",
    "  walls mat_slot=wall height=2\n",
);

/// A gable roof bound outside the stair family: `E_INCOMPATIBLE_MATERIAL`.
const ROOF_OUTSIDE_THE_STAIR_FAMILY: &str = concat!(
    "@cairn 2026.06\n\n",
    "theme t:\n",
    "  slot wall -> @cobblestone\n",
    "  slot roof -> @cobblestone\n\n",
    "struct hut size=5x3\n",
    "  walls class=outer mat_slot=wall height=3 to_roof=false\n",
    "  roof kind=gable mat_slot=roof overhang=0\n",
);

/// Two scopes, one of which lowers to nothing — the `E_PARTIAL_BUILD` shape.
const ONE_SCOPE_WITHOUT_A_SIZE: &str = concat!(
    "@cairn 2026.06\n\n",
    "theme t:\n",
    "  slot floor -> @oak_planks\n\n",
    "struct good size=2x2\n",
    "  floor mat_slot=floor\n\n",
    "struct bad\n",
    "  floor mat_slot=floor\n",
);

/// The only scope's floor naming a slot its theme does not declare, an error that empties it.
const ONLY_SCOPE_UNRESOLVED: &str =
    "theme t:\n  slot floor -> @oak_planks\nstruct s size=2x2\n  floor mat_slot=nope\n";

/// A source with nothing to report, so its array is `[]`.
const NOTHING_TO_REPORT: &str = concat!(
    "@cairn 2026.06\n\n",
    "theme t:\n",
    "  slot floor -> @oak_planks\n\n",
    "struct s size=2x2\n",
    "  floor mat_slot=floor\n",
);

/// The same unknown id, through a `def` three `place` rows instantiate.
const UNKNOWN_ID_PLACED_THREE_TIMES: &str = concat!(
    "@cairn 2026.06\n\n",
    "theme t:\n",
    "  slot floor -> @totally_not_a_block\n\n",
    "def hut size=2x2:\n",
    "  floor mat_slot=floor\n\n",
    "site s:\n",
    "  place id=a use=hut theme=t at=origin\n",
    "  place id=b use=hut theme=t east_of=a gap=4\n",
    "  place id=c use=hut theme=t east_of=b gap=4\n",
);

/// A slot bound to a state Bedrock 1.21.40's map has no form for, which its other versions carry.
const STATE_ONE_MAP_LACKS: &str =
    "theme t:\n  slot f -> @cherry_wood[axis=x]\n\nstruct s size=3x3\n  floor mat_slot=f\n";

/// A slot bound to a value only Bedrock 1.26.60's map holds, read from the first Java release with it.
const VALUE_ONLY_THE_NEWEST_MAP_HOLDS: &str = "theme t:\n  slot f -> @noteblock[instrument=trumpet]\n\n\
     struct s size=3x3\n  floor mat_slot=f\n";

/// An item frame hung in the cell a `fill` builds stone in.
const FRAME_ON_A_BLOCK: &str = concat!(
    "theme t:\n",
    "  slot floor -> @oak_planks\n",
    "  slot dark -> @stone\n\n",
    "struct room size=9x9:\n",
    "  floor mat_slot=floor\n",
    "  walls mat_slot=floor height=3\n",
    "  fill mat_slot=dark from=4,1,4 to=4,1,4\n",
    "  item_frame id=f at=4,1,4 facing=up\n",
);

/// Two item frames hung in one cell.
const TWO_FRAMES_IN_ONE_CELL: &str = concat!(
    "theme t:\n",
    "  slot floor -> @oak_planks\n\n",
    "struct room size=9x9:\n",
    "  floor mat_slot=floor\n",
    "  walls mat_slot=floor height=3\n",
    "  item_frame id=a at=4,1,4 facing=up\n",
    "  item_frame id=b at=4,1,4 facing=north\n",
);

fn fixture(dir: &std::path::Path, source: &str) -> PathBuf {
    let path = dir.join("s.crn");
    std::fs::write(&path, source).expect("write fixture");
    path
}

#[test]
fn a_pinned_target_reports_an_id_that_target_does_not_declare() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let src = fixture(tmp.path(), UNKNOWN_ID);
    let out = cairn(
        "check",
        &[
            src.to_str().unwrap(),
            "--edition",
            "java",
            "--target",
            "1.21.4",
        ],
    );
    let stderr = String::from_utf8(out.stderr).expect("utf-8");
    assert_eq!(out.status.code(), Some(1), "stderr={stderr}");
    assert_stream(
        &stderr,
        &[
            (2, 17, "error", "E_UNKNOWN_ID"),
            (0, 0, "error", "E_PARTIAL_BUILD"),
        ],
    );
    assert!(
        stderr.contains("java 1.21.4"),
        "the refusal names the pinned target, got: {stderr}",
    );
}

#[test]
fn without_a_target_the_same_source_still_passes() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let src = fixture(tmp.path(), UNKNOWN_ID);
    let out = cairn("check", &[src.to_str().unwrap()]);
    let stderr = String::from_utf8(out.stderr).expect("utf-8");
    assert_eq!(out.status.code(), Some(0), "stderr={stderr}");
    // An `--edition` pin alone is not a version either.
    let out = cairn("check", &[src.to_str().unwrap(), "--edition", "java"]);
    let stderr = String::from_utf8(out.stderr).expect("utf-8");
    assert_eq!(out.status.code(), Some(0), "stderr={stderr}");
}

/// `spec/versioning-editions` "A floor is weighed against the registry": `check` weighs no floor.
#[test]
fn a_pinned_check_weighs_no_floor_against_the_blocks_the_build_paints() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let src = fixture(
        tmp.path(),
        "@requires bedrock version>=1.21.40\ntheme t:\n  slot floor -> @stonebrick\nstruct s \
         size=2x2\n  floor mat_slot=floor\n",
    );
    let out = cairn(
        "check",
        &[
            src.to_str().unwrap(),
            "--edition",
            "bedrock",
            "--target",
            "1.21.0",
        ],
    );
    let stderr = String::from_utf8(out.stderr).expect("utf-8");
    assert_eq!(out.status.code(), Some(0), "stderr={stderr}");
    assert_eq!(
        stderr, "",
        "no `E_REQUIRES_CONFLICT` and no `E_VERSION_CAP`"
    );
}

#[test]
fn a_renamed_id_is_judged_per_version_not_per_edition() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let src = fixture(tmp.path(), RENAMED_ID);

    let refused = cairn(
        "check",
        &[
            src.to_str().unwrap(),
            "--edition",
            "bedrock",
            "--target",
            "1.21.0",
        ],
    );
    let stderr = String::from_utf8(refused.stderr).expect("utf-8");
    assert_eq!(refused.status.code(), Some(1), "stderr={stderr}");
    assert_stream(
        &stderr,
        &[
            (2, 17, "error", "E_UNKNOWN_ID"),
            (0, 0, "error", "E_PARTIAL_BUILD"),
        ],
    );
    // From the pack's alias table, not a distance search.
    assert!(
        stderr.contains("minecraft:skull"),
        "the older spelling is the repair, got: {stderr}",
    );

    let accepted = cairn(
        "check",
        &[
            src.to_str().unwrap(),
            "--edition",
            "bedrock",
            "--target",
            "1.21.60",
        ],
    );
    let stderr = String::from_utf8(accepted.stderr).expect("utf-8");
    assert_eq!(accepted.status.code(), Some(0), "stderr={stderr}");
}

#[test]
fn the_json_report_carries_the_unknown_id_payload() {
    // The one CLI run whose JSON carries `DiagnosticData::UnknownId`.
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let src = fixture(tmp.path(), UNKNOWN_ID);
    let out = cairn(
        "check",
        &[
            src.to_str().unwrap(),
            "--edition",
            "java",
            "--target",
            "1.21.4",
            "--format",
            "json",
        ],
    );
    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8(out.stdout).expect("utf-8");
    let parsed: serde_json::Value = serde_json::from_str(&stdout).expect("one JSON document");
    let first = parsed
        .as_array()
        .and_then(|a| a.first())
        .unwrap_or_else(|| panic!("a diagnostics array with the finding in it: {stdout}"));
    assert_eq!(first["code"], "E_UNKNOWN_ID", "got: {stdout}");
    assert_eq!(first["data"]["kind"], "unknown_id", "got: {stdout}");
    assert_eq!(
        first["data"]["id"], "minecraft:totally_not_a_block",
        "got: {stdout}",
    );
    assert_eq!(first["data"]["registry"], "java 1.21.4", "got: {stdout}");
    assert_eq!(first["data"]["origin"], "authored", "got: {stdout}");
}

#[test]
fn a_string_longer_than_an_nbt_string_holds_is_refused_by_check_and_compile_alike() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let src = fixture(
        tmp.path(),
        &format!(
            "theme t:\n  slot m -> @cobblestone\n\nstruct s size=4x4\n  walls mat_slot=m height=3\n  \
         sign at=1,1,1 text=\"{}\"\n",
            "é".repeat(32_768)
        ),
    );
    let path = src.to_str().unwrap();
    let refusal = |encoding: &str| {
        format!(
            "{path}:6:3: error[E_INVALID_MEMBER]: `sign` at 1,1,1 keeps the string `{}…`, which \
             takes 65536 bytes of {encoding}, past the 65535 an NBT string holds\n  \
             note: shorten the string\n",
            "é".repeat(32),
        )
    };
    for (edition, target, encoding) in [
        ("java", "26.3", "Modified UTF-8"),
        ("bedrock", "1.21.60", "UTF-8"),
    ] {
        let pin = [path, "--edition", edition, "--target", target];
        for command in ["check", "compile"] {
            let run = cairn(command, &pin);
            let stderr = String::from_utf8(run.stderr).expect("utf-8");
            assert_eq!(
                (run.status.code(), stderr),
                (Some(1), refusal(encoding)),
                "{command} {edition}",
            );
        }
    }
}

/// `cairn check` and `cairn compile` pinned to one Bedrock `target`, as their exit codes.
fn check_and_compile_exits(src: &std::path::Path, target: &str) -> (Option<i32>, Option<i32>) {
    let out = tempfile::TempDir::new().expect("out tempdir");
    let checked = cairn(
        "check",
        &[
            src.to_str().unwrap(),
            "--edition",
            "bedrock",
            "--target",
            target,
        ],
    );
    let lock = out.path().join("s.lock");
    let compiled = compile(src, "bedrock", target, out.path(), Some(&lock));
    (checked.status.code(), compiled.status.code())
}

#[test]
fn a_pinned_target_reports_a_state_its_map_has_no_form_for() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let src = fixture(tmp.path(), STATE_ONE_MAP_LACKS);
    let pinned = |target| {
        cairn(
            "check",
            &[
                src.to_str().unwrap(),
                "--edition",
                "bedrock",
                "--target",
                target,
            ],
        )
    };

    let refused = pinned("1.21.40");
    let stderr = String::from_utf8(refused.stderr).expect("utf-8");
    assert_eq!(refused.status.code(), Some(1), "stderr={stderr}");
    assert_stream(&stderr, &[(5, 3, "error", "E_STATE_UNMAPPED")]);

    let accepted = pinned("1.21.60");
    let stderr = String::from_utf8(accepted.stderr).expect("utf-8");
    assert_eq!(accepted.status.code(), Some(0), "stderr={stderr}");
    assert_stream(&stderr, &[]);
}

#[test]
fn the_json_report_carries_the_state_unmapped_payload() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let src = fixture(tmp.path(), STATE_ONE_MAP_LACKS);
    let out = cairn(
        "check",
        &[
            src.to_str().unwrap(),
            "--edition",
            "bedrock",
            "--target",
            "1.21.40",
            "--format",
            "json",
        ],
    );
    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8(out.stdout).expect("utf-8");
    let parsed: serde_json::Value = serde_json::from_str(&stdout).expect("one JSON document");
    let data: Vec<&serde_json::Value> = parsed
        .as_array()
        .unwrap_or_else(|| panic!("a diagnostics array: {stdout}"))
        .iter()
        .map(|finding| &finding["data"])
        .collect();
    assert_eq!(
        data,
        [&serde_json::json!({
                "kind": "state_unmapped",
                "id": "minecraft:cherry_wood",
                "states": "axis=x",
            "registry": "bedrock 1.21.40",
        })],
        "got: {stdout}",
    );
}

#[test]
fn a_value_only_another_versions_map_holds_refuses_check_and_compile_alike() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let src = fixture(tmp.path(), VALUE_ONLY_THE_NEWEST_MAP_HOLDS);
    for (target, exit) in [
        ("1.21.0", 1),
        ("1.21.40", 1),
        ("1.21.60", 1),
        ("1.26.60", 0),
    ] {
        assert_eq!(
            check_and_compile_exits(&src, target),
            (Some(exit), Some(exit)),
            "at {target}",
        );
    }
}

#[test]
fn a_bedrock_frame_in_a_taken_cell_refuses_check_and_compile_alike_at_its_line() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    for (source, line) in [(FRAME_ON_A_BLOCK, 9), (TWO_FRAMES_IN_ONE_CELL, 8)] {
        let src = fixture(tmp.path(), source);
        let checked = cairn(
            "check",
            &[
                src.to_str().unwrap(),
                "--edition",
                "bedrock",
                "--target",
                "1.21.60",
            ],
        );
        let stderr = String::from_utf8(checked.stderr).expect("utf-8");
        assert_eq!(checked.status.code(), Some(1), "{stderr}");
        assert_stream(&stderr, &[(line, 3, "error", "E_FRAME_CELL_TAKEN")]);

        let out = tmp.path().join(line.to_string());
        let compiled = compile(&src, "bedrock", "1.21.60", &out, Some(&out.join("s.lock")));
        assert_eq!(compiled.status.code(), Some(1));
        assert_eq!(
            String::from_utf8(compiled.stderr).expect("utf-8"),
            stderr,
            "the compile refuses with the check's findings, before the writer",
        );
        assert!(!out.exists(), "nothing is written");
    }
}

#[test]
fn target_without_edition_is_refused_as_a_usage_error() {
    // `spec/compilation` "Target axes" forbids `--target` alone; the file is never read.
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let src = fixture(tmp.path(), UNKNOWN_ID);
    let out = cairn("check", &[src.to_str().unwrap(), "--target", "1.21.4"]);
    let stderr = String::from_utf8(out.stderr).expect("utf-8");
    assert_eq!(out.status.code(), Some(2), "stderr={stderr}");
    assert!(
        stderr.contains("--edition"),
        "the message names the flag that is missing, got: {stderr}",
    );
}

#[test]
fn a_target_the_edition_does_not_ship_refuses_the_run() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let src = fixture(tmp.path(), UNKNOWN_ID);
    let out = cairn(
        "check",
        &[
            src.to_str().unwrap(),
            "--edition",
            "java",
            "--target",
            "9.9.9",
        ],
    );
    let stderr = String::from_utf8(out.stderr).expect("utf-8");
    assert_eq!(out.status.code(), Some(1), "stderr={stderr}");
    assert!(
        stderr.contains("unsupported java target `9.9.9`"),
        "the same refusal `cairn compile` gives, got: {stderr}",
    );
}

#[test]
fn a_target_that_does_not_resolve_still_lowers_the_file() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let src = fixture(tmp.path(), ABSTRACT_TOKEN_TYPO);
    let out = cairn(
        "check",
        &[
            src.to_str().unwrap(),
            "--edition",
            "java",
            "--target",
            "9.9.9",
        ],
    );
    let stderr = String::from_utf8(out.stderr).expect("utf-8");
    assert_eq!(out.status.code(), Some(1), "stderr={stderr}");
    let finding = stderr
        .find("E_UNKNOWN_ABSTRACT_TOKEN")
        .unwrap_or_else(|| panic!("the lowering-stage finding must survive: {stderr}"));
    let refusal = stderr
        .find("unsupported java target")
        .unwrap_or_else(|| panic!("premise: the target is still refused: {stderr}"));
    assert!(finding < refusal, "the file comes first, got: {stderr}");
    // No `E_UNKNOWN_ID`: no version is pinned to ask.
    assert_stream(&stderr, &[(4, 17, "error", "E_UNKNOWN_ABSTRACT_TOKEN")]);
}

#[test]
fn the_json_report_of_an_unshipped_target_is_the_findings_and_the_exit_code() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let src = fixture(tmp.path(), ABSTRACT_TOKEN_TYPO);
    let out = cairn(
        "check",
        &[
            src.to_str().unwrap(),
            "--edition",
            "java",
            "--target",
            "9.9.9",
            "--format",
            "json",
        ],
    );
    let stdout = String::from_utf8(out.stdout).expect("utf-8");
    let stderr = String::from_utf8(out.stderr).expect("utf-8");
    assert_eq!(out.status.code(), Some(1), "stderr={stderr}");
    let parsed: serde_json::Value = serde_json::from_str(&stdout).expect("one JSON document");
    let codes: Vec<&str> = parsed
        .as_array()
        .expect("an array of findings")
        .iter()
        .filter_map(|d| d["code"].as_str())
        .collect();
    assert!(
        codes.contains(&"E_UNKNOWN_ABSTRACT_TOKEN"),
        "the array reports what was checked, got: {stdout}",
    );
    assert!(
        stderr.contains("unsupported java target `9.9.9`"),
        "and the refusal is on stderr, got: {stderr}",
    );
}

#[test]
fn a_json_consumer_tells_a_run_level_refusal_by_the_exit_over_an_errorless_array() {
    // Both sources raise warnings at most, so each refusal fails the run without an element.
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let partial = fixture(tmp.path(), ONE_SCOPE_WITHOUT_A_SIZE);
    let clean = tmp.path().join("clean.crn");
    std::fs::write(&clean, NOTHING_TO_REPORT).expect("write fixture");

    let rows: [(&PathBuf, &str, &str, &[&str]); 2] = [
        (
            &partial,
            "1.21.4",
            "error[E_PARTIAL_BUILD]",
            &["W_STRUCT_NO_SIZE"],
        ),
        (&clean, "9.9.9", "unsupported java target `9.9.9`", &[]),
    ];
    for (src, target, refusal, expected) in rows {
        let out = cairn(
            "check",
            &[
                src.to_str().unwrap(),
                "--edition",
                "java",
                "--target",
                target,
                "--format",
                "json",
            ],
        );
        let stdout = String::from_utf8(out.stdout).expect("utf-8");
        let stderr = String::from_utf8(out.stderr).expect("utf-8");
        assert_eq!(out.status.code(), Some(1), "{refusal}: stderr={stderr}");
        let parsed: serde_json::Value = serde_json::from_str(&stdout).expect("one JSON document");
        let findings = parsed.as_array().expect("an array of findings");
        let codes: Vec<&str> = findings.iter().filter_map(|d| d["code"].as_str()).collect();
        assert_eq!(codes, expected, "{refusal}: got: {stdout}");
        assert!(
            findings.iter().all(|d| d["severity"] != "error"),
            "{refusal}: the refusal is not an element, got: {stdout}",
        );
        assert!(stderr.contains(refusal), "got: {stderr}");
    }
}

#[test]
fn a_lowering_finding_that_is_not_an_id_verdict_reaches_a_pinned_check() {
    let tmp = tempfile::TempDir::new().expect("tempdir");

    let token = fixture(tmp.path(), ABSTRACT_TOKEN_TYPO);
    let out = cairn(
        "check",
        &[
            token.to_str().unwrap(),
            "--edition",
            "java",
            "--target",
            "1.21.4",
        ],
    );
    let stderr = String::from_utf8(out.stderr).expect("utf-8");
    assert_eq!(out.status.code(), Some(1), "stderr={stderr}");
    assert_stream(&stderr, &[(4, 17, "error", "E_UNKNOWN_ABSTRACT_TOKEN")]);
    assert!(stderr.contains("floor.wood.broadleaf"), "got: {stderr}");

    let roof = tmp.path().join("hut.crn");
    std::fs::write(&roof, ROOF_OUTSIDE_THE_STAIR_FAMILY).expect("write fixture");
    let out = cairn(
        "check",
        &[
            roof.to_str().unwrap(),
            "--edition",
            "java",
            "--target",
            "1.21.4",
        ],
    );
    let stderr = String::from_utf8(out.stderr).expect("utf-8");
    assert_eq!(out.status.code(), Some(1), "stderr={stderr}");
    assert_stream(&stderr, &[(5, 16, "error", "E_INCOMPATIBLE_MATERIAL")]);
}

#[test]
fn a_lost_scope_refuses_the_pinned_check_as_it_refuses_the_compile() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let src = fixture(tmp.path(), ONE_SCOPE_WITHOUT_A_SIZE);
    let out = cairn(
        "check",
        &[
            src.to_str().unwrap(),
            "--edition",
            "java",
            "--target",
            "1.21.4",
        ],
    );
    let stderr = String::from_utf8(out.stderr).expect("utf-8");
    assert_eq!(out.status.code(), Some(1), "stderr={stderr}");
    assert!(
        stderr.contains("error[E_PARTIAL_BUILD]") && stderr.contains("1 of 2 requested scopes"),
        "got: {stderr}",
    );
    assert!(
        stderr.contains("`struct::bad` produced no voxels"),
        "the refusal names what was lost, got: {stderr}",
    );
    assert!(
        !stderr.contains("refusing to certify"),
        "that is the compile's reason, not this one, got: {stderr}",
    );
    let out = cairn("check", &[src.to_str().unwrap()]);
    let stderr = String::from_utf8(out.stderr).expect("utf-8");
    assert_eq!(out.status.code(), Some(0), "stderr={stderr}");
    assert!(!stderr.contains("E_PARTIAL_BUILD"), "got: {stderr}");
}

#[test]
fn an_unshipped_target_is_reported_where_the_build_also_loses_a_scope() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let rows = [
        (
            ONE_SCOPE_WITHOUT_A_SIZE,
            "{src}:9:1: warning[W_STRUCT_NO_SIZE]: struct `bad` has no `size=WxH`; block-array \
             lowering skipped it\n  \
             note: add a `size=WxH` header to give the struct a voxel footprint\n",
        ),
        (
            ONLY_SCOPE_UNRESOLVED,
            "{src}:4:3: error[E_UNRESOLVED_SLOT]: `mat_slot=nope` is not declared in theme `t`\n  \
             note: expected one of: floor\n  \
             note: add `slot nope -> @...` to theme `t` or correct the slot name\n",
        ),
    ];
    for (source, findings) in rows {
        let src = fixture(tmp.path(), source);
        let expected = format!(
            "{}error: unsupported java target `1.21.5`. did you mean `1.21.4`? supported \
             targets: 1.20.4, 1.21, 1.21.4, 26.3, 26.4.1, latest\n",
            findings.replace("{src}", &src.display().to_string()),
        );
        let checked = cairn(
            "check",
            &[
                src.to_str().unwrap(),
                "--edition",
                "java",
                "--target",
                "1.21.5",
            ],
        );
        let out_dir = tmp.path().join("out");
        let compiled = compile(&src, "java", "1.21.5", &out_dir, None);
        for (command, out) in [("check", checked), ("compile", compiled)] {
            let stderr = String::from_utf8(out.stderr).expect("utf-8");
            assert_eq!(stderr, expected, "{command}");
            assert_eq!(out.status.code(), Some(1), "{command}: stderr={stderr}");
        }
        assert!(!out_dir.exists(), "nothing is written");
    }
}

#[test]
fn latest_pins_a_version_like_any_other_target() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let src = fixture(tmp.path(), UNKNOWN_ID);
    let out = cairn(
        "check",
        &[
            src.to_str().unwrap(),
            "--edition",
            "java",
            "--target",
            "latest",
        ],
    );
    let stderr = String::from_utf8(out.stderr).expect("utf-8");
    assert_eq!(out.status.code(), Some(1), "stderr={stderr}");
    assert_stream(
        &stderr,
        &[
            (2, 17, "error", "E_UNKNOWN_ID"),
            (0, 0, "error", "E_PARTIAL_BUILD"),
        ],
    );
    assert!(
        !stderr.contains("java latest"),
        "the refusal names the resolved version, got: {stderr}",
    );
}

#[test]
fn a_bad_target_is_reported_after_the_findings_in_the_file() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    // The theme gives the floor a block, so the struct is not a lost scope.
    let src = fixture(
        tmp.path(),
        "theme t:\n  slot floor -> @stone\n\nstruct s size=2x2 size=3x3\n  floor mat_slot=floor\n",
    );
    let out = cairn(
        "check",
        &[
            src.to_str().unwrap(),
            "--edition",
            "java",
            "--target",
            "9.9.9",
        ],
    );
    let stderr = String::from_utf8(out.stderr).expect("utf-8");
    assert_eq!(out.status.code(), Some(1), "stderr={stderr}");
    let finding = stderr
        .find("E_DUPLICATE_SIZE")
        .unwrap_or_else(|| panic!("premise: the file's own finding is reported: {stderr}"));
    let usage = stderr
        .find("unsupported java target")
        .unwrap_or_else(|| panic!("premise: the target is still refused: {stderr}"));
    assert!(finding < usage, "got: {stderr}");
}

#[test]
fn every_shipped_example_passes_the_pinned_check_on_both_editions() {
    for path in crn_examples() {
        for edition in ["java", "bedrock"] {
            let out = cairn(
                "check",
                &[
                    path.to_str().unwrap(),
                    "--edition",
                    edition,
                    "--target",
                    "latest",
                ],
            );
            let stderr = String::from_utf8(out.stderr).expect("utf-8");
            assert_eq!(
                out.status.code(),
                Some(0),
                "{} on {edition}: stderr={stderr}",
                path.display(),
            );
        }
    }
}

#[test]
fn a_clean_example_passes_the_pinned_check_and_writes_nothing() {
    // From a scratch directory, so an artifact or lockfile written beside the source would show.
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let src = tmp.path().join("cottage.crn");
    std::fs::copy(examples_dir().join("cottage.crn"), &src).expect("copy example");
    let out = cairn(
        "check",
        &[
            src.to_str().unwrap(),
            "--edition",
            "java",
            "--target",
            "1.21.4",
        ],
    );
    let stderr = String::from_utf8(out.stderr).expect("utf-8");
    assert_eq!(out.status.code(), Some(0), "stderr={stderr}");
    assert!(stderr.trim().is_empty(), "nothing to report, got: {stderr}");

    let mut left: Vec<String> = std::fs::read_dir(tmp.path())
        .expect("read scratch dir")
        .map(|entry| {
            entry
                .expect("read an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    left.sort();
    assert_eq!(left, vec!["cottage.crn".to_owned()], "check writes nothing");
}

#[test]
fn a_pinned_target_reports_an_unknown_id_once_per_source_line() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let src = fixture(tmp.path(), UNKNOWN_ID_PLACED_THREE_TIMES);
    let out = cairn(
        "check",
        &[
            src.to_str().unwrap(),
            "--edition",
            "java",
            "--target",
            "1.21.4",
        ],
    );
    let stderr = String::from_utf8(out.stderr).expect("utf-8");
    assert_eq!(out.status.code(), Some(1), "stderr={stderr}");
    let refusals = stderr.matches("E_UNKNOWN_ID").count();
    assert_eq!(
        refusals, 1,
        "three placements read one slot line and there is one id to fix; \
         got {refusals} copies in: {stderr}",
    );
}

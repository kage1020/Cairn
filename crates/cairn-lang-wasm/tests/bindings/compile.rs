//! `compile`: the findings, the run-level messages, the IR and the structure files of one build.

use std::collections::BTreeSet;
use std::io::Read;

use cairn_lang_core::Edition;
use cairn_lang_core::Severity;
use cairn_lang_core::check::RenderedNote;
use cairn_lang_formats::build::run_level::RenderedRunLevelMessage;
use cairn_lang_wasm::report::compile;
use flate2::read::GzDecoder;
use serde_json::json;

use crate::common::{BUILD, codes, example};

fn names(compiled: &cairn_lang_wasm::report::Compiled) -> Vec<&str> {
    compiled
        .artifacts
        .iter()
        .map(|artifact| artifact.name.as_str())
        .collect()
}

fn note(message: &str) -> RenderedNote {
    RenderedNote {
        line: None,
        col: None,
        message: message.to_owned(),
    }
}

#[test]
fn a_clean_build_answers_its_ir_beside_one_structure_file_per_structure() {
    let compiled = compile(BUILD, Edition::Java, "latest");
    assert_eq!(
        serde_json::to_value(&compiled).expect("serialize"),
        json!({
            "ok": true,
            "diagnostics": [],
            "run_level": [],
            "ir": {
                "structures": {
                    "struct::s": {
                        "dims": { "x": 2, "y": 1, "z": 2 },
                        "palette": [{ "id": "minecraft:air" }, { "id": "minecraft:oak_planks" }],
                        "voxels": [1, 1, 1, 1],
                        "source_scope": "struct::s",
                    },
                },
                "members": {
                    "struct::s": [{
                        "role": "floor",
                        "address": "floor[0]",
                        "resolved_state": [{
                            "state": { "id": "minecraft:oak_planks" },
                            "runs": [
                                { "from": [0, 0, 0], "len": 2 },
                                { "from": [0, 0, 1], "len": 2 },
                            ],
                        }],
                        "geometry": {
                            "anchor": [0, 0, 0],
                            "declared_bbox": { "min": [0, 0, 0], "max": [1, 0, 1] },
                            "actual_bbox": { "min": [0, 0, 0], "max": [1, 0, 1] },
                        },
                    }],
                },
            },
        }),
    );
    assert_eq!(names(&compiled), ["s.nbt"]);
    let mut nbt = Vec::new();
    GzDecoder::new(compiled.artifacts[0].bytes.as_slice())
        .read_to_end(&mut nbt)
        .expect("a `.nbt` is gzip");
    // A root compound tag with an empty name, big-endian.
    assert_eq!(nbt[..3], [10, 0, 0]);
}

#[test]
fn bedrock_writes_an_uncompressed_little_endian_mcstructure() {
    let compiled = compile(BUILD, Edition::Bedrock, "latest");
    assert!(compiled.ok, "{compiled:?}");
    assert_eq!(names(&compiled), ["s.mcstructure"]);
    // A root compound tag with an empty name, little-endian, then the `format_version` int.
    assert_eq!(compiled.artifacts[0].bytes[..4], [10, 0, 0, 3]);
}

#[test]
fn a_site_writes_each_placed_structure_and_walkway_in_the_irs_order() {
    let compiled = compile(&example("village"), Edition::Java, "latest");
    assert!(compiled.ok, "{compiled:?}");
    assert_eq!(
        names(&compiled),
        [
            "home1.nbt",
            "home2.nbt",
            "home3.nbt",
            "hamlet_walkway_home1_entry__home2_entry.nbt",
            "hamlet_walkway_home1_entry__home3_entry.nbt",
        ],
    );
    let ir = compiled.ir.expect("an ok build answers its IR");
    assert_eq!(ir.structures.len(), compiled.artifacts.len());
}

#[test]
fn a_parse_failure_is_the_one_finding_and_answers_no_ir() {
    let compiled = compile("struct s size=\n", Edition::Java, "latest");
    assert!(!compiled.ok);
    assert_eq!(codes(&compiled.diagnostics), [("E_PARSE", 1, 15)]);
    assert_eq!(compiled.diagnostics[0].severity, Severity::Error);
    assert_eq!(compiled.run_level, []);
    assert!(compiled.ir.is_none());
    assert_eq!(compiled.artifacts, []);
}

#[test]
fn an_id_the_target_lacks_is_a_finding_that_refuses_the_build_before_its_ir() {
    let source =
        "theme t:\n  slot floor -> @pale_oak_planks\nstruct s size=2x2\n  floor mat_slot=floor\n";
    let compiled = compile(source, Edition::Java, "1.21");
    assert!(!compiled.ok);
    assert_eq!(codes(&compiled.diagnostics), [("E_UNKNOWN_ID", 2, 17)]);
    assert_eq!(
        compiled.diagnostics[0].primary,
        "`minecraft:pale_oak_planks` is not a block in `java 1.21`",
    );
    assert_eq!(compiled.run_level, []);
    assert!(compiled.ir.is_none());
    assert_eq!(compiled.artifacts, []);
}

#[test]
fn an_unshipped_target_is_refused_beside_the_findings_with_the_ir_kept() {
    let compiled = compile(BUILD, Edition::Java, "1.2");
    assert!(!compiled.ok);
    assert_eq!(codes(&compiled.diagnostics), []);
    assert_eq!(
        compiled.run_level,
        [RenderedRunLevelMessage {
            code: None,
            severity: Severity::Error,
            line: None,
            col: None,
            primary: "unsupported java target `1.2`. did you mean `1.21`? supported targets: \
                      1.20.4, 1.21, 1.21.4, 26.3, 26.4.1, latest"
                .to_owned(),
            notes: Vec::new(),
        }],
    );
    assert!(compiled.ir.is_some());
    assert_eq!(compiled.artifacts, []);
}

#[test]
fn an_unshipped_target_is_refused_beside_an_error_finding_and_answers_no_ir() {
    let source =
        "theme t:\n  slot floor -> @oak_planks\nstruct s size=2x2\n  floor mat_slot=nope\n";
    let compiled = compile(source, Edition::Java, "1.2");
    assert!(!compiled.ok);
    assert_eq!(codes(&compiled.diagnostics), [("E_UNRESOLVED_SLOT", 4, 3)]);
    assert_eq!(
        compiled.run_level,
        [RenderedRunLevelMessage {
            code: None,
            severity: Severity::Error,
            line: None,
            col: None,
            primary: "unsupported java target `1.2`. did you mean `1.21`? supported targets: \
                      1.20.4, 1.21, 1.21.4, 26.3, 26.4.1, latest"
                .to_owned(),
            notes: Vec::new(),
        }],
    );
    assert!(compiled.ir.is_none());
    assert_eq!(compiled.artifacts, []);
}

#[test]
fn a_floor_the_target_is_below_is_a_finding_at_its_line_and_no_run_level_refusal() {
    let source = format!("@cairn 2026.7\n\n@requires version>=1.21\n{BUILD}");
    let compiled = compile(&source, Edition::Java, "1.20.4");
    assert!(!compiled.ok);
    assert_eq!(
        serde_json::to_value(&compiled.diagnostics).expect("serialises"),
        json!([{
            "code": "E_VERSION_CAP",
            "severity": "error",
            "line": 3,
            "col": 1,
            "end_line": 3,
            "end_col": 24,
            "primary": "this file requires version>=1.21 (target 1.20.4)",
            "notes": [
                { "message": "valid java targets: 1.21, 1.21.4, 26.3, 26.4.1" },
                { "message": "fix: --target 1.21, or lower the `@requires` floor" },
            ],
            "data": {
                "kind": "version_cap",
                "edition": "java",
                "floor": "version>=1.21",
                "target": "1.20.4",
                "valid": ["1.21", "1.21.4", "26.3", "26.4.1"],
            },
        }]),
    );
    assert_eq!(compiled.run_level, []);
    assert!(compiled.ir.is_none());
    assert_eq!(compiled.artifacts, []);
}

#[test]
fn a_scope_that_lowers_to_nothing_refuses_the_partial_build() {
    let source = "theme t:\n  slot floor -> @oak_planks\nstruct good size=2x2\n  floor mat_slot=floor\n\
                  struct bad\n  floor mat_slot=floor\n";
    let compiled = compile(source, Edition::Java, "latest");
    assert!(!compiled.ok);
    assert_eq!(codes(&compiled.diagnostics), [("W_STRUCT_NO_SIZE", 5, 1)]);
    assert_eq!(
        compiled.run_level,
        [RenderedRunLevelMessage {
            code: Some("E_PARTIAL_BUILD"),
            severity: Severity::Error,
            line: None,
            col: None,
            primary: "1 of 2 requested scopes did not lower; refusing to certify a partial build"
                .to_owned(),
            notes: vec![note("`struct::bad` produced no voxels")],
        }],
    );
    assert_eq!(compiled.artifacts, []);
}

/// Paints `@stonebrick`, which Bedrock declares last at 1.21.0, under a floor above it.
const STONEBRICK_OVER_ITS_LAST_TARGET: &str = "@requires bedrock version>=1.21.40\ntheme t:\n  slot \
                                               wall -> @stonebrick\n\nstruct s size=2x2\n  floor \
                                               mat_slot=wall\n";

/// The `E_REQUIRES_CONFLICT` [`STONEBRICK_OVER_ITS_LAST_TARGET`] raises at every target.
fn stonebrick_conflict() -> RenderedRunLevelMessage {
    RenderedRunLevelMessage {
        code: Some("E_REQUIRES_CONFLICT"),
        severity: Severity::Error,
        line: Some(1),
        col: Some(1),
        primary: "this file requires bedrock version>=1.21.40, but no bedrock target it admits \
                  writes `minecraft:stonebrick`, which this build paints."
            .to_owned(),
        notes: vec![
            RenderedNote {
                line: Some(3),
                col: Some(16),
                message: "the last bedrock target that writes `minecraft:stonebrick` is 1.21.0"
                    .to_owned(),
            },
            note(
                "fix: lower the `@requires` floor to 1.21.0 or below, or replace \
                 `minecraft:stonebrick` with a block a bedrock target at or above 1.21.40 writes",
            ),
        ],
    }
}

#[test]
fn a_floor_no_target_declaring_a_painted_block_clears_refuses_the_build_at_every_target() {
    let source = STONEBRICK_OVER_ITS_LAST_TARGET;
    let conflict = stonebrick_conflict();
    // Below the floor, the conflict is the refusal, ahead of an `E_VERSION_CAP` it would contradict.
    let below = compile(source, Edition::Bedrock, "1.21.0");
    assert!(!below.ok);
    assert_eq!(codes(&below.diagnostics), []);
    assert_eq!(below.run_level, std::slice::from_ref(&conflict));
    assert_eq!(below.artifacts, []);
    let at_floor = compile(source, Edition::Bedrock, "1.21.40");
    assert!(!at_floor.ok);
    assert_eq!(codes(&at_floor.diagnostics), [("E_UNKNOWN_ID", 3, 16)]);
    assert_eq!(at_floor.run_level, [conflict]);
    assert!(at_floor.ir.is_none());
}

#[test]
fn an_unshipped_target_is_refused_after_a_conflict_with_the_ir_kept() {
    let compiled = compile(STONEBRICK_OVER_ITS_LAST_TARGET, Edition::Bedrock, "9.9");
    assert!(!compiled.ok);
    assert_eq!(codes(&compiled.diagnostics), []);
    assert_eq!(
        compiled.run_level,
        [
            stonebrick_conflict(),
            RenderedRunLevelMessage {
                code: None,
                severity: Severity::Error,
                line: None,
                col: None,
                primary: "unsupported bedrock target `9.9`. supported targets: 1.21.0, 1.21.40, \
                          1.21.60, 1.26.60, 1.26.70, latest"
                    .to_owned(),
                notes: Vec::new(),
            },
        ],
    );
    assert!(compiled.ir.is_some());
    assert_eq!(compiled.artifacts, []);
}

#[test]
fn a_token_the_target_spells_another_way_is_written_as_the_target_spells_it() {
    let source = "theme t:\n  slot floor -> @chain\nstruct s size=2x2\n  floor mat_slot=floor\n";
    for (target, written) in [
        ("1.21.4", "minecraft:chain"),
        ("26.3", "minecraft:iron_chain"),
    ] {
        let compiled = compile(source, Edition::Java, target);
        assert!(compiled.ok, "{compiled:?}");
        let ir = compiled.ir.expect("an ok build answers its IR");
        let ids: Vec<&str> = ir.structures["struct::s"]
            .palette
            .entries
            .iter()
            .map(|state| state.id.as_str())
            .collect();
        assert_eq!(ids, ["minecraft:air", written], "at {target}");
    }
}

#[test]
fn an_intent_the_target_can_only_approximate_warns_and_still_writes() {
    let compiled = compile(&example("themed-tower"), Edition::Bedrock, "1.21.60");
    assert!(compiled.ok, "{compiled:?}");
    assert_eq!(
        compiled.run_level,
        [RenderedRunLevelMessage {
            code: Some("W_INTENT_DEGRADED"),
            severity: Severity::Warning,
            line: None,
            col: None,
            primary: "struct::keep: minecraft:dark_oak_stairs[facing=south,half=top,\
                      shape=outer_left]: this Bedrock version has no stair `shape` state; its \
                      stairs render straight, so corners show visual gaps"
                .to_owned(),
            notes: Vec::new(),
        }],
    );
    assert_eq!(names(&compiled), ["keep.mcstructure"]);
}

/// A lever that no route reaches the door from, as the CLI's fixture of the same name.
const WALL_LEVER: &str = "theme t:\n  slot wall -> @oak_planks\n\nstruct room size=9x7\n  floor \
                          mat_slot=wall\n  walls mat_slot=wall height=3\n  door id=d side=front \
                          at=center\n  lever id=l at=inside.back offset=2 y=2 -> sig.a\n  door[id=d] \
                          opened_by=sig.a\n  circuit region=floor void=3\n";

#[test]
fn a_circuit_the_router_cannot_lay_refuses_the_build_before_its_ir() {
    let compiled = compile(WALL_LEVER, Edition::Java, "latest");
    assert!(!compiled.ok);
    assert_eq!(
        codes(&compiled.diagnostics),
        [("E_ROUTE_UNREACHABLE_COMPONENT", 8, 3)]
    );
    assert_eq!(compiled.run_level, []);
    assert!(compiled.ir.is_none());
    assert_eq!(compiled.artifacts, []);
}

#[test]
fn a_laid_circuit_is_written_with_the_structure_it_is_built_in() {
    let laid = [
        (
            Edition::Java,
            "gatehouse.nbt",
            vec![
                "minecraft:air",
                "minecraft:oak_door",
                "minecraft:oak_planks",
                "minecraft:oak_pressure_plate",
                "minecraft:redstone_wall_torch",
                "minecraft:redstone_wire",
                "minecraft:repeater",
                "minecraft:stone",
                "minecraft:structure_void",
            ],
        ),
        (
            Edition::Bedrock,
            "gatehouse.mcstructure",
            vec![
                "minecraft:air",
                "minecraft:oak_planks",
                "minecraft:redstone_torch",
                "minecraft:redstone_wire",
                "minecraft:stone",
                "minecraft:structure_void",
                "minecraft:unlit_redstone_torch",
                "minecraft:unpowered_repeater",
                "minecraft:wooden_door",
                "minecraft:wooden_pressure_plate",
            ],
        ),
    ];
    for (edition, file, blocks) in laid {
        let compiled = compile(&example("redstone-door"), edition, "latest");
        assert!(compiled.ok, "{edition}: {:?}", compiled.diagnostics);
        assert_eq!(names(&compiled), [file], "{edition}");
        let ir = compiled.ir.as_ref().expect("a built source answers its IR");
        let ids: BTreeSet<&str> = ir.structures["struct::gatehouse"]
            .palette
            .entries
            .iter()
            .map(|state| state.id.as_str())
            .collect();
        assert_eq!(ids.into_iter().collect::<Vec<_>>(), blocks, "{edition}");
    }
}

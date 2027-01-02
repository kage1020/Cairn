//! `cairn diff-blocks`' library half: the document a lift compared at its structure's stamp
//! gives, and which refusal ends a run that compares nothing.

use cairn_lang_core::block_array::{BlockState, Dims, PALETTE_CAPACITY};
use cairn_lang_core::check::LineStarts;
use cairn_lang_core::{DiagnosticCode, Edition};
use cairn_lang_formats::bedrock_structure::{ReadByIdAlone, frames_as_blocks};
use cairn_lang_formats::build::artifact::prepare_artifact;
use cairn_lang_formats::build::finding::{Found, render_findings};
use cairn_lang_formats::build::run_level::{RunLevelKind, RunLevelMessage};
use cairn_lang_formats::data_version::resolve_target;
use cairn_lang_formats::diff_blocks::{DiffBlocksRefusal, DiffBlocksRun, diff_blocks};
use cairn_lang_formats::import::{
    DecodeFileError, DecodedStructure, ImportFormat, decode_structure, decode_structure_file,
    import_raw,
};
use cairn_lang_formats::registry::builtin_pack;

use crate::common::{
    admitted_versions, array_of, compile_source, disagreeing_grids, examples, examples_dir,
    far_corner, ir_of, item_frame_at, latest, litematic_bytes, lower_source, mcstructure_bytes,
    mcstructure_root, spelled_array, supported_versions,
};

/// A struct of stone, which every Java target declares.
const STONE: &str = "theme t:\n  slot wall -> @stone\n\nstruct s size=2x2\n  floor mat_slot=wall\n  walls \
     height=2 mat_slot=wall\n";

/// `source` written at `edition` `mc_version` as `cairn compile` writes it, and decoded as an
/// import reads it.
fn written(source: &str, edition: Edition, mc_version: &str) -> DecodedStructure {
    let (bytes, file_name) = file_bytes(source, edition, mc_version);
    let format = match edition {
        Edition::Java => ImportFormat::Nbt,
        Edition::Bedrock => ImportFormat::Mcstructure,
    };
    decode_structure(bytes.as_slice(), format, &file_name).expect("the file decodes")
}

/// The bytes and name of the file `cairn compile` writes for `source` at `edition` `mc_version`.
fn file_bytes(source: &str, edition: Edition, mc_version: &str) -> (Vec<u8>, String) {
    let ir = lower_source(source, edition, Some(mc_version));
    let target = resolve_target(edition, mc_version).expect("a shipped target");
    let (scope, array) = ir
        .structures
        .first()
        .expect("the source builds a structure");
    let prepared = prepare_artifact(&ir, scope, array, &target).expect("the array prepares");
    let mut bytes = Vec::new();
    prepared
        .structure
        .write(&mut bytes)
        .expect("the file writes");
    (bytes, prepared.file_name)
}

/// `source` written as a Java 1.21.4 `.nbt` named `s.nbt`, and decoded as an import reads it.
fn java_structure(source: &str) -> DecodedStructure {
    written(source, Edition::Java, "1.21.4")
}

/// A `def` no site places, which `W_UNUSED_DEF` warns of without refusing the build.
const SPARE: &str = "\ndef spare size=2x2:\n  floor mat_slot=wall\n";

/// The lines `cairn diff-blocks` writes on stderr for `message`, about `source` named `s.crn`.
fn reported(message: &RunLevelMessage, source: &str) -> Vec<String> {
    message.lines("s.crn", source, &LineStarts::new(source))
}

/// Each finding's code, line and column, as the JSON document lists them.
fn listed(document: &serde_json::Value) -> Vec<(String, u64, u64)> {
    document["diagnostics"]
        .as_array()
        .expect("a diagnostics array")
        .iter()
        .map(|d| {
            (
                d["code"].as_str().expect("a code").to_owned(),
                d["line"].as_u64().expect("a line"),
                d["col"].as_u64().expect("a column"),
            )
        })
        .collect()
}

/// A run's findings as the JSON document would list them, whether or not it lists them.
fn found(run: &DiffBlocksRun, source: &str) -> Vec<(String, u64, u64)> {
    let lines = LineStarts::new(source);
    let rendered = render_findings(source, &lines, &run.findings);
    listed(&serde_json::json!({ "diagnostics": rendered }))
}

/// `(code, line, col)` for each of `findings`.
fn at(findings: &[(&str, u64, u64)]) -> Vec<(String, u64, u64)> {
    findings
        .iter()
        .map(|&(code, line, col)| (code.to_owned(), line, col))
        .collect()
}

/// The JSON document of `run` over `source`.
fn json(run: &DiffBlocksRun, source: &str) -> serde_json::Value {
    serde_json::to_value(run.json_document(source)).expect("the document serialises")
}

#[test]
fn a_lift_is_compared_with_its_structure_at_the_stamp() {
    let run = diff_blocks(STONE, &java_structure(STONE));
    let compared = run.outcome.as_ref().expect("the lift is compared");
    let document = json(&run, STONE);
    assert_eq!(
        (
            found(&run, STONE),
            compared.degraded.as_slice(),
            &document["structure"],
            &document["target"],
            &document["saved"],
            &document["converged"],
            &document["block_iou"],
        ),
        (
            Vec::new(),
            &[][..],
            &serde_json::json!("s.nbt"),
            &serde_json::json!({ "edition": "java", "version": "1.21.4" }),
            &serde_json::json!("DataVersion 4189 (1.21.4)"),
            &serde_json::json!(true),
            &serde_json::json!(1.0),
        ),
    );
    assert_eq!(
        document,
        serde_json::to_value(&compared.document).expect("serialises")
    );
}

#[test]
fn a_region_of_only_air_is_no_body_so_its_corner_does_not_move_the_regions_laid_as_one() {
    let air = array_of("hollow", Dims { x: 2, y: 1, z: 1 }, &[], &[0, 0]);
    let stone = array_of(
        "stone",
        Dims { x: 1, y: 1, z: 1 },
        &["minecraft:stone"],
        &[1],
    );
    let dirt = array_of("dirt", Dims { x: 1, y: 1, z: 1 }, &["minecraft:dirt"], &[1]);
    let bytes = litematic_bytes(&[
        ("Hollow", (0, 0, 0), &air),
        ("Stone", (3, 0, 0), &stone),
        ("Dirt", (5, 0, 0), &dirt),
    ]);
    let structure = decode_structure(bytes.as_slice(), ImportFormat::Litematic, "trio.litematic")
        .expect("the file decodes");
    let lift = "struct lift size=3x1\n  raw_block mat=minecraft:stone at=0,0,0\n  \
                raw_block mat=minecraft:dirt at=2,0,0\n";
    let run = diff_blocks(lift, &structure);
    let document = json(&run, lift);
    assert_eq!(
        (
            found(&run, lift),
            &document["block_iou"],
            &document["state_accuracy"]
        ),
        (Vec::new(), &serde_json::json!(1.0), &serde_json::json!(1.0))
    );
}

#[test]
fn an_untouched_import_of_a_structure_with_chunks_of_air_agrees_with_it_at_every_cell() {
    let cases = [
        (
            "struct late size=49x1\n  raw_block mat=minecraft:stone at=48,0,0\n",
            vec!["late_x1_z0"],
        ),
        (
            "struct deep size=1x49\n  raw_block mat=minecraft:stone at=0,0,48\n",
            vec!["deep_x0_z1"],
        ),
        (
            "struct gap size=97x1\n  raw_block mat=minecraft:stone at=0,0,0\n  \
             raw_block mat=minecraft:stone at=96,0,0\n",
            vec!["gap_x0_z0", "gap_x2_z0"],
        ),
        (
            "struct big size=97x97\n  raw_block mat=minecraft:stone at=50,0,50\n  \
             raw_block mat=minecraft:stone at=96,0,60\n  \
             raw_block mat=minecraft:stone at=60,0,96\n",
            vec!["big_x1_z1", "big_x1_z2", "big_x2_z1"],
        ),
    ];
    for (source, chunks) in cases {
        for (edition, format) in [
            (Edition::Java, ImportFormat::Nbt),
            (Edition::Bedrock, ImportFormat::Mcstructure),
        ] {
            let version = latest(edition);
            let (bytes, file_name) = file_bytes(source, edition, version);
            let import = import_raw(bytes.as_slice(), format, &file_name)
                .unwrap_or_else(|error| panic!("{file_name} does not import: {error}"));
            let lift = &import.transliteration.source;
            let run = diff_blocks(lift, &import.decoded);
            let document = json(&run, lift);
            let written: Vec<&str> = import.transliteration.bodies[0]
                .chunks
                .iter()
                .map(String::as_str)
                .collect();
            assert_eq!(
                (
                    written,
                    found(&run, lift),
                    &document["block_iou"],
                    &document["state_accuracy"],
                    &document["regions"],
                ),
                (
                    chunks.clone(),
                    Vec::new(),
                    &serde_json::json!(1.0),
                    &serde_json::json!(1.0),
                    &serde_json::json!([]),
                ),
                "{file_name} at {edition} {version}"
            );
        }
    }
}

#[test]
fn a_lift_is_paired_with_a_structure_of_only_air_as_its_whole() {
    let air = array_of("hollow", Dims { x: 2, y: 1, z: 1 }, &[], &[0, 0]);
    let bytes = litematic_bytes(&[("Hollow", (0, 0, 0), &air)]);
    let structure = decode_structure(
        bytes.as_slice(),
        ImportFormat::Litematic,
        "hollow.litematic",
    )
    .expect("the file decodes");
    let lift = "struct lift size=1x1\n  raw_block mat=minecraft:stone at=0,0,0\n";
    let run = diff_blocks(lift, &structure);
    let counts = serde_json::json!({
        "both_blocks": 0,
        "built_blocks": 1,
        "matched": 0,
        "residual": 1,
        "states_matched": 0,
        "structure_blocks": 0,
    });
    assert_eq!(found(&run, lift), Vec::new());
    assert_eq!(
        json(&run, lift),
        serde_json::json!({
            "code": "E_DECOMPILE_DIFF",
            "structure": "hollow.litematic",
            "target": { "edition": "java", "version": "1.21.4" },
            "saved": "DataVersion 4189 (1.21.4)",
            "converged": false,
            "block_iou": 0.0,
            "state_accuracy": 1.0,
            "residual_ratio": 1.0,
            "counts": counts,
            "thresholds": { "block_iou": 0.985, "state_accuracy": 0.995, "residual_ratio": 0.05 },
            "bodies": [{
                "structure": "hollow",
                "source": "lift",
                "block_iou": 0.0,
                "state_accuracy": 1.0,
                "residual_ratio": 1.0,
                "counts": counts,
            }],
            "regions": [{
                "body": "lift",
                "kind": "extra",
                "mat": "minecraft:stone",
                "from": [0, 0, 0],
                "to": [0, 0, 0],
                "cells": 1,
                "cause": {
                    "kind": "built_by",
                    "member": { "address": "raw_block[0]", "keyword": "raw_block", "line": 2 },
                },
            }],
        })
    );
}

#[test]
fn the_one_bedrock_file_an_example_writes_agrees_with_the_example_at_every_cell() {
    let mut several_files = Vec::new();
    for (name, source) in examples() {
        let edition = Edition::Bedrock;
        for version in admitted_versions(builtin_pack(edition), &source, edition) {
            let label = format!("{name} at bedrock {version}");
            let ir = compile_source(&source, edition, &version)
                .unwrap_or_else(|codes| panic!("{label} does not build: {codes:?}"));
            let [(scope, array)] = ir.structures.iter().collect::<Vec<_>>()[..] else {
                several_files.push(name.clone());
                continue;
            };
            if !ir.walkways.is_empty() {
                several_files.push(name.clone());
                continue;
            }
            let target = resolve_target(edition, &version).expect("a shipped target");
            let prepared = prepare_artifact(&ir, scope, array, &target)
                .unwrap_or_else(|refusal| panic!("{label} is refused: {refusal:?}"));
            let mut bytes = Vec::new();
            prepared
                .structure
                .write(&mut bytes)
                .expect("the file writes");
            let structure = decode_structure(
                bytes.as_slice(),
                ImportFormat::Mcstructure,
                &prepared.file_name,
            )
            .expect("the file decodes");
            let run = diff_blocks(&source, &structure);
            let compared = run
                .outcome
                .as_ref()
                .unwrap_or_else(|refusal| panic!("{label} is not compared: {refusal:?}"));
            let report = &compared.document.report;
            assert_eq!(
                (
                    report.metrics.block_iou,
                    report.metrics.state_accuracy,
                    report.regions.len()
                ),
                (1.0, 1.0, 0),
                "{label}"
            );
        }
    }
    several_files.dedup();
    assert_eq!(
        several_files,
        [
            "at-side-walkway.crn",
            "farmstead.crn",
            "l-walkway.crn",
            "village.crn",
            "window-walkway.crn"
        ]
    );
}

/// A floor head turned to `rotation=8`, which Bedrock keeps in its block entity rather than in a
/// state, and which at 1.21.0 is the state that picks a floor head from the wall heads of `skull`.
const FLOOR_SKULL: &str =
    "struct s size=1x1\n  raw_block mat=minecraft:skull[rotation=8] at=0,0,0\n";

#[test]
fn a_needed_state_bedrock_does_not_read_agrees_at_any_value_and_differs_left_out() {
    let structure = written(FLOOR_SKULL, Edition::Bedrock, "1.21.0");
    let compared = |lift: &str| {
        let run = diff_blocks(lift, &structure);
        let document = json(&run, lift);
        let report = run.outcome.expect("the lift is compared").document.report;
        let states: Vec<(String, Option<String>, Option<String>)> = report
            .regions
            .iter()
            .flat_map(|region| &region.states)
            .map(|s| (s.key.clone(), s.structure.clone(), s.built.clone()))
            .collect();
        (
            document["target"].clone(),
            report.metrics.block_iou,
            report.metrics.state_accuracy,
            states,
        )
    };
    let target = serde_json::json!({ "edition": "bedrock", "version": "1.21.0" });
    for rotation in ["0", "8"] {
        let lift = FLOOR_SKULL.replace("rotation=8", &format!("rotation={rotation}"));
        assert_eq!(
            compared(&lift),
            (target.clone(), 1.0, 1.0, Vec::new()),
            "rotation={rotation}"
        );
    }
    assert_eq!(
        compared(&FLOOR_SKULL.replace("skull[rotation=8]", "skull")),
        (
            target,
            1.0,
            0.0,
            vec![("rotation".to_owned(), Some("0".to_owned()), None)]
        )
    );
}

/// `block` as the one block of a 1x1 struct `s`.
fn one_block(block: &str) -> String {
    format!("struct s size=1x1\n  raw_block mat=minecraft:{block} at=0,0,0\n")
}

/// A state the report finds differs, as its key, the structure's value and the build's.
type Differing = (String, Option<String>, Option<String>);

/// The state `key` the structure holds at `structure` and the build at `built`.
fn differing(key: &str, structure: &str, built: &str) -> Differing {
    (
        key.to_owned(),
        Some(structure.to_owned()),
        Some(built.to_owned()),
    )
}

/// The `state_accuracy` of `lift` against `structure`, with each state the report finds differs.
fn state_differences(lift: &str, structure: &DecodedStructure) -> (f64, Vec<Differing>) {
    let report = diff_blocks(lift, structure)
        .outcome
        .expect("the lift is compared")
        .document
        .report;
    let states = report
        .regions
        .iter()
        .flat_map(|region| &region.states)
        .map(|s| (s.key.clone(), s.structure.clone(), s.built.clone()))
        .collect();
    (report.metrics.state_accuracy, states)
}

#[test]
fn a_java_property_a_lift_leaves_out_is_compared_at_its_block_s_default_state() {
    let turned = java_structure(&one_block(
        "oak_stairs[facing=south,half=top,shape=straight,waterlogged=false]",
    ));
    let at_default = java_structure(&one_block(
        "oak_stairs[facing=north,half=bottom,shape=straight,waterlogged=false]",
    ));
    assert_eq!(
        [
            state_differences(&one_block("oak_stairs"), &turned),
            state_differences(&one_block("oak_stairs[facing=south,half=top]"), &turned),
            state_differences(&one_block("oak_stairs"), &at_default),
        ],
        [
            (
                0.0,
                vec![
                    differing("facing", "south", "north"),
                    differing("half", "top", "bottom")
                ]
            ),
            (1.0, Vec::new()),
            (1.0, Vec::new()),
        ],
    );
}

#[test]
fn a_java_lift_a_default_turns_from_its_structure_is_one_state_region_with_the_edit_that_turns_it()
{
    let turned = java_structure(&one_block(
        "oak_stairs[facing=south,half=top,shape=straight,waterlogged=false]",
    ));
    let lift = one_block("oak_stairs");
    let document = json(&diff_blocks(&lift, &turned), &lift);
    let edit = "edit raw_block[0] set \
                mat=minecraft:oak_stairs[facing=south,half=top,shape=straight,waterlogged=false]";
    assert_eq!(
        serde_json::json!({
            "converged": document["converged"],
            "code": document["code"],
            "block_iou": document["block_iou"],
            "regions": document["regions"],
            "edits": document["patch"]["edits"],
        }),
        serde_json::json!({
            "converged": false,
            "code": "E_DECOMPILE_DIFF",
            "block_iou": 1.0,
            "regions": [{
                "body": "s",
                "kind": "state",
                "from": [0, 0, 0],
                "to": [0, 0, 0],
                "cells": 1,
                "mat": "minecraft:oak_stairs",
                "states": [
                    { "key": "facing", "structure": "south", "built": "north" },
                    { "key": "half", "structure": "top", "built": "bottom" },
                ],
                "cause": {
                    "kind": "built_by",
                    "member": { "address": "raw_block[0]", "keyword": "raw_block", "line": 2 },
                },
                "patch": edit,
            }],
            "edits": [edit],
        }),
    );
}

#[test]
fn a_property_a_java_structure_leaves_out_is_compared_at_its_block_s_default_state() {
    let bare = java_structure(&one_block("oak_stairs"));
    assert_eq!(
        [
            state_differences(&one_block("oak_stairs[facing=north,half=bottom]"), &bare),
            state_differences(&one_block("oak_stairs[facing=south]"), &bare),
        ],
        [
            (1.0, Vec::new()),
            (0.0, vec![differing("facing", "north", "south")]),
        ],
    );
}

#[test]
fn a_bedrock_property_a_lift_leaves_out_is_compared_at_its_state_map_s_default() {
    let turned = written(
        &one_block("oak_stairs[facing=south,half=top]"),
        Edition::Bedrock,
        "1.21.60",
    );
    assert_eq!(
        state_differences(&one_block("oak_stairs"), &turned),
        (
            0.0,
            vec![
                differing("facing", "south", "north"),
                differing("half", "top", "bottom"),
            ],
        ),
    );
}

#[test]
fn a_bedrock_block_with_no_canonical_state_is_compared_without_its_derived_connection_states() {
    let walls = spelled_array(
        "walls",
        Dims { x: 2, y: 1, z: 1 },
        &[
            "minecraft:andesite_wall",
            "minecraft:andesite_wall[east=low,up=true]",
        ],
    );
    let bytes = mcstructure_bytes(&mcstructure_root(&walls, "1.21.0"));
    let structure = decode_structure(
        bytes.as_slice(),
        ImportFormat::Mcstructure,
        "walls.mcstructure",
    )
    .expect("the file decodes");
    let lift = |wall: &str, origin: &str| {
        format!(
            "struct walls size=2x1\n  raw_fill mat=minecraft:{wall} from=0,0,0 to=1,0,0{origin}\n"
        )
    };
    assert_eq!(
        [
            state_differences(&lift("cobblestone_wall", " origin=imported"), &structure),
            state_differences(
                &lift("cobblestone_wall[east=tall,up=false]", ""),
                &structure
            ),
        ],
        [(1.0, Vec::new()), (1.0, Vec::new())],
    );
}

#[test]
fn a_java_default_state_is_the_stamped_version_s() {
    let sign = one_block("oak_sign[rotation=0]");
    let bare = one_block("oak_sign");
    assert_eq!(
        [
            state_differences(&bare, &written(&sign, Edition::Java, "1.21.4")),
            state_differences(&bare, &written(&sign, Edition::Java, "26.3")),
        ],
        [
            (1.0, Vec::new()),
            (0.0, vec![differing("rotation", "0", "8")]),
        ],
    );
}

/// A stone box of 40 blocks with an item frame and a glow item frame lying on its floor.
const FRAMED: &str = "theme t:\n  slot wall -> @stone\n\nstruct s size=4x4\n  floor mat_slot=wall\n  \
     walls height=2 mat_slot=wall\n  item_frame id=plain at=1,1,1 facing=up\n  item_frame id=lit \
     at=2,1,2 facing=up glowing=true\n";

#[test]
fn a_bedrock_item_frame_is_compared_as_the_block_it_is_saved_as() {
    let run = diff_blocks(FRAMED, &written(FRAMED, Edition::Bedrock, "1.21.60"));
    let document = json(&run, FRAMED);
    assert_eq!(
        (
            found(&run, FRAMED),
            &document["converged"],
            &document["counts"],
            &document["regions"],
        ),
        (
            Vec::new(),
            &serde_json::json!(true),
            &serde_json::json!({
                "structure_blocks": 42,
                "built_blocks": 42,
                "both_blocks": 42,
                "matched": 42,
                "states_matched": 42,
                "residual": 0,
            }),
            &serde_json::json!([]),
        ),
    );
}

/// A 1x1 struct whose one cell `token` paints.
fn painted(token: &str) -> String {
    format!("theme t:\n  slot b -> @{token}\n\nstruct s size=1x1\n  floor mat_slot=b\n")
}

#[test]
fn each_block_a_bedrock_target_writes_apart_agrees_with_the_file_it_is_saved_as() {
    let (java, bedrock) = (builtin_pack(Edition::Java), builtin_pack(Edition::Bedrock));
    let canonical = java
        .blocks()
        .ids_for(latest(Edition::Java))
        .expect("the newest Java target has a block table");
    let (mut compared, mut differ, mut uncompared) = (Vec::new(), Vec::new(), Vec::new());
    for version in supported_versions(bedrock) {
        let before = compared.len();
        let declared = bedrock.blocks().ids_for(version).expect("a block table");
        let states = bedrock.states_at(version).expect("a state map");
        for id in canonical
            .iter()
            .filter(|id| declared.binary_search(id).is_err() && states.writes_apart(id))
        {
            let token = id.strip_prefix("minecraft:").expect("a namespaced id");
            let source = painted(token);
            let structure = written(&source, Edition::Bedrock, version);
            // A newer target saving an older one's block version is built at the older one.
            if structure.stamp.mc_version() != version {
                continue;
            }
            let label = format!("{token} at {version}");
            let report = diff_blocks(&source, &structure)
                .outcome
                .unwrap_or_else(|refusal| panic!("{label} is not compared: {refusal:?}"))
                .document
                .report;
            if (report.metrics.block_iou, report.metrics.state_accuracy) != (1.0, 1.0) {
                differ.push(label.clone());
            }
            compared.push(label);
        }
        if compared.len() == before {
            uncompared.push(version);
        }
    }
    assert_eq!(differ, Vec::<String>::new());
    assert_eq!(uncompared, Vec::<&str>::new());
    for covered in [
        "bricks at 1.21.0",
        "wall_torch at 1.21.60",
        "quartz_pillar at 1.21.0",
        "stone_bricks at 1.21.0",
    ] {
        assert!(compared.iter().any(|label| label == covered), "{covered}");
    }
}

#[test]
fn a_built_block_bedrock_writes_apart_is_reported_as_an_import_spells_it() {
    let regions = |lift: &str, structure: &DecodedStructure| {
        json(&diff_blocks(lift, structure), lift)["regions"]
            .as_array()
            .expect("a list of regions")
            .iter()
            .map(|region| {
                (
                    region["kind"].clone(),
                    region["mat"].clone(),
                    region["built"].clone(),
                    region["states"].clone(),
                )
            })
            .collect::<Vec<_>>()
    };
    let torch = written(
        &painted("wall_torch[facing=south]"),
        Edition::Bedrock,
        "1.21.60",
    );
    let stone = written(&painted("stone"), Edition::Bedrock, "1.21.60");
    let raw_torch = written(
        &one_block("torch[facing=south]"),
        Edition::Bedrock,
        "1.21.60",
    );
    assert_eq!(
        [
            regions(&one_block("torch[facing=south]"), &torch),
            regions(&painted("wall_torch[facing=south]"), &raw_torch),
            regions(&painted("wall_torch"), &torch),
            regions(&painted("bricks"), &stone),
        ],
        [
            Vec::new(),
            Vec::new(),
            vec![(
                serde_json::json!("state"),
                serde_json::json!("minecraft:torch"),
                serde_json::Value::Null,
                serde_json::json!([{ "key": "facing", "structure": "south", "built": "north" }]),
            )],
            vec![(
                serde_json::json!("replaced"),
                serde_json::json!("minecraft:stone"),
                serde_json::json!("minecraft:brick_block"),
                serde_json::Value::Null,
            )],
        ],
    );
}

/// What a run compares `painted(source)` with the file `painted(file)` saves as at bedrock
/// `version`: whether it converges, and each block it reads by its id alone.
fn read_by_id_alone(source: &str, file: &str, version: &str) -> (bool, Vec<ReadByIdAlone>) {
    let structure = written(&painted(file), Edition::Bedrock, version);
    let compared = diff_blocks(&painted(source), &structure)
        .outcome
        .unwrap_or_else(|refusal| panic!("{source} is not compared: {refusal:?}"));
    (compared.document.report.converged, compared.by_id_alone)
}

#[test]
fn a_built_block_no_canonical_state_writes_is_compared_by_its_id_alone_and_named() {
    let state_of = |form: &str, java: &str, version: &str, map: &str| {
        format!(
            "`minecraft:{form}` (1 cell) is a state of `minecraft:{java}`, which bedrock {version} \
             does not declare, and the state map {map}; so it is written by its id alone and builds \
             that block's default states"
        )
    };
    let named = |block: &str, why: String| ReadByIdAlone {
        blocks: vec![format!("minecraft:{block}")],
        why,
    };
    let cases = [
        (
            "lava_cauldron",
            "cauldron",
            "1.21.60",
            named(
                "lava_cauldron",
                state_of(
                    "cauldron[cauldron_liquid=lava,fill_level=6]",
                    "lava_cauldron",
                    "1.21.60",
                    "writes `minecraft:cauldron` as \
                     `minecraft:cauldron[cauldron_liquid=water,fill_level=0]`",
                ),
            ),
        ),
        (
            "water_cauldron[level=3]",
            "cauldron",
            "1.21.60",
            named(
                "water_cauldron[level=3]",
                state_of(
                    "cauldron[cauldron_liquid=water,fill_level=6]",
                    "water_cauldron",
                    "1.21.60",
                    "refuses `minecraft:cauldron[level=3]`: `minecraft:cauldron` is \
                     `minecraft:powder_snow_cauldron` or `minecraft:water_cauldron` there, and \
                     these states do not say which",
                ),
            ),
        ),
        (
            "cut_sandstone",
            "sandstone",
            "1.21.0",
            named(
                "cut_sandstone",
                state_of(
                    "sandstone[sand_stone_type=cut]",
                    "cut_sandstone",
                    "1.21.0",
                    "writes `minecraft:sandstone` as `minecraft:sandstone[sand_stone_type=default]`",
                ),
            ),
        ),
        (
            "chipped_anvil[facing=east]",
            "anvil[facing=north]",
            "1.21.0",
            named(
                "chipped_anvil[facing=east]",
                state_of(
                    "anvil[damage=slightly_damaged,minecraft:cardinal_direction=east]",
                    "chipped_anvil",
                    "1.21.0",
                    "writes `minecraft:anvil[facing=east]` as \
                     `minecraft:anvil[damage=undamaged,minecraft:cardinal_direction=east]`",
                ),
            ),
        ),
        (
            "mossy_stone_bricks",
            "stone_bricks",
            "1.21.0",
            named(
                "mossy_stone_bricks",
                state_of(
                    "stonebrick[stone_brick_type=mossy]",
                    "mossy_stone_bricks",
                    "1.21.0",
                    "writes `minecraft:stonebrick` as `minecraft:stonebrick`",
                ),
            ),
        ),
    ];
    for (source, file, version, read) in cases {
        // The import reads both files under one id, so the two blocks compare as one.
        assert_eq!(
            read_by_id_alone(source, file, version),
            (true, vec![read.clone()]),
            "{source} against {file}",
        );
        assert_eq!(
            read_by_id_alone(source, source, version),
            (true, vec![read]),
            "{source} against itself",
        );
    }
}

#[test]
fn a_built_wall_read_by_its_id_alone_is_named_as_building_its_derived_connection_states() {
    let read = ReadByIdAlone {
        blocks: vec![
            "minecraft:andesite_wall[east=none,north=none,south=none,up=true,west=none]".to_owned(),
        ],
        why: "`minecraft:cobblestone_wall[wall_block_type=andesite,wall_connection_type_east=none,\
              wall_connection_type_north=none,wall_connection_type_south=none,\
              wall_connection_type_west=none,wall_post_bit=1]` (1 cell) is a state of \
              `minecraft:andesite_wall`, which bedrock 1.21.0 does not declare, and the state map \
              writes `minecraft:cobblestone_wall[east=none,north=none,south=none,up=true,\
              waterlogged=false,west=none]` as `minecraft:cobblestone_wall[\
              wall_block_type=cobblestone,wall_connection_type_east=none,\
              wall_connection_type_north=none,wall_connection_type_south=none,\
              wall_connection_type_west=none,wall_post_bit=1]`; so it is written by its id alone \
              and builds that block's default states, its connection states as the rules derive \
              them"
            .to_owned(),
    };
    assert_eq!(
        read_by_id_alone("andesite_wall", "andesite_wall", "1.21.0"),
        (true, vec![read]),
    );
}

#[test]
fn built_states_of_one_block_read_by_its_id_alone_are_named_together() {
    let row = "theme t:\n  slot b -> @andesite_wall\n\nstruct s size=4x1\n  floor mat_slot=b\n";
    let structure = written(row, Edition::Bedrock, "1.21.0");
    let compared = diff_blocks(row, &structure)
        .outcome
        .expect("the row is compared");
    let [read] = compared.by_id_alone.as_slice() else {
        panic!("{:?}", compared.by_id_alone);
    };
    let wall = |east: &str, up: &str, west: &str| {
        format!("minecraft:andesite_wall[east={east},north=none,south=none,up={up},west={west}]")
    };
    assert_eq!(
        read.blocks,
        [
            wall("low", "false", "low"),
            wall("low", "true", "none"),
            wall("none", "true", "low"),
        ]
    );
    let (_, others) = read
        .why
        .split_once("as the rules derive them")
        .expect("a wall builds derived connections");
    assert_eq!(
        others,
        "; the same goes for 2 more states of `minecraft:andesite_wall` (2 cells)"
    );
}

#[test]
fn a_built_block_read_by_its_id_alone_keeps_the_connection_states_it_is_built_with() {
    let joined = |wall: &str| {
        format!("theme t:\n  slot b -> @{wall}\n\nstruct s size=2x1\n  floor mat_slot=b\n")
    };
    let apart = "struct s size=2x1\n  raw_fill mat=minecraft:cobblestone_wall[east=none,west=none] \
                 from=0,0,0 to=1,0,0\n";
    let file = |source: &str| written(source, Edition::Bedrock, "1.21.0");
    let some = |value: &str| Some(value.to_owned());
    assert_eq!(
        [
            state_differences(&joined("andesite_wall"), &file(&joined("cobblestone_wall"))),
            state_differences(&joined("andesite_wall"), &file(apart)),
        ],
        [
            (1.0, Vec::new()),
            (
                0.0,
                vec![
                    ("east".to_owned(), some("none"), some("low")),
                    ("west".to_owned(), some("none"), some("low")),
                ],
            ),
        ],
    );
}

#[test]
fn a_missing_region_of_a_block_written_apart_is_short_of_its_member_and_patched() {
    let walled = |height: u32| {
        format!(
            "theme t:\n  slot b -> @bricks\n\nstruct s size=3x3\n  walls mat_slot=b height={height}\n"
        )
    };
    let structure = written(&walled(2), Edition::Bedrock, "1.21.0");
    let lift = walled(1);
    let document = json(&diff_blocks(&lift, &structure), &lift);
    let edit = "edit walls[0] set height=2";
    assert_eq!(
        serde_json::json!({
            "regions": document["regions"],
            "edits": document["patch"]["edits"],
            "block_iou": document["patch"]["block_iou"],
        }),
        serde_json::json!({
            "regions": [{
                "body": "s",
                "kind": "missing",
                "from": [0, 2, 0],
                "to": [2, 2, 2],
                "cells": 8,
                "mat": "minecraft:brick_block",
                "cause": {
                    "kind": "short_of",
                    "member": { "address": "walls[0]", "keyword": "walls", "line": 5 },
                },
                "patch": edit,
            }],
            "edits": [edit],
            "block_iou": 1.0,
        }),
    );
}

#[test]
fn frames_as_blocks_leaves_an_array_whose_grid_disagrees_with_its_dims_as_it_is() {
    let mut framed = array_of("framed", Dims { x: 1, y: 1, z: 1 }, &[], &[0]);
    framed.entities.push(item_frame_at((0, 0, 0)));
    let mut tried = Vec::new();
    for (label, mut array) in disagreeing_grids() {
        let (x, y, z) = far_corner(array.dims);
        // A frame at a cell its dims do not locate is never collected, guard or no guard.
        if array.dims.index(x, y, z).is_none() {
            continue;
        }
        tried.push(label);
        array.entities.push(item_frame_at((x, y, z)));
        let mut ir = ir_of(array);
        ir.structures
            .insert(framed.source_scope.clone(), framed.clone());
        let mut expected = ir.clone();
        let saved = &mut expected.structures[&framed.source_scope];
        saved.voxels[0] = saved.palette.intern(BlockState::bare("minecraft:frame"));
        assert_eq!(frames_as_blocks(&ir), expected, "{label} grid");
    }
    assert_eq!(tried, ["short", "long"]);
}

#[test]
fn frames_as_blocks_leaves_a_frame_held_only_past_the_last_slot_as_it_is() {
    let mut array = array_of("framed", Dims { x: 1, y: 1, z: 1 }, &[], &[0]);
    array.palette.entries.extend(
        (1..PALETTE_CAPACITY)
            .map(|i| BlockState::bare(format!("minecraft:b{i}")))
            .chain([BlockState::bare("minecraft:frame")]),
    );
    array.entities.push(item_frame_at((0, 0, 0)));
    let ir = ir_of(array);
    assert_eq!(frames_as_blocks(&ir), ir);
}

#[test]
fn a_source_a_pass_refuses_lists_every_finding_in_the_document() {
    let source = "struct s size=2x2 size=3x3\n  floor\n";
    let run = diff_blocks(source, &java_structure(STONE));
    let Err(DiffBlocksRefusal::Findings { conflicts }) = &run.outcome else {
        panic!("the findings refuse the run: {:?}", run.outcome);
    };
    assert_eq!(
        (conflicts.as_slice(), listed(&json(&run, source))),
        (
            &[][..],
            at(&[("E_DUPLICATE_SIZE", 1, 19), ("E_MISSING_MATERIAL", 2, 3)]),
        ),
    );
}

#[test]
fn a_source_that_does_not_parse_is_refused_with_its_parse_failure() {
    let source = "struct s size=2x2\n  floor mat_slot=(\n";
    let run = diff_blocks(source, &java_structure(STONE));
    assert!(
        matches!(&run.outcome, Err(DiffBlocksRefusal::Findings { conflicts }) if conflicts.is_empty()),
        "{:?}",
        run.outcome
    );
    assert_eq!(listed(&json(&run, source)), at(&[("E_PARSE", 2, 18)]));
}

/// Bedrock declares `minecraft:stonebrick` last at 1.21.0: below this floor, and at the stamp.
const CONFLICT: &str = "@requires bedrock version>=1.21.40\ntheme t:\n  slot wall -> \
                        @stonebrick\n\nstruct s size=2x2\n  floor mat_slot=wall\n";

/// What `E_REQUIRES_CONFLICT` says of [`CONFLICT`]'s floor, as `cairn diff-blocks` writes it.
fn conflict_lines() -> Vec<String> {
    vec![
        "error[E_REQUIRES_CONFLICT]: s.crn:1:1: this file requires bedrock version>=1.21.40, but \
         no bedrock target it admits writes `minecraft:stonebrick`, which this build paints."
            .to_owned(),
        "  note: s.crn:3:16: the last bedrock target that writes `minecraft:stonebrick` is \
         1.21.0"
            .to_owned(),
        "  fix: lower the `@requires` floor to 1.21.0 or below, or replace `minecraft:stonebrick` \
         with a block a bedrock target at or above 1.21.40 writes"
            .to_owned(),
    ]
}

#[test]
fn a_conflicting_floor_refuses_the_run_ahead_of_the_stamp_it_also_rules_out() {
    let source = format!("{CONFLICT}{SPARE}");
    let run = diff_blocks(&source, &written(STONE, Edition::Bedrock, "1.21.0"));
    let Err(DiffBlocksRefusal::Conflicts(conflicts)) = &run.outcome else {
        panic!("the conflict refuses the run: {:?}", run.outcome);
    };
    assert_eq!(
        (
            conflicts
                .iter()
                .map(|c| reported(c, &source))
                .collect::<Vec<_>>(),
            found(&run, &source),
            json(&run, &source),
        ),
        (
            vec![conflict_lines()],
            at(&[("W_UNUSED_DEF", 8, 1)]),
            serde_json::json!({ "diagnostics": [] }),
        ),
    );
}

#[test]
fn an_error_beside_a_conflicting_floor_refuses_the_run_by_findings_with_the_conflict() {
    let source = CONFLICT.replace("struct s size=2x2", "struct s size=2x2 size=3x3");
    let run = diff_blocks(&source, &written(STONE, Edition::Bedrock, "1.21.0"));
    let Err(DiffBlocksRefusal::Findings { conflicts }) = &run.outcome else {
        panic!("the error refuses the run: {:?}", run.outcome);
    };
    assert_eq!(
        (
            conflicts
                .iter()
                .map(|c| reported(c, &source))
                .collect::<Vec<_>>(),
            listed(&json(&run, &source)),
        ),
        (vec![conflict_lines()], at(&[("E_DUPLICATE_SIZE", 5, 19)]),),
    );
}

/// A site whose `b` builds nothing: `nada`'s one member is a plate whose slot binds a state.
const PARTIAL: &str = "theme t:\n  slot floor -> @oak_planks\n  slot plate -> \
                       @oak_pressure_plate[powered=false]\n\ndef box size=3x3:\n  floor \
                       mat_slot=floor\n\ndef nada size=3x3:\n  pressure_plate at=inside.front \
                       offset=1 mat_slot=plate\n\nsite s:\n  place id=a use=box theme=t \
                       at=origin\n  place id=b use=nada theme=t east_of=a gap=2\n";

#[test]
fn a_dropped_scope_refuses_the_run_ahead_of_a_floor_past_the_stamp() {
    for (source, member) in [
        (PARTIAL.to_owned(), 9),
        (format!("@requires version>=26.3\n{PARTIAL}"), 10),
    ] {
        let run = diff_blocks(&source, &java_structure(STONE));
        let Err(DiffBlocksRefusal::RunLevel(refusal)) = &run.outcome else {
            panic!("the dropped scope refuses the run: {:?}", run.outcome);
        };
        assert_eq!(
            (
                reported(refusal, &source),
                found(&run, &source),
                json(&run, &source),
            ),
            (
                vec![
                    "error[E_PARTIAL_BUILD]: s.crn: 1 of 2 requested scopes did not lower; \
                     refusing to compare a partial build"
                        .to_owned(),
                    "  note: `site::s::b` produced no voxels".to_owned(),
                ],
                at(&[("W_DEFERRED_MEMBER", member, 3)]),
                serde_json::json!({ "diagnostics": [] }),
            ),
            "{source}"
        );
    }
}

const STAMP_NOTE: &str = "  note: `cairn diff-blocks` builds the source at the stamp of `s.nbt`, \
                          java 1.21.4, so its floors must admit that target";

#[test]
fn a_floor_past_the_stamp_refuses_the_run_with_a_fix_it_takes_and_a_note_naming_the_stamp() {
    let shipped = "1.20.4, 1.21, 1.21.4, 26.3, 26.4.1, latest";
    for (floor, admitted, fix) in [
        (
            "26.3",
            "valid java targets: 26.3, 26.4.1".to_owned(),
            "lower this floor to 1.21.4 or below, or save `s.nbt` at java 26.3",
        ),
        (
            "26.4.2",
            format!(
                "supported java targets: {shipped}; none meets every floor this build is held to"
            ),
            "lower this floor to 1.21.4 or below",
        ),
    ] {
        let source = format!("@requires version>={floor}\n{STONE}");
        let run = diff_blocks(&source, &java_structure(STONE));
        let Err(DiffBlocksRefusal::Floor(refusal)) = &run.outcome else {
            panic!("a floor past the stamp refuses the run: {:?}", run.outcome);
        };
        assert_eq!(
            (
                refusal.kind,
                reported(refusal, &source),
                json(&run, &source)
            ),
            (
                RunLevelKind::FloorRefusal(DiagnosticCode::VersionCap),
                vec![
                    format!(
                        "error[E_VERSION_CAP]: s.crn:1:1: this file requires version>={floor} \
                         (target 1.21.4)."
                    ),
                    format!("  {admitted}"),
                    format!("  fix: {fix}"),
                    STAMP_NOTE.to_owned(),
                ],
                serde_json::json!({ "diagnostics": [] }),
            ),
            "{floor}"
        );
    }
}

#[test]
fn a_theme_floor_past_the_stamp_is_refused_with_the_same_fix_after_its_own_note() {
    let source = STONE.replace("theme t:\n", "theme t:\n  requires version>=26.3\n");
    let run = diff_blocks(&source, &java_structure(STONE));
    let Err(DiffBlocksRefusal::Floor(refusal)) = &run.outcome else {
        panic!(
            "a theme floor past the stamp refuses the run: {:?}",
            run.outcome
        );
    };
    assert_eq!(
        reported(refusal, &source),
        [
            "error[E_VERSION_CAP]: s.crn:2:3: `theme t` requires version>=26.3 (target 1.21.4).",
            "  `theme t` declares it, and every scope that binds the theme inherits it",
            "  valid java targets: 26.3, 26.4.1",
            "  fix: lower this floor to 1.21.4 or below, or save `s.nbt` at java 26.3",
            STAMP_NOTE,
        ],
    );
}

/// What `cairn diff-blocks` reports on stderr for `floor` over `STONE`, written at bedrock
/// `written_at` and read back.
fn bedrock_refusal(floor: &str, written_at: &str) -> Vec<String> {
    let source = format!("@requires bedrock version>={floor}\n{STONE}");
    let run = diff_blocks(&source, &written(STONE, Edition::Bedrock, written_at));
    let Err(DiffBlocksRefusal::Floor(refusal)) = &run.outcome else {
        panic!("a floor past the stamp refuses the run: {:?}", run.outcome);
    };
    reported(refusal, &source)
}

#[test]
fn a_resave_is_offered_at_the_oldest_target_whose_files_read_back_at_a_target_the_floors_admit() {
    assert_eq!(
        bedrock_refusal("1.21.60", "1.21.40"),
        [
            "error[E_VERSION_CAP]: s.crn:1:1: this file requires bedrock version>=1.21.60 \
             (target 1.21.40).",
            "  valid bedrock targets: 1.21.60, 1.26.60, 1.26.70",
            "  fix: lower this floor to 1.21.40 or below, or save `s.mcstructure` at bedrock \
             1.21.60",
            "  note: `cairn diff-blocks` builds the source at the stamp of `s.mcstructure`, \
             bedrock 1.21.40, so its floors must admit that target",
        ],
    );
    // 1.26.60 saves the block version of 1.21.60, which reads it back.
    assert_eq!(
        bedrock_refusal("1.26.60", "1.26.60"),
        [
            "error[E_VERSION_CAP]: s.crn:1:1: this file requires bedrock version>=1.26.60 \
             (target 1.21.60).",
            "  valid bedrock targets: 1.26.60, 1.26.70",
            "  fix: lower this floor to 1.21.60 or below",
            "  note: `cairn diff-blocks` builds the source at the stamp of `s.mcstructure`, \
             bedrock 1.21.60, so its floors must admit that target",
        ],
    );
}

/// The notes of the one finding that refuses `source` at the stamp of `structure`.
fn refused_with(source: &str, structure: &DecodedStructure) -> Vec<String> {
    let run = diff_blocks(source, structure);
    assert!(matches!(
        run.outcome,
        Err(DiffBlocksRefusal::Findings { .. })
    ));
    let [Found::Core(finding)] = run.findings.as_slice() else {
        panic!("one finding: {:?}", run.findings);
    };
    finding
        .notes
        .iter()
        .map(|note| note.message.clone())
        .collect()
}

#[test]
fn a_resave_is_offered_only_at_a_target_the_floors_admit() {
    let source = |floor: &str| {
        format!(
            "@requires java version>={floor}\n\nstruct s size=1x1\n  \
             raw_block mat=minecraft:creaking_heart[active=true] at=0,0,0\n"
        )
    };
    let structure = written(STONE, Edition::Java, "26.3");
    assert_eq!(
        refused_with(&source("1.21.4"), &structure),
        [
            "`active=true` is valid at 1.21.4: save `s.nbt` at java 1.21.4, or correct the state \
             literal to a state java 26.3 takes"
        ],
    );
    assert_eq!(
        refused_with(&source("26.3"), &structure),
        ["`active=true` is valid at 1.21.4: correct the state literal to a state java 26.3 takes"],
    );
}

#[test]
fn a_block_the_stamp_lacks_is_offered_a_resave_whose_every_stamp_writes_it() {
    let raw = |id: &str| format!("struct s size=1x1\n  raw_block mat=minecraft:{id} at=0,0,0\n");
    assert_eq!(
        refused_with(
            &raw("pale_oak_planks"),
            &written(STONE, Edition::Java, "1.20.4")
        ),
        [
            "the first target that writes `minecraft:pale_oak_planks` is java 1.21.4, and the \
             source is built at the stamp of `s.nbt`, java 1.20.4: pick a block java 1.20.4 has, \
             or save `s.nbt` at java 1.21.4"
        ],
    );
    // 1.21.60 and 1.26.60 save one block version, and both write the first block.
    let bedrock = written(STONE, Edition::Bedrock, "1.21.40");
    assert_eq!(
        refused_with(&raw("pale_oak_planks"), &bedrock),
        [
            "the first target that writes `minecraft:pale_oak_planks` is bedrock 1.21.60, and \
             the source is built at the stamp of `s.mcstructure`, bedrock 1.21.40: pick a block \
             bedrock 1.21.40 has, or save `s.mcstructure` at bedrock 1.21.60"
        ],
    );
    assert_eq!(
        refused_with(&raw("bush"), &bedrock),
        [
            "the first target that writes `minecraft:bush` is bedrock 1.26.60, and the source is \
             built at the stamp of `s.mcstructure`, bedrock 1.21.40: pick a block bedrock \
             1.21.40 has"
        ],
    );
}

#[test]
fn a_floor_that_names_no_release_keeps_its_own_fix_ahead_of_the_note_naming_the_stamp() {
    let source = format!("@requires version>=1.21.99\n{STONE}");
    let run = diff_blocks(&source, &java_structure(STONE));
    let Err(DiffBlocksRefusal::Floor(refusal)) = &run.outcome else {
        panic!(
            "a floor naming no release refuses the run: {:?}",
            run.outcome
        );
    };
    assert_eq!(
        (refusal.kind, reported(refusal, &source)),
        (
            RunLevelKind::FloorRefusal(DiagnosticCode::RequiresUnorderable),
            vec![
                "error[E_REQUIRES_UNORDERABLE]: s.crn:1:1: this file requires \
                 version>=1.21.99, which names no java release."
                    .to_owned(),
                "  java ships 1.21.11 and then 26.1, and nothing between them; Cairn orders \
                 versions by DataVersion and a label that names no release has none"
                    .to_owned(),
                "  fix: name a java release".to_owned(),
                STAMP_NOTE.to_owned(),
            ],
        ),
    );
}

#[test]
fn what_the_stamp_cannot_write_refuses_the_run_and_what_it_degrades_is_warned_of() {
    let trade = format!(
        "theme t:\n  slot wall -> @stone\n\nstruct s size=5x5\n  walls mat_slot=wall \
         height=3\n  villager id=lib at=2,1,2 profession=librarian\n  trade villager=lib buy=emerald \
         sell=enchanted_book enchant=mymod:glow\n{SPARE}"
    );
    let run = diff_blocks(&trade, &written(STONE, Edition::Bedrock, "1.21.60"));
    let Err(DiffBlocksRefusal::Backend(refusal)) = &run.outcome else {
        panic!(
            "a trade the stamp cannot write refuses the run: {:?}",
            run.outcome
        );
    };
    let lines = reported(refusal, &trade);
    let [line] = lines.as_slice() else {
        panic!("one line: {lines:?}");
    };
    let (refused, rest) = line.split_once("; it writes ").expect("the known ids");
    let (_, fix) = rest.split_once(". Fix: ").expect("a fix");
    assert_eq!(
        (refused, fix, found(&run, &trade), json(&run, &trade)),
        (
            "error: checking `struct::s`: the `minecraft:villager` at 2,1,2 holds or trades an \
             item enchanted with `mymod:glow`, which has no Bedrock number this writer knows",
            "compile with `--edition java`, or write another enchantment",
            at(&[("W_UNUSED_DEF", 9, 1)]),
            serde_json::json!({ "diagnostics": [] }),
        ),
    );

    let tower = std::fs::read_to_string(examples_dir().join("themed-tower.crn"))
        .expect("the example reads");
    let run = diff_blocks(&tower, &written(&tower, Edition::Bedrock, "1.21.60"));
    let compared = run.outcome.as_ref().expect("the tower is compared");
    let degraded: Vec<_> = compared
        .degraded
        .iter()
        .map(|message| reported(message, &tower))
        .collect();
    assert_eq!(
        degraded,
        [["warning[W_INTENT_DEGRADED]: struct::keep: \
             minecraft:dark_oak_stairs[facing=south,half=top,shape=outer_left]: this Bedrock \
             version has no stair `shape` state; its stairs render straight, so corners show \
             visual gaps"]]
    );
}

#[test]
fn a_structure_file_on_disk_is_decoded_as_its_extension_names_or_refused_naming_it() {
    let tmp = tempfile::tempdir().expect("a temporary directory");
    let (bytes, _) = file_bytes(STONE, Edition::Java, "1.21.4");
    let saved = tmp.path().join("s.NBT");
    std::fs::write(&saved, &bytes).expect("write the structure");
    assert_eq!(
        decode_structure_file(&saved).expect("the file decodes"),
        decode_structure(bytes.as_slice(), ImportFormat::Nbt, "s.NBT").expect("the bytes decode"),
    );

    let source = tmp.path().join("s.crn");
    let legacy = tmp.path().join("old.schematic");
    let missing = tmp.path().join("absent.nbt");
    let not_found = std::fs::File::open(&missing).expect_err("the file is absent");
    let truncated = tmp.path().join("truncated.nbt");
    std::fs::write(&truncated, b"junk").expect("write the truncated file");
    let refusals: Vec<(bool, String)> = [&source, &legacy, &missing, &truncated]
        .into_iter()
        .map(|path| {
            let err = decode_structure_file(path).expect_err("the file is refused");
            let unknown = matches!(err, DecodeFileError::UnknownExtension(_));
            (unknown, err.to_string())
        })
        .collect();
    assert_eq!(
        refusals,
        [
            (
                true,
                format!(
                    "`{}` is not a structure file this build reads; name a `.nbt`, `.litematic`, \
                     `.schem` or `.mcstructure` file",
                    source.display()
                ),
            ),
            (
                true,
                format!(
                    "`{}` is not a structure file this build reads; a `.schematic` stores the \
                     numeric block ids of the releases before 1.13, which this version does not \
                     read; save it as a `.schem` from WorldEdit 7 or later and name that; name a \
                     `.nbt`, `.litematic`, `.schem` or `.mcstructure` file",
                    legacy.display()
                ),
            ),
            (
                false,
                format!("cannot read `{}`: {not_found}", missing.display())
            ),
            (
                false,
                format!(
                    "cannot read `{}` as a Java structure file: nbt I/O: unexpected end of file",
                    truncated.display()
                ),
            ),
        ],
    );
}

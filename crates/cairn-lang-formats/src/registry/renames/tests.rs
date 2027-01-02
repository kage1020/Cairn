use super::*;

/// Releases `1.0` to `3.0`, each at a hundred times its number.
fn releases() -> DataVersionTable {
    serde_json::from_value(serde_json::json!({
        "schema_version": 2,
        "latest": "3.0",
        "versions": [
            {"mc_version": "1.0", "data_version": 100},
            {"mc_version": "2.0", "data_version": 200},
            {"mc_version": "3.0", "data_version": 300},
        ],
    }))
    .expect("the table deserialises")
}

fn index(rows: &serde_json::Value) -> Result<RenameIndex, RenamesError> {
    let catalog: RenamesCatalog = serde_json::from_value(serde_json::json!({
        "schema_version": 1,
        "namespace": "minecraft",
        "since": 50,
        "rows": rows,
    }))
    .expect("the catalog deserialises");
    RenameIndex::from_catalog(catalog, &releases())
}

fn block(id: &str, states: &[(&str, &str)]) -> BlockState {
    BlockState {
        id: format!("minecraft:{id}"),
        properties: states
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect(),
    }
}

/// Each release `state`, saved at `saved`, is respelled in on the way to `data_version`, with the
/// block it becomes.
fn steps(
    index: &RenameIndex,
    state: &BlockState,
    saved: i32,
    data_version: i32,
) -> Vec<(String, BlockState)> {
    index
        .renamed(state, saved, data_version)
        .into_iter()
        .map(|step| (step.mc_version.to_owned(), step.state))
        .collect()
}

fn step(mc_version: &str, id: &str, states: &[(&str, &str)]) -> (String, BlockState) {
    (mc_version.to_owned(), block(id, states))
}

#[test]
fn a_file_takes_each_rename_after_its_own_data_version_up_to_the_target_s() {
    let index = index(&serde_json::json!([
        {"mc_version": "2.0", "data_version": 150, "ids": ["turf"], "becomes": "grass"},
        {"mc_version": "3.0", "data_version": 300, "ids": ["grass"], "becomes": "short_grass"},
    ]))
    .expect("valid");
    let turf = block("turf", &[("wet", "true")]);
    let grass = step("2.0", "grass", &[("wet", "true")]);
    let short = step("3.0", "short_grass", &[("wet", "true")]);
    assert_eq!(
        [(50, 300), (100, 299), (149, 150), (150, 300), (49, 300)]
            .map(|(saved, target)| steps(&index, &turf, saved, target)),
        [
            vec![grass.clone(), short.clone()],
            vec![grass.clone()],
            vec![grass],
            vec![],
            vec![],
        ]
    );
    let grass = block("grass", &[("wet", "true")]);
    assert_eq!(steps(&index, &grass, 150, 300), [short]);
}

#[test]
fn a_rows_state_changes_read_the_block_as_it_was_and_apply_together() {
    let index = index(&serde_json::json!([
        {"mc_version": "2.0", "data_version": 200, "ids": ["wire"], "states": [
            {"when": {"north": "none", "east": "none"}, "set": {"north": "side"}},
            {"when": {"east": "none", "north": "none"}, "set": {"east": "side"}},
        ]},
        {"mc_version": "3.0", "data_version": 250, "ids": ["pot"], "states": [
            {"when": {"level": "0"}, "drop": ["level"]},
            {"when": {"level": "1"}, "becomes": "water_pot"},
        ]},
    ]))
    .expect("valid");
    let found = [
        block("wire", &[("north", "none"), ("east", "none")]),
        block("wire", &[("north", "up"), ("east", "none")]),
        block("wire", &[("east", "none")]),
        block("pot", &[("level", "0"), ("lit", "false")]),
        block("pot", &[("level", "1")]),
        block("pot", &[("level", "2")]),
    ]
    .map(|state| steps(&index, &state, 100, 300));
    assert_eq!(
        found,
        [
            vec![step("2.0", "wire", &[("east", "side"), ("north", "side")])],
            vec![],
            vec![],
            vec![step("3.0", "pot", &[("lit", "false")])],
            vec![step("3.0", "water_pot", &[("level", "1")])],
            vec![],
        ]
    );
}

#[test]
fn a_faulty_row_is_refused_by_its_place() {
    let row = |data_version: i32, mc_version: &str| {
        serde_json::json!({
            "mc_version": mc_version, "data_version": data_version, "ids": ["a"], "becomes": "b",
        })
    };
    let both = serde_json::json!({
        "mc_version": "2.0", "data_version": 200, "ids": ["a"], "becomes": "b",
        "states": [{"when": {"k": "v"}, "drop": ["k"]}],
    });
    let neither = serde_json::json!({"mc_version": "2.0", "data_version": 200, "ids": ["a"]});
    let no_id = serde_json::json!({
        "mc_version": "2.0", "data_version": 200, "ids": [], "becomes": "b",
    });
    let misplaced = |index, mc_version: &str, data_version| RenamesError::Misplaced {
        index,
        mc_version: mc_version.to_owned(),
        data_version,
    };
    let faults = [
        serde_json::json!([]),
        serde_json::json!([row(49, "1.0")]),
        serde_json::json!([row(200, "2.0"), row(199, "2.0")]),
        serde_json::json!([row(150, "1.0")]),
        serde_json::json!([row(301, "3.0")]),
        serde_json::json!([both]),
        serde_json::json!([row(100, "1.0"), neither]),
        serde_json::json!([no_id]),
    ]
    .map(|rows| index(&rows).expect_err("a faulty catalog"));
    assert_eq!(
        faults,
        [
            RenamesError::NoRows,
            RenamesError::OutOfOrder {
                index: 0,
                after: 50
            },
            RenamesError::OutOfOrder {
                index: 1,
                after: 200
            },
            misplaced(0, "1.0", 150),
            misplaced(0, "3.0", 301),
            RenamesError::OneChange { index: 0 },
            RenamesError::OneChange { index: 1 },
            RenamesError::NoBlock { index: 0 },
        ]
    );
}

#[test]
fn a_newer_schema_is_refused() {
    let catalog: RenamesCatalog = serde_json::from_value(serde_json::json!({
        "schema_version": 2, "namespace": "minecraft", "since": 50, "rows": [],
    }))
    .expect("the catalog deserialises");
    assert_eq!(
        RenameIndex::from_catalog(catalog, &releases()).expect_err("too new"),
        RenamesError::UnsupportedSchemaVersion {
            got: 2,
            supported: 1,
        }
    );
}

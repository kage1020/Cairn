use indexmap::IndexMap;

use super::*;

fn index(schema_version: u32, rows: &serde_json::Value) -> Result<DefaultIndex, DefaultsError> {
    let catalog: DefaultsCatalog = serde_json::from_value(serde_json::json!({
        "schema_version": schema_version,
        "namespace": "minecraft",
        "rows": rows,
    }))
    .expect("the catalog deserialises");
    DefaultIndex::from_catalog(catalog)
}

fn properties(pairs: &[(&str, &str)]) -> IndexMap<String, String> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

/// A lever and a button that share a default state at both versions, and a sign whose default
/// turns at `2.0`.
fn table() -> DefaultIndex {
    index(
        1,
        &serde_json::json!([
            {"mc_versions": ["1.0", "2.0"], "ids": ["lever", "minecraft:stone_button"],
             "defaults": {"face": "wall", "powered": "false"}},
            {"mc_versions": ["1.0"], "ids": ["oak_sign"], "defaults": {"rotation": "0"}},
            {"mc_versions": ["2.0"], "ids": ["oak_sign"], "defaults": {"rotation": "8"}},
        ]),
    )
    .expect("valid")
}

#[test]
fn a_block_s_default_state_is_its_row_s_at_the_version() {
    let index = table();
    let button = properties(&[("face", "wall"), ("powered", "false")]);
    assert_eq!(
        [
            index.default_state("1.0", "minecraft:oak_sign"),
            index.default_state("2.0", "minecraft:oak_sign"),
            index.default_state("2.0", "minecraft:stone_button"),
            index.default_state("2.0", "minecraft:stone"),
            index.default_state("3.0", "minecraft:oak_sign"),
        ],
        [
            Some(&properties(&[("rotation", "0")])),
            Some(&properties(&[("rotation", "8")])),
            Some(&button),
            None,
            None,
        ],
    );
}

#[test]
fn each_version_lists_its_blocks_in_the_order_the_rows_name_them() {
    let index = table();
    let listed: Vec<(&str, Vec<&str>)> = index
        .versions()
        .map(|version| {
            let ids = index
                .states_at(version)
                .expect("a version the index lists has a table")
                .map(|(id, _)| id)
                .collect();
            (version, ids)
        })
        .collect();
    assert_eq!(
        listed,
        [
            (
                "1.0",
                vec![
                    "minecraft:lever",
                    "minecraft:stone_button",
                    "minecraft:oak_sign"
                ]
            ),
            (
                "2.0",
                vec![
                    "minecraft:lever",
                    "minecraft:stone_button",
                    "minecraft:oak_sign"
                ]
            ),
        ],
    );
    assert!(index.states_at("3.0").is_none());
    assert!(!index.is_empty());
    assert!(DefaultIndex::empty().is_empty());
}

#[test]
fn a_newer_schema_or_a_component_without_rows_is_refused() {
    assert_eq!(
        index(2, &serde_json::json!([])).map(|_| ()),
        Err(DefaultsError::UnsupportedSchemaVersion {
            got: 2,
            supported: 1
        }),
    );
    assert_eq!(
        index(1, &serde_json::json!([]))
            .expect_err("no rows")
            .to_string(),
        "registry pack `defaults` has no rows; a pack without default states names no `defaults` \
         file",
    );
}

#[test]
fn a_row_that_names_no_block_version_or_property_is_refused() {
    let refusals: Vec<String> = [
        serde_json::json!({"mc_versions": ["1.0"], "ids": [], "defaults": {"powered": "false"}}),
        serde_json::json!({"mc_versions": [], "ids": ["lever"], "defaults": {"powered": "false"}}),
        serde_json::json!({"mc_versions": ["1.0"], "ids": ["lever"], "defaults": {}}),
    ]
    .into_iter()
    .map(|row| {
        let ok = serde_json::json!({"mc_versions": ["1.0"], "ids": ["stone_button"],
                                    "defaults": {"powered": "false"}});
        index(1, &serde_json::json!([ok, row]))
            .expect_err("an empty row")
            .to_string()
    })
    .collect();
    assert_eq!(
        refusals,
        [
            "registry pack `defaults` `rows[1]` names no block, so it describes nothing",
            "registry pack `defaults` `rows[1]` names no version, so it describes nothing",
            "registry pack `defaults` `rows[1]` names no property, so it describes nothing",
        ],
    );
}

#[test]
fn a_block_one_version_describes_twice_is_refused() {
    let refusals: Vec<(String, DefaultsError)> = [
        serde_json::json!([
            {"mc_versions": ["1.0", "2.0"], "ids": ["lever"], "defaults": {"powered": "false"}},
            {"mc_versions": ["2.0"], "ids": ["minecraft:lever"], "defaults": {"powered": "true"}},
        ]),
        serde_json::json!([
            {"mc_versions": ["1.0"], "ids": ["lever", "lever"], "defaults": {"powered": "false"}},
        ]),
        serde_json::json!([
            {"mc_versions": ["2.0", "2.0"], "ids": ["lever"], "defaults": {"powered": "false"}},
        ]),
    ]
    .iter()
    .map(|rows| {
        let err = index(1, rows).expect_err("one block described twice");
        (err.to_string(), err)
    })
    .collect();
    let twice = |mc_version: &str| {
        (
            format!("registry pack `defaults` describes `minecraft:lever` twice at `{mc_version}`"),
            DefaultsError::DuplicateId {
                mc_version: mc_version.to_owned(),
                id: "minecraft:lever".to_owned(),
            },
        )
    };
    assert_eq!(refusals, [twice("2.0"), twice("1.0"), twice("2.0")]);
}

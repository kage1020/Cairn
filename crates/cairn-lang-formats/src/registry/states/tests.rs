use cairn_lang_core::Edition;
use cairn_lang_core::block_array::BlockState;
use indexmap::IndexMap;
use serde_json::{Value, json};

use super::*;
use crate::registry::blocks::{BlocksCatalog, BlocksIndex};

/// Two Bedrock versions whose blocks the fixture's families write.
fn blocks() -> BlocksIndex {
    let catalog: BlocksCatalog = serde_json::from_value(json!({
        "schema_version": 2,
        "namespace": "minecraft",
        "base": { "mc_version": "1.0", "blocks": {
            "oak_stairs": { "upside_down_bit": [false, true], "weirdo_direction": [0, 1, 2, 3] },
            "oak_slab": { "minecraft:vertical_half": ["bottom", "top"] },
            "oak_double_slab": { "minecraft:vertical_half": ["bottom", "top"] },
            "oak_fence": {},
            "stonebrick": { "stone_brick_type": ["default", "mossy"] },
            "log": { "old_log_type": ["oak", "birch"], "pillar_axis": ["x", "y", "z"] },
            "standing_sign": { "ground_sign_direction": [0, 1, 2, 3] },
            "cherry_wood": { "pillar_axis": ["y"] },
            "jigsaw": { "facing_direction": [0, 1] },
            "frame": { "facing_direction": [0, 1] },
            "creeper_head": { "facing_direction": [0, 1] },
            "kelp": { "kelp_age": [0, 1] },
            "wall_banner": { "facing_direction": [2, 3] },
            "bed": { "head_piece_bit": [false, true] },
            "birch_slab": { "minecraft:vertical_half": ["bottom", "top"] },
            "birch_double_slab": { "minecraft:vertical_half": ["bottom", "top"] },
            "torch": { "torch_facing_direction": ["top", "east"] },
            "redstone_torch": { "torch_facing_direction": ["top", "north"] },
            "unlit_redstone_torch": { "torch_facing_direction": ["top", "north"] },
            "lamp": { "lit_bit": [false, true], "facing_direction": [0, 2] }
        } },
        "diffs": [{
            "mc_version": "1.1",
            "inherits": "1.0",
            "changed": { "cherry_wood": { "pillar_axis": ["x", "y", "z"] } }
        }]
    }))
    .expect("the fixture's blocks parse");
    BlocksIndex::from_catalog(catalog, Edition::Bedrock).expect("the fixture's blocks fold")
}

fn both() -> Value {
    json!(["1.0", "1.1"])
}

fn waterlogged() -> Value {
    json!(["true", "false"])
}

/// A state map exercising each way an entry resolves.
fn states() -> Value {
    let axis = json!({ "reads": ["axis"], "map": { "x": "x", "y": "y", "z": "z" } });
    let sign = |java: &str| {
        json!({
            "mc_versions": both(), "ids": [format!("standing_sign={java}")],
            "java": { "rotation": ["0", "1", "2", "3"] },
            "defaults": { "rotation": "0" },
            "states": { "ground_sign_direction":
                { "reads": ["rotation"], "map": { "0": 0, "1": 1, "2": 2, "3": 3 } } }
        })
    };
    let log = |java: &str, kind: &str| {
        json!({
            "mc_versions": both(), "ids": [format!("log={java}")],
            "java": { "axis": ["x", "y", "z"] },
            "defaults": { "axis": "y" },
            "states": { "old_log_type": { "value": kind }, "pillar_axis": axis }
        })
    };
    let mut catalog = json!({
        "schema_version": 1,
        "namespace": "minecraft",
        "refused": { "1.0": ["jigsaw", "skull=creeper_head"] },
        "in_water": ["kelp"],
        "families": [
            {
                "mc_versions": both(), "ids": ["oak_stairs"],
                "java": {
                    "facing": ["north", "south", "west", "east"],
                    "half": ["top", "bottom"],
                    "shape": ["straight", "outer_left"],
                    "waterlogged": waterlogged()
                },
                "defaults": {
                    "facing": "north", "half": "bottom", "shape": "straight", "waterlogged": "false"
                },
                "states": {
                    "upside_down_bit": { "reads": ["half"], "map": { "top": true, "bottom": false } },
                    "weirdo_direction": { "reads": ["facing"],
                        "map": { "north": 3, "south": 2, "west": 1, "east": 0 } }
                },
                "dropped": ["shape"]
            },
            {
                "mc_versions": both(), "ids": ["oak_slab"],
                "java": { "type": ["top", "bottom"], "waterlogged": waterlogged() },
                "defaults": { "type": "bottom", "waterlogged": "false" },
                "states": { "minecraft:vertical_half":
                    { "reads": ["type"], "map": { "top": "top", "bottom": "bottom" } } }
            },
            {
                "mc_versions": both(), "ids": ["oak_double_slab=oak_slab"],
                "java": { "type": ["double"], "waterlogged": waterlogged() },
                "defaults": { "type": "bottom", "waterlogged": "false" },
                "states": { "minecraft:vertical_half": { "value": "bottom" } }
            },
            {
                "mc_versions": both(), "ids": ["oak_fence"],
                "java": { "east": ["true", "false"], "north": ["true", "false"] },
                "defaults": { "east": "false", "north": "false" },
                "states": {},
                "dropped": ["east", "north"]
            },
            {
                "mc_versions": both(), "ids": ["stonebrick=stone_bricks"],
                "java": {}, "defaults": {},
                "states": { "stone_brick_type": { "value": "default" } }
            },
            {
                "mc_versions": both(), "ids": ["stonebrick=mossy_stone_bricks"],
                "java": {}, "defaults": {},
                "states": { "stone_brick_type": { "value": "mossy" } }
            },
            log("oak_log", "oak"),
            log("birch_log", "birch"),
            sign("oak_sign"),
            sign("spruce_sign"),
            {
                "mc_versions": ["1.0"], "ids": ["cherry_wood"],
                "java": { "axis": ["y"] }, "defaults": { "axis": "y" },
                "states": { "pillar_axis": { "value": "y" } }
            },
            {
                "mc_versions": ["1.1"], "ids": ["cherry_wood"],
                "java": { "axis": ["x", "y", "z"], "waterlogged": waterlogged() },
                "defaults": { "axis": "y", "waterlogged": "false" },
                "states": { "pillar_axis": axis }
            }
        ]
    });
    catalog["families"]
        .as_array_mut()
        .expect("the fixture lists families")
        .extend(edge_families());
    catalog
}

/// Families only an edge of loading or resolution needs, after the ones tests name by place.
fn edge_families() -> Vec<Value> {
    vec![
        json!({
            "mc_versions": both(), "ids": ["kelp"],
            "java": { "age": ["0", "1"] }, "defaults": { "age": "0" },
            "states": { "kelp_age": { "reads": ["age"], "map": { "0": 0, "1": 1 } } }
        }),
        json!({
            "mc_versions": both(), "ids": ["wall_banner=white_wall_banner"],
            "java": { "facing": ["south", "west"] }, "defaults": { "facing": "north" },
            "states": { "facing_direction":
                { "reads": ["facing"], "map": { "south": 3, "west": 2 } } }
        }),
        json!({
            "mc_versions": both(), "ids": ["bed=white_bed"],
            "java": { "occupied": ["false"], "part": ["head"] },
            "defaults": { "occupied": "false", "part": "foot" },
            "states": { "head_piece_bit": { "value": true } }
        }),
        json!({
            "mc_versions": both(), "ids": ["bed=red_bed"],
            "java": { "occupied": ["true"], "part": ["foot"] },
            "defaults": { "occupied": "false", "part": "foot" },
            "states": { "head_piece_bit": { "value": false } }
        }),
        json!({
            "mc_versions": both(), "ids": ["birch_slab"],
            "java": { "type": ["top"], "waterlogged": ["false"] },
            "defaults": { "type": "bottom", "waterlogged": "false" },
            "states": { "minecraft:vertical_half": { "value": "top" } }
        }),
        json!({
            "mc_versions": both(), "ids": ["birch_double_slab=birch_slab"],
            "java": { "type": ["double"], "waterlogged": ["true"] },
            "defaults": { "type": "bottom", "waterlogged": "false" },
            "states": { "minecraft:vertical_half": { "value": "bottom" } }
        }),
        json!({
            "mc_versions": both(), "ids": ["torch"],
            "java": {}, "defaults": {},
            "states": { "torch_facing_direction": { "value": "top" } }
        }),
        json!({
            "mc_versions": both(), "ids": ["torch=wall_torch"],
            "java": { "facing": ["east"] }, "defaults": { "facing": "east" },
            "states": { "torch_facing_direction":
                { "reads": ["facing"], "map": { "east": "east" } } }
        }),
        redstone_torch("redstone_torch", true),
        redstone_torch("unlit_redstone_torch=redstone_torch", false),
        redstone_wall_torch("redstone_torch=redstone_wall_torch", true),
        redstone_wall_torch("unlit_redstone_torch=redstone_wall_torch", false),
        json!({
            "mc_versions": both(), "ids": ["lamp"],
            "java": { "lit": ["false"], "powered": ["false"] },
            "defaults": { "lit": "false", "powered": "false" },
            "states": { "lit_bit": { "value": false }, "facing_direction": { "value": 0 } }
        }),
        json!({
            "mc_versions": both(), "ids": ["lamp=wall_lamp"],
            "java": { "facing": ["north"], "lit": ["true"] },
            "defaults": { "facing": "north", "lit": "true" },
            "states": { "lit_bit": { "value": true }, "facing_direction": { "value": 2 } }
        }),
    ]
}

/// The standing redstone torch's family at `lit`, written as the Bedrock block `ids` names.
fn redstone_torch(ids: &str, lit: bool) -> Value {
    json!({
        "mc_versions": both(), "ids": [ids],
        "java": { "lit": [lit.to_string()] }, "defaults": { "lit": "true" },
        "states": { "torch_facing_direction": { "value": "top" } }
    })
}

/// The redstone wall torch's family at `lit`, written as the Bedrock block `ids` names.
fn redstone_wall_torch(ids: &str, lit: bool) -> Value {
    json!({
        "mc_versions": both(), "ids": [ids],
        "java": { "facing": ["north"], "lit": [lit.to_string()] },
        "defaults": { "facing": "north", "lit": "true" },
        "states": { "torch_facing_direction":
            { "reads": ["facing"], "map": { "north": "north" } } }
    })
}

fn sensitivity() -> Value {
    json!({
        "schema_version": 1,
        "namespace": "minecraft",
        "dropped_states": {
            "east": [{ "kind": "derived", "reason": "connections follow the neighbours" }],
            "north": [{ "kind": "derived", "reason": "connections follow the neighbours" }],
            "shape": [{ "kind": "missing_state", "reason": "stairs render straight" }]
        }
    })
}

fn load(states: Value, sensitivity: Value) -> Result<StateMapIndex, StatesError> {
    StateMapIndex::from_catalogs(
        serde_json::from_value(states).expect("the states fixture parses"),
        serde_json::from_value(sensitivity).expect("the sensitivity fixture parses"),
        &blocks(),
    )
}

/// The object holding the entry at `pointer`, with the entry's key.
fn parent<'a>(
    catalog: &'a mut Value,
    pointer: &'a str,
) -> (&'a mut serde_json::Map<String, Value>, &'a str) {
    let (parent, key) = pointer.rsplit_once('/').expect("a pointer into an object");
    let object = catalog
        .pointer_mut(parent)
        .and_then(Value::as_object_mut)
        .unwrap_or_else(|| panic!("the fixture has an object at `{parent}`"));
    (object, key)
}

/// `catalog` with `value` set at `pointer`.
fn with(mut catalog: Value, pointer: &str, value: Value) -> Value {
    let (object, key) = parent(&mut catalog, pointer);
    object.insert(key.to_owned(), value);
    catalog
}

/// `catalog` without the entry at `pointer`.
fn without(mut catalog: Value, pointer: &str) -> Value {
    let (object, key) = parent(&mut catalog, pointer);
    object
        .remove(key)
        .unwrap_or_else(|| panic!("the fixture has `{pointer}`"));
    catalog
}

fn resolve(version: &str, id: &str, pairs: &[(&str, &str)]) -> Result<BedrockForm, StateRefusal> {
    resolve_in(
        &load(states(), sensitivity()).expect("the fixture loads"),
        version,
        id,
        pairs,
    )
}

fn resolve_in(
    index: &StateMapIndex,
    version: &str,
    id: &str,
    pairs: &[(&str, &str)],
) -> Result<BedrockForm, StateRefusal> {
    let properties: IndexMap<String, String> = pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    index
        .at(version)
        .expect("the fixture maps the version")
        .resolve(&BlockState {
            id: id.to_owned(),
            properties,
        })
}

fn form(id: &str, states: &[(&str, StateValue)]) -> BedrockForm {
    BedrockForm {
        id: id.to_owned(),
        states: states
            .iter()
            .map(|(name, value)| ((*name).to_owned(), value.clone()))
            .collect(),
        waterlogged: false,
        dropped: Vec::new(),
        rederived: Vec::new(),
        in_entity: None,
    }
}

fn s(value: &str) -> StateValue {
    StateValue::Str(value.to_owned())
}

fn names(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| (*v).to_owned()).collect()
}

fn unmapped(reason: &str) -> StateRefusal {
    StateRefusal::Unmapped {
        reason: reason.to_owned(),
    }
}

/// The refusal of `id`, whose states the version's palette does not declare.
fn palette_refused(id: &str) -> StateRefusal {
    unmapped(&format!(
        "its palette does not declare the states GeyserMC maps `{id}` to, so the pack carries no \
         form for them"
    ))
}

#[test]
fn the_fixture_maps_each_version_it_names_in_order() {
    let index = load(states(), sensitivity()).expect("the fixture loads");
    assert_eq!(index.versions().collect::<Vec<_>>(), ["1.0", "1.1"]);
    assert!(index.at("1.2").is_none());
}

#[test]
fn a_newer_schema_of_either_component_is_refused() {
    assert_eq!(
        load(with(states(), "/schema_version", json!(2)), sensitivity()).unwrap_err(),
        StatesError::UnsupportedSchemaVersion {
            component: "states",
            got: 2,
            supported: 1,
        },
    );
    assert_eq!(
        load(states(), with(sensitivity(), "/schema_version", json!(3))).unwrap_err(),
        StatesError::UnsupportedSchemaVersion {
            component: "sensitivity",
            got: 3,
            supported: 1,
        },
    );
}

#[test]
fn a_version_the_block_tables_lack_is_refused() {
    let unknown = StatesError::UnknownVersion {
        mc_version: "9.9".to_owned(),
    };
    let row = with(states(), "/families/0/mc_versions", json!(["1.0", "9.9"]));
    assert_eq!(load(row, sensitivity()).unwrap_err(), unknown);
    let refused = with(states(), "/refused", json!({ "9.9": ["frame"] }));
    assert_eq!(load(refused, sensitivity()).unwrap_err(), unknown);
}

#[test]
fn a_pair_both_mapped_and_refused_at_one_version_is_refused() {
    let catalog = with(states(), "/refused", json!({ "1.0": ["oak_fence"] }));
    assert_eq!(
        load(catalog, sensitivity()).unwrap_err(),
        StatesError::RefusedAndMapped {
            mc_version: "1.0".to_owned(),
            pair: "oak_fence".to_owned(),
        },
    );
}

#[test]
fn a_block_in_water_no_family_maps_is_refused() {
    let catalog = with(states(), "/in_water", json!(["seagrass"]));
    assert_eq!(
        load(catalog, sensitivity()).unwrap_err(),
        StatesError::InWaterUnmapped {
            java: "minecraft:seagrass".to_owned(),
        },
    );
}

#[test]
fn a_rule_with_a_key_of_neither_shape_does_not_parse() {
    for rule in [
        json!({ "reads": ["half"], "map": { "top": true, "bottom": false }, "typo": 5 }),
        json!({ "reads": ["half"], "map": { "top": true, "bottom": false }, "value": true }),
    ] {
        let catalog = with(states(), "/families/0/states/upside_down_bit", rule);
        assert!(
            serde_json::from_value::<StatesCatalog>(catalog).is_err(),
            "a rule with an extra key parsed",
        );
    }
}

#[test]
fn a_pair_onto_an_undeclared_block_is_refused() {
    let catalog = with(
        states(),
        "/families/0/ids",
        json!(["acacia_stairs=oak_stairs"]),
    );
    assert_eq!(
        load(catalog, sensitivity()).unwrap_err(),
        StatesError::UnknownBlock {
            mc_version: "1.0".to_owned(),
            id: "minecraft:acacia_stairs".to_owned(),
        },
    );
}

#[test]
fn a_state_or_value_the_palette_lacks_is_refused() {
    let value = with(
        states(),
        "/families/0/states/weirdo_direction/map/north",
        json!(4),
    );
    assert_eq!(
        load(value, sensitivity()).unwrap_err(),
        StatesError::OutsidePalette {
            mc_version: "1.0".to_owned(),
            id: "minecraft:oak_stairs".to_owned(),
            state: "weirdo_direction".to_owned(),
            value: "4".to_owned(),
        },
    );
    let state = with(
        states(),
        "/families/3/states",
        json!({ "connected_bit": { "value": true } }),
    );
    assert_eq!(
        load(state, sensitivity()).unwrap_err(),
        StatesError::OutsidePalette {
            mc_version: "1.0".to_owned(),
            id: "minecraft:oak_fence".to_owned(),
            state: "connected_bit".to_owned(),
            value: "true".to_owned(),
        },
    );
    let unwritten = with(
        without(states(), "/families/0/states/upside_down_bit"),
        "/families/0/dropped",
        json!(["shape", "half"]),
    );
    assert_eq!(
        load(unwritten, sensitivity()).unwrap_err(),
        StatesError::StateUnwritten {
            mc_version: "1.0".to_owned(),
            id: "minecraft:oak_stairs".to_owned(),
            state: "upside_down_bit".to_owned(),
        },
    );
}

#[test]
fn a_pair_two_rows_map_at_one_version_is_refused() {
    let mut catalog = states();
    let copy = catalog["families"][0].clone();
    catalog["families"]
        .as_array_mut()
        .expect("families is a list")
        .push(copy);
    assert_eq!(
        load(catalog, sensitivity()).unwrap_err(),
        StatesError::DuplicatePair {
            mc_version: "1.0".to_owned(),
            pair: "oak_stairs".to_owned(),
        },
    );
}

#[test]
fn a_family_at_odds_with_its_properties_is_malformed() {
    let stairs = "/families/0";
    let cases = [
        (
            with(states(), &format!("{stairs}/java/shape"), json!([])),
            "a property holds no value",
        ),
        (
            without(states(), &format!("{stairs}/defaults/shape")),
            "`defaults` does not name exactly the block's properties",
        ),
        (
            with(states(), &format!("{stairs}/defaults/axis"), json!("y")),
            "`defaults` does not name exactly the block's properties",
        ),
        (
            with(states(), &format!("{stairs}/dropped"), json!(["axis"])),
            "it drops `axis`, which it does not hold",
        ),
        (
            with(
                states(),
                &format!("{stairs}/states/weirdo_direction/reads"),
                json!(["axis"]),
            ),
            "`weirdo_direction` reads a property it does not hold",
        ),
        (
            without(
                states(),
                &format!("{stairs}/states/weirdo_direction/map/east"),
            ),
            "`weirdo_direction` does not map exactly the values its reads hold",
        ),
        (
            with(
                states(),
                &format!("{stairs}/states/weirdo_direction/map/up"),
                json!(0),
            ),
            "`weirdo_direction` does not map exactly the values its reads hold",
        ),
        (
            with(
                states(),
                &format!("{stairs}/states/weirdo_direction/map/east"),
                json!(1_i64 << 40),
            ),
            "`weirdo_direction` holds an int past `TAG_Int`",
        ),
        (
            with(
                states(),
                &format!("{stairs}/dropped"),
                json!(["shape", "half"]),
            ),
            "it drops `half`, which a state reads",
        ),
        (
            with(states(), &format!("{stairs}/dropped"), json!([])),
            "it holds `shape` at several values, which no state reads and it does not drop",
        ),
        (
            with(states(), &format!("{stairs}/mc_versions"), json!([])),
            "it maps no pair or no version",
        ),
    ];
    for (catalog, problem) in cases {
        assert_eq!(
            load(catalog, sensitivity()).unwrap_err(),
            StatesError::MalformedFamily {
                pair: "oak_stairs".to_owned(),
                problem: problem.to_owned(),
            },
        );
    }
}

#[test]
fn a_family_that_maps_no_pair_is_named_by_its_place() {
    assert_eq!(
        load(with(states(), "/families/3/ids", json!([])), sensitivity()).unwrap_err(),
        StatesError::MalformedFamily {
            pair: "families[3]".to_owned(),
            problem: "it maps no pair or no version".to_owned(),
        },
    );
}

#[test]
fn two_families_of_one_java_block_with_other_properties_or_defaults_disagree() {
    let disagree = StatesError::Disagree {
        mc_version: "1.0".to_owned(),
        java: "minecraft:oak_slab".to_owned(),
        first: "minecraft:oak_slab".to_owned(),
        second: "minecraft:oak_double_slab".to_owned(),
    };
    let defaults = with(states(), "/families/2/defaults/type", json!("double"));
    assert_eq!(load(defaults, sensitivity()).unwrap_err(), disagree);
    let keys = without(
        without(states(), "/families/2/java/waterlogged"),
        "/families/2/defaults/waterlogged",
    );
    assert_eq!(load(keys, sensitivity()).unwrap_err(), disagree);
}

#[test]
fn two_families_of_one_java_block_holding_one_state_overlap() {
    let catalog = with(
        with(states(), "/families/2/java/type", json!(["double", "top"])),
        "/families/2/states/minecraft:vertical_half",
        json!({ "reads": ["type"], "map": { "double": "bottom", "top": "top" } }),
    );
    assert_eq!(
        load(catalog, sensitivity()).unwrap_err(),
        StatesError::Overlap {
            mc_version: "1.0".to_owned(),
            java: "minecraft:oak_slab".to_owned(),
            first: "minecraft:oak_slab".to_owned(),
            second: "minecraft:oak_double_slab".to_owned(),
        },
    );
}

#[test]
fn a_java_block_whose_id_spells_another_needs_one_bedrock_id_of_its_own() {
    // `log` spells `oak_log` and `birch_log`, so Java's `log` is written as each id of `written`,
    // one per value of its `lit`.
    let mapped = |written: &[(&str, Value)]| {
        let mut catalog = states();
        let families = catalog["families"].as_array_mut().expect("the families");
        for ((id, bedrock_states), lit) in written.iter().zip(["true", "false"]) {
            families.push(json!({
                "mc_versions": ["1.0"], "ids": [format!("{id}=log")],
                "java": { "lit": [lit] }, "defaults": { "lit": "true" }, "states": bedrock_states
            }));
        }
        load(catalog, sensitivity())
    };
    let facing = json!({ "facing_direction": { "value": 0 } });
    let index = mapped(&[("frame", facing.clone())]).expect("one id of its own");
    let at = index.at("1.0").expect("the fixture maps 1.0");
    assert_eq!(at.displaced("minecraft:log"), Some("minecraft:frame"));
    assert_eq!(
        at.displaced("minecraft:oak_log"),
        None,
        "it spells no block"
    );
    assert_eq!(
        at.displaced("minecraft:oak_stairs"),
        None,
        "it spells its own"
    );
    let displaced = StatesError::Displaced {
        mc_version: "1.0".to_owned(),
        java: "minecraft:log".to_owned(),
    };
    let shared = mapped(&[("oak_fence", json!({}))]);
    assert_eq!(shared.unwrap_err(), displaced);
    let several = mapped(&[("frame", facing.clone()), ("creeper_head", facing)]);
    assert_eq!(several.unwrap_err(), displaced);
}

#[test]
fn a_dropped_property_needs_one_classification_per_block() {
    assert_eq!(
        load(states(), without(sensitivity(), "/dropped_states/shape")).unwrap_err(),
        StatesError::Unclassified {
            key: "shape".to_owned(),
            java: "minecraft:oak_stairs".to_owned(),
        },
    );
    let named_elsewhere = with(
        sensitivity(),
        "/dropped_states/shape",
        json!([{ "java": ["birch_stairs"], "kind": "missing_state", "reason": "r" }]),
    );
    assert_eq!(
        load(states(), named_elsewhere).unwrap_err(),
        StatesError::Unclassified {
            key: "shape".to_owned(),
            java: "minecraft:oak_stairs".to_owned(),
        },
    );
    let twice = StatesError::ClassifiedTwice {
        key: "shape".to_owned(),
    };
    let two_defaults = with(
        sensitivity(),
        "/dropped_states/shape",
        json!([
            { "kind": "missing_state", "reason": "r" },
            { "kind": "derived", "reason": "r" }
        ]),
    );
    assert_eq!(load(states(), two_defaults).unwrap_err(), twice);
    let one_block_twice = with(
        sensitivity(),
        "/dropped_states/shape",
        json!([
            { "java": ["oak_stairs"], "kind": "missing_state", "reason": "r" },
            { "java": ["minecraft:oak_stairs"], "kind": "derived", "reason": "r" }
        ]),
    );
    assert_eq!(load(states(), one_block_twice).unwrap_err(), twice);
}

#[test]
fn a_java_block_of_the_same_name_fills_its_defaults() {
    assert_eq!(
        resolve("1.0", "minecraft:oak_stairs", &[]),
        Ok(form(
            "minecraft:oak_stairs",
            &[
                ("upside_down_bit", StateValue::Bool(false)),
                ("weirdo_direction", StateValue::Int(3)),
            ],
        )),
    );
    assert_eq!(
        resolve(
            "1.0",
            "minecraft:oak_stairs",
            &[("half", "top"), ("facing", "east")]
        ),
        Ok(form(
            "minecraft:oak_stairs",
            &[
                ("upside_down_bit", StateValue::Bool(true)),
                ("weirdo_direction", StateValue::Int(0)),
            ],
        )),
    );
}

#[test]
fn a_state_picks_the_family_and_so_the_bedrock_id() {
    assert_eq!(
        resolve("1.0", "minecraft:oak_slab", &[("type", "double")]),
        Ok(form(
            "minecraft:oak_double_slab",
            &[("minecraft:vertical_half", s("bottom"))],
        )),
    );
    assert_eq!(
        resolve("1.0", "minecraft:oak_slab", &[("type", "top")]),
        Ok(form(
            "minecraft:oak_slab",
            &[("minecraft:vertical_half", s("top"))],
        )),
    );
}

#[test]
fn a_default_state_is_that_of_the_one_family_an_id_is_read_through() {
    let index = load(states(), sensitivity()).expect("the fixture loads");
    let at = index.at("1.0").expect("a mapped version");
    let default = |id: &str| {
        at.default_state(id, &IndexMap::new()).map(|state| {
            let pairs: Vec<String> = state.iter().map(|(k, v)| format!("{k}={v}")).collect();
            pairs.join(",")
        })
    };
    let some = |state: &str| Some(state.to_owned());
    assert_eq!(
        default("minecraft:oak_slab"),
        some("type=bottom,waterlogged=false"),
    );
    // Both signs are written under it through one family, and the logs through one each.
    assert_eq!(default("minecraft:standing_sign"), some("rotation=0"));
    assert_eq!(default("minecraft:log"), None);
    // Its family holds no banner facing the default way.
    assert_eq!(default("minecraft:wall_banner"), None);
    assert_eq!(default("minecraft:jigsaw"), None);
}

#[test]
fn waterlogged_is_the_water_layer_not_a_state() {
    let mut expected = form(
        "minecraft:oak_slab",
        &[("minecraft:vertical_half", s("bottom"))],
    );
    expected.waterlogged = true;
    assert_eq!(
        resolve("1.0", "minecraft:oak_slab", &[("waterlogged", "true")]),
        Ok(expected),
    );
}

#[test]
fn a_missing_state_off_its_default_is_dropped_with_its_reason() {
    let mut expected = form(
        "minecraft:oak_stairs",
        &[
            ("upside_down_bit", StateValue::Bool(false)),
            ("weirdo_direction", StateValue::Int(3)),
        ],
    );
    assert_eq!(
        resolve("1.0", "minecraft:oak_stairs", &[("shape", "straight")]),
        Ok(expected.clone()),
    );
    expected.dropped = vec![DroppedState {
        key: "shape".to_owned(),
        value: "outer_left".to_owned(),
        reason: "stairs render straight".to_owned(),
    }];
    assert_eq!(
        resolve("1.0", "minecraft:oak_stairs", &[("shape", "outer_left")]),
        Ok(expected),
    );
}

#[test]
fn a_derived_state_the_entry_names_is_dropped_as_rederived() {
    let mut expected = form("minecraft:oak_fence", &[]);
    assert_eq!(
        resolve("1.0", "minecraft:oak_fence", &[]),
        Ok(expected.clone())
    );
    expected.rederived = ["east", "north"]
        .map(|key| DroppedState {
            key: key.to_owned(),
            value: "true".to_owned(),
            reason: "connections follow the neighbours".to_owned(),
        })
        .to_vec();
    assert_eq!(
        resolve(
            "1.0",
            "minecraft:oak_fence",
            &[("east", "true"), ("north", "true")]
        ),
        Ok(expected),
    );
}

#[test]
fn a_row_naming_the_block_outranks_the_default_row() {
    let catalog = with(
        sensitivity(),
        "/dropped_states/shape",
        json!([
            { "kind": "missing_state", "reason": "stairs render straight" },
            { "java": ["oak_stairs"], "kind": "derived", "reason": "these stairs connect" }
        ]),
    );
    let index = load(states(), catalog).expect("the fixture loads");
    let resolved = resolve_in(
        &index,
        "1.0",
        "minecraft:oak_stairs",
        &[("shape", "outer_left")],
    )
    .expect("stairs");
    assert_eq!(resolved.dropped, []);
}

#[test]
fn a_property_or_value_the_java_block_lacks_is_a_leak() {
    assert_eq!(
        resolve("1.0", "minecraft:oak_stairs", &[("axis", "x")]),
        Err(StateRefusal::UnknownProperty {
            key: "axis".to_owned(),
            valid: names(&["facing", "half", "shape", "waterlogged"]),
        }),
    );
    assert_eq!(
        resolve("1.0", "minecraft:oak_stairs", &[("facing", "up")]),
        Err(StateRefusal::UnknownValue {
            key: "facing".to_owned(),
            value: "up".to_owned(),
            valid: names(&["north", "south", "west", "east"]),
        }),
    );
    assert_eq!(
        resolve("1.0", "minecraft:oak_slab", &[("type", "sideways")]),
        Err(StateRefusal::UnknownValue {
            key: "type".to_owned(),
            value: "sideways".to_owned(),
            valid: names(&["top", "bottom", "double"]),
        }),
    );
}

#[test]
fn a_pair_its_palette_refuses_is_unmapped_even_written_bare() {
    assert_eq!(
        resolve("1.0", "minecraft:jigsaw", &[]),
        Err(palette_refused("minecraft:jigsaw"))
    );
    assert_eq!(
        resolve("1.0", "minecraft:jigsaw", &[("orientation", "north_up")]),
        Err(palette_refused("minecraft:jigsaw")),
    );
    // Refused as `skull=creeper_head`: the Java id reads as itself though Bedrock spells it apart.
    assert_eq!(
        resolve("1.0", "minecraft:creeper_head", &[]),
        Err(palette_refused("minecraft:creeper_head")),
    );
    assert_eq!(
        resolve("1.0", "minecraft:creeper_head", &[("rotation", "4")]),
        Err(palette_refused("minecraft:creeper_head")),
    );
}

#[test]
fn a_state_no_family_holds_on_a_partly_refused_block_is_unmapped() {
    // `oak_fence` maps onto itself, while its pair onto `oak_double_slab` is refused.
    let partly = with(
        states(),
        "/refused",
        json!({ "1.0": ["jigsaw", "skull=creeper_head", "oak_double_slab=oak_fence"] }),
    );
    let index = load(partly, sensitivity()).expect("a partly refused block loads");
    assert_eq!(
        resolve_in(&index, "1.0", "minecraft:oak_fence", &[]),
        Ok(form("minecraft:oak_fence", &[])),
    );
    assert_eq!(
        resolve_in(&index, "1.0", "minecraft:oak_fence", &[("bogus", "1")]),
        Err(palette_refused("minecraft:oak_fence")),
    );
    assert_eq!(
        resolve_in(
            &index,
            "1.0",
            "minecraft:oak_double_slab",
            &[("type", "double")]
        ),
        Ok(form(
            "minecraft:oak_double_slab",
            &[("minecraft:vertical_half", s("bottom"))],
        )),
    );
    assert_eq!(
        resolve_in(
            &index,
            "1.0",
            "minecraft:oak_double_slab",
            &[("bogus", "1")]
        ),
        Err(palette_refused("minecraft:oak_double_slab")),
    );
    let at = index.at("1.0").expect("the fixture maps 1.0");
    assert_eq!(at.canonical_domain("minecraft:oak_fence"), None);
    assert_eq!(at.canonical_domain("minecraft:oak_double_slab"), None);
}

#[test]
fn a_state_only_another_versions_map_holds_is_unmapped_there() {
    assert_eq!(
        resolve("1.0", "minecraft:cherry_wood", &[("axis", "x")]),
        Err(unmapped(
            "its state map there is read from a Java release whose `minecraft:cherry_wood` has \
             no `axis=x`, which the map of 1.1 holds"
        )),
    );
    assert_eq!(
        resolve("1.0", "minecraft:cherry_wood", &[("waterlogged", "true")]),
        Err(unmapped(
            "its state map there is read from a Java release whose `minecraft:cherry_wood` has \
             no `waterlogged`, which the map of 1.1 holds"
        )),
    );
    assert_eq!(
        resolve("1.0", "minecraft:cherry_wood", &[]),
        Ok(form("minecraft:cherry_wood", &[("pillar_axis", s("y"))])),
    );
    assert_eq!(
        resolve("1.1", "minecraft:cherry_wood", &[("axis", "x")]),
        Ok(form("minecraft:cherry_wood", &[("pillar_axis", s("x"))])),
    );
    let index = load(states(), sensitivity()).expect("the fixture loads");
    let sideways = BlockState {
        id: "minecraft:cherry_wood".to_owned(),
        properties: [("axis".to_owned(), "x".to_owned())].into_iter().collect(),
    };
    assert_eq!(
        index.versions_writing(&sideways).collect::<Vec<_>>(),
        ["1.1"]
    );
}

#[test]
fn a_block_that_always_stands_in_water_holds_water() {
    let mut expected = form("minecraft:kelp", &[("kelp_age", StateValue::Int(1))]);
    expected.waterlogged = true;
    assert_eq!(
        resolve("1.0", "minecraft:kelp", &[("age", "1")]),
        Ok(expected)
    );
}

#[test]
fn values_no_one_family_holds_together_are_unmapped() {
    assert_eq!(
        resolve(
            "1.0",
            "minecraft:birch_slab",
            &[("type", "top"), ("waterlogged", "true")]
        ),
        Err(unmapped(
            "no family of `minecraft:birch_slab` there holds these states together, so the pack \
             carries no form for them"
        )),
    );
}

#[test]
fn a_bedrock_spelling_whose_java_default_it_does_not_hold_is_written_bare() {
    assert_eq!(
        resolve("1.0", "minecraft:wall_banner", &[]),
        Ok(form("minecraft:wall_banner", &[])),
    );
    assert_eq!(
        resolve("1.0", "minecraft:wall_banner", &[("facing", "west")]),
        Ok(form(
            "minecraft:wall_banner",
            &[("facing_direction", StateValue::Int(2))]
        )),
    );
}

#[test]
fn a_bedrock_spelling_whose_families_each_take_part_of_the_states_needs_them_to_choose() {
    assert_eq!(
        resolve("1.0", "minecraft:bed", &[("part", "head")]),
        Ok(form(
            "minecraft:bed",
            &[("head_piece_bit", StateValue::Bool(true))]
        )),
    );
    assert_eq!(
        resolve(
            "1.0",
            "minecraft:bed",
            &[("part", "head"), ("occupied", "true")]
        ),
        Err(unmapped(
            "`minecraft:bed` is `minecraft:white_bed` or `minecraft:red_bed` there, and these \
             states do not say which"
        )),
    );
}

#[test]
fn a_bedrock_block_no_java_block_maps_onto_is_written_bare_or_refused() {
    assert_eq!(
        resolve("1.0", "minecraft:frame", &[]),
        Ok(form("minecraft:frame", &[])),
    );
    assert_eq!(
        resolve("1.0", "minecraft:frame", &[("facing", "north")]),
        Err(unmapped(
            "no Java block maps onto `minecraft:frame` there, so the canonical vocabulary names \
             none of its states"
        )),
    );
}

#[test]
fn a_bedrock_spelling_takes_the_states_of_the_java_block_mapped_onto_it() {
    assert_eq!(
        resolve("1.0", "minecraft:oak_double_slab", &[]),
        Ok(form(
            "minecraft:oak_double_slab",
            &[("minecraft:vertical_half", s("bottom"))],
        )),
    );
}

#[test]
fn java_blocks_that_map_alike_onto_one_spelling_resolve_as_one() {
    assert_eq!(
        resolve("1.0", "minecraft:standing_sign", &[("rotation", "2")]),
        Ok(form(
            "minecraft:standing_sign",
            &[("ground_sign_direction", StateValue::Int(2))],
        )),
    );
    assert_eq!(
        resolve("1.0", "minecraft:standing_sign", &[]),
        Ok(form(
            "minecraft:standing_sign",
            &[("ground_sign_direction", StateValue::Int(0))],
        )),
    );
}

#[test]
fn java_blocks_that_map_apart_onto_one_spelling_need_the_states_to_choose() {
    assert_eq!(
        resolve("1.0", "minecraft:log", &[]),
        Ok(form("minecraft:log", &[])),
    );
    assert_eq!(
        resolve("1.0", "minecraft:log", &[("axis", "x")]),
        Err(unmapped(
            "`minecraft:log` is `minecraft:oak_log` or `minecraft:birch_log` there, and these \
             states do not say which"
        )),
    );
    assert_eq!(
        resolve("1.0", "minecraft:log", &[("axis", "w")]),
        Err(StateRefusal::UnknownValue {
            key: "axis".to_owned(),
            value: "w".to_owned(),
            valid: names(&["x", "y", "z"]),
        }),
    );
    assert_eq!(
        resolve("1.0", "minecraft:stonebrick", &[("variant", "mossy")]),
        Err(StateRefusal::UnknownProperty {
            key: "variant".to_owned(),
            valid: Vec::new(),
        }),
    );
}

#[test]
fn several_java_blocks_are_listed_with_a_count_past_four() {
    assert_eq!(and_or_list(&["a"]), "`a`");
    assert_eq!(and_or_list(&["a", "b"]), "`a` or `b`");
    assert_eq!(and_or_list(&["a", "b", "c", "d"]), "`a`, `b`, `c` or `d`");
    assert_eq!(
        and_or_list(&["a", "b", "c", "d", "e"]),
        "`a`, `b`, `c` or 2 other Java blocks",
    );
}

#[test]
fn a_java_block_is_written_apart_only_where_its_forms_are_its_own() {
    let index = load(states(), sensitivity()).expect("the fixture loads");
    let at = index.at("1.0").expect("the fixture maps 1.0");
    assert!(at.writes_apart("minecraft:stone_bricks"));
    assert!(at.writes_apart("minecraft:birch_log"));
    assert!(
        !at.writes_apart("minecraft:oak_sign"),
        "`spruce_sign` writes the same forms"
    );
    assert!(
        !at.writes_apart("minecraft:oak_slab"),
        "a Bedrock spelling is written as itself"
    );
    assert!(!at.writes_apart("minecraft:creeper_head"), "refused here");
    assert!(!at.writes_apart("minecraft:no_such_block"));
}

#[test]
fn a_version_writes_a_java_block_spelled_as_no_bedrock_id_only_where_it_writes_it_apart() {
    let index = load(states(), sensitivity()).expect("the fixture loads");
    let sign = BlockState {
        id: "minecraft:oak_sign".to_owned(),
        properties: [("rotation".to_owned(), "1".to_owned())]
            .into_iter()
            .collect(),
    };
    assert_eq!(
        index.versions_writing(&sign).collect::<Vec<_>>(),
        Vec::<&str>::new(),
        "`spruce_sign` writes the same forms at both versions",
    );
    let bed = BlockState {
        id: "minecraft:white_bed".to_owned(),
        properties: [("part".to_owned(), "head".to_owned())]
            .into_iter()
            .collect(),
    };
    assert_eq!(
        index.versions_writing(&bed).collect::<Vec<_>>(),
        ["1.0", "1.1"]
    );
}

/// The fixture with `red_bed` written as a head as well as a foot, so it takes the one form
/// `white_bed` is written as, and keeps a form of its own.
fn red_bed_takes_the_white_beds_form() -> Value {
    let mut shared = states();
    let red_bed = shared["families"]
        .as_array_mut()
        .and_then(|families| {
            families
                .iter_mut()
                .find(|f| f["ids"] == json!(["bed=red_bed"]))
        })
        .expect("the fixture maps `red_bed`");
    red_bed["java"] = json!({ "occupied": ["true"], "part": ["head", "foot"] });
    red_bed["states"] =
        json!({ "head_piece_bit": { "reads": ["part"], "map": { "head": true, "foot": false } } });
    shared
}

#[test]
fn a_java_block_sharing_one_form_or_refused_one_pair_is_not_written_apart() {
    let apart = |catalog: Value, java: &str| {
        let index = load(catalog, sensitivity()).expect("the variant loads");
        let at = index.at("1.0").expect("the fixture maps 1.0");
        at.writes_apart(java)
    };
    assert!(apart(states(), "minecraft:white_bed"));
    let shared = red_bed_takes_the_white_beds_form();
    assert!(!apart(shared.clone(), "minecraft:red_bed"));
    assert!(!apart(shared, "minecraft:white_bed"));
    let refused = with(
        states(),
        "/refused",
        json!({ "1.0": ["jigsaw", "skull=creeper_head", "frame=white_bed"] }),
    );
    assert!(!apart(refused, "minecraft:white_bed"));
}

#[test]
fn a_java_block_is_written_with_others_only_where_another_takes_every_form_of_it() {
    let with_others = |catalog: Value, java: &str| {
        let index = load(catalog, sensitivity()).expect("the variant loads");
        let at = index.at("1.0").expect("the fixture maps 1.0");
        at.written_with_others(java)
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let shared = red_bed_takes_the_white_beds_form();
    assert_eq!(
        with_others(shared.clone(), "minecraft:white_bed"),
        ["minecraft:bed"]
    );
    let none: [&str; 0] = [];
    assert_eq!(
        with_others(shared, "minecraft:red_bed"),
        none,
        "its foot is written apart"
    );
    assert_eq!(
        with_others(states(), "minecraft:oak_sign"),
        ["minecraft:standing_sign"],
        "`spruce_sign` writes the same forms"
    );
    for (java, why) in [
        ("minecraft:white_bed", "written apart"),
        ("minecraft:stone_bricks", "written apart"),
        (
            "minecraft:oak_slab",
            "a Bedrock spelling is written as itself",
        ),
        ("minecraft:creeper_head", "refused here"),
        ("minecraft:no_such_block", "no such Java block"),
    ] {
        assert_eq!(with_others(states(), java), none, "{java}: {why}");
    }
}

/// The Java blocks `catalog` writes at 1.0 as the Bedrock `id` carrying `key` at `value`.
fn written_with(catalog: Value, id: &str, key: &str, value: &StateValue) -> Vec<String> {
    let index = load(catalog, sensitivity()).expect("the variant loads");
    let at = index.at("1.0").expect("the fixture maps 1.0");
    at.written_with(id, key, value)
        .into_iter()
        .map(str::to_owned)
        .collect()
}

#[test]
fn a_state_each_java_block_holds_at_one_value_names_the_blocks_written_with_that_value() {
    let bricks = |kind: &str| {
        written_with(
            states(),
            "minecraft:stonebrick",
            "stone_brick_type",
            &s(kind),
        )
    };
    assert_eq!(bricks("mossy"), ["minecraft:mossy_stone_bricks"]);
    assert_eq!(bricks("default"), ["minecraft:stone_bricks"]);
    assert_eq!(
        written_with(states(), "minecraft:log", "old_log_type", &s("birch")),
        ["minecraft:birch_log"],
        "`pillar_axis` varies within each log, `old_log_type` does not",
    );
    let bed = |head: bool| {
        written_with(
            states(),
            "minecraft:bed",
            "head_piece_bit",
            &StateValue::Bool(head),
        )
    };
    assert_eq!(bed(true), ["minecraft:white_bed"]);
    assert_eq!(bed(false), ["minecraft:red_bed"]);
}

#[test]
fn a_state_some_java_block_holds_at_several_values_names_no_block() {
    let none: [&str; 0] = [];
    assert_eq!(
        written_with(states(), "minecraft:log", "pillar_axis", &s("x")),
        none
    );
    assert_eq!(
        written_with(states(), "minecraft:kelp", "kelp_age", &StateValue::Int(1)),
        none
    );
    assert_eq!(
        written_with(
            red_bed_takes_the_white_beds_form(),
            "minecraft:bed",
            "head_piece_bit",
            &StateValue::Bool(true)
        ),
        none,
        "`red_bed` is written as a head and as a foot",
    );
}

#[test]
fn a_state_names_no_java_block_written_as_another_id_too_or_refused_a_pair() {
    let none: [&str; 0] = [];
    assert_eq!(
        written_with(
            states(),
            "minecraft:oak_double_slab",
            "minecraft:vertical_half",
            &s("bottom")
        ),
        none,
        "`oak_slab` is written as `oak_slab` too",
    );
    let refused = with(
        states(),
        "/refused",
        json!({ "1.0": ["jigsaw", "skull=creeper_head", "frame=white_bed"] }),
    );
    assert_eq!(
        written_with(
            refused,
            "minecraft:bed",
            "head_piece_bit",
            &StateValue::Bool(true)
        ),
        none
    );
}

#[test]
fn a_token_takes_its_own_java_blocks_states_where_other_blocks_share_its_bedrock_id() {
    let index = load(states(), sensitivity()).expect("the fixture loads");
    let at = index.at("1.0").expect("the fixture maps 1.0");
    let facing = Some(IndexMap::from([("facing".to_owned(), names(&["east"]))]));
    assert_eq!(at.token_domain("minecraft:torch"), Some(IndexMap::new()));
    assert_eq!(at.canonical_domain("minecraft:torch"), facing);
    assert_eq!(at.token_domain("minecraft:wall_torch"), facing);
    assert_eq!(at.canonical_domain("minecraft:wall_torch"), facing);
}

#[test]
fn states_the_map_writes_under_another_bedrock_id_are_unmapped_naming_that_id() {
    let unlit_wall = [("facing", "north"), ("lit", "false")];
    for version in ["1.0", "1.1"] {
        assert_eq!(
            resolve(version, "minecraft:redstone_torch", &unlit_wall),
            Err(unmapped(
                "its state map there writes `minecraft:redstone_wall_torch` with these states as \
                 `minecraft:unlit_redstone_torch`"
            )),
            "no version is named, since each refuses the line alike",
        );
    }
    assert_eq!(
        resolve("1.0", "minecraft:unlit_redstone_torch", &unlit_wall),
        Ok(form(
            "minecraft:unlit_redstone_torch",
            &[("torch_facing_direction", s("north"))],
        )),
    );
    assert_eq!(
        resolve("1.0", "minecraft:redstone_torch", &[("lit", "false")]),
        Ok(form(
            "minecraft:unlit_redstone_torch",
            &[("torch_facing_direction", s("top"))],
        )),
    );
    let index = load(states(), sensitivity()).expect("the fixture loads");
    let state = BlockState {
        id: "minecraft:redstone_torch".to_owned(),
        properties: unlit_wall
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect(),
    };
    assert_eq!(
        index.at("1.0").and_then(|at| at.spelling(&state)),
        Some("minecraft:unlit_redstone_torch"),
    );
    assert_eq!(
        index.versions_writing(&state).collect::<Vec<_>>(),
        Vec::<&str>::new()
    );
}

#[test]
fn another_versions_map_is_named_only_where_it_has_a_form_for_the_whole_state() {
    assert_eq!(
        resolve(
            "1.0",
            "minecraft:cherry_wood",
            &[("axis", "x"), ("waterlogged", "maybe")]
        ),
        Err(StateRefusal::UnknownProperty {
            key: "waterlogged".to_owned(),
            valid: names(&["axis"]),
        }),
        "1.1 holds `waterlogged` but not `waterlogged=maybe`",
    );
}

#[test]
fn a_value_only_another_block_written_under_the_id_holds_is_unmapped_naming_that_block() {
    assert_eq!(
        resolve("1.0", "minecraft:lamp", &[("lit", "true")]),
        Err(unmapped(
            "its state map there reads these states as the Java block `minecraft:lamp`, which has \
             no `lit=true`: only `minecraft:wall_lamp`, written as `minecraft:lamp` too, has it"
        )),
    );
}

#[test]
fn a_property_only_another_block_written_under_the_id_holds_is_unmapped_naming_that_block() {
    for pairs in [
        [("powered", "false"), ("facing", "north")],
        [("facing", "north"), ("powered", "false")],
    ] {
        assert_eq!(
            resolve("1.0", "minecraft:lamp", &pairs),
            Err(unmapped(
                "its state map there reads these states as the Java block `minecraft:lamp`, which \
                 has no `facing`: only `minecraft:wall_lamp`, written as `minecraft:lamp` too, has \
                 it"
            )),
            "{pairs:?}",
        );
    }
    assert_eq!(
        resolve(
            "1.0",
            "minecraft:lamp",
            &[("powered", "false"), ("facing", "south")]
        ),
        Err(StateRefusal::UnknownProperty {
            key: "facing".to_owned(),
            valid: names(&["lit", "powered"]),
        }),
        "no Java block written as `minecraft:lamp` holds `facing=south`",
    );
}

#[test]
fn a_value_outside_the_blocks_states_is_refused_as_one_wherever_it_stands() {
    for pairs in [
        [("lit", "true"), ("powered", "true")],
        [("powered", "true"), ("lit", "true")],
    ] {
        assert_eq!(
            resolve("1.0", "minecraft:lamp", &pairs),
            Err(StateRefusal::UnknownValue {
                key: "powered".to_owned(),
                value: "true".to_owned(),
                valid: names(&["false"]),
            }),
            "{pairs:?}",
        );
    }
    for pairs in [
        [("lit", "false"), ("facing", "south")],
        [("facing", "south"), ("lit", "false")],
    ] {
        assert_eq!(
            resolve("1.0", "minecraft:redstone_torch", &pairs),
            Err(StateRefusal::UnknownValue {
                key: "facing".to_owned(),
                value: "south".to_owned(),
                valid: names(&["north"]),
            }),
            "{pairs:?}",
        );
    }
}

#[test]
fn a_pair_no_block_written_under_the_id_holds_is_refused_before_one_another_block_holds() {
    for pairs in [
        [("facing", "north"), ("bogus", "1")],
        [("bogus", "1"), ("facing", "north")],
    ] {
        assert_eq!(
            resolve("1.0", "minecraft:lamp", &pairs),
            Err(StateRefusal::UnknownProperty {
                key: "bogus".to_owned(),
                valid: names(&["lit", "powered"]),
            }),
            "{pairs:?}",
        );
    }
    for pairs in [
        [("facing", "north"), ("powered", "true")],
        [("powered", "true"), ("facing", "north")],
    ] {
        assert_eq!(
            resolve("1.0", "minecraft:lamp", &pairs),
            Err(StateRefusal::UnknownValue {
                key: "powered".to_owned(),
                value: "true".to_owned(),
                valid: names(&["false"]),
            }),
            "{pairs:?}",
        );
    }
}

#[test]
fn every_other_block_holding_the_property_is_named_whatever_value_it_holds_it_at() {
    let mut catalog = states();
    catalog["families"]
        .as_array_mut()
        .expect("the fixture lists families")
        .push(json!({
            "mc_versions": both(), "ids": ["lamp=ceiling_lamp"],
            "java": { "facing": ["south"], "lit": ["true"] },
            "defaults": { "facing": "south", "lit": "true" },
            "states": { "lit_bit": { "value": true }, "facing_direction": { "value": 0 } }
        }));
    let index = load(catalog, sensitivity()).expect("the catalog loads");
    assert_eq!(
        resolve_in(
            &index,
            "1.0",
            "minecraft:lamp",
            &[("powered", "false"), ("facing", "north")]
        ),
        Err(unmapped(
            "its state map there reads these states as the Java block `minecraft:lamp`, which has \
             no `facing`: only `minecraft:wall_lamp` and `minecraft:ceiling_lamp`, written as \
             `minecraft:lamp` too, have it"
        )),
    );
    assert_eq!(
        resolve_in(&index, "1.0", "minecraft:lamp", &[("lit", "true")]),
        Err(unmapped(
            "its state map there reads these states as the Java block `minecraft:lamp`, which has \
             no `lit=true`: only `minecraft:wall_lamp` and `minecraft:ceiling_lamp`, written as \
             `minecraft:lamp` too, have it"
        )),
    );
}

#[test]
fn a_version_writing_the_state_is_not_named_where_this_one_holds_the_pair_under_another_id() {
    let mut catalog = states();
    let families = catalog["families"]
        .as_array_mut()
        .expect("the fixture lists families");
    for family in families.iter_mut().filter(|family| {
        family["ids"][0]
            .as_str()
            .is_some_and(|ids| ids.ends_with("=redstone_wall_torch"))
    }) {
        family["mc_versions"] = json!(["1.0"]);
    }
    families.push(json!({
        "mc_versions": ["1.1"], "ids": ["redstone_torch=redstone_wall_torch"],
        "java": { "facing": ["north"], "lit": ["false"] },
        "defaults": { "facing": "north", "lit": "false" },
        "states": { "torch_facing_direction":
            { "reads": ["facing"], "map": { "north": "north" } } }
    }));
    let index = load(catalog, sensitivity()).expect("the catalog loads");
    let unlit_wall = [("facing", "north"), ("lit", "false")];
    assert_eq!(
        resolve_in(&index, "1.1", "minecraft:redstone_torch", &unlit_wall),
        Ok(form(
            "minecraft:redstone_torch",
            &[("torch_facing_direction", s("north"))],
        )),
    );
    assert_eq!(
        resolve_in(&index, "1.0", "minecraft:redstone_torch", &unlit_wall),
        Err(unmapped(
            "its state map there writes `minecraft:redstone_wall_torch` with these states as \
             `minecraft:unlit_redstone_torch`"
        )),
        "1.0 holds `lit=false` on both blocks, so 1.1 is not named",
    );
}

/// `pairs` as a state.
fn state_of(pairs: &[(&str, &str)]) -> IndexMap<String, String> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

/// The canonical states the fixture reads `id` with the states `pairs` as at 1.0.
fn canonical(id: &str, pairs: &[(&str, &str)]) -> Vec<(String, IndexMap<String, String>)> {
    let index = load(states(), sensitivity()).expect("the fixture loads");
    let at = index.at("1.0").expect("the fixture maps 1.0");
    at.canonical_states(id, &state_of(pairs))
        .into_iter()
        .map(|(java, state)| (java.to_owned(), state))
        .collect()
}

#[test]
fn an_id_read_as_its_own_java_block_is_read_in_the_states_given() {
    for pairs in [&[][..], &[("type", "top")]] {
        assert_eq!(
            canonical("minecraft:oak_slab", pairs),
            [("minecraft:oak_slab".to_owned(), state_of(pairs))],
        );
    }
}

#[test]
fn a_bedrock_spelling_reads_a_state_it_leaves_out_at_the_java_default_or_the_one_value_held() {
    assert_eq!(
        canonical("minecraft:oak_double_slab", &[]),
        [(
            "minecraft:oak_slab".to_owned(),
            state_of(&[("type", "double"), ("waterlogged", "false")])
        )],
    );
    assert_eq!(
        canonical("minecraft:birch_double_slab", &[]),
        [(
            "minecraft:birch_slab".to_owned(),
            state_of(&[("type", "double"), ("waterlogged", "true")])
        )],
    );
}

#[test]
fn a_bedrock_spelling_reads_a_state_its_family_leaves_open_at_each_value_held() {
    let banner = |facing| {
        (
            "minecraft:white_wall_banner".to_owned(),
            state_of(&[("facing", facing)]),
        )
    };
    assert_eq!(
        canonical("minecraft:wall_banner", &[]),
        [banner("south"), banner("west")]
    );
    assert_eq!(
        canonical("minecraft:wall_banner", &[("facing", "west")]),
        [banner("west")]
    );
}

#[test]
fn a_bedrock_spelling_of_several_java_blocks_is_read_as_each() {
    let sign = |java: &str| (format!("minecraft:{java}"), state_of(&[("rotation", "0")]));
    assert_eq!(
        canonical("minecraft:standing_sign", &[]),
        [sign("oak_sign"), sign("spruce_sign")]
    );
}

/// The fixture with the unlit redstone wall torch mapped at 1.1 alone.
fn wall_torch_unlit_from_1_1() -> StateMapIndex {
    let unlit_wall = "/families/23";
    let catalog = states();
    assert_eq!(
        catalog.pointer(&format!("{unlit_wall}/ids")),
        Some(&json!(["unlit_redstone_torch=redstone_wall_torch"])),
    );
    load(
        with(
            catalog,
            &format!("{unlit_wall}/mc_versions"),
            json!(["1.1"]),
        ),
        sensitivity(),
    )
    .expect("the fixture loads")
}

#[test]
fn a_bedrock_id_is_written_as_only_the_java_blocks_some_version_has_take_the_states() {
    let block = |id: &str, pairs: &[(&str, &str)]| BlockState {
        id: id.to_owned(),
        properties: state_of(pairs),
    };
    let index = wall_torch_unlit_from_1_1();
    assert_eq!(
        index.written_as(
            "minecraft:unlit_redstone_torch",
            &state_of(&[("facing", "north")])
        ),
        [block(
            "minecraft:redstone_wall_torch",
            &[("facing", "north"), ("lit", "false")],
        )],
    );
    assert_eq!(
        index.written_as(
            "minecraft:unlit_redstone_torch",
            &state_of(&[("torch_facing_direction", "north")]),
        ),
        [block("minecraft:redstone_wall_torch", &[("lit", "false")])],
    );
    assert_eq!(
        index.written_as(
            "minecraft:unlit_redstone_torch",
            &state_of(&[("torch_facing_direction", "east")]),
        ),
        [
            block("minecraft:redstone_torch", &[("lit", "false")]),
            block("minecraft:redstone_wall_torch", &[("lit", "false")]),
        ],
        "no form of the id takes the value",
    );
}

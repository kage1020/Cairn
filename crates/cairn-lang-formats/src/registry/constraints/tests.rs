use cairn_lang_core::Edition;
use cairn_lang_core::block_array::{Constraint, Face, Support, Vertical};
use indexmap::IndexMap;

use super::*;
use crate::registry::{builtin_pack, load_builtin_constraints, parse_constraints};

/// The text of a catalog of `tables`, comma-separated JSON members.
fn text(tables: &str) -> String {
    format!(
        r#"{{"schema_version": 1, "name": "t", "description": "d", "namespace": "minecraft"{}{tables}}}"#,
        if tables.is_empty() { "" } else { ", " },
    )
}

/// `text` parsed as a catalog and checked against the built-in packs.
fn parsed(text: &str) -> Result<ConstraintIndex, ConstraintsError> {
    parse_constraints(
        text,
        builtin_pack(Edition::Java),
        builtin_pack(Edition::Bedrock),
    )
}

/// A catalog of `tables`, checked against the built-in packs.
fn catalog(tables: &str) -> Result<ConstraintIndex, ConstraintsError> {
    parsed(&text(tables))
}

/// The refusal of `text` as JSON no catalog has the shape of, as the parser words it.
fn unparsed(text: &str) -> ConstraintsError {
    let err = serde_json::from_str::<ConstraintsCatalog>(text).expect_err("the parser refuses it");
    ConstraintsError::Parse {
        message: err.to_string(),
    }
}

fn props(pairs: &[(&str, &str)]) -> IndexMap<String, String> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

#[test]
fn the_builtin_catalog_loads_and_hashes_its_text() {
    let builtin = load_builtin_constraints().expect("the built-in catalog loads");
    assert_eq!(
        builtin.hash(),
        &HashHex::from_bytes(include_bytes!("../../../registry-data/constraints.json"))
    );
    insta::assert_snapshot!(builtin.hash().to_string());
}

#[test]
fn an_empty_catalog_loads_and_constrains_nothing() {
    let empty = catalog("").expect("a catalog of no table loads");
    assert_eq!(empty.constraint("minecraft:sand", &props(&[])), None);
}

#[test]
fn a_button_hangs_by_its_face_and_facing() {
    let index = catalog(
        r#""attachment": [{"ids": ["oak_button"], "hangs_by": "face",
            "defaults": {"face": "wall", "facing": "north"}}]"#,
    )
    .expect("loads");
    let hangs = |pairs: &[(&str, &str)]| index.constraint("minecraft:oak_button", &props(pairs));
    assert_eq!(
        hangs(&[("face", "floor")]),
        Some(Constraint::Hangs { host: Face::Down })
    );
    assert_eq!(
        hangs(&[("face", "ceiling")]),
        Some(Constraint::Hangs { host: Face::Up })
    );
    assert_eq!(
        hangs(&[("face", "wall"), ("facing", "east")]),
        Some(Constraint::Hangs { host: Face::West }),
    );
    assert_eq!(
        hangs(&[]),
        Some(Constraint::Hangs { host: Face::South }),
        "the default state"
    );
    assert_eq!(
        index.constraint("minecraft:stone_button", &props(&[])),
        None
    );
}

#[test]
fn a_wall_torch_hangs_on_the_block_behind_the_way_it_faces() {
    let index = catalog(
        r#""attachment": [{"ids": ["wall_torch"], "hangs_by": "facing",
            "defaults": {"facing": "north"}}]"#,
    )
    .expect("loads");
    assert_eq!(
        index.constraint("minecraft:wall_torch", &props(&[("facing", "west")])),
        Some(Constraint::Hangs { host: Face::East }),
    );
}

#[test]
fn a_lantern_rests_below_or_hangs_above_as_its_state_says() {
    let index = catalog(
        r#""support": [
            {"ids": ["lantern"], "when": {"hanging": "false"}, "defaults": {"hanging": "false"},
             "on": "below", "needs": "center"},
            {"ids": ["lantern"], "when": {"hanging": "true"}, "defaults": {"hanging": "false"},
             "on": "above", "needs": "center"},
            {"ids": ["redstone_wire"], "on": "below", "needs": "sturdy", "also_on": ["hopper"]}
        ]"#,
    )
    .expect("loads");
    let lantern = |pairs: &[(&str, &str)]| index.constraint("minecraft:lantern", &props(pairs));
    let resting = |host| Constraint::Rests {
        host,
        needs: Support::Center,
    };
    assert_eq!(lantern(&[]), Some(resting(Vertical::Below)));
    assert_eq!(
        lantern(&[("hanging", "true")]),
        Some(resting(Vertical::Above))
    );
    assert!(index.rests_on_any_face("minecraft:redstone_wire", &props(&[]), "minecraft:hopper"));
    assert!(!index.rests_on_any_face("minecraft:redstone_wire", &props(&[]), "minecraft:glass"));
    assert!(!index.rests_on_any_face("minecraft:lantern", &props(&[]), "minecraft:hopper"));
}

#[test]
fn a_state_outside_every_when_has_no_rule() {
    let index = catalog(
        r#""support": [{"ids": ["oak_door"], "when": {"half": "lower"},
            "defaults": {"half": "lower"}, "on": "below", "needs": "sturdy"}]"#,
    )
    .expect("loads");
    assert_eq!(
        index.constraint("minecraft:oak_door", &props(&[("half", "upper")])),
        None,
    );
    assert_eq!(
        index.constraint("minecraft:oak_door", &props(&[])),
        Some(Constraint::Rests {
            host: Vertical::Below,
            needs: Support::Sturdy,
        }),
    );
}

#[test]
fn a_centre_row_gives_its_faces_in_the_states_it_names() {
    let index = catalog(
        r#""center_support": [{"ids": ["chain"], "when": {"axis": "y"},
            "defaults": {"axis": "y"}, "faces": ["up", "down"]}]"#,
    )
    .expect("loads");
    let gives =
        |pairs: &[(&str, &str)], face| index.gives_centre("minecraft:chain", &props(pairs), face);
    assert!(gives(&[], Face::Up));
    assert!(gives(&[("axis", "y")], Face::Down));
    assert!(!gives(&[("axis", "x")], Face::Up));
    assert!(!gives(&[], Face::North));
}

#[test]
fn a_boundary_names_its_edition_and_reason() {
    let index = catalog(
        r#""semantic_sensitivity": [{"edition": "java", "boundary": "1.17",
            "reason": " cauldron split ", "ids": ["cauldron"]}]"#,
    )
    .expect("loads");
    assert_eq!(
        index
            .boundaries_of(Edition::Java, "minecraft:cauldron")
            .collect::<Vec<_>>(),
        [Boundary {
            version: "1.17",
            reason: "cauldron split",
        }],
    );
    assert_eq!(
        index
            .boundaries_of(Edition::Bedrock, "minecraft:cauldron")
            .count(),
        0
    );
}

#[test]
fn an_entity_box_is_read_in_blocks() {
    let index = catalog(
        r#""entity_aabb": [{"entities": ["item_frame"], "width": 0.75, "height": 0.75,
            "depth": 0.0625}]"#,
    )
    .expect("loads");
    assert_eq!(
        index.entity_box("minecraft:item_frame"),
        Some(EntityBox {
            width: 0.75,
            height: 0.75,
            depth: Some(0.0625),
        }),
    );
    assert_eq!(index.entity_box("minecraft:armor_stand"), None);
}

#[test]
fn the_builtin_catalog_boxes_every_entity_a_structured_member_places() {
    let builtin = load_builtin_constraints().expect("the built-in catalog loads");
    let boxes: Vec<(&str, Option<EntityBox>)> = [
        "armor_stand",
        "block_display",
        "glow_item_frame",
        "item_display",
        "item_frame",
        "painting",
        "text_display",
        "villager",
    ]
    .into_iter()
    .map(|id| (id, builtin.entity_box(&format!("minecraft:{id}"))))
    .collect();
    let stands = |width, height| {
        Some(EntityBox {
            width,
            height,
            depth: None,
        })
    };
    let hangs = |width, height| {
        Some(EntityBox {
            width,
            height,
            depth: Some(0.0625),
        })
    };
    assert_eq!(
        boxes,
        [
            ("armor_stand", stands(0.5, 1.975)),
            ("block_display", stands(0.0, 0.0)),
            ("glow_item_frame", hangs(0.75, 0.75)),
            ("item_display", stands(0.0, 0.0)),
            ("item_frame", hangs(0.75, 0.75)),
            ("painting", hangs(1.0, 1.0)),
            ("text_display", stands(0.0, 0.0)),
            ("villager", stands(0.6, 1.95)),
        ]
    );
}

fn malformed(table: &'static str, id: &str, problem: &str) -> ConstraintsError {
    ConstraintsError::MalformedRow {
        table,
        id: format!("minecraft:{id}"),
        problem: problem.to_owned(),
    }
}

fn assert_refused(cases: Vec<(&str, ConstraintsError)>) {
    for (tables, refusal) in cases {
        assert_eq!(catalog(tables).err(), Some(refusal), "{tables}");
    }
}

#[test]
fn a_row_that_names_nothing_or_no_block_is_refused() {
    assert_refused(vec![
        (
            r#""gravity": [{"ids": []}]"#,
            ConstraintsError::EmptyRow {
                table: "gravity",
                index: 0,
                missing: "block",
            },
        ),
        (
            r#""entity_aabb": [{"entities": [], "width": 1, "height": 1}]"#,
            ConstraintsError::EmptyRow {
                table: "entity_aabb",
                index: 0,
                missing: "entity",
            },
        ),
        (
            r#""gravity": [{"ids": ["sand_castle"]}]"#,
            ConstraintsError::UnknownId {
                table: "gravity",
                id: "minecraft:sand_castle".to_owned(),
            },
        ),
    ]);
}

#[test]
fn an_entity_id_the_game_could_not_load_is_refused() {
    let refused = |id: &str| ConstraintsError::MalformedRow {
        table: "entity_aabb",
        id: id.to_owned(),
        problem: "no entity has the id: a namespace and a path are each one or more lower-case \
                  letters, digits, `_`, `-` and `.`, and a path holds `/` too"
            .to_owned(),
    };
    for (written, id) in [
        ("", "minecraft:"),
        (":", "minecraft:"),
        ("mod:", "mod:"),
        ("Armor_Stand", "minecraft:Armor_Stand"),
        ("armor stand", "minecraft:armor stand"),
        ("Mod:golem", "Mod:golem"),
        ("mod:a:b", "mod:a:b"),
    ] {
        let tables =
            format!(r#""entity_aabb": [{{"entities": ["{written}"], "width": 1, "height": 1}}]"#);
        assert_eq!(catalog(&tables).err(), Some(refused(id)), "{written}");
    }
}

#[test]
fn an_entity_id_is_read_in_the_catalogs_namespace_unless_it_names_another() {
    for (written, id) in [
        ("armor_stand", "minecraft:armor_stand"),
        (":armor_stand", "minecraft:armor_stand"),
        ("mod:golem/stone-2.0", "mod:golem/stone-2.0"),
    ] {
        let tables =
            format!(r#""entity_aabb": [{{"entities": ["{written}"], "width": 1, "height": 1}}]"#);
        let index = catalog(&tables).expect("the id loads");
        assert!(index.entity_box(id).is_some(), "{written}");
    }
}

#[test]
fn an_entity_box_has_a_depth_when_and_only_when_the_entity_hangs() {
    for id in ["glow_item_frame", "item_frame", "painting"] {
        assert_eq!(
            catalog(&format!(
                r#""entity_aabb": [{{"entities": ["{id}"], "width": 1, "height": 1}}]"#
            ))
            .err(),
            Some(malformed(
                "entity_aabb",
                id,
                "the entity hangs on a face, so the row gives its `depth`",
            )),
        );
    }
    assert_eq!(
        catalog(
            r#""entity_aabb": [{"entities": ["painting", "armor_stand"], "width": 0.5,
                "height": 2, "depth": 0.1}]"#
        )
        .err(),
        Some(malformed(
            "entity_aabb",
            "armor_stand",
            "only an entity that hangs on a face has a `depth`",
        )),
    );
}

#[test]
fn a_namespace_no_id_is_in_is_refused() {
    for namespace in ["", "Minecraft", "mine craft", "a/b"] {
        assert_eq!(
            parsed(&format!(
                r#"{{"schema_version": 1, "name": "t", "description": "d", "namespace": "{namespace}"}}"#
            ))
            .err(),
            Some(ConstraintsError::InvalidNamespace {
                namespace: namespace.to_owned(),
            }),
        );
    }
}

#[test]
fn a_key_no_table_or_row_has_is_refused() {
    for tables in [
        r#""suport": []"#,
        r#""gravity": [{"ids": ["sand"], "when": {}}]"#,
        r#""attachment": [{"ids": ["lever"], "hangs_by": "face",
            "defaults": {"face": "wall", "facing": "north"}, "on": "below"}]"#,
        r#""support": [{"ids": ["torch"], "on": "below", "needs": "center", "faces": ["up"]}]"#,
        r#""center_support": [{"ids": ["chain"], "faces": ["up"], "needs": "center"}]"#,
        r#""semantic_sensitivity": [{"edition": "java", "boundary": "1.17",
            "reason": "cauldron split", "ids": ["cauldron"], "since": "1.17"}]"#,
        r#""entity_aabb": [{"entities": ["villager"], "width": 0.6, "height": 1.95,
            "ids": ["villager"]}]"#,
    ] {
        let text = text(tables);
        assert_eq!(parsed(&text).err(), Some(unparsed(&text)), "{tables}");
    }
}

#[test]
fn a_catalog_that_lacks_a_key_it_requires_is_refused() {
    let keys = [
        r#""schema_version": 1"#,
        r#""name": "t""#,
        r#""description": "d""#,
        r#""namespace": "minecraft""#,
    ];
    for missing in 0..keys.len() {
        let mut kept = keys.to_vec();
        kept.remove(missing);
        let text = format!("{{{}}}", kept.join(", "));
        assert_eq!(parsed(&text).err(), Some(unparsed(&text)), "{text}");
    }
}

#[test]
fn a_rule_whose_states_or_reach_are_wrong_is_refused() {
    assert_refused(vec![
        (
            r#""support": [{"ids": ["lantern"], "when": {"hanging": "maybe"},
                "defaults": {"hanging": "maybe"}, "on": "below", "needs": "center"}]"#,
            malformed(
                "support",
                "lantern",
                "no version gives the block `hanging=maybe`",
            ),
        ),
        (
            r#""support": [{"ids": ["lantern"], "when": {"hanging": "true"},
                "on": "above", "needs": "center"}]"#,
            malformed(
                "support",
                "lantern",
                "the row reads `hanging`, which `defaults` does not give",
            ),
        ),
        (
            r#""attachment": [{"ids": ["lever"], "hangs_by": "facing",
                "defaults": {"face": "wall", "facing": "north"}}]"#,
            malformed(
                "attachment",
                "lever",
                "`defaults` gives `face`, which the row does not read",
            ),
        ),
        (
            r#""support": [{"ids": ["sand"], "on": "below", "needs": "sturdy"}],
               "gravity": [{"ids": ["sand"]}]"#,
            ConstraintsError::OverlappingRules {
                id: "minecraft:sand".to_owned(),
                first: "support",
                second: "gravity",
            },
        ),
        (
            r#""center_support": [{"ids": ["chain"], "faces": ["top"]}]"#,
            malformed("center_support", "chain", "`top` is no face"),
        ),
        (
            r#""attachment": [{"ids": ["lever"], "hangs_by": "face",
                "defaults": {"face": "wall", "facing": "up"}}]"#,
            malformed(
                "attachment",
                "lever",
                "no version gives the block `facing=up`",
            ),
        ),
        (
            r#""support": [
                {"ids": ["lantern"], "when": {"hanging": "true"}, "defaults": {"hanging": "false"},
                 "on": "above", "needs": "center"},
                {"ids": ["lantern"], "when": {"waterlogged": "true"},
                 "defaults": {"waterlogged": "false"}, "on": "below", "needs": "center"}]"#,
            ConstraintsError::OverlappingRules {
                id: "minecraft:lantern".to_owned(),
                first: "support",
                second: "support",
            },
        ),
        (
            r#""support": [{"ids": ["redstone_wire"], "on": "below", "needs": "sturdy",
                "also_on": ["hoppper"]}]"#,
            ConstraintsError::UnknownId {
                table: "support",
                id: "minecraft:hoppper".to_owned(),
            },
        ),
    ]);
}

#[test]
fn rows_of_a_block_that_give_a_state_two_defaults_are_refused() {
    assert_refused(vec![
        (
            r#""support": [
                {"ids": ["lantern"], "when": {"hanging": "false"}, "defaults": {"hanging": "false"},
                 "on": "below", "needs": "center"},
                {"ids": ["lantern"], "when": {"hanging": "true"}, "defaults": {"hanging": "true"},
                 "on": "above", "needs": "center"}]"#,
            malformed(
                "support",
                "lantern",
                "`defaults` gives `hanging` the default `true`, and another row `false`",
            ),
        ),
        (
            r#""support": [{"ids": ["lantern"], "when": {"hanging": "true"},
                "defaults": {"hanging": "false"}, "on": "above", "needs": "center"}],
               "center_support": [{"ids": ["lantern"], "when": {"hanging": "false"},
                "defaults": {"hanging": "true"}, "faces": ["up"]}]"#,
            malformed(
                "center_support",
                "lantern",
                "`defaults` gives `hanging` the default `true`, and another row `false`",
            ),
        ),
    ]);
}

#[test]
fn a_boundary_or_box_that_is_wrong_is_refused() {
    assert_refused(vec![
        (
            r#""semantic_sensitivity": [{"edition": "bedrock", "boundary": "1.17",
                "reason": "cauldron split", "ids": ["cauldron"]}]"#,
            ConstraintsError::UnknownBoundary {
                edition: Edition::Bedrock,
                boundary: "1.17".to_owned(),
            },
        ),
        (
            r#""semantic_sensitivity": [{"edition": "java", "boundary": "1.17",
                "reason": "  ", "ids": ["cauldron"]}]"#,
            malformed("semantic_sensitivity", "cauldron", "it gives no reason"),
        ),
        (
            r#""entity_aabb": [{"entities": ["villager"], "width": 0.6, "height": -1}]"#,
            malformed(
                "entity_aabb",
                "villager",
                "`height` is not a number of blocks, 0 or more",
            ),
        ),
        (
            r#""entity_aabb": [{"entities": ["painting"], "width": 1, "height": 1, "depth": 0}]"#,
            malformed(
                "entity_aabb",
                "painting",
                "`depth` is not a positive number of blocks",
            ),
        ),
        (
            r#""entity_aabb": [{"entities": ["villager"], "width": -0.5, "height": 1.95}]"#,
            malformed(
                "entity_aabb",
                "villager",
                "`width` is not a number of blocks, 0 or more",
            ),
        ),
        (
            r#""entity_aabb": [{"entities": ["item_frame"], "width": 0.75, "height": 0.75,
                "depth": -1}]"#,
            malformed(
                "entity_aabb",
                "item_frame",
                "`depth` is not a positive number of blocks",
            ),
        ),
        (
            r#""entity_aabb": [{"entities": ["villager"], "width": 0.6, "height": 1.95},
                {"entities": ["villager"], "width": 0.6, "height": 1.95}]"#,
            malformed(
                "entity_aabb",
                "villager",
                "another row gives the entity a box",
            ),
        ),
    ]);
}

#[test]
fn a_schema_newer_than_this_build_is_refused_whatever_its_namespace_and_the_keys_it_adds() {
    for (namespace, tables) in [
        ("minecraft", ""),
        ("", ""),
        ("minecraft", r#", "new_table": []"#),
        (
            "minecraft",
            r#", "gravity": [{"ids": ["sand"], "new_key": true}]"#,
        ),
    ] {
        assert_eq!(
            parsed(&format!(
                r#"{{"schema_version": 2, "name": "t", "description": "d", "namespace": "{namespace}"{tables}}}"#
            ))
            .err(),
            Some(ConstraintsError::UnsupportedSchemaVersion {
                got: 2,
                supported: SUPPORTED_CONSTRAINTS_SCHEMA,
            }),
            "{namespace:?}{tables}",
        );
    }
}

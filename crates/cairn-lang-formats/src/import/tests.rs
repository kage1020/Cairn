//! What the loss of a Bedrock block no canonical state writes says of why.

use cairn_lang_core::block_array::BlockState;

use super::grid::{Unspelled, Unwritten};
use super::unspelled_loss;
use crate::registry::{BedrockForm, NoCanonicalSpelling, StateRefusal, StateValue};

/// What the loss of `minecraft:post[kind=1]` in 2 cells says, its connection states derived where
/// `derives_connections` holds.
fn said_of(why: NoCanonicalSpelling, derives_connections: bool) -> String {
    let unspelled = Unspelled {
        id: "minecraft:post".to_owned(),
        block: "minecraft:post[kind=1]".to_owned(),
        why: Unwritten::NoSpelling(why),
        cells: 2,
        derives_connections,
    };
    unspelled_loss(&[&unspelled], "1.0")
}

fn said(why: NoCanonicalSpelling) -> String {
    said_of(why, false)
}

#[test]
fn a_block_whose_connection_states_the_rules_derive_says_they_are_built_as_derived() {
    assert_eq!(
        said_of(NoCanonicalSpelling::NoState, true),
        "`minecraft:post[kind=1]` (2 cells) has no canonical state at bedrock 1.0, so it is \
         written by its id alone and builds that block's default states, its connection states \
         as the rules derive them"
    );
}

#[test]
fn a_block_not_searched_names_the_java_block_and_how_many_combinations_are_searched() {
    assert_eq!(
        said(NoCanonicalSpelling::Unsearched {
            java: "minecraft:tall_post".to_owned()
        }),
        "`minecraft:post[kind=1]` (2 cells) is not searched for a canonical state at bedrock 1.0, \
         since the values `minecraft:tall_post` reads its states from there take more than 65536 \
         combinations, so it is written by its id alone and builds that block's default states"
    );
}

#[test]
fn a_block_spelled_only_with_undeclared_ids_names_them() {
    assert_eq!(
        said(NoCanonicalSpelling::Undeclared {
            ids: vec![
                "minecraft:tall_post".to_owned(),
                "minecraft:post".to_owned()
            ]
        }),
        "`minecraft:post[kind=1]` (2 cells) is written by its id alone, which bedrock 1.0 does \
         not build: it is spelled `minecraft:tall_post` or `minecraft:post`, neither of which \
         bedrock 1.0 declares"
    );
    assert_eq!(
        said(NoCanonicalSpelling::Undeclared {
            ids: vec!["minecraft:post".to_owned()]
        }),
        "`minecraft:post[kind=1]` (2 cells) is written by its id alone, which bedrock 1.0 does \
         not build: it is spelled `minecraft:post`, which bedrock 1.0 does not declare"
    );
}

#[test]
fn a_block_the_map_refuses_carries_the_maps_reason() {
    assert_eq!(
        said(NoCanonicalSpelling::Refused(StateRefusal::Unmapped {
            reason: "its palette does not declare the states GeyserMC maps `minecraft:post` to, \
                     so the pack carries no form for them"
                .to_owned()
        })),
        "`minecraft:post[kind=1]` (2 cells) is written by its id alone, which bedrock 1.0 does \
         not build: its palette does not declare the states GeyserMC maps `minecraft:post` to, \
         so the pack carries no form for them"
    );
}

#[test]
fn a_block_the_map_refuses_for_a_property_or_a_value_names_it() {
    assert_eq!(
        said(NoCanonicalSpelling::Refused(
            StateRefusal::UnknownProperty {
                key: "kind".to_owned(),
                valid: Vec::new(),
            }
        )),
        "`minecraft:post[kind=1]` (2 cells) is written by its id alone, which bedrock 1.0 does \
         not build: its Java block has no `kind` there"
    );
    assert_eq!(
        said(NoCanonicalSpelling::Refused(StateRefusal::UnknownValue {
            key: "kind".to_owned(),
            value: "1".to_owned(),
            valid: vec!["0".to_owned()],
        })),
        "`minecraft:post[kind=1]` (2 cells) is written by its id alone, which bedrock 1.0 does \
         not build: its Java block takes no `kind=1` there"
    );
}

#[test]
fn a_state_of_a_java_block_the_target_does_not_declare_says_what_the_entry_id_spells_instead() {
    let tall = |written| NoCanonicalSpelling::JavaUndeclared {
        java: "minecraft:tall_post".to_owned(),
        line: Box::new(BlockState {
            id: "minecraft:post".to_owned(),
            properties: [("height".to_owned(), "2".to_owned())]
                .into_iter()
                .collect(),
        }),
        written: Box::new(written),
    };
    let short = BedrockForm {
        id: "minecraft:post".to_owned(),
        states: vec![
            ("kind".to_owned(), StateValue::Int(0)),
            ("lit".to_owned(), StateValue::Bool(true)),
        ],
        waterlogged: false,
        dropped: Vec::new(),
        rederived: Vec::new(),
        in_entity: None,
    };
    assert_eq!(
        said(tall(Ok(short))),
        "`minecraft:post[kind=1]` (2 cells) is a state of `minecraft:tall_post`, which bedrock \
         1.0 does not declare, and the state map writes `minecraft:post[height=2]` as \
         `minecraft:post[kind=0,lit=1]`; so it is written by its id alone and builds that block's \
         default states"
    );
    assert_eq!(
        said(tall(Err(StateRefusal::UnknownProperty {
            key: "height".to_owned(),
            valid: Vec::new(),
        }))),
        "`minecraft:post[kind=1]` (2 cells) is a state of `minecraft:tall_post`, which bedrock \
         1.0 does not declare, and the state map refuses `minecraft:post[height=2]`: its Java \
         block has no `height` there; so it is written by its id alone and builds that block's \
         default states"
    );
}

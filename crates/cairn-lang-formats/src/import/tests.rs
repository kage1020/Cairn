//! What the loss of a Bedrock block no canonical state writes says of why, for the causes no
//! built-in pack reaches.

use super::grid::Unwritten;
use super::unspelled_loss;
use crate::registry::{NoCanonicalSpelling, StateRefusal};

fn said(why: NoCanonicalSpelling) -> String {
    unspelled_loss(
        "minecraft:post[kind=1]",
        &Unwritten::Unspelled(why),
        2,
        "1.0",
    )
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

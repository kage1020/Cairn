use cairn_lang_core::Edition;

use super::*;
use crate::registry::{RegistryPack, builtin_pack};

fn packs() -> [&'static RegistryPack; 2] {
    [builtin_pack(Edition::Java), builtin_pack(Edition::Bedrock)]
}

#[test]
fn a_family_in_braces_stands_for_each_of_its_members_in_order() {
    assert_eq!(
        retired_spellings("minecraft:coral_block"),
        Some(
            [
                "tube_coral_block",
                "brain_coral_block",
                "bubble_coral_block",
                "fire_coral_block",
                "horn_coral_block",
                "dead_tube_coral_block",
                "dead_brain_coral_block",
                "dead_bubble_coral_block",
                "dead_fire_coral_block",
                "dead_horn_coral_block",
            ]
            .map(|path| format!("minecraft:{path}"))
            .to_vec()
        ),
    );
}

#[test]
fn only_an_id_of_the_table_is_retired() {
    for id in ["minecraft:red_wool", "mymod:wool", "wool"] {
        assert_eq!(retired_spellings(id), None, "{id}");
    }
}

/// An alias group holding a retired id would be a second answer that nothing reads.
#[test]
fn no_version_declares_a_retired_id_and_no_alias_group_or_second_row_holds_it() {
    for (at, (path, _)) in RETIRED.iter().enumerate() {
        let id = format!("minecraft:{path}");
        for pack in packs() {
            assert_eq!(pack.blocks().since(&id), None, "`{id}` is declared");
            assert!(
                pack.aliases().spellings_of(&id).is_empty(),
                "`{id}` has aliases"
            );
        }
        assert_eq!(
            RETIRED.iter().position(|(other, _)| other == path),
            Some(at),
            "`{id}` has two rows",
        );
    }
}

#[test]
fn some_version_declares_every_spelling_a_retired_id_is_answered_with() {
    for (path, spellings) in RETIRED {
        assert!(!spellings.is_empty(), "`{path}` names no block");
        for spelling in spellings.iter().flat_map(|spelling| members(spelling)) {
            assert!(
                packs()
                    .iter()
                    .any(|pack| pack.blocks().since(&spelling).is_some()),
                "`{path}` is answered with `{spelling}`, which no version declares",
            );
        }
    }
}

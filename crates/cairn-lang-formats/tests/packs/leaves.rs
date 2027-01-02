//! Leaves a slot names without `persistent` are built so that they stay (`spec/blockstate`
//! "Leaves that stay").

use std::collections::BTreeSet;

use cairn_lang_core::Edition;
use cairn_lang_core::block_array::{BlockState, TargetRegistry};
use cairn_lang_formats::bedrock_structure::build_mcstructure_tag;
use cairn_lang_formats::data_version::resolve_bedrock_target;
use cairn_lang_formats::registry::builtin_pack;

use crate::common::{lower_source, states_for, supported_versions, written_palette};

/// The blocks named `*_leaves`, and Bedrock's own spelling of the flowering azalea's.
fn is_named_leaves(id: &str) -> bool {
    id.ends_with("_leaves") || id == "minecraft:azalea_leaves_flowered"
}

#[test]
fn every_leaves_block_and_no_other_decays_by_default() {
    for edition in [Edition::Java, Edition::Bedrock] {
        let pack = builtin_pack(edition);
        for version in supported_versions(pack).into_iter().map(Some).chain([None]) {
            let view = pack.view(version);
            let declared: BTreeSet<&str> = match version {
                Some(version) => pack
                    .blocks()
                    .ids_for(version)
                    .expect("a supported version's blocks")
                    .iter()
                    .map(String::as_str)
                    .collect(),
                None => pack.blocks().declared_ids().collect(),
            };
            let leaves: BTreeSet<&str> = declared
                .iter()
                .copied()
                .filter(|id| is_named_leaves(id))
                .collect();
            let decaying: BTreeSet<&str> = declared
                .into_iter()
                .filter(|id| view.decays_by_default(&BlockState::bare(*id)) == Some(true))
                .collect();
            assert!(!leaves.is_empty(), "{edition} {version:?}");
            assert_eq!(decaying, leaves, "{edition} {version:?}");
        }
    }
}

/// Leaves that leave `persistent` out, leaves that write it, and leaves a raw line lays.
const HEDGE: &str = "theme t:\n  slot hedge -> @oak_leaves\n  \
                     slot canopy -> @birch_leaves[persistent=false]\n\n\
                     struct s size=3x1\n  fill mat_slot=hedge from=0,0,0 to=0,0,0\n  \
                     fill mat_slot=canopy from=1,0,0 to=1,0,0\n  \
                     raw_block mat=minecraft:spruce_leaves at=2,0,0 origin=imported\n";

#[test]
fn bedrock_writes_persistent_leaves_with_their_persistent_bit() {
    let version = "1.21.60";
    let out = lower_source(HEDGE, Edition::Bedrock, Some(version));
    assert_eq!(out.diagnostics, []);
    let target = resolve_bedrock_target(version).expect("a shipped target");
    let (root, _notes) =
        build_mcstructure_tag(&out.structures["struct::s"], &target, &states_for(&target))
            .expect("build");
    assert_eq!(
        written_palette(&root),
        [
            "minecraft:air[]",
            "minecraft:birch_leaves[persistent_bit=0,update_bit=0]",
            "minecraft:oak_leaves[persistent_bit=1,update_bit=0]",
            "minecraft:spruce_leaves[persistent_bit=0,update_bit=0]",
        ],
    );
}

//! A state a block leaves out whose default the edition's targets disagree on, or that lets leaves
//! decay, is written, unless a raw line lays the block (`spec/blockstate` "Defaults that move
//! between targets" and "Leaves that stay").

use cairn_lang_core::block_array::{BlockIdSet, BlockState, StateDomain, TargetRegistry};

use crate::common::{Wet, duo_with, findings, lowered_with, only_structure, state_at};

/// [`Wet`], on which a `sea_pickle` left without `pickles` is built with another count at another
/// target, and wet by default at every one, and `oak_leaves` left without `persistent` decay.
struct Moved;

impl TargetRegistry for Moved {
    fn lookup(&self, token: &str) -> Option<BlockState> {
        Wet.lookup(token)
    }

    fn known_tokens(&self) -> Vec<String> {
        Wet.known_tokens()
    }

    fn block_ids(&self) -> Option<BlockIdSet<'_>> {
        Wet.block_ids()
    }

    fn state_domain(&self, _state: &BlockState) -> StateDomain {
        StateDomain::Checked(Vec::new())
    }

    fn waterlogged_by_default(&self, state: &BlockState) -> Option<bool> {
        Some(state.id == "minecraft:sea_pickle")
    }

    fn decays_by_default(&self, state: &BlockState) -> Option<bool> {
        Some(state.id == "minecraft:oak_leaves")
    }

    fn moved_defaults(&self, state: &BlockState) -> Vec<(String, String)> {
        if state.id == "minecraft:sea_pickle" && !state.properties.contains_key("pickles") {
            vec![("pickles".to_owned(), "1".to_owned())]
        } else {
            Vec::new()
        }
    }
}

fn written(state: &BlockState) -> String {
    format!("{}[{}]", state.id, state.properties_text())
}

#[test]
fn a_moved_default_is_written_on_each_block_that_leaves_it_out_and_no_raw_line_lays() {
    let source = "theme t:\n  slot stone -> @stone\n  slot bare -> @sea_pickle\n  \
                  slot three -> @sea_pickle[pickles=3]\n\n\
                  struct s size=4x1\n  fill mat_slot=stone from=0,0,0 to=0,0,0\n  \
                  fill mat_slot=bare from=1,0,0 to=1,0,0\n  \
                  fill mat_slot=three from=2,0,0 to=2,0,0\n  \
                  raw_block mat=minecraft:sea_pickle at=3,0,0 origin=imported\n";
    let out = lowered_with(source, &Moved);
    assert_eq!(findings(source, &out), []);
    let array = only_structure(&out);
    let row: Vec<String> = (0..4).map(|x| written(state_at(array, x, 0, 0))).collect();
    assert_eq!(
        row,
        [
            "minecraft:stone[]",
            "minecraft:sea_pickle[pickles=1,waterlogged=false]",
            "minecraft:sea_pickle[pickles=3,waterlogged=false]",
            "minecraft:sea_pickle[]",
        ],
    );
}

#[test]
fn leaves_are_written_persistent_unless_their_state_or_a_raw_line_says_otherwise() {
    let source = "theme t:\n  slot hedge -> @oak_leaves\n  \
                  slot canopy -> @oak_leaves[persistent=false]\n\n\
                  struct s size=3x1\n  fill mat_slot=hedge from=0,0,0 to=0,0,0\n  \
                  fill mat_slot=canopy from=1,0,0 to=1,0,0\n  \
                  raw_block mat=minecraft:oak_leaves at=2,0,0 origin=imported\n";
    let out = lowered_with(source, &Moved);
    assert_eq!(findings(source, &out), []);
    let array = only_structure(&out);
    let row: Vec<String> = (0..3).map(|x| written(state_at(array, x, 0, 0))).collect();
    assert_eq!(
        row,
        [
            "minecraft:oak_leaves[persistent=true]",
            "minecraft:oak_leaves[persistent=false]",
            "minecraft:oak_leaves[]",
        ],
    );
}

#[test]
fn a_walkway_s_block_is_laid_with_its_moved_default_written() {
    let src = duo_with("connect anchor.entry to peer.entry path=@sea_pickle");
    let out = lowered_with(&src, &Moved);
    let laid: Vec<String> = out
        .structures
        .iter()
        .filter(|(key, _)| key.starts_with("walkway::"))
        .flat_map(|(_, array)| &array.palette.entries)
        .map(written)
        .collect();
    assert_eq!(
        laid,
        [
            "minecraft:air[]",
            "minecraft:sea_pickle[pickles=1,waterlogged=false]",
        ],
    );
}

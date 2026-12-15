//! A block the target builds waterlogged where its state leaves `waterlogged` out is written
//! `waterlogged=false` where no water reaches it, unless a raw line lays it (`spec/blockstate`
//! "`waterlogged`").

use cairn_lang_core::block_array::{BlockIdSet, BlockState, StateDomain, TargetRegistry};

use crate::common::{Wet, duo_with, findings, lowered_with, only_structure, state_at};

/// [`Wet`], on which a `sea_pickle` also holds water, and is built waterlogged by default, read
/// by its id alone so lowering must not dry one whose state writes `waterlogged`.
struct Briny;

impl TargetRegistry for Briny {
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

    fn holds_water(&self, state: &BlockState) -> Option<bool> {
        if state.id == "minecraft:sea_pickle" {
            return Some(true);
        }
        Wet.holds_water(state)
    }

    fn waterlogged_by_default(&self, state: &BlockState) -> Option<bool> {
        Some(state.id == "minecraft:sea_pickle")
    }
}

/// Each block of row `z = 0`, `y = 0`, written as its id and states.
fn row(source: &str) -> Vec<String> {
    let out = lowered_with(source, &Briny);
    assert_eq!(findings(source, &out), []);
    let array = only_structure(&out);
    (0..array.dims.x)
        .map(|x| {
            let state = state_at(array, x, 0, 0);
            format!("{}[{}]", state.id, state.properties_text())
        })
        .collect()
}

const PICKLES: &str = "theme t:\n  slot stone -> @stone\n  slot pickle -> @sea_pickle[pickles=3]\n\n\
                       struct s size=6x1\n  fill mat_slot=stone from=0,0,0 to=0,0,0\n  \
                       fill mat_slot=pickle from=1,0,0 to=2,0,0\n  \
                       raw_block mat=minecraft:sea_pickle at=3,0,0 origin=imported\n  \
                       raw_block mat=minecraft:sea_pickle at=4,0,0\n  \
                       fill fluid=water from=2,0,0 to=2,0,0\n";

#[test]
fn a_block_built_wet_by_default_is_dried_where_no_water_reaches_it_and_no_raw_line_lays_it() {
    assert_eq!(
        row(PICKLES),
        [
            "minecraft:stone[]",
            "minecraft:sea_pickle[pickles=3,waterlogged=false]",
            "minecraft:sea_pickle[pickles=3,waterlogged=true]",
            "minecraft:sea_pickle[]",
            "minecraft:sea_pickle[]",
            "minecraft:air[]",
        ],
    );
}

#[test]
fn a_dried_block_stays_the_member_s_that_painted_it() {
    let out = lowered_with(PICKLES, &Briny);
    let by_member: Vec<(String, Vec<String>)> = out.members["struct::s"]
        .iter()
        .map(|member| {
            let states = member
                .resolved_state
                .iter()
                .map(|block| {
                    let cells: Vec<_> = block.cells().collect();
                    format!(
                        "{}[{}] x{}",
                        block.state.id,
                        block.state.properties_text(),
                        cells.len()
                    )
                })
                .collect();
            (member.role.clone(), states)
        })
        .collect();
    assert_eq!(
        by_member,
        [
            ("fill".to_owned(), vec!["minecraft:stone[] x1".to_owned()]),
            (
                "fill".to_owned(),
                vec![
                    "minecraft:sea_pickle[pickles=3,waterlogged=false] x1".to_owned(),
                    "minecraft:sea_pickle[pickles=3,waterlogged=true] x1".to_owned(),
                ],
            ),
            (
                "raw_block".to_owned(),
                vec!["minecraft:sea_pickle[] x1".to_owned()]
            ),
            (
                "raw_block".to_owned(),
                vec!["minecraft:sea_pickle[] x1".to_owned()]
            ),
        ],
    );
}

#[test]
fn a_walkway_of_a_block_built_wet_by_default_is_laid_dry() {
    let src = duo_with("connect anchor.entry to peer.entry path=@sea_pickle");
    let out = lowered_with(&src, &Briny);
    let laid: Vec<String> = out
        .structures
        .iter()
        .filter(|(key, _)| key.starts_with("walkway::"))
        .flat_map(|(_, array)| &array.palette.entries)
        .map(|state| format!("{}[{}]", state.id, state.properties_text()))
        .collect();
    assert_eq!(
        laid,
        ["minecraft:air[]", "minecraft:sea_pickle[waterlogged=false]"],
    );
}

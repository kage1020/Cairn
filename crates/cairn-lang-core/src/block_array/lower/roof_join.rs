//! The block each cell holds where the roofs of several sections of a body meet
//! (`spec/compilation` "Overlapping footprints").

use std::collections::{BTreeMap, HashMap};

use crate::block_array::geometry::Cell;
use crate::block_array::joins::Compass;
use crate::block_array::roof::RoofBlock;

/// The blocks a cell could hold, each with the section whose roof lays it, best first.
struct Choice {
    /// Of several, all but the last are stairs.
    blocks: Vec<(usize, RoofBlock)>,
    /// The sides on which air of a room stands beside the cell, or all four with it above.
    rooms: Vec<Compass>,
}

/// The one block each cell holds, with the section whose roof lays it, of what `drawn` lists the
/// roofs of the sections to draw there, in their order. `is_room` tells the cells where air of a
/// room stands: a stair that would leave one open in the shape the game turns it to gives way to
/// the next block.
pub(super) fn join(
    drawn: &BTreeMap<Cell, Vec<(usize, RoofBlock)>>,
    is_room: impl Fn(Cell) -> bool,
) -> HashMap<Cell, (usize, RoofBlock)> {
    let mut choices: BTreeMap<Cell, Choice> = drawn
        .iter()
        .map(|(&cell, blocks)| {
            let is_room = |beside| !drawn.contains_key(&beside) && is_room(beside);
            (cell, Choice::of(cell, blocks, is_room))
        })
        .collect();
    loop {
        let open: Vec<Cell> = choices
            .iter()
            .filter(|(_, choice)| choice.blocks.len() > 1)
            .filter(|&(&cell, choice)| {
                let stair = choice.blocks[0].1;
                let mut rooms = choice.rooms.iter();
                rooms.any(|&side| !shaped(&choices, cell, stair).closes(side))
            })
            .map(|(&cell, _)| cell)
            .collect();
        if open.is_empty() {
            break;
        }
        for cell in open {
            if let Some(choice) = choices.get_mut(&cell) {
                choice.blocks.remove(0);
            }
        }
    }
    choices
        .iter()
        .map(|(&cell, choice)| {
            let (section, block) = choice.blocks[0];
            (cell, (section, shaped(&choices, cell, block)))
        })
        .collect()
}

impl Choice {
    fn of(cell: Cell, drawn: &[(usize, RoofBlock)], is_room: impl Fn(Cell) -> bool) -> Self {
        let (x, y, z) = cell;
        let rooms = if is_room((x, y.saturating_add(1), z)) {
            Compass::ALL.to_vec()
        } else {
            let beside = |side: &Compass| beside(cell, *side).is_some_and(&is_room);
            Compass::ALL.into_iter().filter(beside).collect()
        };
        let deck = drawn.iter().find(|(_, block)| *block == RoofBlock::Full);
        let filled = drawn
            .first()
            .map(|&(section, _)| (section, RoofBlock::Full));
        let climbs = |way: Compass| drawn.iter().any(|(_, block)| block.climbs_to(way));
        let back_to_back = Compass::ALL
            .into_iter()
            .any(|way| climbs(way) && climbs(way.opposite()));
        let stairs = drawn.iter().copied().filter(|_| !back_to_back);
        let blocks = match deck {
            Some(&deck) => vec![deck],
            None => stairs.chain(filled).collect(),
        };
        Self { blocks, rooms }
    }
}

/// `block` at `cell` in the shape the game gives it beside the blocks `choices` come to.
fn shaped(choices: &BTreeMap<Cell, Choice>, cell: Cell, block: RoofBlock) -> RoofBlock {
    let RoofBlock::Stair { facing, .. } = block else {
        return block;
    };
    RoofBlock::stair_beside(facing, |side| {
        match choices.get(&beside(cell, side)?)?.blocks[0].1 {
            RoofBlock::Stair { facing, .. } => Some(facing),
            RoofBlock::Full => None,
        }
    })
}

/// The cell beside `cell` on `side`, `None` past the low edge of the grid.
fn beside((x, y, z): Cell, side: Compass) -> Option<Cell> {
    let (dx, _, dz) = side.face().step();
    Some((x.checked_add_signed(dx)?, y, z.checked_add_signed(dz)?))
}

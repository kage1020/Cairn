//! Writing a state a block leaves out where the target's default would build it wet with no water
//! poured (`spec/blockstate` "`waterlogged`"), let it decay (`spec/blockstate` "Leaves that stay")
//! or build it otherwise than another target does (`spec/blockstate` "Defaults that move between
//! targets").

use std::collections::HashMap;

use crate::block_array::{BlockState, PaletteIndex, TargetRegistry};

use super::canvas::{Canvas, LazySlot, ScopePalette};
use super::phase::Phase;
use super::waterlogged::WATERLOGGED;

/// The state that keeps leaves from decaying with no log near them.
const PERSISTENT: &str = "persistent";

/// `state` with each state it leaves out that lowering writes in place of the target's default, or
/// `None` where it stays as it is.
pub(super) fn with_defaults(
    registry: &dyn TargetRegistry,
    state: &BlockState,
) -> Option<BlockState> {
    let mut defaults = registry.moved_defaults(state);
    if !state.properties.contains_key(WATERLOGGED)
        && registry.waterlogged_by_default(state) == Some(true)
    {
        defaults.push((WATERLOGGED.to_owned(), "false".to_owned()));
    }
    if !state.properties.contains_key(PERSISTENT) && registry.decays_by_default(state) == Some(true)
    {
        defaults.push((PERSISTENT.to_owned(), "true".to_owned()));
    }
    if defaults.is_empty() {
        return None;
    }
    let mut written = state.clone();
    written.properties.extend(defaults);
    written.properties.sort_keys();
    Some(written)
}

/// Write [`with_defaults`] onto each block a member other than a raw one painted, repainted under
/// the member that painted it.
pub(super) fn write_defaults(
    registry: &dyn TargetRegistry,
    palette: &mut ScopePalette,
    canvas: &mut Canvas,
) {
    let mut written: HashMap<PaletteIndex, LazySlot> = (0..palette.len())
        .filter_map(|slot| {
            let index = PaletteIndex(u16::try_from(slot).ok()?);
            Some((
                index,
                LazySlot::new(with_defaults(registry, palette.state(slot))?),
            ))
        })
        .collect();
    if written.is_empty() {
        return;
    }
    let dims = canvas.dims();
    for cell in (0..dims.volume()).filter_map(|index| dims.position(index)) {
        let (Some(slot), Some(owner)) = (canvas.slot_at(cell), canvas.owner_at(cell)) else {
            continue;
        };
        // A raw member's block keeps its state as written, and the game's defaults with it.
        if canvas.phase_of(owner) == Some(Phase::Raw) {
            continue;
        }
        let Some(lazy) = written.get_mut(&slot) else {
            continue;
        };
        let state = lazy.intern(palette);
        canvas.for_member(owner).paint(cell, || state);
    }
}

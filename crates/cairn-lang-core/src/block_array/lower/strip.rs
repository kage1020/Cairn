//! The constraint checks on the strips the `connect` rows of each site lay, judged against the
//! site's layout (`spec/lint` "Constraint checks").

use std::collections::HashMap;

use indexmap::IndexMap;

use crate::diagnostic::{Diagnostic, Severity};
use crate::ids::{SiteName, WalkwayScopeKey};

use crate::block_array::material::TargetRegistry;
use crate::block_array::{BlockArray, BlockState, PaletteIndex, ResolvedBlock, Walkway};

use super::constraints::{Judged, Surroundings, judged_findings};
use super::site_floor::PlacedBody;

/// A world cell, wide enough to step past any `i32` one.
type Wide = (i64, i64, i64);

/// The findings of every check `registry`'s catalog asks of the strip of each of `walkways` whose
/// row raised no error in `raised`, on a site whose every placement the checks judged.
pub(super) fn strip_findings(
    walkways: &IndexMap<WalkwayScopeKey, Walkway>,
    placed: &IndexMap<String, PlacedBody>,
    structures: &IndexMap<String, BlockArray>,
    raised: &[Diagnostic],
    registry: &dyn TargetRegistry,
) -> Vec<Diagnostic> {
    let strips: Vec<(&Walkway, &BlockArray)> = walkways
        .iter()
        .filter_map(|(key, walkway)| Some((walkway, structures.get(key.as_str())?)))
        .collect();
    let mut by_site: HashMap<&SiteName, HashMap<Wide, &BlockState>> = HashMap::new();
    for &(walkway, array) in &strips {
        by_site
            .entry(&walkway.site)
            .or_default()
            .extend(blocks(walkway, array));
    }
    let mut found = Vec::new();
    for &(walkway, array) in &strips {
        let site = &walkway.site;
        let bodies: Vec<(&PlacedBody, &BlockArray)> = placed
            .iter()
            .filter(|(_, body)| body.placement.site == *site)
            .filter_map(|(key, body)| Some((body, structures.get(key)?)))
            .collect();
        let refused = raised
            .iter()
            .any(|d| d.span == walkway.span && d.severity() == Severity::Error);
        if refused || bodies.iter().any(|(body, _)| !body.judged) {
            continue;
        }
        let (Some(ground), Some(laid)) = (
            bodies.iter().map(|(body, _)| body.placement.origin.1).min(),
            by_site.get(site),
        ) else {
            continue;
        };
        let (x, y, z) = walkway.origin;
        let layout = SiteLayout {
            corner: (i64::from(x) - 1, i64::from(y) - 1, i64::from(z) - 1),
            array,
            ground: i64::from(ground),
            laid,
            bodies: &bodies,
            air: BlockState::air(),
        };
        let judged = Judged {
            role: "connect",
            span: &walkway.span,
            blocks: &layout.own_blocks(),
        };
        found.extend(judged_findings(&judged, &layout, registry));
    }
    found
}

/// Each world cell the strip `array` of `walkway` lays a block in, with the block.
fn blocks<'a>(
    walkway: &Walkway,
    array: &'a BlockArray,
) -> impl Iterator<Item = (Wide, &'a BlockState)> {
    let (x, y, z) = walkway.origin;
    (0..array.voxels.len()).filter_map(move |index| {
        let slot = array.voxels[index];
        let (dx, dy, dz) = array.dims.position(index)?;
        let world = (
            i64::from(x) + i64::from(dx),
            i64::from(y) + i64::from(dy),
            i64::from(z) + i64::from(dz),
        );
        (slot != PaletteIndex::AIR).then_some((world, &array.palette.entries[usize::from(slot.0)]))
    })
}

/// One site as the checks on one of its strips read it, in a frame one cell wider than the strip's
/// array on every side, whose `(0, 0, 0)` is the world cell `corner`.
struct SiteLayout<'a> {
    corner: Wide,
    array: &'a BlockArray,
    /// The lowest ground row of the site's placements; what lies below it is the world's.
    ground: i64,
    /// Each cell a strip of the site lays a block in, with the block.
    laid: &'a HashMap<Wide, &'a BlockState>,
    bodies: &'a [(&'a PlacedBody, &'a BlockArray)],
    air: BlockState,
}

impl SiteLayout<'_> {
    /// The world cell `cell` of the frame is.
    fn world(&self, (x, y, z): (u32, u32, u32)) -> Wide {
        (
            self.corner.0 + i64::from(x),
            self.corner.1 + i64::from(y),
            self.corner.2 + i64::from(z),
        )
    }

    /// The blocks of the strip's own array, at their cells in the frame.
    fn own_blocks(&self) -> Vec<ResolvedBlock> {
        let mut blocks: Vec<ResolvedBlock> = Vec::new();
        for (index, &slot) in self.array.voxels.iter().enumerate() {
            let Some((x, y, z)) = self
                .array
                .dims
                .position(index)
                .filter(|_| slot != PaletteIndex::AIR)
            else {
                continue;
            };
            let state = &self.array.palette.entries[usize::from(slot.0)];
            let at = blocks
                .iter()
                .position(|block| block.state == *state)
                .unwrap_or_else(|| {
                    blocks.push(ResolvedBlock {
                        state: state.clone(),
                        runs: Vec::new(),
                    });
                    blocks.len() - 1
                });
            blocks[at].push((x + 1, y + 1, z + 1));
        }
        blocks
    }

    /// The block the strip's own array lays at `cell` of the frame, if any.
    fn own(&self, (x, y, z): (u32, u32, u32)) -> Option<&BlockState> {
        let index =
            self.array
                .dims
                .index(x.checked_sub(1)?, y.checked_sub(1)?, z.checked_sub(1)?)?;
        let slot = self.array.voxels[index];
        (slot != PaletteIndex::AIR).then_some(&self.array.palette.entries[usize::from(slot.0)])
    }
}

impl Surroundings for SiteLayout<'_> {
    fn state_at(&self, cell: (u32, u32, u32)) -> Option<&BlockState> {
        if let Some(state) = self.own(cell) {
            return Some(state);
        }
        let world = self.world(cell);
        if world.1 < self.ground {
            return None;
        }
        if let Some(state) = self.laid.get(&world) {
            return Some(state);
        }
        for (body, array) in self.bodies {
            let (x, y, z) = body.placement.origin;
            let along = |at: i64, from: i32| u32::try_from(at - i64::from(from)).ok();
            if let (Some(x), Some(y), Some(z)) =
                (along(world.0, x), along(world.1, y), along(world.2, z))
                && let Some(index) = array.dims.index(x, y, z)
            {
                return Some(&array.palette.entries[usize::from(array.voxels[index].0)]);
            }
        }
        Some(&self.air)
    }

    /// `cell` as a world cell, the frame the lockfile records a walkway's origin in.
    fn named(&self, cell: (u32, u32, u32)) -> String {
        let (x, y, z) = self.world(cell);
        format!("{x},{y},{z}")
    }
}

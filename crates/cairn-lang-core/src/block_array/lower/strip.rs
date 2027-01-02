//! The constraint checks on the strips the `connect` rows of each site lay, judged against the
//! site's layout (`spec/lint` "Constraint checks").

use std::collections::{HashMap, HashSet};

use indexmap::IndexMap;

use crate::diagnostic::{Diagnostic, Severity};
use crate::error::Span;
use crate::ids::{SiteName, WalkwayScopeKey};
use crate::intent::{Member, MemberRole, SiteIr};
use crate::resolve::{ScopeResolution, place_scope_key};

use crate::block_array::material::TargetRegistry;
use crate::block_array::{BlockArray, BlockState, PaletteIndex, Placement, ResolvedBlock, Walkway};

use super::constraints::{Cell, Judged, Surroundings, judged_findings};
use super::site_floor::PlacedBody;

/// A cell of the world, wide enough to step past any `i32` one.
type WorldCell = (i64, i64, i64);

/// The names of the sites of `sites` with a row an error among `raised` is on, or a `place` row
/// that resolved to no scope of `scopes`.
pub(super) fn sites_in_error<'s, 'd>(
    sites: &'s [SiteIr],
    scopes: &IndexMap<String, ScopeResolution>,
    raised: impl IntoIterator<Item = &'d Diagnostic>,
) -> HashSet<&'s str> {
    // A fault said once is on the first row that has it, which can be another site's.
    let resolved = |site: &SiteIr, row: &Member| {
        let key = row.id.as_deref().map(|id| place_scope_key(&site.name, id));
        key.is_some_and(|key| scopes.contains_key(&key))
    };
    let unresolved = sites.iter().filter_map(|site| {
        let mut rows = site.placements.iter();
        rows.any(|row| row.role == MemberRole::Place && !resolved(site, row))
            .then_some(site.name.as_str())
    });
    let mut rows: Vec<(&Span, &str)> = sites
        .iter()
        .flat_map(|site| {
            site.placements
                .iter()
                .map(|row| (&row.span, site.name.as_str()))
        })
        .collect();
    rows.sort_by_key(|(span, _)| span.start);
    raised
        .into_iter()
        .filter(|d| d.severity() == Severity::Error)
        .filter_map(|d| {
            // Rows are lines, so only the last one to start at or before an error can hold it.
            let after = rows.partition_point(|(row, _)| row.start <= d.span.start);
            let &(row, site) = rows.get(after.checked_sub(1)?)?;
            (d.span.end <= row.end).then_some(site)
        })
        .chain(unresolved)
        .collect()
}

/// The findings of every check `registry`'s catalog asks of the strip of each of `walkways`, on a
/// site not in `in_error` whose every placement the checks judged.
pub(super) fn strip_findings(
    walkways: &IndexMap<WalkwayScopeKey, Walkway>,
    placed: &IndexMap<String, PlacedBody>,
    structures: &IndexMap<String, BlockArray>,
    in_error: &HashSet<&str>,
    registry: &dyn TargetRegistry,
) -> Vec<Diagnostic> {
    let mut sites: IndexMap<&SiteName, Vec<(&WalkwayScopeKey, &Walkway)>> = IndexMap::new();
    for (key, walkway) in walkways {
        sites.entry(&walkway.site).or_default().push((key, walkway));
    }
    let mut found = Vec::new();
    for (site, rows) in sites {
        if in_error.contains(site.as_str()) {
            continue;
        }
        let strips: Option<Vec<(&Walkway, &BlockArray)>> = rows
            .iter()
            .map(|&(key, walkway)| Some((walkway, structures.get(key.as_str())?)))
            .collect();
        let Some(strips) = strips else {
            // INVARIANT: `lower_connects` keeps each walkway's array in `structures` under its key.
            debug_assert!(false, "a walkway of site `{site}` has no array");
            continue;
        };
        let Some(layout) = SiteLayout::of(site, &strips, placed, structures) else {
            continue;
        };
        for &(walkway, array) in &strips {
            let strip = Strip::new(&layout, walkway, array);
            found.extend(judged_findings(&strip.judged(), &strip, registry));
        }
    }
    found
}

/// Whether a cell holding `slot` of a walkway's `array` is one its strip lays.
fn lays(array: &BlockArray, slot: PaletteIndex) -> bool {
    entry(array, slot).builds()
}

/// The block `array` holds in `slot`.
fn entry(array: &BlockArray, slot: PaletteIndex) -> &BlockState {
    &array.palette.entries[usize::from(slot.0)]
}

/// The slot `array`, whose cell `(0, 0, 0)` is the world cell `origin`, holds at the world cell
/// `at`, or `None` outside it.
fn slot_at(array: &BlockArray, origin: (i32, i32, i32), at: WorldCell) -> Option<PaletteIndex> {
    let along = |at: i64, from: i32| u32::try_from(at - i64::from(from)).ok();
    let (x, y, z) = (
        along(at.0, origin.0)?,
        along(at.1, origin.1)?,
        along(at.2, origin.2)?,
    );
    Some(array.voxels[array.dims.index(x, y, z)?])
}

/// One site as the checks on its strips read it.
struct SiteLayout<'a> {
    /// The lowest ground row of the site's placements; what lies below it is the world's.
    ground: i64,
    /// Each world cell a strip of the site lays a block in, with the block.
    laid: HashMap<WorldCell, &'a BlockState>,
    /// Each placement of the site, with the array its file writes.
    bodies: Vec<(&'a Placement, &'a BlockArray)>,
}

impl<'a> SiteLayout<'a> {
    /// The layout of `site`, whose walkways lay `strips`, or `None` when a placement of it is
    /// not judged.
    fn of(
        site: &SiteName,
        strips: &[(&'a Walkway, &'a BlockArray)],
        placed: &'a IndexMap<String, PlacedBody>,
        structures: &'a IndexMap<String, BlockArray>,
    ) -> Option<Self> {
        let mut bodies = Vec::new();
        for (key, body) in placed
            .iter()
            .filter(|(_, body)| body.placement.site == *site)
        {
            if !body.judged {
                return None;
            }
            let Some(array) = structures.get(key) else {
                // INVARIANT: `lower_site` keeps the body of each placement it records, under its key.
                debug_assert!(false, "placement `{key}` has no array");
                return None;
            };
            bodies.push((&body.placement, array));
        }
        let Some(ground) = bodies.iter().map(|(placement, _)| placement.origin.1).min() else {
            // INVARIANT: a walkway joins two placements of its site.
            debug_assert!(false, "site `{site}` lays a strip and places nothing");
            return None;
        };
        let mut laid = HashMap::new();
        for &(walkway, array) in strips {
            let (x, y, z) = walkway.origin;
            for (index, &slot) in array.voxels.iter().enumerate() {
                if let Some((dx, dy, dz)) = array.dims.position(index).filter(|_| lays(array, slot))
                {
                    let world = (
                        i64::from(x) + i64::from(dx),
                        i64::from(y) + i64::from(dy),
                        i64::from(z) + i64::from(dz),
                    );
                    laid.insert(world, entry(array, slot));
                }
            }
        }
        Some(Self {
            ground: i64::from(ground),
            laid,
            bodies,
        })
    }
}

/// One strip as the checks read it, in a frame one cell wider than its array on every side.
struct Strip<'a> {
    site: &'a SiteLayout<'a>,
    walkway: &'a Walkway,
    array: &'a BlockArray,
    /// The world cell the frame's `(0, 0, 0)` is.
    corner: WorldCell,
    /// The strip's blocks, at their cells in the frame.
    blocks: Vec<ResolvedBlock>,
}

impl<'a> Strip<'a> {
    fn new(site: &'a SiteLayout<'a>, walkway: &'a Walkway, array: &'a BlockArray) -> Self {
        let (x, y, z) = walkway.origin;
        let corner = (i64::from(x) - 1, i64::from(y) - 1, i64::from(z) - 1);
        let mut blocks: Vec<ResolvedBlock> = Vec::new();
        for (index, &slot) in array.voxels.iter().enumerate() {
            let Some((x, y, z)) = array.dims.position(index).filter(|_| lays(array, slot)) else {
                continue;
            };
            let state = entry(array, slot);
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
        Self {
            site,
            walkway,
            array,
            corner,
            blocks,
        }
    }

    /// The strip's `connect` row as the checks judge it, with its blocks.
    fn judged(&self) -> Judged<'_> {
        Judged {
            role: "connect",
            span: &self.walkway.span,
            blocks: &self.blocks,
        }
    }

    /// The world cell `cell` of the frame is.
    fn world(&self, (x, y, z): Cell) -> WorldCell {
        (
            self.corner.0 + i64::from(x),
            self.corner.1 + i64::from(y),
            self.corner.2 + i64::from(z),
        )
    }
}

impl Surroundings for Strip<'_> {
    fn state_at(&self, cell: Cell) -> Option<&BlockState> {
        let world = self.world(cell);
        let own = slot_at(self.array, self.walkway.origin, world);
        if let Some(slot) = own.filter(|&slot| lays(self.array, slot)) {
            return Some(entry(self.array, slot));
        }
        if world.1 < self.site.ground {
            return None;
        }
        if let Some(state) = self.site.laid.get(&world) {
            return Some(state);
        }
        for &(placement, array) in &self.site.bodies {
            if let Some(state) =
                slot_at(array, placement.origin, world).map(|slot| entry(array, slot))
                && !state.is_structure_void()
            {
                return Some(state);
            }
        }
        Some(entry(self.array, PaletteIndex::AIR))
    }

    /// `cell` as a world cell, the frame the lockfile records a walkway's origin in.
    fn named(&self, cell: Cell) -> String {
        let (x, y, z) = self.world(cell);
        format!("{x},{y},{z}")
    }
}

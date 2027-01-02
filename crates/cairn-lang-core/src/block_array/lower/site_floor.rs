//! The cells the placed bodies of each site take up on one walk plane, which a `connect` strip of
//! that site on that plane routes around.

use std::collections::{HashMap, HashSet};

use indexmap::IndexMap;

use crate::error::Span;
use crate::ids::SiteName;

use crate::block_array::geometry::Bbox;
use crate::block_array::wall_column::WallColumn;
use crate::block_array::{BlockArray, Dims, Footprint, PaletteIndex, Placement};

use super::anchor::PlaceAnchor;

/// A world cell, `(x, y, z)`.
pub(super) type Cell = (i32, i32, i32);

/// One `place` row that lowered, with its span, its origin selector, and the masonry and openings
/// its body lowered with.
///
/// Not on [`Placement`], which is hashed into `resolved_ir_hash`.
pub(super) struct PlacedBody {
    pub(super) placement: Placement,
    /// Byte range of the `place` row.
    pub(super) row: Span,
    /// The origin selector the row was placed by.
    pub(super) anchor: PlaceAnchor,
    /// The rows this body's `walls` painted, as the openings phase cut against them.
    pub(super) walls: WallColumn,
    /// The doors and windows the openings phase cut, by member span.
    pub(super) cut: HashSet<Span>,
    /// The `def`'s `size=`: the outer face of its walls, centred in the array's overhang ring.
    pub(super) footprint: Footprint,
    /// The box each entity of its body is declared to stand in, in the array's cells.
    pub(super) entity_boxes: Vec<Bbox>,
    /// Whether the constraint checks judged its body.
    pub(super) judged: bool,
}

/// What one site's placements take up on one walk plane.
pub(super) struct FloorPlan {
    /// The placements whose boxes hold each world cell of the plane, in placement order.
    pub(super) owners: HashMap<Cell, Vec<FloorOwner>>,
    /// The box each placement spans on the plane, under its `site::SITE::PLACE_ID` key.
    pub(super) extents: IndexMap<String, FloorExtent>,
}

impl FloorPlan {
    /// Each cell a box holds, with whether it is open to no walkway, as one under eaves alone is
    /// to its placements' own.
    pub(super) fn taken(&self) -> impl Iterator<Item = (Cell, bool)> + '_ {
        self.owners.iter().map(|(&cell, owners)| {
            let shut = owners.iter().any(|owner| owner.holds != Holding::Eaves);
            (cell, shut)
        })
    }

    /// Whether the walkway joining the placements `ends` may cross `cell`: no box holds it, or only
    /// the eaves of those two do.
    pub(super) fn is_open(&self, cell: Cell, ends: [usize; 2]) -> bool {
        self.owners
            .get(&cell)
            .is_none_or(|owners| owners.iter().all(|owner| owner.is_open_to(ends)))
    }
}

/// One placement whose box holds a cell of the plane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct FloorOwner {
    /// The placement's index in `placed`.
    pub(super) placement: usize,
    pub(super) holds: Holding,
}

impl FloorOwner {
    /// Whether it lets the walkway joining the placements `ends` cross the cell.
    pub(super) fn is_open_to(self, ends: [usize; 2]) -> bool {
        self.holds == Holding::Eaves && ends.contains(&self.placement)
    }
}

/// What a placement has at a cell of its box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Holding {
    /// A block, as an index into its palette.
    Block(PaletteIndex),
    /// An entity and no block, in the overhang ring round its footprint.
    Entity,
    /// No block, inside its footprint.
    Room,
    /// Nothing, in the overhang ring round its footprint, where its own ports stand.
    Eaves,
}

/// The world-space box one placement spans on a walk plane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct FloorExtent {
    /// The walk plane the cells lie on.
    pub(super) y: i32,
    pub(super) min_x: i32,
    pub(super) max_x: i32,
    pub(super) min_z: i32,
    pub(super) max_z: i32,
}

/// Collect the [`FloorPlan`] of every lowered placement of `site` on the world row `plane`.
pub(super) fn collect_floor_cells(
    structures: &IndexMap<String, BlockArray>,
    placed: &IndexMap<String, PlacedBody>,
    site: &SiteName,
    plane: i32,
) -> FloorPlan {
    let mut owners: HashMap<Cell, Vec<FloorOwner>> = HashMap::new();
    let mut extents: IndexMap<String, FloorExtent> = IndexMap::new();
    for (index, (key, body)) in placed.iter().enumerate() {
        let PlacedBody {
            placement,
            footprint,
            entity_boxes,
            ..
        } = body;
        if placement.site != *site {
            continue;
        }
        let Some(ba) = structures.get(key) else {
            // INVARIANT: `lower_site` inserts each key into `placed` and `structures` together.
            debug_assert!(false, "placement `{key}` has no structure");
            continue;
        };
        // INVARIANT: a lowered body has a row 0.
        debug_assert!(ba.dims.y > 0, "row 0 of `{key}` is outside {:?}", ba.dims);
        // Only the plane: the router searches the ports' shared row alone.
        let Some(row) = u32::try_from(i64::from(plane) - i64::from(placement.origin.1))
            .ok()
            .filter(|row| *row < ba.dims.y)
        else {
            continue;
        };
        let encloses = in_footprint(ba.dims, *footprint);
        for z in 0..ba.dims.z {
            for x in 0..ba.dims.x {
                let Some(i) = ba.dims.index(x, row, z) else {
                    // INVARIANT: the loop stays inside `dims`, `row` among them.
                    debug_assert!(
                        false,
                        "cell ({x}, {row}, {z}) of `{key}` is outside {:?}",
                        ba.dims
                    );
                    continue;
                };
                let voxel = ba.voxels[i];
                let state = &ba.palette.entries[usize::from(voxel.0)];
                let holds = if voxel != PaletteIndex::AIR && !state.is_structure_void() {
                    Holding::Block(voxel)
                } else if encloses(x, z) {
                    Holding::Room
                } else if entity_boxes.iter().any(|held| held.contains((x, row, z))) {
                    Holding::Entity
                } else {
                    Holding::Eaves
                };
                let world = |origin: i32, local: u32| {
                    i32::try_from(local)
                        .ok()
                        .and_then(|local| origin.checked_add(local))
                };
                // INVARIANT: `PlaceAnchor::origin` refused any body reaching past `i32`.
                let (Some(wx), Some(wz)) =
                    (world(placement.origin.0, x), world(placement.origin.2, z))
                else {
                    debug_assert!(
                        false,
                        "cell ({x}, {row}, {z}) of `{key}` at {:?} has no world coordinate; \
                         `PlaceAnchor::origin` should have refused the row",
                        placement.origin,
                    );
                    continue;
                };
                owners.entry((wx, plane, wz)).or_default().push(FloorOwner {
                    placement: index,
                    holds,
                });
                extents
                    .entry(key.clone())
                    .and_modify(|e| {
                        e.min_x = e.min_x.min(wx);
                        e.max_x = e.max_x.max(wx);
                        e.min_z = e.min_z.min(wz);
                        e.max_z = e.max_z.max(wz);
                    })
                    .or_insert(FloorExtent {
                        y: plane,
                        min_x: wx,
                        max_x: wx,
                        min_z: wz,
                        max_z: wz,
                    });
            }
        }
    }
    FloorPlan { owners, extents }
}

/// Whether array column `(x, z)` of a body of `dims` is inside `footprint`, with the overhang
/// ring around it as wide on every side.
fn in_footprint(dims: Dims, footprint: Footprint) -> impl Fn(u32, u32) -> bool {
    let ring_x = dims.x.saturating_sub(footprint.x) / 2;
    let ring_z = dims.z.saturating_sub(footprint.z) / 2;
    move |x, z| {
        (ring_x..ring_x.saturating_add(footprint.x)).contains(&x)
            && (ring_z..ring_z.saturating_add(footprint.z)).contains(&z)
    }
}

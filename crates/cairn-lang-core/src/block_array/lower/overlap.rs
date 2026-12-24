//! Placements of one site whose boxes share a cell (`spec/entities` "Anchor conventions").

use std::fmt;

use indexmap::IndexMap;

use crate::diagnostic::{Diagnostic, DiagnosticCode, DiagnosticNote};

use crate::block_array::Placement;

use super::anchor::PlaceAnchor;
use super::site_floor::PlacedBody;

/// The cells a placement's structure file writes, or the part two of them share.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct WorldBox {
    min: (i64, i64, i64),
    max: (i64, i64, i64),
}

impl WorldBox {
    /// Every cell `placement`'s array covers in the world.
    fn of(placement: &Placement) -> Self {
        let (x, y, z) = placement.origin;
        let far = |low: i32, extent: u32| i64::from(low) + i64::from(extent) - 1;
        Self {
            min: (i64::from(x), i64::from(y), i64::from(z)),
            max: (
                far(x, placement.dims.x),
                far(y, placement.dims.y),
                far(z, placement.dims.z),
            ),
        }
    }

    /// The cells both boxes hold, or `None` when they share none.
    fn meet(self, other: Self) -> Option<Self> {
        let min = (
            self.min.0.max(other.min.0),
            self.min.1.max(other.min.1),
            self.min.2.max(other.min.2),
        );
        let max = (
            self.max.0.min(other.max.0),
            self.max.1.min(other.max.1),
            self.max.2.min(other.max.2),
        );
        (min.0 <= max.0 && min.1 <= max.1 && min.2 <= max.2).then_some(Self { min, max })
    }
}

impl fmt::Display for WorldBox {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            min: (x0, y0, z0),
            max: (x1, y1, z1),
        } = self;
        write!(f, "({x0}, {y0}, {z0}) to ({x1}, {y1}, {z1})")
    }
}

/// Report every `place` row whose box shares a cell with an earlier row's in the same site.
pub(super) fn report_placement_overlaps(
    placed: &IndexMap<String, PlacedBody>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let bodies: Vec<&PlacedBody> = placed.values().collect();
    for (later_at, later) in bodies.iter().enumerate() {
        let later_box = WorldBox::of(&later.placement);
        for earlier in &bodies[..later_at] {
            if earlier.placement.site != later.placement.site {
                continue;
            }
            let earlier_box = WorldBox::of(&earlier.placement);
            if let Some(shared) = later_box.meet(earlier_box) {
                diagnostics.push(diag_placement_overlap(
                    (later, later_box),
                    (earlier, earlier_box),
                    shared,
                ));
            }
        }
    }
}

fn diag_placement_overlap(
    (later, later_box): (&PlacedBody, WorldBox),
    (earlier, earlier_box): (&PlacedBody, WorldBox),
    shared: WorldBox,
) -> Diagnostic {
    let (later_id, earlier_id) = (&later.placement.place_id, &earlier.placement.place_id);
    let fix = match later.anchor {
        PlaceAnchor::EastOf { gap, .. } => format!(
            "write `gap={}` on this row to move it, and every row placed relative to it, east of \
             `place id={earlier_id}`",
            gap + (earlier_box.max.0 - later_box.min.0 + 1),
        ),
        PlaceAnchor::NorthOf { gap, .. } => format!(
            "write `gap={}` on this row to move it, and every row placed relative to it, north of \
             `place id={earlier_id}`",
            gap + (later_box.max.2 - earlier_box.min.2 + 1),
        ),
        PlaceAnchor::WorldOrigin => "this row's `at=origin` puts it on the world origin, which \
                                     no `gap=` moves; place it `east_of=` or `north_of=` the row \
                                     it should stand beside"
            .to_owned(),
    };
    Diagnostic {
        code: DiagnosticCode::PlacementOverlap,
        span: later.row.clone(),
        primary: format!(
            "`place id={later_id}` spans {later_box} and shares {shared} with `place \
             id={earlier_id}`",
        ),
        notes: vec![
            DiagnosticNote {
                span: Some(earlier.row.clone()),
                message: format!("`place id={earlier_id}` spans {earlier_box}"),
            },
            DiagnosticNote {
                span: None,
                message: format!(
                    "two placements of one site may share no cell: each is written with air in \
                     every cell its body does not fill, so whichever of the two is placed second \
                     decides what those cells hold; {fix}"
                ),
            },
        ],
        data: None,
    }
}

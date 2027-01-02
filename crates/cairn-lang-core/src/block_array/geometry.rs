//! Where a member sits in its body's block array and what it occupies there: its anchor, its
//! declared and actual bboxes and its host face (`spec/entities` "Anchor conventions").

use std::fmt;
use std::ops::Range;

use serde::Serialize;

use super::joins::Face;
use super::openings::WallSide;

/// A cell of a block array, `(x, y, z)`.
pub(crate) type Cell = (u32, u32, u32);

/// A cell of a body's block array as an `at=` on a line directly in that body writes it, shown
/// as `x,y,z` (`spec/lint` "Naming a cell").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AtCell {
    /// Along x, from the low corner of the `size=` footprint.
    pub x: i64,
    /// Up from the base plane.
    pub y: i64,
    /// Along z, from the low corner of the `size=` footprint.
    pub z: i64,
}

impl AtCell {
    /// The array cell `(x, y, z)`, which may lie outside the array, named from `origin`, the
    /// array cell `at=0,0,0` names.
    #[must_use]
    pub fn from_origin((x, y, z): (i64, i64, i64), origin: (u32, u32, u32)) -> Self {
        Self {
            x: x - i64::from(origin.0),
            y: y - i64::from(origin.1),
            z: z - i64::from(origin.2),
        }
    }
}

impl fmt::Display for AtCell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{},{}", self.x, self.y, self.z)
    }
}

/// A box of cells, both corners included, whose `min` is at most its `max` on every axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct Bbox {
    min: (u32, u32, u32),
    max: (u32, u32, u32),
}

impl Bbox {
    /// The corner with the lowest `x`, `y` and `z`.
    #[must_use]
    pub const fn min(self) -> (u32, u32, u32) {
        self.min
    }

    /// The corner with the highest `x`, `y` and `z`.
    #[must_use]
    pub const fn max(self) -> (u32, u32, u32) {
        self.max
    }

    /// The box holding `cell` alone.
    #[must_use]
    pub const fn cell(cell: (u32, u32, u32)) -> Self {
        Self {
            min: cell,
            max: cell,
        }
    }

    /// Whether `cell` is one of the box's.
    pub(crate) fn contains(self, cell: (u32, u32, u32)) -> bool {
        self.including(cell) == self
    }

    /// The box with `a` and `b` as two of its opposite corners, in either order.
    #[must_use]
    pub fn spanning(a: (u32, u32, u32), b: (u32, u32, u32)) -> Self {
        Self::cell(a).including(b)
    }

    /// The smallest box holding this one and `cell`.
    #[must_use]
    pub fn including(self, cell: (u32, u32, u32)) -> Self {
        Self {
            min: (
                self.min.0.min(cell.0),
                self.min.1.min(cell.1),
                self.min.2.min(cell.2),
            ),
            max: (
                self.max.0.max(cell.0),
                self.max.1.max(cell.1),
                self.max.2.max(cell.2),
            ),
        }
    }

    /// The smallest box holding every one of `cells`, or `None` when there are none.
    pub(crate) fn around(cells: impl IntoIterator<Item = Cell>) -> Option<Self> {
        cells.into_iter().fold(None, |held, cell| {
            Some(held.map_or(Self::cell(cell), |held: Self| held.including(cell)))
        })
    }

    /// The box `rows` higher.
    #[must_use]
    pub(crate) fn raised(self, rows: u32) -> Self {
        Self {
            min: raised(self.min, rows),
            max: raised(self.max, rows),
        }
    }
}

/// `cell`, `rows` higher.
pub(crate) fn raised((x, y, z): Cell, rows: u32) -> Cell {
    (x, y.saturating_add(rows), z)
}

/// The columns a `size=` covers, as `(x, z)` cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Plot {
    /// Its lowest column.
    pub(crate) low: (u32, u32),
    /// How many columns it is wide, along x.
    pub(crate) w: u32,
    /// How many columns it is deep, along z.
    pub(crate) h: u32,
}

impl Plot {
    /// The columns a body's own `size=` covers, counted from its low corner.
    pub(crate) const fn of_size((w, h): (u32, u32)) -> Self {
        Self { low: (0, 0), w, h }
    }

    /// How many columns an `overhang` round it reaches past a body of `size`, on the side it
    /// reaches furthest.
    pub(crate) fn ring(self, overhang: u32, size: (u32, u32)) -> u32 {
        let margin = |low: u32, length: u32, extent: u32| {
            let high = extent.saturating_sub(low.saturating_add(length));
            low.min(high)
        };
        let (x, z) = self.low;
        overhang.saturating_sub(margin(x, self.w, size.0).min(margin(z, self.h, size.1)))
    }

    /// The same columns `by` further along x and z.
    pub(crate) const fn moved(self, by: u32) -> Self {
        let (x, z) = self.low;
        Self {
            low: (x + by, z + by),
            ..self
        }
    }

    /// Length of the `side` wall along its `offset` axis.
    pub(crate) fn wall_length(self, side: WallSide) -> u32 {
        match side {
            WallSide::Front | WallSide::Back => self.w,
            WallSide::Left | WallSide::Right => self.h,
        }
    }

    /// The column `u` cells along `side` from the wall's left end as seen from outside, so that
    /// `sym=true` mirrors about its middle, or `None` past its end.
    pub(crate) fn wall_column(self, side: WallSide, u: u32) -> Option<(u32, u32)> {
        if u >= self.wall_length(side) {
            return None;
        }
        let (last_x, last_z) = (self.w.saturating_sub(1), self.h.saturating_sub(1));
        let (x, z) = match side {
            WallSide::Front => (u, last_z),
            WallSide::Back => (last_x - u, 0),
            WallSide::Left => (0, u),
            WallSide::Right => (last_x, last_z - u),
        };
        Some((self.low.0.saturating_add(x), self.low.1.saturating_add(z)))
    }

    /// Whether `column` is one of its columns, `inset` or more of them from every edge.
    pub(crate) fn holds(self, column: (u32, u32), inset: u32) -> bool {
        let within = |at: u32, low: u32, length: u32| {
            at.checked_sub(low).is_some_and(|at| {
                at >= inset && at.checked_add(inset).is_some_and(|far| far < length)
            })
        };
        within(column.0, self.low.0, self.w) && within(column.1, self.low.1, self.h)
    }

    /// Whether `column` is one of its columns, on an edge.
    pub(crate) fn on_edge(self, column: (u32, u32)) -> bool {
        self.holds(column, 0) && !self.holds(column, 1)
    }

    /// Its columns, `x` fastest.
    pub(crate) fn columns(self) -> impl Iterator<Item = (u32, u32)> {
        let Self { low, w, h } = self;
        (0..h).flat_map(move |z| (0..w).map(move |x| (low.0 + x, low.1 + z)))
    }
}

/// A member's anchor, declared bbox, actual bbox and host face, in its body's block array.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct MemberGeometry {
    /// The cell the member's line places it by.
    pub anchor: (u32, u32, u32),
    /// The box the member's line declares.
    pub declared_bbox: Bbox,
    /// The box around every cell the member holds once its body is painted.
    pub actual_bbox: Bbox,
    /// The face of the wall or wall top the member is set against, named for the way it looks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_face: Option<Face>,
}

impl MemberGeometry {
    /// This geometry `rows` higher, as a circuit laid under the body raises it.
    #[must_use]
    pub(crate) fn raised(self, rows: u32) -> Self {
        Self {
            anchor: raised(self.anchor, rows),
            declared_bbox: self.declared_bbox.raised(rows),
            actual_bbox: self.actual_bbox.raised(rows),
            ..self
        }
    }
}

/// What a member's line declares, before lowering knows which cells it holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Declared {
    pub(crate) anchor: Cell,
    pub(crate) bbox: Bbox,
    pub(crate) host_face: Option<Face>,
}

impl Declared {
    /// A member that declares the one `cell` it is anchored at.
    pub(crate) const fn cell(cell: Cell, host_face: Option<Face>) -> Self {
        Self {
            anchor: cell,
            bbox: Bbox::cell(cell),
            host_face,
        }
    }

    /// A member that declares `bbox`, anchored at its low corner.
    pub(crate) const fn boxed(bbox: Bbox, host_face: Option<Face>) -> Self {
        Self {
            anchor: bbox.min,
            bbox,
            host_face,
        }
    }

    /// The geometry of a member that declared this and holds the cells `actual` bounds.
    pub(crate) const fn holding(self, actual: Bbox) -> MemberGeometry {
        MemberGeometry {
            anchor: self.anchor,
            declared_bbox: self.bbox,
            actual_bbox: actual,
            host_face: self.host_face,
        }
    }
}

/// The face of the `side` wall that looks out of the struct.
pub(crate) const fn outer_face(side: WallSide) -> Face {
    match side {
        WallSide::Front => Face::South,
        WallSide::Back => Face::North,
        WallSide::Left => Face::West,
        WallSide::Right => Face::East,
    }
}

/// The cells a section of a body takes up, built in or not: those over its footprint on its rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Tract {
    pub(crate) footprint: Plot,
    pub(crate) rows: Range<u32>,
}

impl Tract {
    /// Whether it takes up `cell`.
    pub(crate) fn holds(&self, (x, y, z): Cell) -> bool {
        self.rows.contains(&y) && self.footprint.holds((x, z), 0)
    }
}

#[cfg(test)]
mod tests;

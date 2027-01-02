//! Roof voxel generators: each kind's rules are `spec/compilation` "Gable roof voxel rules",
//! "Shed roof voxel rules", "Hip roof voxel rules" and "Flat roof voxel rules".
//! A roof spans the overhang-inflated box from `wall_top + 1`, its stairs facing the ridge.

use indexmap::IndexMap;

use super::BlockState;
use super::joins::Compass;
use super::openings::WallSide;

/// Stair id a sloped roof falls back to when its `mat_slot=` binds nothing usable.
pub const STAIR_BASE_ID: &str = "minecraft:spruce_stairs";

/// Planks id a `flat` roof falls back to when it has no `mat_slot=`.
pub const FLAT_BASE_ID: &str = "minecraft:spruce_planks";

/// Whether `id` names a stair: its path, not its namespace, ends in `_stairs`.
#[must_use]
pub fn is_stair(id: &str) -> bool {
    let path = id.rsplit_once(':').map_or(id, |(_, path)| path);
    path.ends_with("_stairs")
}

/// One of the four supported roof kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoofKind {
    /// Two opposing stair slopes meeting at a ridge along the long axis.
    Gable,
    /// Single stair slope rising toward a chosen wall side.
    Shed,
    /// Four-sided stair pyramid, with a ridge on a rectangular footprint.
    Hip,
    /// Single layer of solid planks above the wall top.
    Flat,
}

impl RoofKind {
    /// Every kind, the whole set a `kind=` can name.
    ///
    /// A kind added here needs its `slope_to=` row in `MemberRole::conditional_arguments`.
    pub const ALL: [Self; 4] = [Self::Gable, Self::Shed, Self::Hip, Self::Flat];

    /// The [`RoofKind`] a `kind=` identifier names, or `None`.
    #[must_use]
    pub fn from_ident(name: &str) -> Option<Self> {
        match name {
            "gable" => Some(Self::Gable),
            "shed" => Some(Self::Shed),
            "hip" => Some(Self::Hip),
            "flat" => Some(Self::Flat),
            _ => None,
        }
    }

    /// Every kind name, as a message lists them: `gable, shed, hip, flat`.
    #[must_use]
    pub fn names() -> String {
        Self::ALL
            .iter()
            .map(|kind| kind.name())
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Lowercase kind name, matching the source `kind=` identifier.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Gable => "gable",
            Self::Shed => "shed",
            Self::Hip => "hip",
            Self::Flat => "flat",
        }
    }

    /// Block id this kind paints when no `mat_slot=` binding supplies one.
    #[must_use]
    pub fn base_block_id(self) -> &'static str {
        match self {
            Self::Gable | Self::Shed | Self::Hip => STAIR_BASE_ID,
            Self::Flat => FLAT_BASE_ID,
        }
    }

    /// Whether this kind attaches stair blockstates, and so needs a stair ([`is_stair`]).
    #[must_use]
    pub fn paints_stairs(self) -> bool {
        match self {
            Self::Gable | Self::Shed | Self::Hip => true,
            Self::Flat => false,
        }
    }
}

/// The compass direction a block faces when it faces into the struct from `side`'s wall: opposite the
/// wall's outward normal.
pub(super) fn inward_compass(side: WallSide) -> Compass {
    match side {
        WallSide::Front => Compass::North,
        WallSide::Back => Compass::South,
        WallSide::Left => Compass::East,
        WallSide::Right => Compass::West,
    }
}

/// A stair's `shape` property value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StairShape {
    /// Straight stair.
    Straight,
    /// Inner corner with an extra step on the left of the facing.
    InnerLeft,
    /// Inner corner with an extra step on the right of the facing.
    InnerRight,
    /// Outer corner keeping only the step on the left of the facing.
    OuterLeft,
    /// Outer corner keeping only the step on the right of the facing.
    OuterRight,
}

impl StairShape {
    /// String form used inside a `BlockState.properties["shape"]`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Straight => "straight",
            Self::InnerLeft => "inner_left",
            Self::InnerRight => "inner_right",
            Self::OuterLeft => "outer_left",
            Self::OuterRight => "outer_right",
        }
    }
}

/// The block one cell of a roof holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RoofBlock {
    /// A stair, its lower half filling the cell, that climbs toward `facing`.
    Stair {
        /// The side its step stands on.
        facing: Compass,
        shape: StairShape,
    },
    /// A full block.
    Full,
}

impl RoofBlock {
    /// The stair the game makes of one that climbs toward `facing`, `beside` telling which way a
    /// stair on a side of it climbs: it turns an outer corner on the one ahead of it, or else an
    /// inner one on the one behind it, unless a stair of its own row is in the way.
    pub(super) fn stair_beside(
        facing: Compass,
        beside: impl Fn(Compass) -> Option<Compass>,
    ) -> Self {
        let left = facing.counter_clockwise();
        let turns = |side: Compass, blocked: fn(Compass) -> Compass| {
            let turned = beside(side)?;
            let across = turned == left || turned == left.opposite();
            (across && beside(blocked(turned)) != Some(facing)).then_some(turned == left)
        };
        let shape = match (
            turns(facing, Compass::opposite),
            turns(facing.opposite(), |turned| turned),
        ) {
            (Some(true), _) => StairShape::OuterLeft,
            (Some(false), _) => StairShape::OuterRight,
            (None, Some(true)) => StairShape::InnerLeft,
            (None, Some(false)) => StairShape::InnerRight,
            (None, None) => StairShape::Straight,
        };
        Self::Stair { facing, shape }
    }

    /// Whether it is a stair that climbs toward `way`.
    pub(super) fn climbs_to(self, way: Compass) -> bool {
        matches!(self, Self::Stair { facing, .. } if facing == way)
    }

    /// Whether it leaves no way through its cell from `side`.
    pub(super) fn closes(self, side: Compass) -> bool {
        let Self::Stair { facing, shape } = self else {
            return true;
        };
        let left = facing.counter_clockwise();
        match shape {
            StairShape::InnerLeft if side == left => true,
            StairShape::InnerRight if side == left.opposite() => true,
            StairShape::OuterLeft | StairShape::OuterRight => false,
            _ => side == facing,
        }
    }

    /// Its state, built of the block `id`.
    pub(super) fn state(self, id: &str) -> BlockState {
        match self {
            Self::Stair { facing, shape } => stair_state(id, facing, "bottom", shape),
            Self::Full => BlockState::bare(id),
        }
    }
}

/// Which face of the gable a voxel belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StairFace {
    /// Slope on the short axis's low side, and the one ridge row of an odd span.
    LowSlope,
    /// Slope on the short axis's high side.
    HighSlope,
}

/// Ridge orientation chosen for a roof bounding box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    /// Ridge runs along `x` (slopes face `±z`).
    X,
    /// Ridge runs along `z` (slopes face `±x`).
    Z,
}

/// One stair voxel of a roof surface, tagged with the face it belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoofVoxel<F> {
    /// Grid position `(x, y, z)` to write the stair into.
    pub pos: (u32, u32, u32),
    /// Which face this voxel belongs to.
    pub face: F,
}

/// One stair voxel produced by [`gable_voxels`].
pub type GableVoxel = RoofVoxel<StairFace>;

/// Vertical rise of a gable roof above its wall top, ridge layer included.
#[must_use]
pub fn gable_extra_height(short_span: u32) -> u32 {
    short_span.div_ceil(2).max(1)
}

/// The ridge axis: the longer one, ties to `x` (`spec/compilation` "Gable roof voxel rules").
#[must_use]
pub fn gable_ridge_axis(roof_w: u32, roof_h: u32) -> Axis {
    if roof_w >= roof_h { Axis::X } else { Axis::Z }
}

/// The block of one face of a gable roof.
pub(super) fn gable_block(ridge_axis: Axis, face: StairFace) -> RoofBlock {
    slope(match (ridge_axis, face) {
        (Axis::X, StairFace::LowSlope) => Compass::South,
        (Axis::X, StairFace::HighSlope) => Compass::North,
        (Axis::Z, StairFace::LowSlope) => Compass::East,
        (Axis::Z, StairFace::HighSlope) => Compass::West,
    })
}

/// Every stair voxel of a gable roof over a `roof_w` × `roof_h` box, from `wall_top + 1`.
#[must_use]
pub fn gable_voxels(roof_w: u32, roof_h: u32, wall_top: u32) -> Vec<GableVoxel> {
    let ridge_axis = gable_ridge_axis(roof_w, roof_h);
    let span = match ridge_axis {
        Axis::X => roof_h,
        Axis::Z => roof_w,
    };
    let long_axis_len = match ridge_axis {
        Axis::X => roof_w,
        Axis::Z => roof_h,
    };
    let layers = gable_extra_height(span);

    let mut out: Vec<GableVoxel> = Vec::new();
    for layer in 0..layers {
        let y = wall_top.saturating_add(1).saturating_add(layer);
        let low_index = layer;
        let high_index = span.saturating_sub(1).saturating_sub(layer);
        emit_gable_row(
            &mut out,
            ridge_axis,
            long_axis_len,
            y,
            low_index,
            StairFace::LowSlope,
        );
        if high_index != low_index {
            emit_gable_row(
                &mut out,
                ridge_axis,
                long_axis_len,
                y,
                high_index,
                StairFace::HighSlope,
            );
        }
    }
    out
}

fn emit_gable_row(
    out: &mut Vec<GableVoxel>,
    ridge_axis: Axis,
    long_axis_len: u32,
    y: u32,
    short_index: u32,
    face: StairFace,
) {
    for i in 0..long_axis_len {
        let pos = match ridge_axis {
            Axis::X => (i, y, short_index),
            Axis::Z => (short_index, y, i),
        };
        out.push(GableVoxel { pos, face });
    }
}

/// Vertical rise of a shed roof above its wall top: one layer per voxel of `slope_span`.
#[must_use]
pub fn shed_extra_height(slope_span: u32) -> u32 {
    slope_span.max(1)
}

/// Compass direction the high edge of a shed roof sits on, which its stairs face.
#[must_use]
pub fn shed_high_side(slope_to: WallSide) -> Compass {
    match slope_to {
        WallSide::Front => Compass::South,
        WallSide::Back => Compass::North,
        WallSide::Left => Compass::West,
        WallSide::Right => Compass::East,
    }
}

/// Span of a shed roof along its slope axis: `z` for a front or back high edge, `x` otherwise.
#[must_use]
pub fn shed_slope_span(roof_w: u32, roof_h: u32, slope_to: WallSide) -> u32 {
    match slope_to {
        WallSide::Front | WallSide::Back => roof_h,
        WallSide::Left | WallSide::Right => roof_w,
    }
}

/// The block every cell of a shed roof holds.
pub(super) fn shed_block(slope_to: WallSide) -> RoofBlock {
    slope(shed_high_side(slope_to))
}

/// Every stair voxel of a shed roof whose high edge is on `slope_to`.
#[must_use]
pub fn shed_voxels(
    roof_w: u32,
    roof_h: u32,
    wall_top: u32,
    slope_to: WallSide,
) -> Vec<(u32, u32, u32)> {
    let mut out: Vec<(u32, u32, u32)> = Vec::new();
    let slope_span = shed_slope_span(roof_w, roof_h, slope_to);
    let (perp_span, axis_is_z) = match slope_to {
        WallSide::Front | WallSide::Back => (roof_w, true),
        WallSide::Left | WallSide::Right => (roof_h, false),
    };
    let layers = shed_extra_height(slope_span);
    let high_on_max = matches!(slope_to, WallSide::Front | WallSide::Right);
    for layer in 0..layers {
        let y = wall_top.saturating_add(1).saturating_add(layer);
        let slope_index = if high_on_max {
            layer
        } else {
            slope_span.saturating_sub(1).saturating_sub(layer)
        };
        for i in 0..perp_span {
            out.push(if axis_is_z {
                (i, y, slope_index)
            } else {
                (slope_index, y, i)
            });
        }
    }
    out
}

/// Which part of a hip roof a voxel belongs to: a side or corner of an inset frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HipFace {
    /// North-side slope row (`z = layer`), `facing=south`.
    SlopeNorth,
    /// South-side slope row (`z = roof_h - 1 - layer`), `facing=north`.
    SlopeSouth,
    /// West-side slope column (`x = layer`), `facing=east`.
    SlopeWest,
    /// East-side slope column (`x = roof_w - 1 - layer`), `facing=west`.
    SlopeEast,
    /// North-west corner — `facing=south`, `shape=outer_left`.
    CornerNorthWest,
    /// North-east corner — `facing=south`, `shape=outer_right`.
    CornerNorthEast,
    /// South-west corner — `facing=north`, `shape=outer_right`.
    CornerSouthWest,
    /// South-east corner — `facing=north`, `shape=outer_left`.
    CornerSouthEast,
}

/// One stair voxel produced by [`hip_voxels`].
pub type HipVoxel = RoofVoxel<HipFace>;

/// Vertical rise of a hip roof above its wall top, as a gable's over the short span.
#[must_use]
pub fn hip_extra_height(roof_w: u32, roof_h: u32) -> u32 {
    gable_extra_height(roof_w.min(roof_h))
}

/// The block of one face of a hip roof.
pub(super) fn hip_block(face: HipFace) -> RoofBlock {
    let (facing, shape) = match face {
        HipFace::SlopeNorth => (Compass::South, StairShape::Straight),
        HipFace::SlopeSouth => (Compass::North, StairShape::Straight),
        HipFace::SlopeWest => (Compass::East, StairShape::Straight),
        HipFace::SlopeEast => (Compass::West, StairShape::Straight),
        HipFace::CornerNorthWest => (Compass::South, StairShape::OuterLeft),
        HipFace::CornerNorthEast => (Compass::South, StairShape::OuterRight),
        HipFace::CornerSouthWest => (Compass::North, StairShape::OuterRight),
        HipFace::CornerSouthEast => (Compass::North, StairShape::OuterLeft),
    };
    RoofBlock::Stair { facing, shape }
}

/// Every stair voxel of a hip roof: an inset frame per layer, except that the top layer of a roof
/// more than one course high is its inset rectangle faced as a gable's top layer.
#[must_use]
pub fn hip_voxels(roof_w: u32, roof_h: u32, wall_top: u32) -> Vec<HipVoxel> {
    let layers = hip_extra_height(roof_w, roof_h);
    let ridge_axis = gable_ridge_axis(roof_w, roof_h);
    let mut out: Vec<HipVoxel> = Vec::new();
    for layer in 0..layers {
        let y = wall_top.saturating_add(1).saturating_add(layer);
        let is_ridge = layer > 0 && layer + 1 == layers;

        let lo_x = layer;
        let hi_x = roof_w.saturating_sub(1).saturating_sub(layer);
        let lo_z = layer;
        let hi_z = roof_h.saturating_sub(1).saturating_sub(layer);
        if lo_x > hi_x || lo_z > hi_z {
            // Unreachable for non-zero dims under `hip_extra_height`.
            continue;
        }

        if !is_ridge {
            emit_hip_frame(&mut out, lo_x, hi_x, lo_z, hi_z, y);
            continue;
        }

        // Straight to its ends: a corner shape beside a row of one facing is undone by the game.
        let ((along_lo, along_hi), (across_lo, across_hi), low_face, high_face) = match ridge_axis {
            Axis::X => (
                (lo_x, hi_x),
                (lo_z, hi_z),
                HipFace::SlopeNorth,
                HipFace::SlopeSouth,
            ),
            Axis::Z => (
                (lo_z, hi_z),
                (lo_x, hi_x),
                HipFace::SlopeWest,
                HipFace::SlopeEast,
            ),
        };
        for along in along_lo..=along_hi {
            for across in across_lo..=across_hi {
                let face = if across == across_lo {
                    low_face
                } else {
                    high_face
                };
                let pos = match ridge_axis {
                    Axis::X => (along, y, across),
                    Axis::Z => (across, y, along),
                };
                out.push(HipVoxel { pos, face });
            }
        }
    }
    out
}

fn emit_hip_frame(out: &mut Vec<HipVoxel>, lo_x: u32, hi_x: u32, lo_z: u32, hi_z: u32, y: u32) {
    // No position is emitted twice, even for a collapsed frame: lowering reports a cell written
    // twice as a conflict.
    out.push(HipVoxel {
        pos: (lo_x, y, lo_z),
        face: HipFace::CornerNorthWest,
    });
    if hi_x > lo_x {
        out.push(HipVoxel {
            pos: (hi_x, y, lo_z),
            face: HipFace::CornerNorthEast,
        });
    }
    if hi_z > lo_z {
        out.push(HipVoxel {
            pos: (lo_x, y, hi_z),
            face: HipFace::CornerSouthWest,
        });
    }
    if hi_x > lo_x && hi_z > lo_z {
        out.push(HipVoxel {
            pos: (hi_x, y, hi_z),
            face: HipFace::CornerSouthEast,
        });
    }
    if hi_x >= lo_x + 2 {
        for x in (lo_x + 1)..hi_x {
            out.push(HipVoxel {
                pos: (x, y, lo_z),
                face: HipFace::SlopeNorth,
            });
            if hi_z > lo_z {
                out.push(HipVoxel {
                    pos: (x, y, hi_z),
                    face: HipFace::SlopeSouth,
                });
            }
        }
    }
    if hi_z >= lo_z + 2 {
        for z in (lo_z + 1)..hi_z {
            out.push(HipVoxel {
                pos: (lo_x, y, z),
                face: HipFace::SlopeWest,
            });
            if hi_x > lo_x {
                out.push(HipVoxel {
                    pos: (hi_x, y, z),
                    face: HipFace::SlopeEast,
                });
            }
        }
    }
}

/// Vertical rise of a flat roof above its wall top: one solid layer.
#[must_use]
pub const fn flat_extra_height() -> u32 {
    1
}

/// Every voxel of a flat roof's deck: the whole inflated box at `y = wall_top + 1`.
#[must_use]
pub fn flat_voxels(roof_w: u32, roof_h: u32, wall_top: u32) -> Vec<(u32, u32, u32)> {
    let y = wall_top.saturating_add(1);
    let mut out: Vec<(u32, u32, u32)> = Vec::with_capacity((roof_w as usize) * (roof_h as usize));
    for z in 0..roof_h {
        for x in 0..roof_w {
            out.push((x, y, z));
        }
    }
    out
}

/// The stair of a slope that climbs toward `facing`.
fn slope(facing: Compass) -> RoofBlock {
    RoofBlock::Stair {
        facing,
        shape: StairShape::Straight,
    }
}

/// A stair [`BlockState`], its properties in name order as a parsed state literal's are.
pub(super) fn stair_state(id: &str, facing: Compass, half: &str, shape: StairShape) -> BlockState {
    let mut properties: IndexMap<String, String> = IndexMap::new();
    properties.insert("facing".to_owned(), facing.as_str().to_owned());
    properties.insert("half".to_owned(), half.to_owned());
    properties.insert("shape".to_owned(), shape.as_str().to_owned());
    BlockState {
        id: id.to_owned(),
        properties,
    }
}

#[cfg(test)]
mod tests;

//! The cells a `roof` draws and the block each holds.

use crate::intent::Member;

use crate::block_array::geometry::{Cell, Plot};
use crate::block_array::roof::{
    RoofBlock, RoofKind, flat_voxels, gable_block, gable_ridge_axis, gable_voxels, hip_block,
    hip_voxels, shed_block, shed_voxels,
};

use super::roof_kind::{roof_draws, slope_to_of};

/// Where the roofs of a section are drawn.
#[derive(Debug, Clone, Copy)]
pub(super) struct RoofSeat {
    /// The columns the section stands on, in the block array.
    pub(super) footprint: Plot,
    /// How many columns the roofs reach past the footprint.
    pub(super) overhang: u32,
    /// The row they seat on.
    pub(super) row: u32,
}

impl RoofSeat {
    /// The width and depth of the box a roof spans.
    pub(super) fn size(self) -> (u32, u32) {
        let ring = self.overhang.saturating_mul(2);
        let Plot { w, h, .. } = self.footprint;
        (w.saturating_add(ring), h.saturating_add(ring))
    }
}

/// Each cell the roof `member` draws on `seat`, with the block it holds, or `None` when it draws
/// nothing.
pub(super) fn roof_cells(member: &Member, seat: RoofSeat) -> Option<Vec<(Cell, RoofBlock)>> {
    let (w, h) = seat.size();
    let drawn: Vec<(Cell, RoofBlock)> = match roof_draws(member)? {
        RoofKind::Gable => {
            let ridge_axis = gable_ridge_axis(w, h);
            let voxels = gable_voxels(w, h, seat.row).into_iter();
            voxels
                .map(|voxel| (voxel.pos, gable_block(ridge_axis, voxel.face)))
                .collect()
        }
        RoofKind::Shed => {
            let slope_to = slope_to_of(member)?;
            let cells = shed_voxels(w, h, seat.row, slope_to).into_iter();
            cells.map(|cell| (cell, shed_block(slope_to))).collect()
        }
        RoofKind::Hip => {
            let voxels = hip_voxels(w, h, seat.row).into_iter();
            voxels
                .map(|voxel| (voxel.pos, hip_block(voxel.face)))
                .collect()
        }
        RoofKind::Flat => {
            let cells = flat_voxels(w, h, seat.row).into_iter();
            cells.map(|cell| (cell, RoofBlock::Full)).collect()
        }
    };
    let (low_x, low_z) = seat.footprint.low;
    let (low_x, low_z) = (low_x - seat.overhang, low_z - seat.overhang);
    Some(
        drawn
            .into_iter()
            .map(|((x, y, z), block)| ((low_x + x, y, low_z + z), block))
            .collect(),
    )
}

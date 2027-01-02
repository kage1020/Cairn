//! Laying the `frame=` a theme binds on a `door` or `window` round the openings it cut
//! (`spec/materials-themes` "Selector bindings").

use crate::block_array::BlockState;

use super::canvas::{Canvas, LazySlot, ScopePalette};
use super::members::{Contexts, StructCtx};
use super::opened_wall::{Masonry, OpenedWall};

/// One rectangle an opening cut, in the columns and rows of its wall.
#[derive(Debug, Clone, Copy)]
pub(super) struct Cut {
    pub(super) wall: OpenedWall,
    pub(super) offset: u32,
    pub(super) y_start: u32,
    pub(super) width: u32,
    pub(super) height: u32,
}

impl Cut {
    /// Whether wall-local `(u, v)` lies inside the rectangle.
    fn holds(self, u: u32, v: u32) -> bool {
        (self.offset..self.offset.saturating_add(self.width)).contains(&u)
            && (self.y_start..self.y_start.saturating_add(self.height)).contains(&v)
    }

    /// The cells one step round the rectangle, in the wall course that holds it and off the
    /// columns its wall shares with another.
    fn ring(self, ctx: &StructCtx<'_>) -> Vec<(u32, u32, u32)> {
        let Some((bottom, top)) = self.wall.course_at(self.y_start, ctx) else {
            return Vec::new();
        };
        let own = self.wall.own_columns(ctx);
        let last_row = self.y_start.saturating_add(self.height.saturating_sub(1));
        let rows = self.y_start.saturating_sub(1).max(bottom)..=last_row.saturating_add(1).min(top);
        let columns = self.offset.saturating_sub(1)..=self.offset.saturating_add(self.width);
        rows.flat_map(|v| columns.clone().map(move |u| (u, v)))
            .filter(|&(u, v)| own.contains(&u) && !self.holds(u, v))
            .filter_map(|(u, v)| self.wall.cell(u, v, ctx))
            .collect()
    }
}

/// The frame a `door` or `window` binds, with the openings it cut.
pub(super) struct Frame {
    /// The member's index in the flattened paint list.
    member: u32,
    slot: LazySlot,
    cuts: Vec<Cut>,
}

impl Frame {
    pub(super) fn new(member: u32, state: BlockState, cuts: Vec<Cut>) -> Self {
        Self {
            member,
            slot: LazySlot::new(state),
            cuts,
        }
    }
}

/// Lay each of `frames`, in paint-list order, on the cells of the ring round its openings that
/// their wall held once every opening was cut.
pub(super) fn lay_frames(
    frames: Vec<Frame>,
    masonry: &Masonry,
    contexts: &Contexts<'_>,
    palette: &mut ScopePalette,
    canvas: &mut Canvas,
) {
    // Read before any is laid, as a frame takes the cells it is laid on from their wall.
    let rings: Vec<Vec<_>> = frames
        .iter()
        .map(|frame| {
            let ctx = contexts.of(frame.member);
            let of_wall = |cut: &Cut, cell| {
                canvas
                    .owner_at(cell)
                    .is_some_and(|owner| cut.wall.is_built_by(owner, masonry))
            };
            frame
                .cuts
                .iter()
                .flat_map(|cut| {
                    let ring = cut.ring(ctx).into_iter();
                    ring.filter(move |&cell| of_wall(cut, cell))
                })
                .collect()
        })
        .collect();
    for (mut frame, ring) in frames.into_iter().zip(rings) {
        let mut member_canvas = canvas.for_frame(frame.member);
        for cell in ring {
            member_canvas.paint(cell, || frame.slot.intern(palette));
        }
    }
}

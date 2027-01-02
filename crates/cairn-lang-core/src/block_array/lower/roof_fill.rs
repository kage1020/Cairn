//! Painting a `roof` member.

use std::convert::Infallible;

use crate::diagnostic::Diagnostic;
use crate::intent::Member;

use crate::block_array::PaletteIndex;
use crate::block_array::args::diag_invalid_member;
use crate::block_array::geometry::{Cell, Declared};
use crate::block_array::joins::Face;
use crate::block_array::roof::RoofBlock;

use super::canvas::{MemberCanvas, ScopePalette};
use super::geometry_material::{Family, GeometryMemberDescription, geometry_material_id};
use super::members::{MemberState, StructCtx, resolve_member_state};
use super::roof_cells::roof_cells;
use super::roof_kind::{roof_draws, roof_line_refused, roof_rise};

pub(super) fn fill_roof(
    member: &Member,
    ctx: &StructCtx<'_>,
    palette: &mut ScopePalette,
    canvas: &mut MemberCanvas<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    // A roof its own line refuses draws nothing, so its material is never resolved.
    if roof_line_refused(member, diagnostics) {
        return;
    }
    let seat = ctx.roof_seat();
    let (roof_w, roof_h) = seat.size();
    let (Some(kind), Some(rise), Some(cells)) = (
        roof_draws(member),
        roof_rise(member, roof_w, roof_h),
        roof_cells(member, seat),
    ) else {
        debug_assert!(false, "a roof its line does not refuse draws");
        return;
    };
    let resolved = match resolve_member_state(
        member,
        ctx.scope,
        ctx.registry,
        diagnostics,
        ctx.theme_missing,
    ) {
        MemberState::Bound(state) => Some(state),
        MemberState::Unbound => None,
        MemberState::Refused => return,
    };
    let Ok(base_id) = geometry_material_id(
        member,
        ctx,
        resolved.as_ref(),
        || Ok::<_, Infallible>(kind.base_block_id().to_owned()),
        &GeometryMemberDescription {
            subject: format!("`{}` roof", kind.name()),
            states_from: "the geometry",
            requires: kind.paints_stairs().then_some(Family::Stair),
        },
        diagnostics,
    );

    let kept: Vec<(Cell, RoofBlock, RoofBlock)> = cells
        .iter()
        .filter_map(|&(cell, drawn)| {
            let block = ctx.hulls.roofed_with(ctx.index, cell, drawn)?;
            Some((cell, drawn, block))
        })
        .collect();
    if kept.is_empty()
        && cells
            .iter()
            .any(|&(cell, _)| !ctx.hulls.keeps_roof(ctx.index, cell))
    {
        diagnostics.push(nothing_left(member));
        return;
    }
    canvas.declare(Declared::boxed(
        ctx.footprint_box(seat.row.saturating_add(1), seat.row.saturating_add(rise)),
        Some(Face::Up),
    ));
    let mut claimed: Vec<(RoofBlock, PaletteIndex)> = Vec::new();
    for (cell, drawn, block) in kept {
        canvas.paint(cell, || {
            if let Some(&(_, idx)) = claimed.iter().find(|(seen, _)| *seen == block) {
                return idx;
            }
            // A cell no stair closes, under a roof with no full block of its own.
            let filled = (block == RoofBlock::Full && drawn != block)
                .then(|| ctx.hulls.masonry(ctx.index))
                .flatten();
            let idx = palette.intern(filled.cloned().unwrap_or_else(|| block.state(&base_id)));
            claimed.push((block, idx));
            idx
        });
    }
}

/// The refusal of a roof whose every cell another section of the body keeps.
fn nothing_left(member: &Member) -> Diagnostic {
    diag_invalid_member(
        member,
        "none of this roof is built: the rooms, walls and floors of the body's other levels take \
         every cell it draws"
            .to_owned(),
        vec![
            "remove it, or give it an `overhang=` that reaches past the walls that stand on it"
                .to_owned(),
        ],
    )
}

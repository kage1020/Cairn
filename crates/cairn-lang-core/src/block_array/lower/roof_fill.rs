//! Painting a `roof` member, and the cells one draws.

use std::convert::Infallible;

use crate::diagnostic::Diagnostic;
use crate::intent::Member;

use crate::block_array::geometry::{Cell, Declared};
use crate::block_array::joins::Face;
use crate::block_array::openings::WallSide;
use crate::block_array::roof::{
    GableVoxel, HipVoxel, RoofKind, RoofVoxel, ShedVoxel, flat_block_state, flat_voxels,
    gable_ridge_axis, gable_stair_state, gable_voxels, hip_stair_state, hip_voxels,
    shed_stair_state, shed_voxels,
};
use crate::block_array::{BlockState, PaletteIndex};

use super::canvas::{MemberCanvas, ScopePalette};
use super::geometry_material::{Family, GeometryMemberDescription, geometry_material_id};
use super::members::{MemberState, StructCtx, resolve_member_state};
use super::roof_kind::{roof_draws, roof_line_refused, roof_rise, slope_to_of};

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
    let (Some(kind), Some(rise), Some(drawn)) = (
        roof_draws(member),
        roof_rise(member, ctx.dims.x, ctx.dims.z),
        Drawn::of(member, ctx),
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

    let (roof_w, roof_h, wall_top) = (ctx.dims.x, ctx.dims.z, ctx.wall_top);
    canvas.declare(Declared::boxed(
        ctx.footprint_box(wall_top.saturating_add(1), wall_top.saturating_add(rise)),
        Some(Face::Up),
    ));
    match drawn {
        Drawn::Gable(voxels) => {
            let ridge_axis = gable_ridge_axis(roof_w, roof_h);
            paint_roof(
                voxels,
                |face| gable_stair_state(ridge_axis, face),
                &base_id,
                palette,
                canvas,
            );
        }
        Drawn::Shed(voxels, slope_to) => paint_roof(
            voxels,
            |face| shed_stair_state(slope_to, face),
            &base_id,
            palette,
            canvas,
        ),
        Drawn::Hip(voxels) => {
            // Hip takes gable's ridge rule (`spec/compilation` "Hip roof voxel rules").
            let ridge_axis = gable_ridge_axis(roof_w, roof_h);
            paint_roof(
                voxels,
                |face| hip_stair_state(ridge_axis, face),
                &base_id,
                palette,
                canvas,
            );
        }
        // A deck is one material, so its voxels share the one face `()`.
        Drawn::Flat(cells) => paint_roof(
            cells.into_iter().map(|pos| RoofVoxel { pos, face: () }),
            |()| flat_block_state(),
            &base_id,
            palette,
            canvas,
        ),
    }
}

/// The voxels a roof that draws paints, by its kind.
enum Drawn {
    Gable(Vec<GableVoxel>),
    /// With the wall its slope rises toward.
    Shed(Vec<ShedVoxel>, WallSide),
    Hip(Vec<HipVoxel>),
    Flat(Vec<Cell>),
}

impl Drawn {
    /// The voxels `member` draws over the body of `ctx`, or `None` when it draws nothing.
    fn of(member: &Member, ctx: &StructCtx<'_>) -> Option<Self> {
        let (roof_w, roof_h, wall_top) = (ctx.dims.x, ctx.dims.z, ctx.wall_top);
        Some(match roof_draws(member)? {
            RoofKind::Gable => Self::Gable(gable_voxels(roof_w, roof_h, wall_top)),
            RoofKind::Shed => {
                let slope_to = slope_to_of(member)?;
                Self::Shed(shed_voxels(roof_w, roof_h, wall_top, slope_to), slope_to)
            }
            RoofKind::Hip => Self::Hip(hip_voxels(roof_w, roof_h, wall_top)),
            RoofKind::Flat => Self::Flat(flat_voxels(roof_w, roof_h, wall_top)),
        })
    }

    fn cells(self) -> Vec<Cell> {
        fn positions<F>(voxels: Vec<RoofVoxel<F>>) -> Vec<Cell> {
            voxels.into_iter().map(|voxel| voxel.pos).collect()
        }
        match self {
            Self::Gable(voxels) => positions(voxels),
            Self::Shed(voxels, _) => positions(voxels),
            Self::Hip(voxels) => positions(voxels),
            Self::Flat(cells) => cells,
        }
    }
}

/// The cells the roof `member` draws over the body of `ctx`: none when it draws nothing.
pub(super) fn roof_cells(member: &Member, ctx: &StructCtx<'_>) -> Vec<Cell> {
    match Drawn::of(member, ctx) {
        Some(drawn) if !material_refused(member, ctx) => drawn.cells(),
        _ => Vec::new(),
    }
}

/// Whether the pinned target refuses the material of the roof `member`, which then is not built.
fn material_refused(member: &Member, ctx: &StructCtx<'_>) -> bool {
    let mut reported_where_the_roof_is_painted = Vec::new();
    let state = resolve_member_state(
        member,
        ctx.scope,
        ctx.registry,
        &mut reported_where_the_roof_is_painted,
        ctx.theme_missing,
    );
    matches!(state, MemberState::Refused)
}

/// Paint a roof's voxels, interning each face's state under `base_id` on first use only.
fn paint_roof<F: Copy + PartialEq>(
    voxels: impl IntoIterator<Item = RoofVoxel<F>>,
    state_of: impl Fn(F) -> BlockState,
    base_id: &str,
    palette: &mut ScopePalette,
    canvas: &mut MemberCanvas<'_>,
) {
    let mut claimed: Vec<(F, PaletteIndex)> = Vec::new();
    for RoofVoxel { pos, face } in voxels {
        canvas.paint(pos, || {
            if let Some(&(_, idx)) = claimed.iter().find(|(seen, _)| *seen == face) {
                return idx;
            }
            let mut state = state_of(face);
            base_id.clone_into(&mut state.id);
            let idx = palette.intern(state);
            claimed.push((face, idx));
            idx
        });
    }
}

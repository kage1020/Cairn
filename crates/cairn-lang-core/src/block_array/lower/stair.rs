//! Painting an eave `stair` member.

use std::convert::Infallible;

use crate::ast::ValueKind;
use crate::diagnostic::Diagnostic;
use crate::intent::Member;

use crate::block_array::args::{
    NonNegRead, diag_deferred_member_noted, diag_invalid_member, ident_or_ignore,
    nonneg_int_or_refuse,
};
use crate::block_array::geometry::{Cell, Declared, outer_face};
use crate::block_array::openings::WallSide;
use crate::block_array::roof::{
    STAIR_BASE_ID, StairShape, inward_compass, shed_high_side, stair_state,
};
use crate::block_array::{Bbox, Compass};

use super::canvas::{MemberCanvas, ScopePalette};
use super::geometry_material::{Family, GeometryMemberDescription, geometry_material_id};
use super::members::{
    MemberState, StructCtx, resolve_member_state, side_name, unplaced_walls_note,
};
use super::waterlogged::{
    WrittenWaterlogged, keep_waterlogged, read_waterlogged, waterlogged_state,
};

/// The `shape=` values an eave stair takes, in the order Minecraft lists a stair's shapes.
const STAIR_SHAPES: [&str; 5] = [
    "straight",
    "inner_left",
    "inner_right",
    "outer_left",
    "outer_right",
];

/// The note on a stair refused for its `kind=`, naming the one kind there is.
const STAIR_KINDS: &str = "write `kind=stairs`, the one stair kind: a band of stairs in the \
                           overhang outside a wall; steps up to the next `level` are a \
                           `staircase`";

/// Paint a `stair kind=stairs` member as a band of stairs in the overhang outside a wall.
pub(super) fn fill_stair(
    member: &Member,
    y_offset: u32,
    ctx: &StructCtx<'_>,
    palette: &mut ScopePalette,
    canvas: &mut MemberCanvas<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    // Read before anything can refuse the stair, so every unreadable state is reported now.
    let mut unread = Vec::new();
    let mut ident = |key: &'static str, expected: &'static str, default: &'static str| {
        ident_or_ignore(member, key, expected).unwrap_or_else(|argument| {
            unread.push((argument, default));
            None
        })
    };
    let facing = ident("facing", "`out` or `in`", "out");
    let half = ident("half", "`top` or `bottom`", "top");
    let shape = ident(
        "shape",
        "`straight`, `inner_left`, `inner_right`, `outer_left`, or `outer_right`",
        "straight",
    );
    let waterlogged = read_waterlogged(member).unwrap_or_else(|argument| {
        unread.push((argument, "auto"));
        None
    });
    let states = EaveStates {
        facing,
        half,
        shape,
        waterlogged,
    };
    let built = draw_eave_band(member, states, y_offset, ctx, palette, canvas, diagnostics);
    for (argument, default) in unread {
        let consequence = if built {
            format!(
                "the stair is built with the default `{}={default}`",
                argument.key
            )
        } else {
            "this stair is not built either way — see the finding on the same line".to_owned()
        };
        diagnostics.push(argument.report(&consequence));
    }
}

/// The eave's `facing`, `half`, `shape` and `waterlogged` as written; `None` takes the default.
#[derive(Debug, Clone, Copy)]
struct EaveStates<'m> {
    facing: Option<&'m str>,
    half: Option<&'m str>,
    shape: Option<&'m str>,
    waterlogged: Option<WrittenWaterlogged<'m>>,
}

/// [`fill_stair`]'s refusals and paint; whether the band was drawn.
fn draw_eave_band(
    member: &Member,
    states: EaveStates<'_>,
    y_offset: u32,
    ctx: &StructCtx<'_>,
    palette: &mut ScopePalette,
    canvas: &mut MemberCanvas<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) -> bool {
    if !eave_kind_is_stairs(member, diagnostics) {
        return false;
    }
    let Some(side) = side_of(member, diagnostics) else {
        return false;
    };
    let Some((facing, half, shape)) = states.block_states(member, side, diagnostics) else {
        return false;
    };
    let waterlogged = match waterlogged_state(member, states.waterlogged) {
        Ok(kept) => kept,
        Err(refusal) => {
            diagnostics.push(*refusal);
            return false;
        }
    };
    let Some(y_world) = eave_row(member, side, y_offset, ctx, diagnostics) else {
        return false;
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
        MemberState::Refused => return false,
    };
    let band = eave_band(side, y_world, ctx);
    let Some(&anchor) = band.first() else {
        diagnostics.push(no_room_outside(member, side));
        return false;
    };
    let Ok(stair_id) = geometry_material_id(
        member,
        ctx,
        resolved.as_ref(),
        || Ok::<_, Infallible>(STAIR_BASE_ID.to_owned()),
        &GeometryMemberDescription {
            subject: "eave `stair`".to_owned(),
            states_from: "its own arguments",
            // `eave_kind_is_stairs` has refused any other `kind=`.
            requires: Some(Family::Stair),
        },
        diagnostics,
    );
    let mut state = stair_state(&stair_id, facing, half, shape);
    keep_waterlogged(&mut state.properties, waterlogged);
    let idx = palette.intern(state);
    canvas.declare(Declared {
        anchor,
        bbox: Bbox::around(band.iter().copied()).unwrap_or(Bbox::cell(anchor)),
        host_face: Some(outer_face(side)),
    });
    for cell in band {
        canvas.paint(cell, || idx);
    }
    true
}

/// Whether the stair's `kind=` is `stairs`, refusing any other with an `E_INVALID_MEMBER`.
fn eave_kind_is_stairs(member: &Member, diagnostics: &mut Vec<Diagnostic>) -> bool {
    let primary = match member.arguments.get("kind") {
        None => "stair has no `kind=`, so nothing says what it builds".to_owned(),
        Some(raw) => match &raw.value.kind {
            ValueKind::Ident(kind) if kind == "stairs" => return true,
            ValueKind::Ident(kind) => format!("unknown stair `kind={kind}`"),
            _ => format!(
                "stair `kind=` must be an identifier, not {}",
                raw.value.describe(),
            ),
        },
    };
    diagnostics.push(diag_invalid_member(
        member,
        primary,
        vec![STAIR_KINDS.to_owned()],
    ));
    false
}

impl EaveStates<'_> {
    /// The `facing`, `half` and `shape` the band carries on `side`, or `None` after a refusal.
    fn block_states(
        self,
        member: &Member,
        side: WallSide,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Option<(Compass, &'static str, StairShape)> {
        let mut refuse = |key: &str, other: &str, values: &[&str]| {
            diagnostics.push(diag_invalid_member(
                member,
                format!("unknown stair `{key}={other}`"),
                vec![format!("`{key}=` takes one of {}", values.join(", "))],
            ));
        };
        let half = match self.half {
            Some("top") | None => "top",
            Some("bottom") => "bottom",
            Some(other) => {
                refuse("half", other, &["top", "bottom"]);
                return None;
            }
        };
        let facing = match self.facing {
            Some("out") | None => shed_high_side(side),
            Some("in") => inward_compass(side),
            Some(other) => {
                refuse("facing", other, &["out", "in"]);
                return None;
            }
        };
        let shape = match self.shape {
            Some("straight") | None => StairShape::Straight,
            Some("inner_left") => StairShape::InnerLeft,
            Some("inner_right") => StairShape::InnerRight,
            Some("outer_left") => StairShape::OuterLeft,
            Some("outer_right") => StairShape::OuterRight,
            Some(other) => {
                refuse("shape", other, &STAIR_SHAPES);
                return None;
            }
        };
        Some((facing, half, shape))
    }
}

/// The row an eave band lands on, or `None` after the finding that refuses the stair.
///
/// The stair's own line is asked against the struct as written first, so its fault is an error
/// even when a `roof` or `walls` member that would have held it paints nothing too.
fn eave_row(
    member: &Member,
    side: WallSide,
    y_offset: u32,
    ctx: &StructCtx<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<u32> {
    let y_local = match nonneg_int_or_refuse(member, "y", diagnostics) {
        NonNegRead::Valid(v) => v,
        NonNegRead::Absent => 0,
        NonNegRead::Refused => return None,
    };
    let y_world = y_local.saturating_add(y_offset);
    let written = &ctx.written;
    if ctx.written_room(side) == 0 {
        diagnostics.push(diag_invalid_member(
            member,
            "eave `stair` has no overhang to sit in: no roof on this struct has an `overhang=` of at least 1".to_owned(),
            vec![
                format!(
                    "an eave band sits one voxel outside the wall, in the ring a roof's \
                     `overhang=` adds; give a `roof` in {} an `overhang=` of at least 1",
                    ctx.roof_home(),
                ),
            ],
        ));
        return None;
    }
    let above_written = y_world >= written.height;
    if above_written && !written.unplaced_walls && y_world >= written.reach {
        diagnostics.push(above_the_struct(member, y_world, ctx));
        return None;
    }
    let past_the_struct = || past_the_struct(y_world, ctx);
    let deferral = if above_written && written.unplaced_walls {
        Some((
            past_the_struct(),
            unplaced_walls_note("this row", "the stair is built"),
        ))
    } else if above_written {
        Some((past_the_struct(), ROOF_SHAPE_UNREAD.to_owned()))
    } else if ctx.room(side) == 0 {
        // The overhang a roof draws, not the `overhang=` written: a roof that draws nothing gives
        // none.
        Some((
            "eave `stair` has no overhang to sit in: the roof written with an `overhang=` draws \
             nothing"
                .to_owned(),
            "the stair is built once that roof draws".to_owned(),
        ))
    } else if y_world >= ctx.dims.y {
        Some((
            past_the_struct(),
            ctx.shortfall().note("this row", "the stair is built"),
        ))
    } else {
        None
    };
    if let Some((primary, note)) = deferral {
        diagnostics.push(diag_deferred_member_noted(member, &primary, &note));
        return None;
    }
    Some(y_world)
}

/// The note on a stair deferred to a row only a roof whose shape does not read may rise to.
const ROOF_SHAPE_UNREAD: &str = "a `roof` whose `kind=` or `slope_to=` does not read may rise to \
                                 this row; the stair is built once that roof draws";

/// The primary of a stair whose row is at or above `dims.y`.
fn past_the_struct(y_world: u32, ctx: &StructCtx<'_>) -> String {
    format!(
        "stair y={y_world} does not fit in the struct (dims.y={})",
        ctx.dims.y
    )
}

/// The refusal of a stair at `y_world`, above every row the struct as written reaches.
fn above_the_struct(member: &Member, y_world: u32, ctx: &StructCtx<'_>) -> Diagnostic {
    let written_top = ctx.written.height.saturating_sub(1);
    let mut notes = vec![format!("the struct's top row is {written_top}")];
    notes.extend(ctx.unread_roof_note());
    let built = ctx.dims.y;
    if built <= written_top {
        let rows = if built == written_top {
            format!("row {built} waits")
        } else {
            format!("rows {built} to {written_top} wait")
        };
        notes.push(format!("{rows} on {}", ctx.shortfall().members()));
    }
    notes.push(format!(
        "lower the stair or its `level`, or {} to reach its row",
        ctx.raise(),
    ));
    diag_invalid_member(member, past_the_struct(y_world, ctx), notes)
}

/// The cells along the `side` wall at `y_world`, one voxel out in the overhang column, that no other
/// section of the body reaches.
fn eave_band(side: WallSide, y_world: u32, ctx: &StructCtx<'_>) -> Vec<Cell> {
    (0..ctx.footprint.wall_length(side))
        .filter_map(|u| {
            let Some((wx, _wy, wz)) = ctx.wall_cell(side, u, y_world) else {
                // INVARIANT(wall-grid-validated): `u` is on the wall; `eave_row` checked `y_world`.
                debug_assert!(
                    false,
                    "eave stair cell u={u} y={y_world} on the {} wall is outside the wall grid; \
                     the band's `u < wall_length` / `y_world < dims.y` checks stopped agreeing \
                     with `StructCtx::wall_cell`",
                    side_name(side),
                );
                return None;
            };
            let (x, z) = shift_outward(side, wx, wz);
            Some((x, y_world, z))
        })
        .filter(|&cell| ctx.hulls.leaves_clear(ctx.index, cell))
        .collect()
}

/// The refusal of a stair every cell of whose band another section of the body reaches.
fn no_room_outside(member: &Member, side: WallSide) -> Diagnostic {
    let name = side_name(side);
    diag_invalid_member(
        member,
        format!(
            "eave `stair` has no cell to sit in: the body's other levels take every cell along the \
             {name} wall on its row"
        ),
        vec!["name a `side=` that stands clear of them, or move the stair with `y=`".to_owned()],
    )
}

/// Shift a wall voxel's `(x, z)` one voxel along the wall's outward normal.
pub(super) fn shift_outward(side: WallSide, x: u32, z: u32) -> (u32, u32) {
    let (dx, dz) = side.outward_normal();
    (x.saturating_add_signed(dx), z.saturating_add_signed(dz))
}

/// The wall the eave stair `member` runs along, or `None` after the finding that refuses its
/// `side=`.
fn side_of(member: &Member, diagnostics: &mut Vec<Diagnostic>) -> Option<WallSide> {
    let Some(raw) = member.ident_value("side") else {
        let reason = match member.written("side") {
            Some(written) => format!(
                "`side=` must be one of front, back, left, right, not {}",
                written.value.describe(),
            ),
            None => "missing `side=` (expected one of front, back, left, right)".to_owned(),
        };
        diagnostics.push(diag_invalid_member(member, reason, Vec::new()));
        return None;
    };
    if let Some(side) = WallSide::from_ident(raw) {
        return Some(side);
    }
    diagnostics.push(diag_invalid_member(
        member,
        format!("unknown `side={raw}` (expected one of front, back, left, right)"),
        Vec::new(),
    ));
    None
}

//! Painting a `walls` member: its `height=` rows, and with `to_roof=true` the rows between them
//! and the roof (`spec/compilation` "Gable roof voxel rules").

use std::collections::HashMap;

use crate::ast::ValueKind;
use crate::diagnostic::{Diagnostic, DiagnosticCode, DiagnosticNote};
use crate::intent::{BindingKey, Member};

use crate::block_array::args::{
    CHANGING_RELEASE, deprecated, diag_invalid_member, member_or_slot_span, read_or_ignore,
};
use crate::block_array::geometry::{Declared, Plot};

use super::canvas::{LazySlot, MemberCanvas, ScopePalette};
use super::members::{StructCtx, bound_block, resolve_member_state};
use super::sizing::wall_height;

/// Why a `walls` member paints nothing, as the note on a value of its line that was not read.
#[derive(Clone, Copy)]
enum Unbuilt {
    Line,
    Material,
}

impl Unbuilt {
    fn note(self) -> &'static str {
        match self {
            Self::Line => "these walls are not built either way — see the finding on the same line",
            Self::Material => {
                "these walls are not built either way — see the finding on the material their \
                 `mat_slot=` names"
            }
        }
    }
}

pub(super) fn fill_walls(
    member: &Member,
    y_offset: u32,
    ctx: &StructCtx<'_>,
    palette: &mut ScopePalette,
    canvas: &mut MemberCanvas<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let to_roof = read_or_ignore(
        member,
        "to_roof",
        |kind| match kind {
            ValueKind::Bool(to_roof) => Some(*to_roof),
            _ => None,
        },
        "`true` or `false`",
    );
    let read = to_roof.as_ref().map_or(Some(false), |written| *written);
    let built = raise_walls(member, y_offset, read, ctx, palette, canvas, diagnostics);
    if let Err(argument) = to_roof {
        diagnostics.push(argument.report(built.err().map_or(
            "the walls end at the last of their `height=` rows, as `to_roof=false` leaves them",
            Unbuilt::note,
        )));
    }
}

/// [`fill_walls`] with `to_roof=` read as `to_roof`, `None` when the line leaves it out, answering
/// why the walls paint nothing.
fn raise_walls(
    member: &Member,
    y_offset: u32,
    to_roof: Option<bool>,
    ctx: &StructCtx<'_>,
    palette: &mut ScopePalette,
    canvas: &mut MemberCanvas<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Result<(), Unbuilt> {
    let trim = bound_block(member, BindingKey::Trim, ctx, diagnostics);
    let height = wall_height(member, diagnostics).ok_or(Unbuilt::Line)?;
    let state = resolve_member_state(
        member,
        ctx.scope,
        ctx.registry,
        diagnostics,
        ctx.theme_missing,
    )
    .bound()
    .ok_or(Unbuilt::Material)?;
    let mut wall = LazySlot::new(state);
    let mut trim = trim.map(LazySlot::new);
    // One above the base plane the floor owns; the cap only guards a stray `height=`.
    let start = 1u32.saturating_add(y_offset);
    let end = height
        .saturating_add(y_offset)
        .min(ctx.dims.y.saturating_sub(1));
    let ring = ring(ctx);
    let undersides = match to_roof {
        Some(true) => undersides(end, ctx),
        _ => None,
    };
    let top_of = |column: (u32, u32)| {
        undersides
            .and_then(|undersides| undersides.get(&column))
            .map_or(end, |row| row.saturating_sub(1))
    };
    let reach = ring
        .iter()
        .map(|&(column, _)| top_of(column))
        .max()
        .unwrap_or(end);
    let reached = (start..=reach).flat_map(|y| ring.iter().map(move |&ends| (y, ends)));
    let (kept, left): (Vec<_>, Vec<_>) = reached
        .filter(|&(y, (column, _))| y <= top_of(column))
        .map(|(y, ((x, z), corner))| ((x, y, z), corner))
        .partition(|&(cell, _)| ctx.hulls.walled_by(cell) == Some(ctx.index));
    let mut rooms = left
        .iter()
        .filter_map(|&(cell, _)| ctx.hulls.room_over(ctx.index, cell));
    if kept.is_empty()
        && let Some(room) = rooms.next()
    {
        diagnostics.push(inside_a_room(member, room));
        return Err(Unbuilt::Line);
    }
    match to_roof {
        Some(true) => diagnostics.extend(routed_past(member, end, ctx)),
        Some(false) => {}
        None => diagnostics.extend(stopped_short(member, end, &ring, ctx)),
    }
    canvas.declare(Declared::boxed(ctx.footprint_box(start, reach), None));
    for (cell, corner) in kept {
        let slot = match &mut trim {
            Some(trim) if corner => trim,
            _ => &mut wall,
        };
        canvas.paint(cell, || slot.intern(palette));
    }
    Ok(())
}

/// The refusal of walls no cell of which is built, lying in the room `room`.
fn inside_a_room(member: &Member, room: &str) -> Diagnostic {
    diag_invalid_member(
        member,
        format!("none of these walls is built: they stand inside the walls of {room}"),
        vec![
            "footprints that overlap open into one room, so no wall of one stands inside \
             another; to divide a room, lay each inner wall as a `fill` one cell thick along x or \
             z"
            .to_owned(),
        ],
    )
}

/// Each column of the wall ring as its `(x, z)` in the block array, with whether two wall faces
/// meet on it.
fn ring(ctx: &StructCtx<'_>) -> Vec<((u32, u32), bool)> {
    let Plot { low, w, h } = ctx.footprint;
    let at_an_end = |at: u32, low: u32, length: u32| at == low || at + 1 == low + length;
    ctx.footprint
        .columns()
        .filter_map(|(x, z)| {
            let (on_a_side, on_an_end) = (at_an_end(x, low.0, w), at_an_end(z, low.1, h));
            (on_a_side || on_an_end).then_some(((x, z), on_a_side && on_an_end))
        })
        .collect()
}

/// The lowest row a roof draws on over each `(x, z)` column, for walls that end at row `end`, or
/// `None` unless that row is the one a roof seats on.
fn undersides<'a>(end: u32, ctx: &StructCtx<'a>) -> Option<&'a HashMap<(u32, u32), u32>> {
    (end == ctx.seat).then(|| ctx.hulls.undersides(ctx.index))
}

/// The `W_DEPRECATED` on walls that write no `to_roof=` and end at row `end`, below a roof that
/// `to_roof=true` would carry them up to.
fn stopped_short(
    member: &Member,
    end: u32,
    ring: &[((u32, u32), bool)],
    ctx: &StructCtx<'_>,
) -> Option<Diagnostic> {
    let undersides = undersides(end, ctx)?;
    let short: u32 = ring
        .iter()
        .filter_map(|(column, _)| undersides.get(column))
        .map(|underside| underside.saturating_sub(end.saturating_add(1)))
        .sum();
    (short > 0).then(|| {
        deprecated(
            member.span.clone(),
            format!(
                "these walls end at row {end}, {short} cell{} short of the roof, since the line \
                 has no `to_roof=`; from {CHANGING_RELEASE} such a line builds the walls up to \
                 the roof",
                if short == 1 { "" } else { "s" },
            ),
            "write `to_roof=true` to build them up to the roof now, or `to_roof=false` to keep \
             them as they are"
                .to_owned(),
        )
    })
}

/// The `W_IGNORED_ARGUMENT` on a `to_roof=true` its struct holds no roof for, written on walls
/// that end at row `end`: `spec/lint` "Error vs warning".
fn routed_past(member: &Member, end: u32, ctx: &StructCtx<'_>) -> Option<Diagnostic> {
    let seat = ctx.seat;
    let (primary, note) = if ctx.written.roofs == 0 {
        (
            format!(
                "`to_roof=true` carries the walls up to a roof, and this {} writes no `roof`; the \
                 value was ignored",
                ctx.footed(),
            ),
            "the walls end at the last of their `height=` rows — write a `roof`, or remove the \
             argument"
                .to_owned(),
        )
    } else if end < seat {
        (
            format!(
                "`to_roof=true` is read on the walls that end at the wall top, row {seat}, \
                 and these end at row {end}; the value was ignored"
            ),
            format!(
                "a roof seats on row {seat}, so the walls that end there are the ones that \
                 rise to it — write `to_roof=true` on those, or remove the argument"
            ),
        )
    } else {
        return None;
    };
    let raw = member.written("to_roof")?;
    Some(Diagnostic {
        code: DiagnosticCode::IgnoredArgument,
        span: member_or_slot_span(member, raw),
        primary,
        notes: vec![DiagnosticNote {
            span: None,
            message: note,
        }],
        data: None,
    })
}

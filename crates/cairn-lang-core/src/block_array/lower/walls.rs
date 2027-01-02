//! Painting a `walls` member: its `height=` rows, and the rows between them and the roof unless
//! the line says `to_roof=false` (`spec/compilation` "Gable roof voxel rules").

use std::collections::{HashMap, HashSet};

use crate::ast::ValueKind;
use crate::diagnostic::{Diagnostic, DiagnosticCode, DiagnosticNote};
use crate::intent::{BindingKey, Member, MemberRole};

use crate::block_array::args::{member_or_slot_span, read_or_ignore};
use crate::block_array::geometry::Declared;

use super::canvas::{LazySlot, MemberCanvas, ScopePalette};
use super::members::{StructCtx, bound_block, resolve_member_state};
use super::roof_fill::roof_cells;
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
    let read = to_roof.as_ref().ok().copied().flatten();
    let built = raise_walls(member, y_offset, read, ctx, palette, canvas, diagnostics);
    if let Err(argument) = to_roof {
        diagnostics.push(argument.report(built.err().map_or(
            "these walls are built as they are without the key, up to a roof over them",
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
    if let Some(to_roof) = to_roof {
        diagnostics.extend(routed_past(member, to_roof, end, ctx));
    }
    let undersides = match to_roof {
        Some(false) => HashMap::new(),
        Some(true) | None => roof_undersides(end, ctx),
    };
    let top_of = |column: (u32, u32)| {
        undersides
            .get(&column)
            .map_or(end, |row| row.saturating_sub(1))
    };
    let reach = ring
        .iter()
        .map(|&(column, _)| top_of(column))
        .max()
        .unwrap_or(end);
    canvas.declare(Declared::boxed(ctx.footprint_box(start, reach), None));
    for y in start..=reach {
        for &((x, z), corner) in &ring {
            if y > top_of((x, z)) {
                continue;
            }
            let slot = match &mut trim {
                Some(trim) if corner => trim,
                _ => &mut wall,
            };
            canvas.paint((x, y, z), || slot.intern(palette));
        }
    }
    Ok(())
}

/// Each `(x, z)` column of the footprint a plane on row `row` leaves out: one whose wall holds the
/// row, and one the row meets the roof in or passes over it at.
pub(super) fn closed_columns(row: u32, ctx: &StructCtx<'_>) -> HashSet<(u32, u32)> {
    let ring = || ring(ctx).into_iter().map(|(column, _)| column);
    if ctx.wall_column.contains_rows(row, 1) {
        return ring().collect();
    }
    if row <= ctx.seat || row > ctx.seat.saturating_add(ctx.rise) {
        return HashSet::new();
    }
    let undersides = roof_undersides(ctx.seat, ctx);
    let in_or_over_the_roof = undersides
        .iter()
        .filter(|&(_, underside)| row >= *underside)
        .map(|(column, _)| *column);
    let in_a_risen_wall = ring().filter(|column| {
        ctx.walls_rise
            && undersides
                .get(column)
                .is_some_and(|underside| row < *underside)
    });
    in_or_over_the_roof.chain(in_a_risen_wall).collect()
}

/// Each column of the wall ring as its `(x, z)` in the block array, with whether two wall faces
/// meet on it.
fn ring(ctx: &StructCtx<'_>) -> Vec<((u32, u32), bool)> {
    let mut columns = Vec::new();
    for z_local in 0..ctx.interior_h {
        for x_local in 0..ctx.interior_w {
            let on_a_side = x_local == 0 || x_local + 1 == ctx.interior_w;
            let on_an_end = z_local == 0 || z_local + 1 == ctx.interior_h;
            if on_a_side || on_an_end {
                let column = (ctx.overhang + x_local, ctx.overhang + z_local);
                columns.push((column, on_a_side && on_an_end));
            }
        }
    }
    columns
}

/// The lowest row a roof draws on over each `(x, z)` column, for walls that end at row `end`:
/// none unless that row is the wall top.
fn roof_undersides(end: u32, ctx: &StructCtx<'_>) -> HashMap<(u32, u32), u32> {
    let mut undersides = HashMap::new();
    if end != ctx.seat {
        return undersides;
    }
    let roofs = ctx
        .paint_set
        .iter()
        .filter(|member| matches!(member.role, MemberRole::Roof));
    for (x, y, z) in roofs.flat_map(|roof| roof_cells(roof, ctx)) {
        undersides
            .entry((x, z))
            .and_modify(|row: &mut u32| *row = y.min(*row))
            .or_insert(y);
    }
    undersides
}

/// The `W_IGNORED_ARGUMENT` on a `to_roof=` its struct holds no roof for, written `to_roof` on
/// walls that end at row `end`: `spec/lint` "Error vs warning".
fn routed_past(
    member: &Member,
    to_roof: bool,
    end: u32,
    ctx: &StructCtx<'_>,
) -> Option<Diagnostic> {
    let seat = ctx.seat;
    let note = |span, message: &str| DiagnosticNote {
        span,
        message: message.to_owned(),
    };
    let (primary, notes) = if ctx.written.roofs == 0 {
        let does = if to_roof {
            "carries the walls up to"
        } else {
            "ends the walls short of"
        };
        (
            format!(
                "`to_roof={to_roof}` {does} a roof, and this struct writes no `roof`; the value \
                 was ignored"
            ),
            vec![note(
                None,
                "the walls end at the last of their `height=` rows — write a `roof`, or remove \
                 the argument",
            )],
        )
    } else if end < seat {
        let top = ctx.seated_on.map(|walls| walls.span.clone());
        let repair = if to_roof {
            "the walls that end at the wall top rise to the roof without the key — remove the \
             argument"
        } else {
            "write `to_roof=false` on the walls that end at the wall top to leave the rows under \
             the roof open, or remove the argument"
        };
        (
            format!(
                "`to_roof={to_roof}` is read on the walls that end at the wall top, row {seat}, \
                 and these end at row {end}; the value was ignored"
            ),
            vec![
                note(top, "these walls end at the wall top"),
                note(None, repair),
            ],
        )
    } else {
        return None;
    };
    let raw = member.written("to_roof")?;
    Some(Diagnostic {
        code: DiagnosticCode::IgnoredArgument,
        span: member_or_slot_span(member, raw),
        primary,
        notes,
        data: None,
    })
}

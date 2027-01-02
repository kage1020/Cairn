//! Painting one member of the paint set with the generator its role names.

use crate::diagnostic::Diagnostic;
use crate::intent::{Member, MemberRole};

use crate::block_array::args::diag_invalid_member;
use crate::block_array::geometry::{Cell, Declared};

use super::arch::fill_arch;
use super::beam::fill_beam;
use super::bed::fill_bed;
use super::canvas::{LazySlot, MemberCanvas, ScopePalette};
use super::cell_box::Shape;
use super::chest::fill_chest;
use super::column::fill_column;
use super::component::{
    BUTTON, DAYLIGHT, DISPENSER, LAMP, LEVER, OBSERVER, PISTON, fill_component,
};
use super::display::{fill_block_display, fill_hologram, fill_item_display, fill_text_display};
use super::door::{HungDoor, fill_door};
use super::fill::fill_material;
use super::flight::fill_flight;
use super::frame::Frame;
use super::hanging::{fill_item_frame, fill_painting};
use super::members::{StructCtx, resolve_member_state};
use super::note_block::fill_note_block;
use super::part::{Part, fill_part};
use super::place::fill_place;
use super::plate::fill_pressure_plate;
use super::raw::fill_raw;
use super::roof_fill::fill_roof;
use super::sign::fill_sign;
use super::stair::fill_stair;
use super::standing::{fill_armor_stand, fill_spawn, fill_trade, fill_villager};
use super::trapdoor::fill_trapdoor;
use super::walls::{closed_columns, fill_walls};
use super::window::fill_window;

/// What the openings phase leaves to finish once every opening is cut.
#[derive(Default)]
pub(super) struct Openings {
    /// Each `door` that stands.
    pub(super) hung: Vec<HungDoor>,
    /// Each frame a theme binds on an opening that was cut, in paint-list order.
    pub(super) frames: Vec<Frame>,
}

/// Paint one member of the paint set with the generator its role names; a `door` that stands, and
/// the frame of an opening that was cut, are added to `openings`.
#[expect(
    clippy::too_many_lines,
    reason = "one arm per member role, each calling that role's generator"
)]
pub(super) fn paint_member(
    member: &Member,
    y_offset: u32,
    ctx: &StructCtx<'_>,
    palette: &mut ScopePalette,
    canvas: &mut MemberCanvas<'_>,
    openings: &mut Openings,
    diagnostics: &mut Vec<Diagnostic>,
) {
    match &member.role {
        MemberRole::Floor => fill_floor(member, y_offset, ctx, palette, canvas, diagnostics),
        MemberRole::Walls => fill_walls(member, y_offset, ctx, palette, canvas, diagnostics),
        MemberRole::Fill => fill_material(member, y_offset, ctx, palette, canvas, diagnostics),
        // A roof seats on the tallest walls, whichever `level` writes it.
        MemberRole::Roof => fill_roof(member, ctx, palette, canvas, diagnostics),
        MemberRole::Stair => fill_stair(member, y_offset, ctx, palette, canvas, diagnostics),
        MemberRole::Beam => fill_beam(member, y_offset, ctx, palette, canvas, diagnostics),
        MemberRole::Column => fill_column(member, y_offset, ctx, palette, canvas, diagnostics),
        MemberRole::Arch => fill_arch(member, y_offset, ctx, palette, canvas, diagnostics),
        MemberRole::Staircase | MemberRole::Ladder => {
            fill_flight(member, y_offset, ctx, palette, canvas, diagnostics);
        }
        MemberRole::Place => fill_place(member, y_offset, ctx, palette, canvas, diagnostics),
        MemberRole::Door => {
            let hung = &mut openings.hung;
            let frame = fill_door(member, y_offset, ctx, palette, canvas, hung, diagnostics);
            openings.frames.extend(frame);
        }
        MemberRole::Window => {
            let frame = fill_window(member, y_offset, ctx, palette, canvas, diagnostics);
            openings.frames.extend(frame);
        }
        MemberRole::PressurePlate => {
            fill_pressure_plate(member, y_offset, ctx, palette, canvas, diagnostics);
        }
        MemberRole::Lever => {
            fill_component(&LEVER, member, y_offset, ctx, palette, canvas, diagnostics);
        }
        MemberRole::Button => {
            fill_component(&BUTTON, member, y_offset, ctx, palette, canvas, diagnostics);
        }
        MemberRole::Daylight => {
            fill_component(
                &DAYLIGHT,
                member,
                y_offset,
                ctx,
                palette,
                canvas,
                diagnostics,
            );
        }
        MemberRole::Observer => {
            fill_component(
                &OBSERVER,
                member,
                y_offset,
                ctx,
                palette,
                canvas,
                diagnostics,
            );
        }
        MemberRole::Lamp => {
            fill_component(&LAMP, member, y_offset, ctx, palette, canvas, diagnostics);
        }
        MemberRole::Piston => {
            fill_component(&PISTON, member, y_offset, ctx, palette, canvas, diagnostics);
        }
        MemberRole::Dispenser => {
            fill_component(
                &DISPENSER,
                member,
                y_offset,
                ctx,
                palette,
                canvas,
                diagnostics,
            );
        }
        MemberRole::Chest => fill_chest(member, y_offset, ctx, palette, canvas, diagnostics),
        MemberRole::Trapdoor => {
            fill_trapdoor(member, y_offset, ctx, palette, canvas, diagnostics);
        }
        MemberRole::NoteBlock => {
            fill_note_block(member, y_offset, ctx, palette, canvas, diagnostics);
        }
        MemberRole::Sign => fill_sign(member, y_offset, ctx, palette, canvas, diagnostics),
        MemberRole::Bed => fill_bed(member, y_offset, ctx, palette, canvas, diagnostics),
        MemberRole::Painting => fill_painting(member, y_offset, ctx, canvas, diagnostics),
        MemberRole::ItemFrame => fill_item_frame(member, y_offset, ctx, canvas, diagnostics),
        MemberRole::ArmorStand => fill_armor_stand(member, y_offset, ctx, canvas, diagnostics),
        MemberRole::Villager => fill_villager(member, y_offset, ctx, canvas, diagnostics),
        MemberRole::Trade => fill_trade(member, ctx, canvas, diagnostics),
        MemberRole::TextDisplay => fill_text_display(member, y_offset, ctx, canvas, diagnostics),
        MemberRole::BlockDisplay => {
            fill_block_display(member, y_offset, ctx, canvas, diagnostics);
        }
        MemberRole::ItemDisplay => fill_item_display(member, y_offset, ctx, canvas, diagnostics),
        MemberRole::Hologram => {
            fill_hologram(member, y_offset, ctx, palette, canvas, diagnostics);
        }
        MemberRole::Spawn => fill_spawn(member, y_offset, ctx, canvas, diagnostics),
        MemberRole::Repeater => {
            fill_part(
                Part::Repeater,
                member,
                y_offset,
                ctx,
                palette,
                canvas,
                diagnostics,
            );
        }
        MemberRole::Comparator => {
            fill_part(
                Part::Comparator,
                member,
                y_offset,
                ctx,
                palette,
                canvas,
                diagnostics,
            );
        }
        MemberRole::RedstoneTorch => {
            fill_part(
                Part::Torch,
                member,
                y_offset,
                ctx,
                palette,
                canvas,
                diagnostics,
            );
        }
        MemberRole::RedstoneDust => {
            fill_part(
                Part::Dust,
                member,
                y_offset,
                ctx,
                palette,
                canvas,
                diagnostics,
            );
        }
        MemberRole::RawBlock => {
            fill_raw(
                member,
                Shape::Cell,
                y_offset,
                ctx,
                palette,
                canvas,
                diagnostics,
            );
        }
        MemberRole::RawFill => {
            fill_raw(
                member,
                Shape::Box,
                y_offset,
                ctx,
                palette,
                canvas,
                diagnostics,
            );
        }
        MemberRole::Level
        | MemberRole::RawRepeat
        | MemberRole::Circuit
        | MemberRole::Connect
        | MemberRole::Other(_) => {
            unreachable!("no phase paints a `{}`", MemberRole::keyword(&member.role))
        }
    }
}

/// Lay a `floor` on its level's base row, over every cell of the footprint no wall holds there and
/// no slope of the roof passes under (`spec/compilation` "Level grouping and volume derivation"), or
/// refuse one with no such cell.
fn fill_floor(
    member: &Member,
    y: u32,
    ctx: &StructCtx<'_>,
    palette: &mut ScopePalette,
    canvas: &mut MemberCanvas<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let resolved = resolve_member_state(
        member,
        ctx.scope,
        ctx.registry,
        diagnostics,
        ctx.theme_missing,
    );
    let Some(state) = resolved.bound() else {
        return;
    };
    let closed = closed_columns(y, ctx);
    let laid: Vec<Cell> = (0..ctx.interior_h)
        .flat_map(|z| (0..ctx.interior_w).map(move |x| (x, z)))
        .map(|(x, z)| (ctx.overhang + x, ctx.overhang + z))
        .filter(|column| !closed.contains(column))
        .map(|(x, z)| (x, y, z))
        .collect();
    if laid.is_empty() {
        diagnostics.push(diag_invalid_member(
            member,
            "none of this floor is laid: walls and the slope of the roof take every cell of its row"
                .to_owned(),
            vec![
                "remove it, or move its `level` to a row that the walls leave open inside them and \
                 the roof does not pass"
                    .to_owned(),
            ],
        ));
        return;
    }
    canvas.declare(Declared::boxed(ctx.footprint_box(y, y), None));
    let mut slot = LazySlot::new(state);
    for cell in laid {
        canvas.paint(cell, || slot.intern(palette));
    }
}

//! Placing a `pressure_plate` member.

use crate::diagnostic::Diagnostic;
use crate::intent::Member;

use crate::block_array::BlockState;
use crate::block_array::args::diag_deferred_member_noted;
use crate::block_array::geometry::Declared;

use super::canvas::{MemberCanvas, ScopePalette};
use super::fixture::{Fixture, Refusal, fixture_cell, note_unbuilt_binding, outside_the_array};
use super::geometry_material::{
    Family, GeometryMemberDescription, bare_binding, incompatible_material,
};
use super::members::{MemberState, StructCtx, default_block_id, resolve_member_state};
use super::softened::softened_fallback;

/// Catalog token a `pressure_plate`'s default material comes from; the pack spells it per edition.
pub(super) const PRESSURE_PLATE_TOKEN: &str = "pressure_plate.default";

/// Pressure plate id used when the pack cannot supply one: the Java spelling, Java being the base
/// edition (`spec/versioning-editions` "Backend = data tables").
pub(super) const PRESSURE_PLATE_BASE_ID: &str = "minecraft:oak_pressure_plate";

/// How a plate's findings name it.
const PLATE: Fixture = Fixture {
    keyword: "pressure_plate",
    noun: "plate",
};

/// Paint a `pressure_plate` fixture as a single plate voxel.
pub(super) fn fill_pressure_plate(
    member: &Member,
    y_offset: u32,
    ctx: &StructCtx<'_>,
    palette: &mut ScopePalette,
    canvas: &mut MemberCanvas<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let raised = diagnostics.len();
    let built = place_plate(member, y_offset, ctx, palette, canvas, diagnostics).unwrap_or_else(
        |refusal| {
            diagnostics.push(*refusal);
            false
        },
    );
    if !built {
        note_unbuilt_binding(PLATE, member, ctx, &mut diagnostics[raised..]);
    }
}

/// [`fill_pressure_plate`], answering whether the plate is built or the finding that refuses it.
fn place_plate(
    member: &Member,
    y_offset: u32,
    ctx: &StructCtx<'_>,
    palette: &mut ScopePalette,
    canvas: &mut MemberCanvas<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Result<bool, Refusal> {
    let (anchor, cell) = fixture_cell(PLATE, member, y_offset, ctx)?;
    let Some(base_id) = plate_id_for_member(member, ctx, diagnostics)? else {
        return Ok(false);
    };
    canvas.declare(Declared::cell(cell, Some(anchor.host_face())));
    // Interned only once the cell exists, so a refusal leaves no palette entry.
    if canvas.try_paint(cell, || palette.intern(BlockState::bare(base_id))) {
        Ok(true)
    } else {
        Err(Box::new(outside_the_array(PLATE, member, ctx)))
    }
}

/// The block id a `pressure_plate` paints: its `mat_slot=` when that binds a pressure plate, else
/// the pack's default; `None` for a binding whose state literal the target refused.
///
/// A pressure plate's taken state literal defers and paints nothing; an unbound one falls back,
/// with a finding of its own only where no other says why.
fn plate_id_for_member(
    member: &Member,
    ctx: &StructCtx<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Result<Option<String>, Refusal> {
    let fallback = || {
        ctx.built_from_default(member);
        default_block_id(
            member,
            ctx.registry,
            PRESSURE_PLATE_TOKEN,
            PRESSURE_PLATE_BASE_ID,
        )
    };
    match resolve_member_state(
        member,
        ctx.scope,
        ctx.registry,
        diagnostics,
        ctx.theme_missing,
    ) {
        MemberState::Bound(state) => {
            let shape = GeometryMemberDescription {
                subject: PLATE.keyword.to_owned(),
                // No message reads it: a plate derives no states.
                states_from: "the cell it stands in",
                requires: Some(Family::PressurePlate),
            };
            if let Some(refusal) =
                incompatible_material(member, ctx.scope, ctx.registry, &state, &shape)
            {
                diagnostics.push(refusal);
                return fallback().map(Some);
            }
            if state.properties.is_empty() {
                return Ok(Some(state.id));
            }
            Err(Box::new(diag_deferred_member_noted(
                member,
                &format!(
                    "pressure_plate does not honour bracketed state literals; the `mat_slot=` binding to `{}[...]` was not applied",
                    state.id,
                ),
                &bare_binding(&state.id),
            )))
        }
        MemberState::Unbound => {
            let fallback = fallback()?;
            diagnostics.extend(softened_fallback(
                member,
                ctx.scope,
                PLATE.keyword,
                &fallback,
            ));
            Ok(Some(fallback))
        }
        MemberState::Refused => Ok(None),
    }
}

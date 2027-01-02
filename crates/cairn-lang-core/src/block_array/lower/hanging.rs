//! Hanging a `painting` or an `item_frame` on the face of the block behind it
//! (`spec/entities` "Hanging entities").

use std::collections::HashMap;
use std::num::NonZeroU32;

use crate::ast::ValueKind;
use crate::diagnostic::{Diagnostic, DiagnosticCode, DiagnosticNote};
use crate::intent::Member;
use crate::suggest::{did_you_mean, nearest_match};

use crate::block_array::args::{
    UnreadArgument, diag_deferred_member_noted, diag_invalid_member, read_or_ignore,
};
use crate::block_array::geometry::{Declared, Plot};
use crate::block_array::material::{PaintingLookup, is_stand_in};
use crate::block_array::openings::WallSide;
use crate::block_array::{
    Bbox, BlockArray, BlockState, Compass, Entity, EntityData, PaletteIndex, StampedFile,
    hanging_point,
};

use super::canvas::{Canvas, MemberCanvas};
use super::constraints::{Surroundings, note};
use super::entity::{
    EVERY_FACE, Hold, Spot, item_of, nbt_of, place, place_one, report_unread, spot,
};
use super::fixture::{Fixture, Refusal};
use super::members::{RowFit, StructCtx};
use super::stand::COMPASS_FACES;

/// How a painting's findings name it.
const PAINTING: Fixture = Fixture {
    keyword: "painting",
    noun: "painting",
};

/// How an item frame's findings name it.
const ITEM_FRAME: Fixture = Fixture {
    keyword: "item_frame",
    noun: "item frame",
};

/// What becomes of an unread argument of an entity that is not built.
const NOT_BUILT: &str = "this entity is not built either way — see the finding on the same line";

/// Hang a `painting` of its `variant=` on the face its line names.
pub(super) fn fill_painting(
    member: &Member,
    y_offset: u32,
    ctx: &StructCtx<'_>,
    canvas: &mut MemberCanvas<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut unread = Vec::new();
    let built = match hang_painting(member, y_offset, ctx, canvas, &mut unread) {
        Ok(()) => true,
        Err(refusal) => {
            diagnostics.push(*refusal);
            false
        }
    };
    report_unread(unread, diagnostics, |_| {
        if built {
            "the painting is hung without it"
        } else {
            NOT_BUILT
        }
    });
}

/// [`fill_painting`], or the finding that refuses the painting.
fn hang_painting(
    member: &Member,
    y_offset: u32,
    ctx: &StructCtx<'_>,
    canvas: &mut MemberCanvas<'_>,
    unread: &mut Vec<UnreadArgument>,
) -> Result<(), Refusal> {
    let name = variant_of(member)?;
    let (spelling, width, height) = match ctx
        .registry
        .map_or(PaintingLookup::Unrecorded, |registry| {
            registry.painting(name)
        }) {
        PaintingLookup::Known(variant) => (Some(variant.spelling), variant.width, variant.height),
        PaintingLookup::Unknown {
            registry,
            known,
            elsewhere,
        } => {
            let stamped = ctx.registry.and_then(|registry| registry.stamped_file());
            return Err(Box::new(unknown_variant(
                member, name, &registry, &known, &elsewhere, stamped,
            )));
        }
        PaintingLookup::Unrecorded => (None, NonZeroU32::MIN, NonZeroU32::MIN),
    };
    let mut spot = spot(
        PAINTING,
        Hold::Hangs {
            faces: &COMPASS_FACES,
        },
        member,
        y_offset,
        ctx,
        unread,
    )?;
    let facing = Compass::of(spot.facing).expect("a painting hangs on a compass face");
    // The whole painting is judged before its first cell's deferral, so its own fault is an error.
    let painting = Painting {
        member,
        name,
        width,
        height,
        facing,
        y_offset,
    };
    if let Some(refusal) = painting.refusal(&mut spot, ctx) {
        return Err(refusal);
    }
    let placed = spot.placed(ctx)?;
    let right = facing.counter_clockwise().face();
    let at = |across: u32, up: u32| {
        let (dx, _, dz) = right.step();
        let (x, y, z) = placed.cell;
        let x = i64::from(x) + i64::from(dx) * i64::from(across);
        let z = i64::from(z) + i64::from(dz) * i64::from(across);
        Some((
            u32::try_from(x).ok()?,
            y.checked_add(up)?,
            u32::try_from(z).ok()?,
        ))
    };
    let far = at(width.get() - 1, height.get() - 1)
        .expect("a painting no finding refuses lies inside the block array");
    canvas.declare(Declared {
        anchor: placed.cell,
        bbox: Bbox::spanning(placed.cell, far),
        host_face: placed.host_face,
    });
    let hung = at((width.get() - 1) / 2, (height.get() - 1) / 2)
        .expect("the painting's cell lies between its first and its far one");
    canvas.place_entity(
        member.span.start,
        Entity {
            id: "minecraft:painting".to_owned(),
            pos: painting_point(hung, facing, width, height),
            block_pos: hung,
            data: EntityData::Painting {
                facing,
                variant: name.to_owned(),
                spelling,
                width,
                height,
            },
            nbt: nbt_of(member, unread),
        },
    );
    Ok(())
}

/// The middle of the face a `width` by `height` painting facing `facing` covers, kept by `hung`:
/// `hung`'s point, moved half a block right for an even width and up for an even height.
fn painting_point(
    hung: (u32, u32, u32),
    facing: Compass,
    width: NonZeroU32,
    height: NonZeroU32,
) -> (f64, f64, f64) {
    let half = |side: NonZeroU32| {
        if side.get().is_multiple_of(2) {
            0.5
        } else {
            0.0
        }
    };
    let (x, y, z) = hanging_point(hung, facing.face());
    let (dx, _, dz) = facing.counter_clockwise().face().step();
    (
        x + f64::from(dx) * half(width),
        y + half(height),
        z + f64::from(dz) * half(width),
    )
}

/// A painting's line, read as far as the cells it covers.
struct Painting<'a> {
    member: &'a Member,
    /// The name its `variant=` writes.
    name: &'a str,
    width: NonZeroU32,
    height: NonZeroU32,
    facing: Compass,
    /// The `y` of the `level` it hangs under.
    y_offset: u32,
}

/// How far a painting's cells run past the struct, as written or as built.
#[derive(Debug, Clone, Copy)]
struct Overrun {
    /// Its columns past the struct's end along the way it runs.
    columns: u64,
    /// Its rows above the struct's top row.
    rows: u64,
}

impl Overrun {
    /// What leaves, as a primary names it: "its last 2 columns and its top row leave".
    fn leaving(self) -> Option<String> {
        let mut leaving = Vec::new();
        if self.columns > 0 {
            leaving.push(match self.columns {
                1 => "its last column".to_owned(),
                n => format!("its last {n} columns"),
            });
        }
        if self.rows > 0 {
            leaving.push(match self.rows {
                1 => "its top row".to_owned(),
                n => format!("its top {n} rows"),
            });
        }
        let verb = if leaving.len() > 1 || self.columns > 1 || self.rows > 1 {
            "leave"
        } else {
            "leaves"
        };
        (!leaving.is_empty()).then(|| format!("{} {verb}", leaving.join(" and ")))
    }
}

/// The note on a painting a `roof` whose overhang draws nothing keeps out.
const UNDRAWN_OVERHANG: &str = "a `roof` written with an `overhang=` wide enough to hold the \
                                painting draws nothing; it hangs once that roof draws";

impl Painting<'_> {
    /// The finding on the painting hung at `spot` when a cell of it lies outside the struct's
    /// block array: its own line's fault when the struct as written does not hold it either, a
    /// deferral when only an unbuilt member keeps it out (`spec/entities` "Hanging entities").
    fn refusal(&self, spot: &mut Spot, ctx: &StructCtx<'_>) -> Option<Refusal> {
        const X: (WallSide, WallSide) = (WallSide::Left, WallSide::Right);
        const Z: (WallSide, WallSide) = (WallSide::Back, WallSide::Front);
        let (x, y, z) = spot.cell.local;
        let (dx, _, dz) = self.facing.counter_clockwise().face().step();
        // The way its columns run, and the axis across it, which its one cell spans.
        let Plot { w, h, .. } = ctx.footprint;
        let (from, step, length, ends, depth, across, faces) = if dx == 0 {
            (z, dz, h, Z, x, w, X)
        } else {
            (x, dx, w, X, z, h, Z)
        };
        let width = u64::from(self.width.get());
        let columns_past = |room: &dyn Fn(WallSide) -> u32| {
            let inside = if step > 0 {
                i64::from(length) + i64::from(room(ends.1)) - from
            } else {
                from + i64::from(room(ends.0)) + 1
            };
            width.saturating_sub(u64::try_from(inside).unwrap_or(0))
        };
        let top = y + u64::from(self.height.get()) - 1;
        let rows_past = |rows: u32| (top + 1).saturating_sub(u64::from(rows));
        let off_the_ring = depth < -i64::from(ctx.room(faces.0))
            || depth >= i64::from(across) + i64::from(ctx.room(faces.1));
        let roof_waits = off_the_ring || columns_past(&|side| ctx.room(side)) > 0;
        let fit = ctx.row_fit(
            top,
            &format!("row {top}"),
            if roof_waits {
                "its top row lies inside"
            } else {
                "the painting hangs"
            },
        );
        let written = Overrun {
            columns: columns_past(&|side| ctx.written_room(side)),
            rows: if fit == RowFit::Above {
                rows_past(ctx.written.height)
            } else {
                0
            },
        };
        if let Some(leaving) = written.leaving() {
            return Some(self.at_fault(&leaving, written, top, ctx));
        }
        let mut notes = Vec::new();
        if let RowFit::Waits(note) = fit {
            notes.push(note);
        }
        if roof_waits {
            notes.push(if notes.is_empty() {
                UNDRAWN_OVERHANG.to_owned()
            } else {
                "a `roof` written with an `overhang=` wide enough to hold the painting draws \
                 nothing too; it hangs once that roof draws as well"
                    .to_owned()
            });
        }
        let first = notes.first()?;
        let built = Overrun {
            columns: columns_past(&|side| ctx.room(side)),
            rows: rows_past(ctx.dims.y),
        };
        let mut deferral = match built.leaving() {
            Some(leaving) => Box::new(diag_deferred_member_noted(
                self.member,
                &format!("{} the struct's block array", self.covers(&leaving)),
                first,
            )),
            // Only the overhang its first cell hangs in is missing, as that cell's deferral says.
            None => spot
                .cell
                .waits
                .take()
                .expect("a cell off the overhang ring the struct as built draws is deferred"),
        };
        deferral.notes = notes.iter().map(|text| note(text)).collect();
        Some(deferral)
    }

    /// "painting `variant=pointer` covers 4 by 4 cells, so" and `leaving`.
    fn covers(&self, leaving: &str) -> String {
        format!(
            "painting `variant={}` covers {} by {} cells, so {leaving}",
            self.name, self.width, self.height,
        )
    }

    /// The `E_INVALID_MEMBER` on a painting whose `written` overrun of the struct as written
    /// `leaving` names, with its top row at `top`.
    fn at_fault(&self, leaving: &str, written: Overrun, top: u64, ctx: &StructCtx<'_>) -> Refusal {
        let member = self.member;
        let structure = &ctx.written;
        let side = |built: u32| {
            built
                .saturating_sub(ctx.at_origin.0.saturating_mul(2))
                .saturating_add(structure.ring.saturating_mul(2))
        };
        let (size_x, size_z) = (side(ctx.dims.x), side(ctx.dims.z));
        let along = if self.facing.counter_clockwise().face().step().0 == 0 {
            size_z
        } else {
            size_x
        };
        let width = self.width.get();
        let fits = (written.columns == 0 || width <= along)
            && (written.rows == 0
                || self.height.get() <= structure.height.saturating_sub(self.y_offset));
        let by_the_wall = !matches!(
            member.written("at").map(|raw| &raw.value.kind),
            Some(ValueKind::Coord { .. })
        );
        let shift = match (by_the_wall, written.columns > 0, written.rows > 0) {
            _ if !fits => "",
            (false, ..) => ", or move it with `at=`",
            (true, true, true) => {
                ", or move it along the wall with `offset=` and lower it with `y=`"
            }
            (true, true, false) => ", or move it along the wall with `offset=`",
            (true, false, _) => ", or lower it with `y=`",
        };
        let mut notes = vec![format!(
            "a painting runs right and up from the cell its line names, seen from in front of \
             it, and the struct as written is {size_x}x{}x{size_z} cells; hang a smaller \
             `variant=`{shift}, so that every cell of it lies inside",
            structure.height,
        )];
        if written.rows > 0 {
            notes.extend(ctx.unread_roof_note());
        }
        let built = ctx.dims.y;
        let reached = top.min(u64::from(structure.height.saturating_sub(1)));
        if u64::from(built) <= reached {
            let rows = if u64::from(built) == reached {
                format!("row {built} waits")
            } else {
                format!("rows {built} to {reached} wait")
            };
            notes.push(format!("{rows} on {}", ctx.shortfall().members()));
        }
        Box::new(diag_invalid_member(
            member,
            format!("{} the struct", self.covers(leaving)),
            notes,
        ))
    }
}

/// The name a painting's `variant=` writes, or the refusal of a line that writes none.
fn variant_of(member: &Member) -> Result<&str, Refusal> {
    match member.written("variant").map(|raw| &raw.value.kind) {
        Some(ValueKind::Ident(name)) => Ok(name.as_str()),
        written => Err(Box::new(diag_invalid_member(
            member,
            match written {
                None => "painting has no `variant=`, so nothing says which painting hangs".into(),
                Some(_) => format!(
                    "painting `variant=` must be the name of a painting, not {}",
                    member
                        .written("variant")
                        .map(|raw| raw.value.describe())
                        .unwrap_or_default(),
                ),
            },
            vec!["write `variant=` with a painting the target has, such as `variant=kebab`".into()],
        ))),
    }
}

/// The `E_INVALID_MEMBER` for a variant `registry` has no painting of, `stamped` being the file
/// whose stamp pins it.
fn unknown_variant(
    member: &Member,
    name: &str,
    registry: &str,
    known: &[String],
    elsewhere: &[String],
    stamped: Option<&StampedFile>,
) -> Diagnostic {
    let mut notes = Vec::new();
    if elsewhere.is_empty() {
        notes.extend(
            nearest_match(name, known.iter().map(String::as_str))
                .map(|near| did_you_mean(&format!("variant={near}"))),
        );
        notes.push(format!(
            "`{registry}` has the paintings {}",
            known.join(", ")
        ));
    } else {
        let build = match stamped {
            Some(file) => file
                .resave(elsewhere)
                .map_or_else(String::new, |save| format!("{save}, or ")),
            None => "pass a `--target` that has it, or ".to_owned(),
        };
        notes.push(format!(
            "`{name}` is a painting of {}: {build}pick another",
            elsewhere.join(", ")
        ));
    }
    diag_invalid_member(
        member,
        format!("painting `variant={name}` is no painting `{registry}` has"),
        notes,
    )
}

/// Hang an `item_frame` on the face its line names, holding its `item=`.
pub(super) fn fill_item_frame(
    member: &Member,
    y_offset: u32,
    ctx: &StructCtx<'_>,
    canvas: &mut MemberCanvas<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut unread = Vec::new();
    let placed = place(
        ITEM_FRAME,
        Hold::Hangs { faces: &EVERY_FACE },
        member,
        y_offset,
        ctx,
        &mut unread,
    );
    let item = item_of(member, "item", ctx.registry, &mut unread);
    let glowing = read_or_ignore(
        member,
        "glowing",
        |kind| match kind {
            ValueKind::Bool(glowing) => Some(*glowing),
            _ => None,
        },
        "`true` or `false`",
    )
    .unwrap_or_else(|argument| {
        unread.push(argument);
        None
    });
    let built = placed.is_ok();
    match placed {
        Ok(placed) => place_one(
            member,
            canvas,
            placed,
            if glowing == Some(true) {
                "minecraft:glow_item_frame"
            } else {
                "minecraft:item_frame"
            },
            hanging_point(placed.cell, placed.facing),
            EntityData::ItemFrame {
                facing: placed.facing,
                item,
            },
            &mut unread,
        ),
        Err(refusal) => diagnostics.push(*refusal),
    }
    report_unread(unread, diagnostics, |key| match (built, key) {
        (false, _) => NOT_BUILT,
        (true, "item") => "the frame is hung empty",
        (true, "glowing") => "the frame does not glow",
        (true, _) => "the frame is hung without it",
    });
}

/// Remove from `placed`, with an `E_FRAME_CELL_TAKEN` each, every item frame whose cell of `array`
/// holds a block, or a frame `placed` keeps before it, and reword for an unbuilt frame each of its
/// `W_IGNORED_ARGUMENT`s among the body's findings, which start at `raised`.
pub(super) fn refuse_taken_frame_cells(
    flattened: &[(u32, &Member)],
    canvas: &Canvas,
    array: &BlockArray,
    placed: &mut Vec<(u32, Entity)>,
    raised: usize,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut hung: HashMap<(u32, u32, u32), (&Member, String)> = HashMap::new();
    let mut refused = Vec::new();
    placed.retain(|(index, entity)| {
        if !matches!(entity.data, EntityData::ItemFrame { .. }) {
            return true;
        }
        let (_, member) = flattened[*index as usize];
        let cell = entity.block_pos;
        let held = array
            .dims
            .index(cell.0, cell.1, cell.2)
            .map_or(PaletteIndex::AIR, |i| array.voxels[i]);
        let taker = if held != PaletteIndex::AIR {
            let owner = canvas
                .owner_at(cell)
                .expect("every voxel a member paints records its owner");
            Taker::Block(
                &array.palette.entries[usize::from(held.0)],
                flattened[owner as usize].1,
            )
        } else if let Some((first, id)) = hung.get(&cell) {
            Taker::Frame(first, id)
        } else {
            hung.insert(cell, (member, entity.id.clone()));
            return true;
        };
        diagnostics.push(diag_frame_cell_taken(member, entity, array, &taker));
        refused.push(member.span.clone());
        false
    });
    // A refused frame's unread arguments were reported, worded for a built frame, as it was hung.
    for finding in &mut diagnostics[raised..] {
        if finding.code == DiagnosticCode::IgnoredArgument
            && refused
                .iter()
                .any(|line| line.start <= finding.span.start && finding.span.end <= line.end)
            && let Some(consequence) = finding.notes.last_mut()
        {
            *consequence = note(NOT_BUILT);
        }
    }
}

/// What holds the cell a frame hangs in.
enum Taker<'a> {
    /// A block, with the member that built it.
    Block(&'a BlockState, &'a Member),
    /// A frame an earlier line hangs there, with its entity id.
    Frame(&'a Member, &'a str),
}

fn diag_frame_cell_taken(
    member: &Member,
    entity: &Entity,
    array: &BlockArray,
    taker: &Taker<'_>,
) -> Diagnostic {
    let cell = array.named(entity.block_pos);
    let (holds, (by, said), fix) = match *taker {
        Taker::Block(state, by) => {
            // Only a target's pack names the block a stand-in becomes.
            let block = (!is_stand_in(state)).then(|| format!("`{}`", state.literal()));
            let block = block.as_deref().unwrap_or("a block");
            (
                format!("a cell that holds {block}"),
                (
                    by,
                    format!("`{}` builds {block} at {cell}", by.role.keyword()),
                ),
                "move the frame, or the block, to a cell of its own",
            )
        }
        Taker::Frame(first, id) => (
            "a cell another frame hangs in".to_owned(),
            (
                first,
                format!("`{}` hangs `{id}` at {cell} first", first.role.keyword()),
            ),
            "move one of the two frames to a cell of its own",
        ),
    };
    let there = DiagnosticNote {
        span: Some(by.span.clone()),
        message: said,
    };
    Diagnostic {
        code: DiagnosticCode::FrameCellTaken,
        span: member.span.clone(),
        primary: format!(
            "`{}` hangs `{}` at {cell}, {holds}, and Bedrock builds an item frame as a block of \
             its cell",
            member.role.keyword(),
            entity.id,
        ),
        notes: vec![
            there,
            note(
                "on Bedrock, an item frame hangs only in a cell that holds air and no other frame",
            ),
            note(fix),
        ],
        data: None,
    }
}

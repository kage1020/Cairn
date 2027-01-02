//! Building a `staircase`, one stair a row along a wall, or a `ladder`, one column on it, up to the
//! `level` it climbs to, and cutting the floors it passes (`spec/blockstate` "Derive by default,
//! promote on override").

use std::ops::RangeInclusive;

use indexmap::IndexMap;

use crate::diagnostic::{Diagnostic, DiagnosticNote};
use crate::ids::shown_text;
use crate::intent::{Member, MemberRole};

use crate::block_array::args::{UnreadArgument, diag_invalid_member, ident_or_ignore};
use crate::block_array::geometry::{AtCell, Declared};
use crate::block_array::openings::{DOOR_HEIGHT, WallSide};
use crate::block_array::roof::{StairShape, stair_state};
use crate::block_array::{Bbox, BlockState, Compass, PaletteIndex};

use super::canvas::{MemberCanvas, ScopePalette};
use super::cell_box::Cell;
use super::fixture::{
    Anchor, AnchorForms, Fixture, INTERIOR_NEEDS, Refusal, Toward, anchor_in, coordinate,
    thin_axes, thin_growth, thin_sizes, written_facing,
};
use super::geometry_material::{Family, GeometryMemberDescription, geometry_material_id};
use super::members::{
    Contexts, MemberState, StructCtx, default_block_id, resolve_member_state, side_name,
};
use super::opening::placed_opening;
use super::storey::{Storey, climbed_to};

/// Catalog token a `staircase`'s default stair comes from; the pack spells it per edition.
const STAIRCASE_TOKEN: &str = "staircase.default";

/// Staircase stair id used when the pack cannot supply one, in the base edition's spelling.
const STAIRCASE_BASE_ID: &str = "minecraft:oak_stairs";

/// Catalog token a `ladder`'s block comes from; the pack spells it per edition.
const LADDER_TOKEN: &str = "ladder.default";

/// Ladder id used when the pack cannot supply one, in the base edition's spelling.
const LADDER_BASE_ID: &str = "minecraft:ladder";

/// The anchor a flight's `at=` names.
const ANCHORS: AnchorForms = AnchorForms {
    outside: false,
    note: "write `at=inside.<side>` to climb along the inside of a wall, where `<side>` is front, \
           back, left or right",
};

/// The ways a staircase climbs along its wall, its default first.
const ALONG_THE_WALL: [Toward; 2] = [Toward::Right, Toward::Left];

/// The rows over a stair that the climb to the next one takes: a player two rows tall rises half a
/// row more before leaving it.
const CLIMBING_ROWS: u32 = 3;

/// The rows a player standing on the last step takes.
const STANDING_ROWS: u32 = 2;

/// Build the `staircase` or `ladder` at `index` of the paint set.
pub(super) fn fill_flight(
    index: u32,
    contexts: &Contexts<'_>,
    palette: &mut ScopePalette,
    canvas: &mut MemberCanvas<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (_, member) = contexts.member(index);
    let keyword = member.role.keyword();
    let unread = read_facing(member).err();
    let not_built = match build(index, contexts, palette, canvas, diagnostics) {
        Ok(true) => None,
        Ok(false) => Some(format!(
            "this {keyword} is not built either way — see the finding on the material its \
             `mat_slot=` names"
        )),
        Err(refusal) => {
            diagnostics.push(*refusal);
            Some(format!(
                "this {keyword} is not built either way — see the finding on the same line"
            ))
        }
    };
    diagnostics.extend(unread.map(|argument| {
        argument.report(not_built.as_deref().unwrap_or(
            "the staircase climbs toward the right end of its wall, as with `facing=right`",
        ))
    }));
}

/// The `facing=` a staircase writes; a ladder takes none.
fn read_facing(member: &Member) -> Result<Option<&str>, UnreadArgument> {
    if matches!(member.role, MemberRole::Ladder) {
        return Ok(None);
    }
    ident_or_ignore(member, "facing", "`left` or `right`")
}

/// [`fill_flight`], answering whether the flight was built, or the finding that refuses it; a state
/// literal the target refuses is reported where it is written and builds nothing.
fn build(
    index: u32,
    contexts: &Contexts<'_>,
    palette: &mut ScopePalette,
    canvas: &mut MemberCanvas<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Result<bool, Refusal> {
    let (y_offset, member) = contexts.member(index);
    let ctx = contexts.of(index);
    let climb = Climb::read(member, y_offset, ctx)?;
    let flight = climb.flight(climb.offset(ctx)?, ctx);
    if let Some(refusal) = climb.door_refusal(&flight, contexts, ctx) {
        return Err(refusal);
    }
    if let Some(refusal) = climb.crossing_refusal(&flight, contexts, ctx) {
        return Err(refusal);
    }
    let cut = climb.cut(&flight, canvas, ctx)?;
    let Some(state) = climb.state(ctx, diagnostics)? else {
        return Ok(false);
    };
    let first = flight.steps[0];
    let bbox = Bbox::around(flight.steps.iter().copied()).unwrap_or(Bbox::cell(first));
    canvas.declare(Declared {
        anchor: first,
        bbox,
        host_face: Some(Anchor::Inside(climb.side).host_face()),
    });
    for cell in cut {
        canvas.paint(cell, || PaletteIndex::AIR);
    }
    let slot = palette.intern(state);
    for cell in flight.steps {
        canvas.paint(cell, || slot);
    }
    Ok(true)
}

/// A `staircase` or `ladder` line read against its body, before its `offset=`.
struct Climb<'a> {
    member: &'a Member,
    fixture: Fixture,
    side: WallSide,
    /// The way a staircase climbs along its wall; `None` for a ladder.
    along: Option<Toward>,
    /// The base row of the storey it stands on.
    base: u32,
    to: Storey<'a>,
    /// How many cells its wall is long, corners included.
    length: u32,
}

/// The cells one flight takes.
struct Flight {
    /// Its stairs or rungs, lowest first.
    steps: Vec<Cell>,
    /// Each cell a climber passes through over a step, after that step.
    headroom: Vec<(Cell, Cell)>,
    /// The cells of the floor above over the cell a climber takes the first step from, where they
    /// stand no higher than that step up.
    over_the_foot: Option<Cell>,
}

impl<'a> Climb<'a> {
    /// The line of `member`, or the refusal of one that names no wall, no way or no level.
    fn read(member: &'a Member, y_offset: u32, ctx: &StructCtx<'a>) -> Result<Self, Refusal> {
        let keyword = match member.role {
            MemberRole::Ladder => "ladder",
            _ => "staircase",
        };
        let fixture = Fixture {
            keyword,
            noun: keyword,
        };
        let Anchor::Inside(side) = anchor_in(fixture, member, ANCHORS)? else {
            return Err(Box::new(diag_invalid_member(
                member,
                format!("{keyword} stands outside its wall, where no `level` has a floor"),
                vec![ANCHORS.note.to_owned()],
            )));
        };
        let along = if member.role == MemberRole::Ladder {
            None
        } else {
            let word = read_facing(member).unwrap_or(None);
            let written = written_facing(fixture, member, word, &ALONG_THE_WALL)?;
            Some(written.unwrap_or(ALONG_THE_WALL[0]))
        };
        let thin = thin_axes(ctx);
        if !thin.is_empty() {
            return Err(Box::new(diag_invalid_member(
                member,
                format!(
                    "{keyword} has no interior to stand in: the struct's {}",
                    thin_sizes(&thin),
                ),
                vec![
                    INTERIOR_NEEDS.to_owned(),
                    format!("grow {}", thin_growth(&thin)),
                ],
            )));
        }
        Ok(Self {
            member,
            fixture,
            side,
            along,
            base: y_offset,
            to: climbed_to(member, y_offset, ctx.storeys, ctx.body_footprint())?,
            length: ctx.footprint.wall_length(side),
        })
    }

    /// How many rows it climbs, at least 1.
    fn rows(&self) -> u32 {
        self.to.base - self.base
    }

    /// The `offset=` values it fits from, clear of the wall's corners, or `None` on a wall too
    /// short for it.
    fn offsets(&self) -> Option<RangeInclusive<u32>> {
        let last = self.length - 2;
        let range = match self.along {
            None => 1..=last,
            Some(Toward::Left) => self.rows()..=last,
            Some(_) => 1..=(last + 1).saturating_sub(self.rows()),
        };
        (!range.is_empty()).then_some(range)
    }

    /// The `offset=` its line writes, or the refusal of one it does not fit from.
    fn offset(&self, ctx: &StructCtx<'_>) -> Result<u32, Refusal> {
        let keyword = self.fixture.keyword;
        let wall = side_name(self.side);
        let last = self.length - 2;
        let fits = self.offsets();
        let primary = if self.member.written("offset").is_none() {
            format!("{keyword} has no `offset=`, so nothing says where along the wall it starts")
        } else {
            let offset = coordinate(
                self.fixture,
                self.member,
                "offset",
                "cells along the wall from 0, its left end seen from outside",
            )?;
            if fits.as_ref().is_some_and(|fits| fits.contains(&offset)) {
                return Ok(offset);
            }
            if (1..=last).contains(&offset) {
                let left = match self.along {
                    Some(Toward::Left) => offset,
                    _ => last + 1 - offset,
                };
                format!(
                    "{keyword} climbs {} to {}, a cell of the {wall} wall for each, and from \
                     `offset={offset}` it has {}",
                    counted(self.rows(), "row"),
                    self.to.named(),
                    counted(left, "cell"),
                )
            } else {
                format!("{keyword} `offset={offset}` is no cell inside the {wall} wall")
            }
        };
        let fix = match fits {
            Some(fits) if fits.start() == fits.end() => format!(
                "a {keyword} up to {} fits the {wall} wall from `offset={}`",
                self.to.named(),
                fits.start(),
            ),
            Some(fits) => format!(
                "a {keyword} up to {} fits the {wall} wall from `offset={}` to `offset={}`",
                self.to.named(),
                fits.start(),
                fits.end(),
            ),
            None => self.longer_wall(ctx),
        };
        Err(Box::new(diag_invalid_member(
            self.member,
            primary,
            vec![fix],
        )))
    }

    /// The note on a staircase longer than its wall, with the length it needs.
    fn longer_wall(&self, ctx: &StructCtx<'_>) -> String {
        let needs = u64::from(self.rows()) + 2;
        let (axis, across) = match self.side {
            WallSide::Front | WallSide::Back => ("size.w", ctx.footprint.h),
            WallSide::Left | WallSide::Right => ("size.h", ctx.footprint.w),
        };
        let turned = if u64::from(across) >= needs {
            let sides = match self.side {
                WallSide::Front | WallSide::Back => "`left` or `right`",
                WallSide::Left | WallSide::Right => "`front` or `back`",
            };
            format!(", lay it along the {sides} wall, {across} long")
        } else {
            String::new()
        };
        format!(
            "{} with a corner at each end need a wall {needs} long, and the {} wall is {}: grow \
             `{axis}` to {needs}{turned}, or write a `ladder`, which takes one cell of the wall",
            counted(self.rows(), "step"),
            side_name(self.side),
            self.length,
        )
    }

    /// The cells it takes from `offset`, one of [`Self::offsets`].
    fn flight(&self, offset: u32, ctx: &StructCtx<'_>) -> Flight {
        let top = self.to.base;
        let climbs = (0..self.rows()).zip(self.base + 1..=top);
        let Some(along) = self.along else {
            let steps: Vec<Cell> = climbs
                .map(|(_, row)| self.inside(offset, 1, row, ctx))
                .collect();
            let over = |step: Cell| (1..=STANDING_ROWS).map(move |up| (step, above(step, up)));
            let headroom = steps.last().copied().into_iter().flat_map(over).collect();
            return Flight {
                steps,
                headroom,
                over_the_foot: None,
            };
        };
        let column = |step: u32| match along {
            Toward::Left => offset - step,
            _ => offset + step,
        };
        let steps: Vec<Cell> = climbs
            .map(|(step, row)| self.inside(column(step), 1, row, ctx))
            .collect();
        let headroom = steps
            .iter()
            .flat_map(|&step| {
                (1..=CLIMBING_ROWS)
                    .map(move |up| (step, above(step, up)))
                    .filter(|(_, over)| over.1 <= top.saturating_add(STANDING_ROWS))
            })
            .collect();
        // The climber steps up from the cell before the first step, or with the wall's corner
        // there, from the cell beside it.
        let before = match along {
            Toward::Left => offset + 1,
            _ => offset - 1,
        };
        let across = match self.side {
            WallSide::Front | WallSide::Back => ctx.footprint.h,
            WallSide::Left | WallSide::Right => ctx.footprint.w,
        };
        let foot = if (1..=self.length - 2).contains(&before) {
            Some(self.inside(before, 1, top, ctx))
        } else {
            (across > 3).then(|| self.inside(offset, 2, top, ctx))
        };
        Flight {
            steps,
            headroom,
            over_the_foot: foot.filter(|_| self.rows() <= CLIMBING_ROWS),
        }
    }

    /// The cell `depth` cells in from the wall at `offset`, on row `row`.
    fn inside(&self, offset: u32, depth: u32, row: u32, ctx: &StructCtx<'_>) -> Cell {
        let (x, z) = ctx
            .footprint
            .wall_column(self.side, offset)
            .expect("a flight lies along its wall");
        let (dx, dz) = self.side.outward_normal();
        let inward = |at: u32, step: i32| {
            let moved = i64::from(at) - i64::from(step) * i64::from(depth);
            u32::try_from(moved).expect("a cell inside the walls lies in the footprint")
        };
        (inward(x, dx), row, inward(z, dz))
    }

    /// The refusal of a flight that stands in a cell a `door` opens onto, or `None`.
    fn door_refusal(
        &self,
        flight: &Flight,
        contexts: &Contexts<'_>,
        ctx: &StructCtx<'_>,
    ) -> Option<Refusal> {
        let doorways = doorways(contexts);
        let in_the_way = |flight: &Flight| {
            doorways.iter().find_map(|(door, cells)| {
                let step = flight.steps.iter().find(|step| cells.contains(step))?;
                Some((*door, *step))
            })
        };
        let (door, step) = in_the_way(flight)?;
        let keyword = self.fixture.keyword;
        let wall = side_name(self.side);
        let written = self.member.nonneg_u32("offset").unwrap_or(0);
        let clear = self
            .offsets()
            .into_iter()
            .flatten()
            .filter(|&offset| in_the_way(&self.flight(offset, ctx)).is_none())
            .min_by_key(|offset| offset.abs_diff(written));
        let fix = match clear {
            Some(offset) => format!("from `offset={offset}` it keeps every door clear"),
            None => format!(
                "no `offset=` along the {wall} wall keeps every door clear: lay the {keyword} \
                 along another wall, or move the door"
            ),
        };
        Some(self.refusal_at(
            format!(
                "{keyword} stands at {}, a cell the {} opens onto",
                at(step, ctx),
                named(door),
            ),
            (door, "the door is cut here"),
            fix,
        ))
    }

    /// The refusal of a flight that takes a step of another, or that another's step stands over
    /// too low to climb under, or `None`.
    fn crossing_refusal(
        &self,
        flight: &Flight,
        contexts: &Contexts<'_>,
        ctx: &StructCtx<'_>,
    ) -> Option<Refusal> {
        let flights = ctx.paint_set.iter().zip(contexts.section_of);
        let others = flights.filter(|((_, other), _)| {
            matches!(other.role, MemberRole::Staircase | MemberRole::Ladder)
                && other.span != self.member.span
        });
        for (&(y_offset, other), &section) in others {
            let Ok(steps) = steps_of(other, y_offset, &contexts.sections[section]) else {
                continue;
            };
            let taken = flight
                .steps
                .iter()
                .map(|step| (step, step))
                .chain(flight.headroom.iter().map(|(step, over)| (step, over)))
                .find(|(_, cell)| steps.contains(cell));
            if let Some((&step, &cell)) = taken {
                return Some(self.blocked(step, cell, other, ctx));
            }
        }
        None
    }

    /// The cells of the floors over `flight` to cut, or the refusal of one that climbs into a block
    /// it does not cut.
    fn cut(
        &self,
        flight: &Flight,
        canvas: &MemberCanvas<'_>,
        ctx: &StructCtx<'_>,
    ) -> Result<Vec<Cell>, Refusal> {
        let is_floor = |cell: Cell, holder: &Member| {
            cell.1 <= self.to.base && matches!(holder.role, MemberRole::Floor | MemberRole::Fill)
        };
        let holder = |cell: Cell| {
            // Another opening's cell is contested as any two members of one phase contest one.
            canvas
                .holder_at(cell)
                .filter(|_| canvas.opening_at(cell).is_none())
                .map(|index| ctx.paint_set[index as usize].1)
        };
        let steps = flight.steps.iter().map(|&step| (step, step));
        let mut cut = Vec::new();
        for (step, cell) in steps.chain(flight.headroom.iter().copied()) {
            let Some(holder) = holder(cell) else {
                continue;
            };
            if !is_floor(cell, holder) {
                return Err(self.blocked(step, cell, holder, ctx));
            }
            if step != cell {
                cut.push(cell);
            }
        }
        cut.extend(
            flight
                .over_the_foot
                .filter(|&cell| holder(cell).is_some_and(|holder| is_floor(cell, holder))),
        );
        Ok(cut)
    }

    /// The refusal of a flight with a block of `holder` at `cell`, in the way of a climber on
    /// `step`.
    fn blocked(&self, step: Cell, cell: Cell, holder: &Member, ctx: &StructCtx<'_>) -> Refusal {
        let keyword = self.fixture.keyword;
        let holder_named = named(holder);
        let primary = if step == cell {
            format!(
                "{keyword} stands at {}, where the {holder_named} stands",
                at(cell, ctx),
            )
        } else {
            format!(
                "{keyword} climbs into the {holder_named} at {}, over its {} at {}",
                at(cell, ctx),
                if self.along.is_some() {
                    "step"
                } else {
                    "top rung"
                },
                at(step, ctx),
            )
        };
        let room = match self.along {
            None => "a ladder needs the two rows over its top rung free",
            Some(_) => {
                "a staircase needs the three rows over each step free, and the two over its last"
            }
        };
        self.refusal_at(
            primary,
            (
                holder,
                &format!("the `{}` in the way", holder.role.keyword()),
            ),
            format!("{room}: move the {keyword} along its wall or to another one"),
        )
    }

    /// The refusal `primary`, pointing at `other` and closing with `fix`.
    fn refusal_at(&self, primary: String, (other, why): (&Member, &str), fix: String) -> Refusal {
        let mut refusal = diag_invalid_member(self.member, primary, vec![fix]);
        refusal.notes.insert(
            0,
            DiagnosticNote {
                span: Some(other.span.clone()),
                message: why.to_owned(),
            },
        );
        Box::new(refusal)
    }

    /// The state its steps are built in, or `None` for a binding whose state literal the target
    /// refused.
    fn state(
        &self,
        ctx: &StructCtx<'_>,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<Option<BlockState>, Refusal> {
        let (member, registry) = (self.member, ctx.registry);
        let Some(along) = self.along else {
            let id = default_block_id(member, registry, LADDER_TOKEN, LADDER_BASE_ID)?;
            let facing = Anchor::Inside(self.side).host_face();
            let properties = IndexMap::from([("facing".to_owned(), facing.as_str().to_owned())]);
            return Ok(Some(BlockState { id, properties }));
        };
        let resolved =
            match resolve_member_state(member, ctx.scope, registry, diagnostics, ctx.theme_missing)
            {
                MemberState::Bound(state) => Some(state),
                MemberState::Unbound => None,
                MemberState::Refused => return Ok(None),
            };
        let id = geometry_material_id(
            member,
            ctx,
            resolved.as_ref(),
            || default_block_id(member, registry, STAIRCASE_TOKEN, STAIRCASE_BASE_ID),
            &GeometryMemberDescription {
                subject: "staircase".to_owned(),
                states_from: "the way it climbs",
                requires: Some(Family::Stair),
            },
            diagnostics,
        )?;
        let climbs = Compass::of(along.face(self.side)).expect("a wall runs along a horizontal");
        Ok(Some(stair_state(
            &id,
            climbs,
            "bottom",
            StairShape::Straight,
        )))
    }
}

/// The cells `member` steps on, in the section of `ctx`.
fn steps_of(member: &Member, y_offset: u32, ctx: &StructCtx<'_>) -> Result<Vec<Cell>, Refusal> {
    let climb = Climb::read(member, y_offset, ctx)?;
    Ok(climb.flight(climb.offset(ctx)?, ctx).steps)
}

/// Every `door` of the body that stands, with the cells a player passing through it takes.
fn doorways<'a>(contexts: &Contexts<'a>) -> Vec<(&'a Member, Vec<Cell>)> {
    contexts
        .openings()
        .filter(|(_, (_, member))| matches!(member.role, MemberRole::Door))
        .filter_map(|(ctx, (y_offset, door))| {
            let opening = placed_opening(door, y_offset, ctx)?;
            let (at, _) = *opening.stamps.first()?;
            let (x, top, z) = opening.wall.cell(at, opening.top, ctx)?;
            let (dx, dz) = opening.wall.seen_as().outward_normal();
            let cells = [-1, 0, 1]
                .into_iter()
                .flat_map(|by| {
                    let (x, z) = (
                        x.saturating_add_signed(dx * by),
                        z.saturating_add_signed(dz * by),
                    );
                    (0..DOOR_HEIGHT).map(move |down| (x, top.saturating_sub(down), z))
                })
                .collect();
            Some((door, cells))
        })
        .collect()
}

/// `cell`, `rows` higher.
fn above((x, y, z): Cell, rows: u32) -> Cell {
    (x, y.saturating_add(rows), z)
}

/// `cell` as an `at=` in the body writes it.
fn at((x, y, z): Cell, ctx: &StructCtx<'_>) -> AtCell {
    AtCell::from_origin((i64::from(x), i64::from(y), i64::from(z)), ctx.at_origin)
}

/// `member` as a message names it: `` `door id=front` ``, or its keyword alone without an `id=`.
fn named(member: &Member) -> String {
    let keyword = member.role.keyword();
    match &member.id {
        Some(id) => format!("`{keyword} id={}`", shown_text(id)),
        None => format!("`{keyword}`"),
    }
}

/// `count` of `noun`: `1 row`, or `3 rows`.
fn counted(count: u32, noun: &str) -> String {
    if count == 1 {
        format!("1 {noun}")
    } else {
        format!("{count} {noun}s")
    }
}

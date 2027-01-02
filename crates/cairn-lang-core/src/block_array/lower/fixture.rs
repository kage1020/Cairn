//! Where a one-cell member set against a wall, a `pressure_plate`, another sensor or actuator, or
//! a `chest` or `trapdoor`, stands and which way it looks (`spec/redstone` "Signal binding",
//! `spec/blockstate` "Derive by default, promote on override").

use crate::ast::ValueKind;
use crate::diagnostic::{Diagnostic, DiagnosticNote};
use crate::ids::shown_text;
use crate::intent::{Member, MemberRole, SENSOR_HOSTS};
use crate::suggest::{did_you_mean, nearest_match};

use crate::block_array::args::{diag_deferred_member_noted, diag_invalid_member};
use crate::block_array::joins::Face;
use crate::block_array::openings::WallSide;

use super::cell_box::Named;
use super::circuit::names_a_signal;
use super::members::{RowFit, StructCtx, side_name};

/// A member set against a wall, as its findings name it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Fixture {
    /// Its keyword, such as `pressure_plate`.
    pub(super) keyword: &'static str,
    /// What a note calls it, such as `plate`.
    pub(super) noun: &'static str,
}

/// How a hologram's findings name it, whichever member form it is built as.
pub(super) const HOLOGRAM: Fixture = Fixture {
    keyword: "hologram",
    noun: "hologram",
};

impl Fixture {
    /// How the findings on `member`, built as this form, name it: by the keyword its line writes.
    pub(super) fn on_the_line_of(self, member: &Member) -> Self {
        if member.role == MemberRole::Hologram {
            HOLOGRAM
        } else {
            self
        }
    }

    /// The note, on a finding whose rule is this form's own, that says a hologram is built as it.
    pub(super) fn built_as(self, member: &Member) -> Option<String> {
        (member.role == MemberRole::Hologram).then(|| {
            format!(
                "the hologram is built as a `{}`, the member form its slot binds",
                self.keyword
            )
        })
    }
}

/// Note on the finding on `member`'s own line among `raised`, the findings its painting raised,
/// that a binding of it still reaches the netlist, when synthesis reads one: its own `->` tail or
/// actuator key, or the key of a patch that binds it, each naming a signal.
pub(super) fn note_unbuilt_binding(
    fixture: Fixture,
    member: &Member,
    ctx: &StructCtx<'_>,
    raised: &mut [Diagnostic],
) {
    let Some(message) = binding_note(fixture, member, ctx) else {
        return;
    };
    if let Some(finding) = raised.iter_mut().rev().find(|d| d.span == member.span) {
        finding.notes.push(DiagnosticNote {
            span: None,
            message,
        });
    }
}

/// The note [`note_unbuilt_binding`] adds, or `None` when synthesis reads no binding of `member`.
fn binding_note(fixture: Fixture, member: &Member, ctx: &StructCtx<'_>) -> Option<String> {
    let noun = fixture.noun;
    let sensor = SENSOR_HOSTS.contains(&member.role.keyword()) && member.selector.is_none();
    if sensor && member.binding.as_ref().is_some_and(names_a_signal) {
        return Some(format!(
            "its signal binding still reaches the netlist, with no {noun} placed to drive it"
        ));
    }
    let actuator = member.role.actuator()?;
    let key = actuator.key();
    if member
        .arguments
        .get(key)
        .is_some_and(|raw| names_a_signal(&raw.value))
    {
        return Some(format!(
            "its `{key}=` binding still reaches the netlist, with no {noun} placed for it to drive"
        ));
    }
    let id = member
        .id
        .as_deref()
        .filter(|_| ctx.patched.contains(&member.span.start))?;
    Some(format!(
        "the `{key}=` binding the `{}[id={}]` patch gives it still reaches the netlist, with no \
         {noun} placed for it to drive",
        actuator.keyword(),
        shown_text(id),
    ))
}

/// Which way a fixture's front looks, relative to the wall it stands by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Toward {
    /// Straight up.
    Up,
    /// Straight down.
    Down,
    /// Into the struct.
    In,
    /// Out of the struct.
    Out,
    /// Along the wall toward `offset=0`.
    Left,
    /// Along the wall away from `offset=0`.
    Right,
}

impl Toward {
    /// The four horizontal ways, in the order a finding lists them.
    pub(super) const HORIZONTAL: [Self; 4] = [Self::In, Self::Out, Self::Left, Self::Right];

    /// [`Self::ALL`] as the finding on an unread `facing=` lists it.
    pub(super) const ALL_WORDS: &str = "`up`, `down`, `in`, `out`, `left` or `right`";

    /// [`Self::HORIZONTAL`] as the finding on an unread `facing=` lists it.
    pub(super) const HORIZONTAL_WORDS: &str = "`in`, `out`, `left` or `right`";

    /// Every way, in the order a finding lists them.
    pub(super) const ALL: [Self; 6] = [
        Self::Up,
        Self::Down,
        Self::In,
        Self::Out,
        Self::Left,
        Self::Right,
    ];

    /// The way `name` spells.
    fn from_ident(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|toward| toward.name() == name)
    }

    /// `ways` as a finding lists them, each in backticks and the last after `or`.
    #[cfg(test)]
    fn listed(ways: &[Self]) -> String {
        let words: Vec<String> = ways.iter().map(|way| format!("`{}`", way.name())).collect();
        match words.split_last() {
            Some((last, [])) => last.clone(),
            Some((last, head)) => format!("{} or {last}", head.join(", ")),
            None => String::new(),
        }
    }

    /// The word `facing=` spells this way with.
    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::Up => "up",
            Self::Down => "down",
            Self::In => "in",
            Self::Out => "out",
            Self::Left => "left",
            Self::Right => "right",
        }
    }

    /// Away from the wall `anchor` stands by: into the struct from inside it, out from outside.
    pub(super) fn away_from_the_wall(anchor: Anchor) -> Self {
        match anchor {
            Anchor::Inside(_) => Self::In,
            Anchor::Outside(_) => Self::Out,
        }
    }

    /// The face a fixture by `side` looks toward.
    pub(super) fn face(self, side: WallSide) -> Face {
        // The wall's outward normal, and the way its `offset=` grows.
        let (out, right) = match side {
            WallSide::Front => (Face::South, Face::East),
            WallSide::Back => (Face::North, Face::West),
            WallSide::Left => (Face::West, Face::South),
            WallSide::Right => (Face::East, Face::North),
        };
        match self {
            Self::Up => Face::Up,
            Self::Down => Face::Down,
            Self::In => out.opposite(),
            Self::Out => out,
            Self::Left => right.opposite(),
            Self::Right => right,
        }
    }
}

/// The way a fixture's `facing=` names among `accepted`, `None` when it writes none, or the
/// refusal of a word outside them.
pub(super) fn written_facing(
    fixture: Fixture,
    member: &Member,
    written: Option<&str>,
    accepted: &[Toward],
) -> Result<Option<Toward>, Refusal> {
    let Some(word) = written else {
        return Ok(None);
    };
    if let Some(toward) = Toward::from_ident(word).filter(|toward| accepted.contains(toward)) {
        return Ok(Some(toward));
    }
    let names: Vec<&str> = accepted.iter().map(|toward| toward.name()).collect();
    let mut notes = vec![format!("`facing=` takes one of {}", names.join(", "))];
    // A compass word is what the game writes; the line names a way from its own wall instead.
    if let Some(compass) = Face::from_name(word).filter(|face| Face::SIDES.contains(face)) {
        let side = anchor_of(fixture, member).ok().map(Anchor::side);
        let meant = side.and_then(|side| {
            accepted
                .iter()
                .find(|toward| toward.face(side) == compass)
                .map(|toward| (side, toward.name()))
        });
        notes.push(match meant {
            Some((side, toward)) => format!(
                "`facing=` names a way from the wall the {} stands by, and `{word}` from the {} \
                 wall is `facing={toward}`",
                fixture.noun,
                side_name(side),
            ),
            None => format!(
                "`facing=` names a way from the wall the {} stands by, not a compass direction",
                fixture.noun,
            ),
        });
    }
    Err(Box::new(diag_invalid_member(
        member,
        format!("unknown {} `facing={word}`", fixture.keyword),
        notes,
    )))
}

/// The anchors a fixture's `at=` may name, and the note saying how to write one.
#[derive(Debug, Clone, Copy)]
pub(super) struct AnchorForms {
    /// Whether `<side>.outside` is one; a suggestion offers it only then.
    pub(super) outside: bool,
    /// The note on an `at=` that names none.
    pub(super) note: &'static str,
}

/// Both anchors, by a wall's outer face and its inner one.
const ANCHORS: AnchorForms = AnchorForms {
    outside: true,
    note: "write `at=<side>.outside` to sit outside a wall or `at=inside.<side>` to sit inside \
           it, where `<side>` is front, back, left or right",
};

/// The note on an `at=inside.<side>` fixture or def by a wall of a struct with no interior.
pub(super) const INTERIOR_NEEDS: &str = "an interior needs a size of at least 3 on both axes";

/// The finding that leaves a fixture unplaced.
pub(super) type Refusal = Box<Diagnostic>;

/// The side names an anchor takes.
const SIDE_NAMES: [&str; 4] = ["front", "back", "left", "right"];

/// The words that say which face of the wall an anchor sits on.
const PLACE_NAMES: [&str; 2] = ["outside", "inside"];

/// Which side of the wall a fixture's `at=<side>.outside | inside.<side>` sets it on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Anchor {
    Outside(WallSide),
    Inside(WallSide),
}

impl Anchor {
    /// The wall it stands by.
    pub(super) fn side(self) -> WallSide {
        match self {
            Self::Outside(s) | Self::Inside(s) => s,
        }
    }

    /// The face of its wall it stands against: the outer face from outside, the inner from inside.
    pub(super) fn host_face(self) -> Face {
        Toward::away_from_the_wall(self).face(self.side())
    }
}

/// Parse a fixture's `at=` value, or the refusal of any other shape.
pub(super) fn anchor_of(fixture: Fixture, member: &Member) -> Result<Anchor, Refusal> {
    anchor_in(fixture, member, ANCHORS)
}

/// [`anchor_of`] for a fixture whose `at=` takes `forms`, which its findings suggest.
pub(super) fn anchor_in(
    fixture: Fixture,
    member: &Member,
    forms: AnchorForms,
) -> Result<Anchor, Refusal> {
    let keyword = fixture.keyword;
    let refuse = |primary: String| {
        Box::new(diag_invalid_member(
            member,
            primary,
            vec![forms.note.to_owned()],
        ))
    };
    let Some(raw) = member.arguments.get("at") else {
        return Err(refuse(format!(
            "{keyword} has no `at=`, so nothing says which wall it sits by"
        )));
    };
    let ValueKind::DotRef(dotref) = &raw.value.kind else {
        let mut refusal = refuse(format!(
            "{keyword} `at=` must be a two-segment reference, not {}",
            raw.value.describe(),
        ));
        if let ValueKind::Ident(word) = &raw.value.kind
            && let Some(side) = known_or_nearest(word, &SIDE_NAMES)
        {
            let message = if forms.outside {
                format!("did you mean `at={side}.outside` or `at=inside.{side}`?")
            } else {
                format!("did you mean `at=inside.{side}`?")
            };
            refusal.notes.push(DiagnosticNote {
                span: None,
                message,
            });
        }
        return Err(refusal);
    };
    let segments = dotref.segments();
    if segments.len() != 2 {
        return Err(refuse(format!(
            "{keyword} `at={dotref}` has {} segments, and an anchor has two",
            segments.len(),
        )));
    }
    let (head, tail) = (segments[0].as_str(), segments[1].as_str());
    let refuse_with_suggestion = |primary: String, note: String| {
        let mut notes = vec![note];
        notes.extend(intended_anchor(head, tail, forms).map(|anchor| did_you_mean(&anchor)));
        Box::new(diag_invalid_member(member, primary, notes))
    };
    let not_a_side = |name: &str, example: &str| {
        refuse_with_suggestion(
            format!("{keyword} `at={dotref}`: `{name}` is not a wall side"),
            format!("a side is one of front, back, left, right, as in `at={example}`"),
        )
    };
    if tail == "outside" {
        let example = if forms.outside {
            "front.outside"
        } else {
            "inside.front"
        };
        return WallSide::from_ident(head)
            .map(Anchor::Outside)
            .ok_or_else(|| not_a_side(head, example));
    }
    if head == "inside" {
        return WallSide::from_ident(tail)
            .map(Anchor::Inside)
            .ok_or_else(|| not_a_side(tail, "inside.front"));
    }
    Err(refuse_with_suggestion(
        format!("{keyword} `at={dotref}` is not an anchor"),
        forms.note.to_owned(),
    ))
}

/// `word` as it appears in `vocabulary`, or the entry one typo from it.
fn known_or_nearest(word: &str, vocabulary: &[&'static str]) -> Option<&'static str> {
    vocabulary
        .iter()
        .copied()
        .find(|known| *known == word)
        .or_else(|| nearest_match(word, vocabulary.iter().copied()))
}

/// The `at=` anchor among `forms` that `head.tail` was likely meant as, when a segment is
/// misspelled or the two are swapped.
fn intended_anchor(head: &str, tail: &str, forms: AnchorForms) -> Option<String> {
    let (side, place) = match (
        known_or_nearest(head, &SIDE_NAMES),
        known_or_nearest(tail, &PLACE_NAMES),
    ) {
        (Some(side), Some(place)) => (side, place),
        _ => (
            known_or_nearest(tail, &SIDE_NAMES)?,
            known_or_nearest(head, &PLACE_NAMES)?,
        ),
    };
    Some(if place == "outside" && forms.outside {
        format!("at={side}.outside")
    } else {
        format!("at=inside.{side}")
    })
}

/// Read a fixture's `key=` as a non-negative integer, `0` when absent.
pub(super) fn coordinate(
    fixture: Fixture,
    member: &Member,
    key: &str,
    counts: &str,
) -> Result<u32, Refusal> {
    let Some(raw) = member.written(key) else {
        return Ok(0);
    };
    member.nonneg_u32(key).ok_or_else(|| {
        Box::new(diag_invalid_member(
            member,
            format!(
                "{} `{key}=` must be a non-negative integer that fits in u32, not {}",
                fixture.keyword,
                raw.value.describe(),
            ),
            vec![format!("`{key}=` counts {counts}")],
        ))
    })
}

/// The anchor a fixture's line names and the cell it takes there, or the finding that leaves it
/// unplaced.
pub(super) fn fixture_cell(
    fixture: Fixture,
    member: &Member,
    y_offset: u32,
    ctx: &StructCtx<'_>,
) -> Result<(Anchor, (u32, u32, u32)), Refusal> {
    let (anchor, cell) = fixture_spot(fixture, member, y_offset, ctx)?;
    Ok((anchor, cell.built(ctx)?))
}

/// The anchor a fixture's line names and the cell it takes there in the struct as written, or the
/// refusal of its line.
///
/// `<side>.outside` lands only in the overhang ring, and `inside.<side>` only strictly inside the
/// wall ring.
pub(super) fn fixture_spot(
    fixture: Fixture,
    member: &Member,
    y_offset: u32,
    ctx: &StructCtx<'_>,
) -> Result<(Anchor, Named), Refusal> {
    let anchor = anchor_of(fixture, member)?;
    let side = anchor.side();
    let offset = coordinate(
        fixture,
        member,
        "offset",
        "cells along the wall from 0, its left end seen from outside",
    )?;
    let row = Row {
        y: coordinate(
            fixture,
            member,
            "y",
            &format!(
                "rows up from 0, the base row of the struct or of the {}'s `level`",
                fixture.noun
            ),
        )?,
        level: y_offset,
    };
    let y_world = row.world();
    // The fixture's own line is asked first, so its fault is an error even when another member is
    // missing too.
    let length = ctx.footprint.wall_length(side);
    if offset >= length {
        return Err(Box::new(past_the_wall(
            fixture, member, anchor, offset, length, ctx,
        )));
    }
    if let Anchor::Inside(_) = anchor
        && let Some((primary, notes)) = inside_refusal(fixture, side, offset, length, y_world, ctx)
    {
        return Err(Box::new(diag_invalid_member(member, primary, notes)));
    }
    let fit = ctx.row_fit(
        u64::from(y_world),
        "this row",
        &format!("the {} fits", fixture.noun),
    );
    if fit == RowFit::Above {
        return Err(Box::new(above_the_struct(
            fixture, member, anchor, row, ctx,
        )));
    }
    let outside = matches!(anchor, Anchor::Outside(_));
    if outside && ctx.written_room(side) == 0 {
        return Err(Box::new(no_exterior_voxel(
            fixture, member, side, length, row, ctx,
        )));
    }
    // From here the repair is on another member, so the fixture only defers.
    let waits = displaced(fixture, side, row, outside, fit, ctx)
        .map(|(primary, note)| Box::new(diag_deferred_member_noted(member, &primary, &note)));
    let (wall_x, wall_z) = ctx
        .footprint
        .wall_column(side, offset)
        .expect("the offset lies on the wall");
    let from_the_low = |at: u32, low: u32| i64::from(at) - i64::from(low);
    let (dx, dz) = side.outward_normal();
    let step = if outside { 1 } else { -1 };
    let local = (
        from_the_low(wall_x, ctx.footprint.low.0) + i64::from(dx) * step,
        u64::from(y_world),
        from_the_low(wall_z, ctx.footprint.low.1) + i64::from(dz) * step,
    );
    Ok((anchor, Named { local, waits }))
}

/// The primary and note of the deferral that leaves a fixture unplaced until another member is
/// repaired, or `None` when nothing displaces it; `fit` is how its row fits the body.
fn displaced(
    fixture: Fixture,
    side: WallSide,
    row: Row,
    outside: bool,
    fit: RowFit,
    ctx: &StructCtx<'_>,
) -> Option<(String, String)> {
    if let RowFit::Waits(note) = fit {
        Some((row_past_the_struct(fixture, row, ctx), note))
    } else if outside && ctx.room(side) == 0 {
        // An overhang a roof is written with and does not draw is the roof's to repair.
        Some((
            no_exterior_primary(fixture, side, row, ctx),
            format!(
                "a `roof` written with an `overhang=` draws nothing, so the struct has no overhang \
                 to hold the {}; it fits once that roof draws",
                fixture.noun,
            ),
        ))
    } else {
        None
    }
}

/// The finding on a fixture whose cell lies outside the struct's block array.
pub(super) fn outside_the_array(
    fixture: Fixture,
    member: &Member,
    ctx: &StructCtx<'_>,
) -> Diagnostic {
    diag_deferred_member_noted(
        member,
        &format!(
            "{} resolved to a voxel outside the struct's block array",
            fixture.keyword
        ),
        &ctx.array_note(fixture.noun),
    )
}

/// A fixture's `y=` and the `level y=` it is written under.
#[derive(Debug, Clone, Copy)]
struct Row {
    y: u32,
    level: u32,
}

impl Row {
    /// The struct row the fixture stands on.
    fn world(self) -> u32 {
        self.y.saturating_add(self.level)
    }

    /// The row as a message names it: `y=N`, or under a raised level the level and world row too.
    fn named(self, ctx: &StructCtx<'_>) -> String {
        if self.level == 0 {
            format!("y={}", self.y)
        } else {
            format!(
                "y={} under {} (row {})",
                self.y,
                ctx.level_named(self.level),
                self.world()
            )
        }
    }
}

/// The primary of a fixture whose row is at or above `dims.y`.
fn row_past_the_struct(fixture: Fixture, row: Row, ctx: &StructCtx<'_>) -> String {
    format!(
        "{} {} does not fit in the struct (dims.y={})",
        fixture.keyword,
        row.named(ctx),
        ctx.dims.y,
    )
}

/// The refusal of a fixture whose row is above every row the struct as written reaches.
fn above_the_struct(
    fixture: Fixture,
    member: &Member,
    anchor: Anchor,
    row: Row,
    ctx: &StructCtx<'_>,
) -> Diagnostic {
    let noun = fixture.noun;
    let top = ctx.written.height.saturating_sub(1);
    let level = row.level;
    let runs_to = |highest: u32| {
        if highest == 0 {
            "`y=` takes only 0".to_owned()
        } else {
            format!("`y=` runs from 0 to {highest}")
        }
    };
    let mut notes = vec![if level == 0 {
        format!("{}, the struct's top row", runs_to(top))
    } else if let Some(highest) = top.checked_sub(level) {
        format!(
            "{} under {}, the struct's top row being {top}",
            runs_to(highest),
            ctx.level_named(level),
        )
    } else {
        format!(
            "the struct's top row is {top}, below this {noun}'s {}",
            ctx.level_named(level),
        )
    }];
    notes.extend(ctx.unread_roof_note());
    let built = ctx.dims.y;
    if built <= top {
        let rows = if built == top {
            format!("row {built} waits")
        } else {
            format!("rows {built} to {top} wait")
        };
        notes.push(format!("{rows} on {}", ctx.shortfall().members()));
    }
    // Under a level above the top row, no `y=` brings the fixture down far enough.
    notes.push(if level > top {
        format!(
            "lower the {noun}'s `level`, or {} to reach its row",
            ctx.raise()
        )
    } else {
        format!("lower the {noun}, or {} to reach its row", ctx.raise())
    });
    notes.extend(outside_needs_a_roof(fixture, anchor, ctx));
    diag_invalid_member(member, row_past_the_struct(fixture, row, ctx), notes)
}

/// The fix in a struct's body an `at=<side>.outside` fixture needs too, when no roof on it is
/// written with an overhang.
fn outside_needs_a_roof(fixture: Fixture, anchor: Anchor, ctx: &StructCtx<'_>) -> Option<String> {
    match anchor {
        Anchor::Outside(side) if ctx.written_room(side) == 0 => Some(format!(
            "an `at={}.outside` {} also needs a `roof` in {} with an `overhang=` of at least 1",
            side_name(side),
            fixture.noun,
            ctx.roof_home(),
        )),
        _ => None,
    }
}

/// The refusal of a fixture whose `offset=` is at or past its wall's length.
fn past_the_wall(
    fixture: Fixture,
    member: &Member,
    anchor: Anchor,
    offset: u32,
    length: u32,
    ctx: &StructCtx<'_>,
) -> Diagnostic {
    let name = side_name(anchor.side());
    let noun = fixture.noun;
    let thin = thin_axes(ctx);
    let notes = match anchor {
        Anchor::Outside(_) => std::iter::once(format!(
            "an `at={name}.outside` {noun} takes an `offset=` from 0 to {}",
            length - 1,
        ))
        .chain(outside_needs_a_roof(fixture, anchor, ctx))
        .collect(),
        Anchor::Inside(_) if thin.is_empty() => vec![format!(
            "an `at=inside.{name}` {noun} takes an `offset=` {}, clear of the wall's corners",
            inside_offsets(length),
        )],
        Anchor::Inside(_) => vec![
            format!(
                "the struct's {}, so no `offset=` reaches an interior voxel; {INTERIOR_NEEDS}",
                thin_sizes(&thin),
            ),
            format!(
                "grow {} and use an `offset=` {}",
                thin_growth(&thin),
                inside_offsets(length),
            ),
        ],
    };
    diag_invalid_member(
        member,
        format!(
            "{} `offset={offset}` runs past the {name} wall (length {length})",
            fixture.keyword
        ),
        notes,
    )
}

/// The size axes of `ctx` under 3, each with its extent, `w` before `h`.
pub(super) fn thin_axes(ctx: &StructCtx<'_>) -> Vec<(&'static str, u32)> {
    [("w", ctx.footprint.w), ("h", ctx.footprint.h)]
        .into_iter()
        .filter(|&(_, extent)| extent < 3)
        .collect()
}

/// `thin` as "size.w is 2 and size.h is 1".
pub(super) fn thin_sizes(thin: &[(&str, u32)]) -> String {
    thin.iter()
        .map(|(axis, extent)| format!("size.{axis} is {extent}"))
        .collect::<Vec<_>>()
        .join(" and ")
}

/// `thin` as the growth that gives the struct an interior, completing "grow …".
pub(super) fn thin_growth(thin: &[(&str, u32)]) -> String {
    thin.iter()
        .map(|(axis, _)| format!("`size.{axis}` to at least 3"))
        .collect::<Vec<_>>()
        .join(" and ")
}

/// The `offset=` values an `at=inside.<side>` fixture on a wall `length` long takes, completing
/// "an `offset=` …".
fn inside_offsets(length: u32) -> String {
    match length {
        0..=2 => "away from both ends of the wall".to_owned(),
        3 => "of 1".to_owned(),
        _ => format!("from 1 to {}", length - 2),
    }
}

/// The primary of an `at=<side>.outside` fixture with no exterior voxel beside it.
fn no_exterior_primary(fixture: Fixture, side: WallSide, row: Row, ctx: &StructCtx<'_>) -> String {
    format!(
        "{} `at={}.outside` at {} has no exterior voxel to sit on",
        fixture.keyword,
        side_name(side),
        row.named(ctx),
    )
}

/// The refusal of an `at=<side>.outside` fixture beside no roof written with an overhang, on a
/// wall `length` long.
fn no_exterior_voxel(
    fixture: Fixture,
    member: &Member,
    side: WallSide,
    length: u32,
    row: Row,
    ctx: &StructCtx<'_>,
) -> Diagnostic {
    let roof = format!(
        "give a `roof` in {} an `overhang=` of at least 1",
        ctx.roof_home(),
    );
    let fix = if thin_axes(ctx).is_empty() {
        // On row 0 an inside fixture would replace a floor block, one below the floor's top.
        let (raised, on_the_floor) = if row.world() == 0 && ctx.written.floor {
            (" y=1", ", on top of the floor")
        } else {
            ("", "")
        };
        format!(
            "{roof}, or use `at=inside.{}{raised}` with an `offset=` {}{on_the_floor}",
            side_name(side),
            inside_offsets(length),
        )
    } else {
        roof
    };
    diag_invalid_member(
        member,
        no_exterior_primary(fixture, side, row, ctx),
        vec![
            "no roof on this struct draws an overhang, so it has no voxel outside its walls"
                .to_owned(),
            fix,
        ],
    )
}

/// Why an `at=inside.<side>` fixture at an `offset=` within its wall's `length` has no interior
/// cell, as a primary and its notes, or `None`.
///
/// The interior is strictly inside the footprint's wall ring, whether or not walls paint it.
fn inside_refusal(
    fixture: Fixture,
    side: WallSide,
    offset: u32,
    length: u32,
    y: u32,
    ctx: &StructCtx<'_>,
) -> Option<(String, Vec<String>)> {
    let name = side_name(side);
    let keyword = fixture.keyword;
    let thin = thin_axes(ctx);
    let corner = offset == 0 || offset == length - 1;
    if thin.is_empty() && !corner {
        return None;
    }
    let valid_offsets = inside_offsets(length);
    if thin.is_empty() {
        let inside_it = if ctx.written.walls.course_top_at(y).is_some() {
            "belongs to the neighbouring wall"
        } else {
            "is not an interior cell of this struct"
        };
        return Some((
            format!(
                "{keyword} `at=inside.{name} offset={offset}` is at a corner of the {name} \
                 wall, so the voxel inside it {inside_it}",
            ),
            vec![format!(
                "use an `offset=` {valid_offsets} to reach an interior voxel"
            )],
        ));
    }
    let also_corner = if corner {
        format!(", and `offset={offset}` is at a corner of the {name} wall besides")
    } else {
        String::new()
    };
    let use_offset = if corner {
        format!(" and use an `offset=` {valid_offsets}")
    } else {
        String::new()
    };
    // `<side>.outside` finds a cell only in a drawn overhang.
    let outside = if ctx.room(side) > 0 && y < ctx.dims.y {
        format!(", or anchor the {} with `at={name}.outside`", fixture.noun)
    } else {
        String::new()
    };
    Some((
        format!(
            "{keyword} `at=inside.{name} offset={offset}`: the struct's {}, so it has no \
             interior voxel{also_corner}",
            thin_sizes(&thin),
        ),
        vec![
            INTERIOR_NEEDS.to_owned(),
            format!("grow {}{use_offset}{outside}", thin_growth(&thin)),
        ],
    ))
}

#[cfg(test)]
mod tests {
    use super::Toward;
    use crate::block_array::joins::Face;
    use crate::block_array::openings::WallSide;

    #[test]
    fn each_list_of_ways_is_worded_as_its_array() {
        assert_eq!(Toward::listed(&Toward::ALL), Toward::ALL_WORDS);
        assert_eq!(
            Toward::listed(&Toward::HORIZONTAL),
            Toward::HORIZONTAL_WORDS
        );
    }

    /// `out` is each wall's outward normal, `right` the way its `offset=` grows, and `up` and
    /// `down` the same from every wall.
    #[test]
    fn a_fixture_turns_by_the_walls_own_axes() {
        for side in [
            WallSide::Front,
            WallSide::Back,
            WallSide::Left,
            WallSide::Right,
        ] {
            let flat = |toward: Toward| {
                let (dx, _, dz) = toward.face(side).step();
                (dx, dz)
            };
            assert_eq!(flat(Toward::Out), side.outward_normal(), "{side:?}");
            assert_eq!(flat(Toward::Right), side.along(), "{side:?}");
            let (dx, dz) = side.outward_normal();
            assert_eq!(flat(Toward::In), (-dx, -dz), "{side:?}");
            let (dx, dz) = side.along();
            assert_eq!(flat(Toward::Left), (-dx, -dz), "{side:?}");
            assert_eq!(Toward::Up.face(side), Face::Up, "{side:?}");
            assert_eq!(Toward::Down.face(side), Face::Down, "{side:?}");
        }
    }
}

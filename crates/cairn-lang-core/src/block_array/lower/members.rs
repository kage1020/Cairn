//! The paint set of a body: its members, the phase that paints each, and the material each reads.

use std::cell::RefCell;
use std::collections::HashSet;

use crate::diagnostic::{Diagnostic, DiagnosticNote};
use crate::intent::{BindingKey, DefIr, Member, MemberRole, ValueWithSpan};
use crate::prose::and_list;
use crate::resolve::{LibraryRow, ScopeResolution, form_word, member_form};

use crate::block_array::args::{diag_invalid_member, member_or_slot_span};
use crate::block_array::geometry::{Cell, Plot};
use crate::block_array::material::{
    IdOrigin, MaterialDeferred, TargetRegistry, resolve_block_state, validated_spelling,
};
use crate::block_array::openings::WallSide;
pub(super) use crate::block_array::openings::side_name;
use crate::block_array::wall_column::WallColumn;
use crate::block_array::{Bbox, BlockState, Dims, PaletteIndex};

use super::canvas::ScopePalette;
use super::hull::Hulls;
use super::phase::Phase;
use super::repeat::{Repeat, Repeats};
use super::roof_cells::RoofSeat;
use super::softened::softened_unbuilt;
use super::storey::Storey;
use super::token_diag::{
    IdSite, MemberFallback, NamedBy, TokenSite, check_state_literal, diag_abstract_token,
    diag_state_unmapped, diag_undeclared_id, diag_unknown_abstract_token,
};
use super::written::Written;

/// What a member's painter reads of its body, and of the section of it the member stands in.
pub(super) struct StructCtx<'a> {
    pub(super) scope: Option<&'a ScopeResolution>,
    pub(super) registry: Option<&'a dyn TargetRegistry>,
    /// The file's defs, which a `place` line builds ahead of the furniture library's.
    pub(super) defs: &'a [DefIr],
    pub(super) theme_missing: bool,
    pub(super) dims: Dims,
    /// The array cell `at=0,0,0` on a line in the body names.
    pub(super) at_origin: Cell,
    /// The array columns the section's `size=` covers.
    pub(super) footprint: Plot,
    /// The `level` that writes that footprint, `None` for the body's own section.
    pub(super) level: Option<&'a Member>,
    /// The row the section is measured from, `0` for the body's own.
    pub(super) base: u32,
    /// How many columns its roofs reach past the footprint.
    pub(super) overhang: u32,
    /// The row a roof seats on: the walls' highest, or with no walls the columns', `0` with neither.
    /// A cut checks [`StructCtx::wall_column`] instead.
    pub(super) seat: u32,
    /// Rows the tallest roof that draws rises above [`Self::seat`].
    pub(super) rise: u32,
    /// The `y` extent the own rows of the members that build reach.
    pub(super) own_rows: u32,
    /// Every row the walls members paint, gaps and all; ports read this same column.
    pub(super) wall_column: WallColumn,
    /// The `(level y, height)` of each `walls` member that paints.
    pub(super) painting_walls: Vec<(u32, u32)>,
    /// Which section keeps each cell of the body's walls, floors and roofs.
    pub(super) hulls: &'a Hulls,
    /// The section's index in [`Self::hulls`].
    pub(super) index: usize,
    /// The struct as written, which a member's own line is judged against.
    pub(super) written: Written,
    /// The span start of each member a well-formed actuator patch binds a signal to.
    pub(super) patched: &'a HashSet<usize>,
    /// The copies of each raw member a `raw_repeat` holds.
    pub(super) repeats: &'a Repeats,
    /// The body's `level`s, for a `staircase` or `ladder` to climb to.
    pub(super) storeys: &'a [Storey<'a>],
    /// The body's paint set, each member with its level's `y` offset, in the order a canvas
    /// numbers them.
    pub(super) paint_set: &'a [(u32, &'a Member)],
    /// The index in [`Self::paint_set`] of each member of the section, in order.
    pub(super) own_members: Vec<u32>,
    /// The span start of each member built from its default, its binding missing or refused.
    pub(super) defaulted: &'a RefCell<HashSet<usize>>,
}

/// The [`StructCtx`] each member of a body is painted with.
pub(super) struct Contexts<'a> {
    /// One per section of the body, its own first.
    pub(super) sections: Vec<StructCtx<'a>>,
    /// Per member of the paint set, its section's index in [`Self::sections`].
    pub(super) section_of: &'a [usize],
}

impl<'a> Contexts<'a> {
    /// The context of the section the member at `index` of the paint set stands in.
    pub(super) fn of(&self, index: u32) -> &StructCtx<'a> {
        &self.sections[self.section_of[index as usize]]
    }

    /// The member at `index` of the paint set, with its level's `y` offset.
    pub(super) fn member(&self, index: u32) -> (u32, &'a Member) {
        self.sections[0].paint_set[index as usize]
    }

    /// Every `door` and `window` of the body, with the context of its section and its level's `y`
    /// offset.
    pub(super) fn openings(
        &self,
    ) -> impl Iterator<Item = (&StructCtx<'a>, (u32, &'a Member))> + '_ {
        let sections = self.sections.iter();
        sections.flat_map(|ctx| ctx.openings().map(move |opening| (ctx, opening)))
    }

    /// The context of the body's own section.
    pub(super) fn body(&self) -> &StructCtx<'a> {
        &self.sections[0]
    }
}

impl<'a> StructCtx<'a> {
    /// Record that `member` is built from its default.
    pub(super) fn built_from_default(&self, member: &Member) {
        self.defaulted.borrow_mut().insert(member.span.start);
    }

    /// The copies `member` is written as: its `raw_repeat`'s, or the one line.
    pub(super) fn repeat_of(&self, member: &Member) -> Repeat {
        self.repeats
            .get(&member.span.start)
            .copied()
            .unwrap_or(Repeat::ONCE)
    }

    /// The note on a `noun` some cell of which lies outside the block array, giving its size.
    pub(super) fn array_note(&self, noun: &str) -> String {
        format!(
            "the struct's block array is {}x{}x{} cells, its `size=` footprint with any overhang \
             around it; move the {noun} so that every cell of it lies inside",
            self.dims.x, self.dims.y, self.dims.z,
        )
    }

    /// Where the section's roofs are drawn.
    pub(super) fn roof_seat(&self) -> RoofSeat {
        RoofSeat {
            footprint: self.footprint,
            overhang: self.overhang,
            row: self.seat,
        }
    }

    /// The cells over the footprint from row `low` to row `high`.
    pub(super) fn footprint_box(&self, low: u32, high: u32) -> Bbox {
        let Plot { low: (x, z), w, h } = self.footprint;
        Bbox::spanning(
            (x, low, z),
            (
                x.saturating_add(w).saturating_sub(1),
                high,
                z.saturating_add(h).saturating_sub(1),
            ),
        )
    }

    /// The cell `u` columns along the `side` wall on row `y`, or `None` past the wall's end or the
    /// block array's top.
    pub(super) fn wall_cell(&self, side: WallSide, u: u32, y: u32) -> Option<Cell> {
        let (x, z) = self.footprint.wall_column(side, u)?;
        (y < self.dims.y).then_some((x, y, z))
    }

    /// How many columns the block array holds past the `side` wall.
    pub(super) fn room(&self, side: WallSide) -> u32 {
        let Plot { low: (x, z), w, h } = self.footprint;
        match side {
            WallSide::Left => x,
            WallSide::Back => z,
            WallSide::Right => self.dims.x.saturating_sub(x.saturating_add(w)),
            WallSide::Front => self.dims.z.saturating_sub(z.saturating_add(h)),
        }
    }

    /// [`Self::room`] in the struct as written.
    pub(super) fn written_room(&self, side: WallSide) -> u32 {
        self.room(side)
            .saturating_sub(self.at_origin.0)
            .saturating_add(self.written.ring)
    }

    /// The footprint, from the low corner of the body's `size=`.
    pub(super) fn body_footprint(&self) -> Plot {
        let (x, z) = self.footprint.low;
        Plot {
            low: (x - self.at_origin.0, z - self.at_origin.2),
            ..self.footprint
        }
    }

    /// What the footprint belongs to, as a message names it: "struct" or "level".
    pub(super) fn footed(&self) -> &'static str {
        match self.level {
            None => "struct",
            Some(_) => "level",
        }
    }

    /// The `level` with the base row `y`, as a message names it to a member under it:
    /// `` `level y=4` `` or `` `level at=3,4,0` ``.
    pub(super) fn level_named(&self, y: u32) -> String {
        match self.level {
            None => format!("`level y={y}`"),
            Some(level) => format!("`level {}`", level.level_placing()),
        }
    }

    /// Where a roof over the footprint is written, completing "a `roof` in …".
    pub(super) fn roof_home(&self) -> &'static str {
        match self.level {
            None => "the struct's body",
            Some(_) => "its `level`",
        }
    }

    /// The members of the section, each after its index in [`Self::paint_set`] and with its level's
    /// `y` offset.
    pub(super) fn section(&self) -> impl Iterator<Item = (u32, (u32, &'a Member))> + '_ {
        self.own_members
            .iter()
            .map(|&index| (index, self.paint_set[index as usize]))
    }

    /// Every `villager` of the body, for a `trade` to name.
    pub(super) fn villagers(&self) -> impl Iterator<Item = &'a Member> + '_ {
        self.paint_set
            .iter()
            .map(|(_, member)| *member)
            .filter(|member| matches!(member.role, MemberRole::Villager))
    }

    /// Every `door` and `window` of the section, with its level's `y` offset.
    pub(super) fn openings(&self) -> impl Iterator<Item = (u32, &'a Member)> + '_ {
        self.section()
            .map(|(_, placed)| placed)
            .filter(|(_, member)| matches!(member.role, MemberRole::Door | MemberRole::Window))
    }

    /// The note on a refusal above the struct as written when a roof whose shape does not read
    /// may raise its top row, or `None`.
    pub(super) fn unread_roof_note(&self) -> Option<String> {
        (self.written.reach > self.written.height).then(|| {
            format!(
                "a `roof` whose `kind=` or `slope_to=` does not read may raise it to row {}",
                self.written.reach - 1,
            )
        })
    }

    /// What a note tells the author to do for a row above the struct, completing "…, or … to reach
    /// its rows".
    pub(super) fn raise(&self) -> &'static str {
        if self.written.placed_walls.is_empty() {
            "stand a `column` or a `fill`"
        } else {
            "raise the `walls`"
        }
    }

    /// Which members keep [`Self::dims`] below the written height.
    pub(super) fn shortfall(&self) -> Shortfall {
        Shortfall {
            walls: !self.written.placed_walls.is_empty() && self.written.seat > self.seat,
            roof: self.written.rise > self.rise,
            own: self.written.own_rows > self.own_rows,
        }
    }

    /// How a member whose top row is `top` fits the body; a wait's note says of `rows` that
    /// `outcome` happens once the member it waits on builds.
    pub(super) fn row_fit(&self, top: u64, rows: &str, outcome: &str) -> RowFit {
        let written = &self.written;
        let above_written = top >= u64::from(written.height);
        if above_written && !written.unplaced_walls && top >= u64::from(written.reach) {
            return RowFit::Above;
        }
        let note = if above_written && written.unplaced_walls {
            unplaced_walls_note(rows, outcome)
        } else if above_written {
            format!(
                "a `roof` whose `kind=` or `slope_to=` does not read may rise to {rows}; \
                 {outcome} once that roof draws"
            )
        } else if top >= u64::from(self.dims.y) {
            self.shortfall().note(rows, outcome)
        } else {
            return RowFit::Fits;
        };
        RowFit::Waits(note)
    }
}

/// How a member's top row stands against the rows of its body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum RowFit {
    /// The body holds it.
    Fits,
    /// It is above every row the struct as written reaches.
    Above,
    /// It is above the body as built until another member builds, as the note says.
    Waits(String),
}

/// Which members keep the struct built below the struct as written.
#[derive(Debug, Clone, Copy)]
pub(super) struct Shortfall {
    /// A `walls` member that would reach higher paints nothing.
    walls: bool,
    /// A `roof` that would rise higher draws nothing.
    roof: bool,
    /// A member whose own rows would reach higher paints nothing.
    own: bool,
}

impl Shortfall {
    /// Each member the missing rows wait on, as a note names it.
    fn named(self) -> Vec<String> {
        [
            (self.walls, "a `walls` member that paints nothing"),
            (self.roof, "a `roof` that draws nothing"),
            (self.own, "a `floor` or `fill` that paints nothing"),
        ]
        .into_iter()
        .filter(|(waits, _)| *waits)
        .map(|(_, name)| name.to_owned())
        .collect()
    }

    /// The members the missing rows wait on, completing "rows N to M wait on …".
    pub(super) fn members(self) -> String {
        and_list(&self.named()).unwrap_or_else(|| "a member that builds nothing".to_owned())
    }

    /// The note on a member deferred to `rows` the struct as written reaches and the struct built
    /// does not, with `outcome` saying what happens to it then: "the stair is built".
    pub(super) fn note(self, rows: &str, outcome: &str) -> String {
        let waits = self.named();
        match self {
            _ if waits.len() > 1 => format!(
                "{} keep the struct below {rows}; {outcome} once {} build",
                self.members(),
                if waits.len() == 2 { "both" } else { "they all" },
            ),
            Self { roof: true, .. } => format!(
                "a `roof` that would rise to {rows} draws nothing; {outcome} once that roof draws"
            ),
            Self { own: true, .. } => format!(
                "a `floor` or `fill` that would reach {rows} paints nothing; {outcome} once that \
                 member's material resolves to a block"
            ),
            Self { .. } => format!(
                "a `walls` member that would reach {rows} paints nothing; {outcome} once that \
                 member's material resolves to a block"
            ),
        }
    }
}

/// What the phase model does with a member.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum MemberDisposition {
    /// Evaluated in this phase, and paints voxels there.
    Paints(Phase),
    /// Reserves something a later pass reads and paints nothing; its shape is still checked.
    Reserves,
    /// The check pass refuses its line, so this pass builds and reports nothing for it.
    Refused,
}

/// Where a member's role puts it, per `spec/compilation` "Phase evaluation".
///
/// Every role is spelled out, so a new one fails the compile here instead of panicking later.
pub(super) fn member_disposition(member: &Member) -> MemberDisposition {
    match &member.role {
        MemberRole::Fill if member.pours_fluid() => MemberDisposition::Paints(Phase::Fluids),
        MemberRole::Floor | MemberRole::Walls | MemberRole::Fill | MemberRole::Column => {
            MemberDisposition::Paints(Phase::Massing)
        }
        MemberRole::Roof | MemberRole::Stair | MemberRole::Beam => {
            MemberDisposition::Paints(Phase::Envelope)
        }
        MemberRole::Door
        | MemberRole::Window
        | MemberRole::Arch
        | MemberRole::Staircase
        | MemberRole::Ladder => MemberDisposition::Paints(Phase::Openings),
        MemberRole::PressurePlate
        | MemberRole::Lever
        | MemberRole::Button
        | MemberRole::Daylight
        | MemberRole::Observer
        | MemberRole::Lamp
        | MemberRole::Piston
        | MemberRole::Dispenser
        | MemberRole::Chest
        | MemberRole::Trapdoor
        | MemberRole::NoteBlock
        | MemberRole::Sign
        | MemberRole::Bed
        | MemberRole::Painting
        | MemberRole::ItemFrame
        | MemberRole::ArmorStand
        | MemberRole::Villager
        | MemberRole::Trade
        | MemberRole::TextDisplay
        | MemberRole::BlockDisplay
        | MemberRole::ItemDisplay
        | MemberRole::Hologram
        | MemberRole::Spawn
        | MemberRole::Repeater
        | MemberRole::Comparator
        | MemberRole::RedstoneTorch
        | MemberRole::RedstoneDust
        | MemberRole::Place => MemberDisposition::Paints(Phase::Fixtures),
        MemberRole::RawBlock | MemberRole::RawFill => MemberDisposition::Paints(Phase::Raw),
        MemberRole::Circuit => MemberDisposition::Reserves,
        MemberRole::Connect | MemberRole::Other(_) => MemberDisposition::Refused,
        MemberRole::Level | MemberRole::RawRepeat => unreachable!(
            "`{}` members must be flattened before phase-bucketing (see `PaintSet`)",
            member.role.keyword(),
        ),
    }
}

/// The note on an opening deferred because the `walls` member written to hold its rows paints
/// nothing.
pub(super) const UNPAINTED_COURSE: &str = "a `walls` member written to hold these rows paints \
                                           nothing; the opening is cut once that member's \
                                           material resolves to a block";

/// The note on a member deferred because a `walls` member under a `level` that is not placed may
/// hold `rows`, with `outcome` saying what happens to it then: "the door is cut".
pub(super) fn unplaced_walls_note(rows: &str, outcome: &str) -> String {
    format!(
        "a `level` that is not placed holds a `walls` member that may reach {rows}; {outcome} once \
         that `level` is placed"
    )
}

/// A member's `mat_slot=` binding, resolved without touching the palette.
#[derive(Debug)]
pub(super) enum MemberState {
    /// The block state the binding names.
    Bound(BlockState),
    /// No material, with the diagnostic saying why reported; a geometry member falls back.
    Unbound,
    /// A state literal the pinned target refuses, already reported; the member is not built.
    Refused,
}

impl MemberState {
    /// The bound block state, or `None` for a member that paints nothing from its binding.
    pub(super) fn bound(self) -> Option<BlockState> {
        match self {
            Self::Bound(state) => Some(state),
            Self::Unbound | Self::Refused => None,
        }
    }
}

/// What reads a slot, which the findings on its binding are worded for.
#[derive(Debug, Clone, Copy)]
pub(super) enum SlotReader<'a> {
    /// The member's own line.
    Line,
    /// A `fill` of the furniture library's def of this name, which is no line of the file.
    Library(&'a str),
}

impl SlotReader<'_> {
    /// Where the slot's `@token` was read from, for a member of `role`.
    fn token_site(self, role: &MemberRole) -> TokenSite {
        match self {
            Self::Line => TokenSite::MemberSlot(MemberFallback::for_role(role)),
            Self::Library(_) => TokenSite::LibrarySlot,
        }
    }

    /// The note, if any, that closes each finding on the binding of `slot`, which `row` binds,
    /// when the reader cannot build from it.
    fn note(self, slot: &str, row: Option<LibraryRow>) -> Option<DiagnosticNote> {
        let Self::Library(def) = self else {
            return None;
        };
        let message = match row? {
            LibraryRow::Own => format!(
                "the furniture library's `{def}` reads this slot; drop the row so the library's \
                 own theme binds it"
            ),
            // A line of the file reads the row too, which dropping it would leave unbound.
            LibraryRow::Shared => return None,
            LibraryRow::Absent => format!(
                "the furniture library's `{def}` reads slot `{slot}`, which the library's own theme \
                 binds; bind `{slot}` in the body's theme to build that part from another block"
            ),
        };
        Some(DiagnosticNote {
            span: None,
            message,
        })
    }
}

/// Resolve a member's `mat_slot=` binding into a [`MemberState`], with each finding it raises.
pub(super) fn resolve_member_state(
    member: &Member,
    scope: Option<&ScopeResolution>,
    registry: Option<&dyn TargetRegistry>,
    diagnostics: &mut Vec<Diagnostic>,
    theme_missing: bool,
) -> MemberState {
    resolve_slot_state(
        member,
        SlotReader::Line,
        scope,
        registry,
        diagnostics,
        theme_missing,
    )
}

/// [`resolve_member_state`] for the slot `reader` reads, its findings worded for that reader.
pub(super) fn resolve_slot_state(
    member: &Member,
    reader: SlotReader<'_>,
    scope: Option<&ScopeResolution>,
    registry: Option<&dyn TargetRegistry>,
    diagnostics: &mut Vec<Diagnostic>,
    theme_missing: bool,
) -> MemberState {
    if theme_missing || member.read_slot().is_none() {
        return MemberState::Unbound;
    }
    let Some(binding) = scope.and_then(|scope| scope.members.get(&member.span.start)) else {
        return MemberState::Unbound;
    };
    // INVARIANT(upstream-diagnosed): the resolver reports every reason `slot_value` is `None` but
    // a slot only a sibling variant binds, which `softened_unbuilt` reports, or `softened_fallback`
    // for a member built from its default block.
    let Some(slot_value) = binding.slot_value.as_ref() else {
        diagnostics.extend(softened_unbuilt(member, scope));
        return MemberState::Unbound;
    };
    let raised = diagnostics.len();
    let state = bound_slot(member, reader, slot_value, registry, diagnostics);
    let note = || reader.note(member.read_slot()?, binding.library_row);
    if let (MemberState::Unbound | MemberState::Refused, Some(note)) = (&state, note()) {
        for finding in &mut diagnostics[raised..] {
            finding.notes.push(note.clone());
        }
    }
    state
}

/// What `slot_value`, the binding of the slot `member` reads, resolves to, with each finding
/// pushed to `diagnostics`.
fn bound_slot(
    member: &Member,
    reader: SlotReader<'_>,
    slot_value: &ValueWithSpan,
    registry: Option<&dyn TargetRegistry>,
    diagnostics: &mut Vec<Diagnostic>,
) -> MemberState {
    if member_form(&slot_value.value).is_some() {
        diagnostics.push(diag_member_form_bound(member, reader, slot_value));
        return MemberState::Unbound;
    }
    let site = reader.token_site(&member.role);
    let unbound = match resolve_block_state(slot_value, registry) {
        Ok(state)
            if check_state_literal(
                slot_value,
                &state,
                IdSite::Semantic(site),
                registry,
                diagnostics,
            ) =>
        {
            return MemberState::Bound(state);
        }
        Ok(_) => return MemberState::Refused,
        Err(unbound) => unbound,
    };
    match unbound {
        MaterialDeferred::Abstract(token) => {
            diagnostics.push(diag_abstract_token(
                member_or_slot_span(member, slot_value),
                &token,
                site,
            ));
        }
        MaterialDeferred::UnknownAbstract { token, suggestion } => {
            diagnostics.push(diag_unknown_abstract_token(
                member_or_slot_span(member, slot_value),
                &token,
                suggestion.as_deref(),
                site,
            ));
        }
        MaterialDeferred::UnknownId(unknown) => {
            diagnostics.push(diag_undeclared_id(
                slot_value.span.clone(),
                &unknown,
                IdSite::Semantic(site),
                registry,
            ));
        }
        // INVARIANT(upstream-diagnosed): `check_slot_targets` reports `E_UNKNOWN_SLOT_TARGET`.
        MaterialDeferred::AlreadyDiagnosed => {}
    }
    MemberState::Unbound
}

/// The `E_INVALID_MEMBER` on a member other than a `hologram` whose slot binds a member form.
fn diag_member_form_bound(
    member: &Member,
    reader: SlotReader<'_>,
    slot_value: &ValueWithSpan,
) -> Diagnostic {
    let keyword = member.role.keyword();
    let slot = member.read_slot().unwrap_or_default();
    let form = form_word(&slot_value.value);
    let bind = format!("bind `{slot}` to a block, as `slot {slot} -> @oak_planks`");
    let (subject, note) = match reader {
        SlotReader::Line => (
            format!("{keyword} `mat_slot={slot}`"),
            format!("{bind}, or give the {keyword} a slot that binds one"),
        ),
        SlotReader::Library(_) => (format!("slot `{slot}`"), bind),
    };
    let mut diagnostic = diag_invalid_member(
        member,
        format!("{subject} binds the member form `{form}`, which only a `hologram` is built as"),
        vec![note],
    );
    diagnostic.span = member_or_slot_span(member, slot_value);
    diagnostic
}

/// The block a theme selector row binds `key` to on `member`, or `None` when no row does or after
/// the finding that says the target cannot build its value.
pub(super) fn bound_block(
    member: &Member,
    key: BindingKey,
    ctx: &StructCtx<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<BlockState> {
    let value = ctx
        .scope?
        .members
        .get(&member.span.start)?
        .selector_extras
        .get(key.key())?;
    let site = TokenSite::Binding(key);
    let unbound = match resolve_block_state(value, ctx.registry) {
        Ok(state) => {
            if !check_state_literal(
                value,
                &state,
                IdSite::Semantic(site),
                ctx.registry,
                diagnostics,
            ) {
                return None;
            }
            let unmapped = ctx.registry.and_then(|registry| {
                diag_state_unmapped(value.span.clone(), &state, registry, NamedBy::Part(key))
            });
            return match unmapped {
                Some(finding) => {
                    diagnostics.push(finding);
                    None
                }
                None => Some(state),
            };
        }
        Err(unbound) => unbound,
    };
    match unbound {
        MaterialDeferred::Abstract(token) => {
            diagnostics.push(diag_abstract_token(value.span.clone(), &token, site));
        }
        MaterialDeferred::UnknownAbstract { token, suggestion } => {
            diagnostics.push(diag_unknown_abstract_token(
                value.span.clone(),
                &token,
                suggestion.as_deref(),
                site,
            ));
        }
        MaterialDeferred::UnknownId(unknown) => {
            diagnostics.push(diag_undeclared_id(
                value.span.clone(),
                &unknown,
                IdSite::Semantic(site),
                ctx.registry,
            ));
        }
        // INVARIANT(upstream-diagnosed): `check_slot_targets` reports `E_UNKNOWN_SLOT_TARGET`.
        MaterialDeferred::AlreadyDiagnosed => {}
    }
    None
}

/// The block a member is built from when no `mat_slot=` binds one: the pack's `token`, or
/// `base_id` when no pack declares it, checked against the target.
///
/// # Errors
///
/// The `E_UNKNOWN_ID` for an id the target neither declares nor writes under another id.
pub(super) fn default_block_id(
    member: &Member,
    registry: Option<&dyn TargetRegistry>,
    token: &'static str,
    base_id: &'static str,
) -> Result<String, Box<Diagnostic>> {
    let (state, origin) = match registry.and_then(|r| r.lookup(token)) {
        Some(state) => (
            state,
            IdOrigin::Catalog {
                token: token.to_owned(),
            },
        ),
        None => (BlockState::bare(base_id), IdOrigin::Builtin { token }),
    };
    validated_spelling(state, registry, &origin)
        .map(|state| state.id)
        .map_err(|unknown| {
            let site = TokenSite::MemberSlot(MemberFallback::for_role(&member.role));
            Box::new(diag_undeclared_id(
                member.span.clone(),
                &unknown,
                IdSite::Semantic(site),
                registry,
            ))
        })
}

/// [`resolve_member_state`], interned.
pub(super) fn palette_index_for(
    member: &Member,
    scope: Option<&ScopeResolution>,
    registry: Option<&dyn TargetRegistry>,
    palette: &mut ScopePalette,
    diagnostics: &mut Vec<Diagnostic>,
    theme_missing: bool,
) -> Option<PaletteIndex> {
    resolve_member_state(member, scope, registry, diagnostics, theme_missing)
        .bound()
        .map(|state| palette.intern(state))
}

/// Whether the pinned target refuses the material of `member`, which then is not built.
pub(super) fn material_refused(
    member: &Member,
    scope: Option<&ScopeResolution>,
    registry: Option<&dyn TargetRegistry>,
    theme_missing: bool,
) -> bool {
    let mut ignored_diagnostics = Vec::new();
    let state = resolve_member_state(
        member,
        scope,
        registry,
        &mut ignored_diagnostics,
        theme_missing,
    );
    matches!(state, MemberState::Refused)
}

/// Whether this member will put a block anywhere, asked as the massing phase paints it.
pub(super) fn member_will_paint(
    member: &Member,
    scope: Option<&ScopeResolution>,
    registry: Option<&dyn TargetRegistry>,
    theme_missing: bool,
) -> bool {
    let mut ignored_diagnostics = Vec::new();
    resolve_member_state(
        member,
        scope,
        registry,
        &mut ignored_diagnostics,
        theme_missing,
    )
    .bound()
    .is_some()
}

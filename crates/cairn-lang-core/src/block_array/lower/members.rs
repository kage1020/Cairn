//! The paint set of a body: its members, the phase that paints each, and the material each reads.

use std::cell::RefCell;
use std::collections::HashSet;

use crate::diagnostic::{Diagnostic, DiagnosticNote};
use crate::intent::{BindingKey, DefIr, Member, MemberRole, ValueWithSpan};
use crate::resolve::{LibraryRow, ScopeResolution, form_word, member_form};

use crate::block_array::args::{
    diag_deferred_member_noted, diag_invalid_member, member_or_slot_span,
};
use crate::block_array::material::{
    IdOrigin, MaterialDeferred, TargetRegistry, resolve_block_state, validated_spelling,
};
use crate::block_array::openings::WallSide;
pub(super) use crate::block_array::openings::side_name;
use crate::block_array::wall_column::WallColumn;
use crate::block_array::{Bbox, BlockState, Dims, PaletteIndex};

use super::canvas::ScopePalette;
use super::phase::Phase;
use super::repeat::{Repeat, Repeats, diag_empty_repeat, read_repeat};
use super::roof_kind::roof_line_refused;
use super::softened::softened_unbuilt;
use super::token_diag::{
    IdSite, MemberFallback, NamedBy, TokenSite, check_state_literal, diag_abstract_token,
    diag_state_unmapped, diag_undeclared_id, diag_unknown_abstract_token,
};
use super::written::Written;

/// Per-body context every member painter reads.
pub(super) struct StructCtx<'a> {
    pub(super) scope: Option<&'a ScopeResolution>,
    pub(super) registry: Option<&'a dyn TargetRegistry>,
    /// The file's defs, which a `place` line builds ahead of the furniture library's.
    pub(super) defs: &'a [DefIr],
    pub(super) theme_missing: bool,
    pub(super) dims: Dims,
    pub(super) overhang: u32,
    pub(super) interior_w: u32,
    pub(super) interior_h: u32,
    /// The row a roof seats on: the walls' highest, or with no walls the columns', `0` with neither.
    /// A cut checks [`StructCtx::wall_column`] instead.
    pub(super) seat: u32,
    /// The member whose top row is [`Self::seat`], `None` with neither.
    pub(super) seated_on: Option<&'a Member>,
    /// Rows the tallest roof that draws rises above [`Self::seat`].
    pub(super) rise: u32,
    /// Every row the walls members paint, gaps and all; ports read this same column.
    pub(super) wall_column: WallColumn,
    /// The `(level y, height)` of each `walls` member that paints.
    pub(super) painting_walls: Vec<(u32, u32)>,
    /// Whether the walls that end at [`Self::seat`] carry on up to the roof.
    pub(super) walls_rise: bool,
    /// The struct as written, which a member's own line is judged against.
    pub(super) written: Written<'a>,
    /// The span start of each member a well-formed actuator patch binds a signal to.
    pub(super) patched: HashSet<usize>,
    /// The copies of each raw member a `raw_repeat` holds.
    pub(super) repeats: &'a Repeats,
    /// Every `door` and `window` of the paint set, with its level's `y` offset, for a `beam` to
    /// rest on.
    pub(super) openings: Vec<(u32, &'a Member)>,
    /// Every `villager` of the paint set, for a `trade` to name.
    pub(super) villagers: Vec<&'a Member>,
    /// The flattened paint list, in the order a canvas numbers its members.
    pub(super) paint_set: Vec<&'a Member>,
    /// The span start of each member built from its default, its binding missing or refused.
    pub(super) defaulted: RefCell<HashSet<usize>>,
}

impl StructCtx<'_> {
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

    /// The cells over the body's `size=` footprint from row `low` to row `high`.
    pub(super) fn footprint_box(&self, low: u32, high: u32) -> Bbox {
        let o = self.overhang;
        Bbox::spanning(
            (o, low, o),
            (
                o.saturating_add(self.interior_w).saturating_sub(1),
                high,
                o.saturating_add(self.interior_h).saturating_sub(1),
            ),
        )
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
    pub(super) fn shortfall(&self) -> Shortfall<'_> {
        let written = &self.written;
        Shortfall {
            own: written
                .own
                .filter(|&(_, rows)| rows == written.height)
                .map(|(keyword, _)| keyword),
            walls: !written.placed_walls.is_empty() && written.seat > self.seat,
            roof: written.rise > self.rise,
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
pub(super) struct Shortfall<'a> {
    /// The keyword of a member that builds nothing and would reach the written height by its own
    /// rows.
    own: Option<&'a str>,
    /// A `walls` member that would reach higher paints nothing.
    walls: bool,
    /// A `roof` that would rise higher draws nothing.
    roof: bool,
}

impl Shortfall<'_> {
    /// The members the missing rows wait on, completing "rows N to M wait on …".
    pub(super) fn members(self) -> String {
        match self {
            Self { own: Some(own), .. } => return format!("a `{own}` that builds nothing"),
            Self {
                walls: true,
                roof: true,
                ..
            } => "a `walls` member that paints nothing and a `roof` that draws nothing",
            Self { roof: true, .. } => "a `roof` that draws nothing",
            Self { .. } => "a `walls` member that paints nothing",
        }
        .to_owned()
    }

    /// The note on a member deferred to `rows` the struct as written reaches and the struct built
    /// does not, with `outcome` saying what happens to it then: "the stair is built".
    pub(super) fn note(self, rows: &str, outcome: &str) -> String {
        match self {
            Self { own: Some(own), .. } => format!(
                "a `{own}` that would reach {rows} builds nothing; {outcome} once every slot it \
                 reads resolves"
            ),
            Self {
                walls: true,
                roof: true,
                ..
            } => format!(
                "a `walls` member that paints nothing and a `roof` that draws nothing keep the \
                 struct below {rows}; {outcome} once both build"
            ),
            Self { roof: true, .. } => format!(
                "a `roof` that would rise to {rows} draws nothing; {outcome} once that roof draws"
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
        MemberRole::Door | MemberRole::Window | MemberRole::Arch => {
            MemberDisposition::Paints(Phase::Openings)
        }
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
            "`{}` members must be flattened before phase-bucketing (see `flatten_members`)",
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

/// The note on a `level` with no `y=`, saying what one is.
const LEVEL_Y_FORM: &str = "write `level y=N`, where `N` is a non-negative integer: the members \
                            under it are measured from row `N`, as the members of the body are \
                            from row 0";

/// The `E_INVALID_MEMBER` on a `level` whose `y=` is missing or not a non-negative integer.
fn level_offset_refusal(level: &Member) -> Diagnostic {
    let primary = match level.arguments.get("y") {
        Some(raw) => format!(
            "level `y=` must be a non-negative integer that fits in u32, not {}",
            raw.value.describe(),
        ),
        None => "level has no `y=`, so nothing says which row its members stand on".to_owned(),
    };
    diag_invalid_member(level, primary, vec![LEVEL_Y_FORM.to_owned()])
}

/// Flatten `level` and `raw_repeat` blocks into the body's paint set, each member with its level's
/// `y` offset, and the copies of each raw member a `raw_repeat` holds.
///
/// Sizing reads the same list, so the volume and the paint agree on which members count.
pub(super) fn flatten_members<'a>(
    members: &'a [Member],
    diagnostics: &mut Vec<Diagnostic>,
) -> (Vec<(u32, &'a Member)>, Repeats) {
    let mut out: Vec<(u32, &'a Member)> = Vec::new();
    let mut repeats = Repeats::new();
    let roofed_at = roofed_at(members);
    for member in members {
        if matches!(member.role, MemberRole::Level) {
            let Some(y_offset) = member.nonneg_u32("y") else {
                // `check` refuses a level with members under it and no offset as
                // `E_UNSUPPORTED_NESTING`.
                if member.children.members.is_empty() {
                    diagnostics.push(level_offset_refusal(member));
                }
                continue;
            };
            for child in &member.children.members {
                // `check` refuses a level inside a level as `E_UNSUPPORTED_NESTING`.
                if matches!(child.role, MemberRole::Level) {
                    continue;
                }
                if matches!(child.role, MemberRole::Roof) && y_offset != roofed_at {
                    // A roof's own line is read first, so the deferral hides none of its faults.
                    if !roof_line_refused(child, diagnostics) {
                        diagnostics.push(diag_deferred_member_noted(
                            child,
                            "a `roof` over a lower storey is not yet supported",
                            &lower_roof_note(roofed_at),
                        ));
                    }
                    continue;
                }
                push_painted(y_offset, child, &mut out, &mut repeats, diagnostics);
            }
        } else {
            push_painted(0, member, &mut out, &mut repeats, diagnostics);
        }
    }
    (out, repeats)
}

/// Add `member` to the paint set at `y_offset`, or for a `raw_repeat`, the raw members under it
/// with its copies.
fn push_painted<'a>(
    y_offset: u32,
    member: &'a Member,
    out: &mut Vec<(u32, &'a Member)>,
    repeats: &mut Repeats,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if !matches!(member.role, MemberRole::RawRepeat) {
        out.push((y_offset, member));
        return;
    }
    let repeat = match read_repeat(member) {
        Ok(repeat) => repeat,
        Err(refusal) => {
            diagnostics.push(*refusal);
            return;
        }
    };
    if !member
        .children
        .members
        .iter()
        .any(|child| child.role.is_repeatable())
    {
        diagnostics.push(diag_empty_repeat(member));
        return;
    }
    // `check` refuses any other line under a `raw_repeat` as `E_UNSUPPORTED_NESTING`.
    for child in member
        .children
        .members
        .iter()
        .filter(|child| child.role.is_repeatable())
    {
        repeats.insert(child.span.start, repeat);
        out.push((y_offset, child));
    }
}

/// The `y` offset of the `roof` members that are built: `0` while the body writes one, else that of
/// the highest `level` that does.
fn roofed_at(members: &[Member]) -> u32 {
    let offset_of = |member: &Member| match member.role {
        MemberRole::Roof => Some(0),
        MemberRole::Level => member
            .children
            .members
            .iter()
            .any(|child| matches!(child.role, MemberRole::Roof))
            .then(|| member.nonneg_u32("y"))
            .flatten(),
        _ => None,
    };
    let offsets: Vec<u32> = members.iter().filter_map(offset_of).collect();
    if offsets.contains(&0) {
        return 0;
    }
    offsets.into_iter().max().unwrap_or(0)
}

/// The note on a `roof` left unbuilt for the one written at `roofed_at`.
fn lower_roof_note(roofed_at: u32) -> String {
    let built = match roofed_at {
        0 => "the `roof` in the body".to_owned(),
        y => format!("the `roof` under `level y={y}`"),
    };
    format!(
        "a struct's `roof` seats on its tallest walls, and this one has {built}; a second roof, \
         over a lower storey, is reserved for a later extension, so remove this one or lay it \
         with a `fill`"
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

pub(super) fn side_of(member: &Member, diagnostics: &mut Vec<Diagnostic>) -> Option<WallSide> {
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

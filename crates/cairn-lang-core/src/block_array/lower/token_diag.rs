//! Findings about a material token or state literal, worded for the site
//! that wrote it.

use crate::ast::ValueKind;
use crate::diagnostic::{Diagnostic, DiagnosticCode, DiagnosticData, DiagnosticNote};
use crate::error::Span;
use crate::intent::{BindingKey, Member, MemberRole, ValueWithSpan};
use crate::suggest::{candidate_list, did_you_mean_note, nearest_match};

use crate::block_array::material::{
    AbsentConcept, DeclaredElsewhere, DomainFault, IdOrigin, IdReading, NativePair, NativeState,
    OutOfDomain, SharedSpelling, Sides, StateDomain, TargetRegistry, UnknownId, UnmappedState,
};
use crate::block_array::{BlockState, StampedFile};

use super::id_path::is_bed;

/// What becomes of a member whose `mat_slot=` resolves to no material.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum MemberFallback {
    /// A `floor`: `fill_floor` is not reached, so its cells stay air.
    Air,
    /// A `fill`: it paints none of its box, which keeps what the other members paint there.
    Unpainted,
    /// A `walls`: it paints no row and claims none in the volume, so a door or window cut into it,
    /// or a beam laid on it, is deferred.
    Absent,
    /// A `window`: [`fill_window`] refuses it, so the wall stays and a port on it is refused.
    ///
    /// [`fill_window`]: super::window::fill_window
    WallStays,
    /// A `roof`, an eave `stair`, a `beam`, a `column`, an `arch`, a `staircase`, a `door`, a
    /// `pressure_plate`, a `button`, a `chest`, a `trapdoor`, a `sign`, a `hologram` built as a
    /// `sign`, or a `bed`: built from its default block.
    DefaultBlock,
    /// A `block_display`: it shows no block, so none is placed.
    Unplaced,
}

impl MemberFallback {
    /// The consequence for a member of this role, each spelled out as in [`paint_member`].
    ///
    /// [`paint_member`]: super::paint::paint_member
    pub(super) fn for_role(role: &MemberRole) -> Self {
        match role {
            MemberRole::Floor => Self::Air,
            MemberRole::Fill => Self::Unpainted,
            MemberRole::Walls => Self::Absent,
            MemberRole::Window => Self::WallStays,
            MemberRole::Roof
            | MemberRole::Stair
            | MemberRole::Beam
            | MemberRole::Column
            | MemberRole::Arch
            | MemberRole::Staircase
            | MemberRole::Door
            | MemberRole::PressurePlate
            | MemberRole::Button
            | MemberRole::Chest
            | MemberRole::Trapdoor
            | MemberRole::Sign
            | MemberRole::Hologram
            | MemberRole::Bed => Self::DefaultBlock,
            MemberRole::BlockDisplay => Self::Unplaced,
            MemberRole::Level
            | MemberRole::Ladder
            | MemberRole::Lever
            | MemberRole::Daylight
            | MemberRole::Observer
            | MemberRole::Lamp
            | MemberRole::Piston
            | MemberRole::Dispenser
            | MemberRole::NoteBlock
            | MemberRole::Repeater
            | MemberRole::Comparator
            | MemberRole::RedstoneTorch
            | MemberRole::RedstoneDust
            | MemberRole::Circuit
            | MemberRole::RawBlock
            | MemberRole::RawFill
            | MemberRole::RawRepeat
            | MemberRole::Place
            | MemberRole::Connect
            | MemberRole::Painting
            | MemberRole::ItemFrame
            | MemberRole::ArmorStand
            | MemberRole::Villager
            | MemberRole::Trade
            | MemberRole::TextDisplay
            | MemberRole::ItemDisplay
            | MemberRole::Spawn
            | MemberRole::Other(_) => {
                unreachable!(
                    "no painter resolves the `mat_slot=` of a `{}`",
                    MemberRole::keyword(role)
                )
            }
        }
    }

    /// What the build does instead, as a clause that follows a `;`.
    pub(super) fn consequence(self) -> &'static str {
        match self {
            Self::Air => "the floor is not laid, and its cells stay air",
            Self::Unpainted => "the fill paints none of its box",
            Self::Absent => {
                "the walls are not built and take up no rows, so a door or window cut into them, \
                 or a beam laid on them, is deferred"
            }
            Self::WallStays => "the window is not cut, and the wall stays",
            Self::DefaultBlock => "the member is built from its default block",
            Self::Unplaced => "no block display is placed",
        }
    }
}

/// Where an `@token` was read from, for the prose of the abstract-token diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum TokenSite {
    /// A `connect` row's `path=`.
    WalkwayPath,
    /// A member's `mat_slot=` binding, with what becomes of the member without it.
    MemberSlot(MemberFallback),
    /// The binding of a slot that a furniture library def reads, none of whose lines is the
    /// file's.
    LibrarySlot,
    /// A theme selector row's binding, naming the block of a part of the member.
    Binding(BindingKey),
}

impl TokenSite {
    fn token_noun(self) -> &'static str {
        match self {
            Self::WalkwayPath => "abstract path token",
            Self::MemberSlot(_) | Self::LibrarySlot | Self::Binding(_) => "abstract token",
        }
    }

    /// What the build does instead, following "cannot be lowered without the registry pack; ".
    fn consequence(self) -> &'static str {
        match self {
            Self::WalkwayPath => "the walkway falls back to air",
            Self::Binding(BindingKey::Trim) => "no corner posts are laid",
            Self::Binding(BindingKey::Frame) => "no frame is laid",
            Self::MemberSlot(fallback) => fallback.consequence(),
            Self::LibrarySlot => "the library's def builds no block from it",
        }
    }

    fn canonical_example(self) -> &'static str {
        match self {
            Self::WalkwayPath => "path=@gravel",
            Self::MemberSlot(_) | Self::LibrarySlot => "@oak_planks",
            Self::Binding(BindingKey::Trim) => "trim=@spruce_log",
            Self::Binding(BindingKey::Frame) => "frame=@spruce_wood",
        }
    }

    fn catalog_note(self) -> &'static str {
        match self {
            Self::WalkwayPath => {
                "abstract path tokens must be declared in the pack's `materials` catalog"
            }
            Self::MemberSlot(_) | Self::LibrarySlot | Self::Binding(_) => {
                "abstract material tokens must be declared in the pack's `materials` catalog \
                 (see `spec/materials-themes` \"Canonical vocabulary\")"
            }
        }
    }
}

pub(super) fn diag_abstract_token(span: Span, token: &str, site: TokenSite) -> Diagnostic {
    Diagnostic {
        code: DiagnosticCode::AbstractTokenDeferred,
        span,
        primary: format!(
            "{} `@{token}` cannot be lowered without the registry pack; {}",
            site.token_noun(),
            site.consequence(),
        ),
        notes: vec![DiagnosticNote {
            span: None,
            message: format!(
                "use a canonical block token (e.g. `{}`) until the registry pack ships",
                site.canonical_example(),
            ),
        }],
        data: None,
    }
}

pub(super) fn diag_unknown_abstract_token(
    span: Span,
    token: &str,
    suggestion: Option<&str>,
    site: TokenSite,
) -> Diagnostic {
    let mut notes = Vec::with_capacity(2);
    notes.extend(suggestion.map(|s| did_you_mean_note(&format!("@{s}"))));
    notes.push(DiagnosticNote {
        span: None,
        message: site.catalog_note().to_owned(),
    });
    Diagnostic {
        code: DiagnosticCode::UnknownAbstractToken,
        span,
        primary: format!(
            "{} `@{token}` is not declared by the registry pack's materials catalog",
            site.token_noun(),
        ),
        notes,
        data: None,
    }
}

/// Check the state literal `value` carries at `site` against the pinned target, reporting each
/// pair outside its block's states, or the literal as unchecked where the target records none;
/// `false` when a pair is outside, and what binds it (a member, a walkway, or a selector
/// binding's part) is then not built.
pub(super) fn check_state_literal(
    value: &ValueWithSpan,
    state: &BlockState,
    site: IdSite,
    registry: Option<&dyn TargetRegistry>,
    diagnostics: &mut Vec<Diagnostic>,
) -> bool {
    let (ValueKind::Token(text) | ValueKind::BlockId(text), Some(registry)) =
        (&value.value.kind, registry)
    else {
        return true;
    };
    if state.properties.is_empty() || !text.contains('[') {
        return true;
    }
    match IdReading::of(&value.value).domain(state, registry) {
        StateDomain::Unpinned | StateDomain::AnsweredElsewhere => true,
        StateDomain::Unrecorded => {
            diagnostics.push(diag_state_literal_unchecked(
                value.span.clone(),
                state,
                &Pinned::of(registry).label,
            ));
            true
        }
        StateDomain::Checked(faults) => {
            let pinned = Pinned::of(registry);
            let native = registry.native_state(state, &faults);
            diagnostics.extend(faults.iter().map(|fault| {
                let answer = native
                    .as_ref()
                    .and_then(|native| NativeAnswer::of(native, state, &fault.key, site));
                diag_state_domain(
                    value.span.clone(),
                    &state.id,
                    fault,
                    &pinned,
                    StateOrigin::Literal,
                    answer.as_ref(),
                )
            }));
            faults.is_empty()
        }
    }
}

/// How a literal's pair whose key the pinned target's own block table gives the block, but no
/// canonical state names, is answered.
struct NativeAnswer<'a> {
    pair: &'a NativePair,
    /// The blocks written with the literal's picking pairs, which it spells as written.
    picked: Option<(&'a [String], String)>,
    /// Whether the literal is a raw block's, which cannot carry a canonical token.
    raw: bool,
}

impl<'a> NativeAnswer<'a> {
    /// The answer for the pair of `state` at `key`, which `native` reads at `site`; `None` when
    /// `native` holds no such pair.
    fn of(native: &'a NativeState, state: &BlockState, key: &str, site: IdSite) -> Option<Self> {
        let (_, pair) = native
            .pairs
            .iter()
            .find(|(native_key, _)| native_key == key)?;
        let picking: Vec<String> = native
            .pairs
            .iter()
            .filter(|(_, pair)| *pair == NativePair::Picks)
            .filter_map(|(key, _)| Some(format!("{key}={}", state.properties.get(key)?)))
            .collect();
        Some(Self {
            pair,
            picked: (*pair == NativePair::Picks && !native.blocks.is_empty())
                .then(|| (native.blocks.as_slice(), picking.join(","))),
            raw: matches!(site, IdSite::Raw),
        })
    }

    /// The notes that stand in place of a finding's fix on the pair `key=value` of block `id`,
    /// and the fix that ends them; `None` where the finding's own fix stands.
    fn replaced(
        &self,
        id: &str,
        key: &str,
        value: &str,
        target: &str,
    ) -> Option<(Vec<DiagnosticNote>, String)> {
        match (self.pair, &self.picked) {
            (NativePair::Outside { values }, _) => {
                let mut notes = vec![DiagnosticNote {
                    span: None,
                    message: format!(
                        "`{value}` is none of the values {target} gives `{key}`, which are {}",
                        values.join(", ")
                    ),
                }];
                notes.extend(
                    nearest_match(value, values.iter().map(String::as_str))
                        .map(|near| did_you_mean_note(&format!("{key}={near}"))),
                );
                Some((notes, format!("correct `{key}` to one of its values")))
            }
            (NativePair::Picks, Some((blocks, pairs))) => {
                let tokens: Vec<String> = blocks.iter().map(|block| token_of(block)).collect();
                let named = match tokens.as_slice() {
                    [token] => format!("the canonical token `{token}`"),
                    _ => format!("one of the canonical tokens {}", candidate_list(&tokens)),
                };
                let put = if self.raw {
                    format!("bind {named} to a theme slot instead")
                } else {
                    format!("write {named} in its place")
                };
                Some((
                    Vec::new(),
                    format!(
                        "{target} writes {} as `{id}[{pairs}]`: {put}",
                        candidate_list(blocks)
                    ),
                ))
            }
            _ => None,
        }
    }
}

/// The canonical token naming block `id`, with its `@`.
fn token_of(id: &str) -> String {
    format!("@{}", id.strip_prefix("minecraft:").unwrap_or(id))
}

/// Report each pair of `state`, which lowering built for the member at `span`, outside its
/// block's states at the pinned target, its block id read as `reading`.
pub(super) fn diag_derived_state_domain(
    span: &Span,
    state: &BlockState,
    registry: &dyn TargetRegistry,
    reading: IdReading,
) -> Vec<Diagnostic> {
    let StateDomain::Checked(faults) = reading.domain(state, registry) else {
        return Vec::new();
    };
    let pinned = Pinned::of(registry);
    faults
        .iter()
        .map(|fault| {
            diag_state_domain(
                span.clone(),
                &state.id,
                fault,
                &pinned,
                StateOrigin::Derived,
                None,
            )
        })
        .collect()
}

/// Whether the `key` of `state`, which `member`'s own `key=` wrote, is one its block takes at the
/// pinned target; each pair outside is reported on that value.
pub(super) fn check_written_state(
    member: &Member,
    key: &str,
    state: &BlockState,
    registry: Option<&dyn TargetRegistry>,
    diagnostics: &mut Vec<Diagnostic>,
) -> bool {
    let (Some(registry), Some(written)) = (registry, member.written(key)) else {
        return true;
    };
    let StateDomain::Checked(faults) = registry.state_domain(state) else {
        return true;
    };
    let pinned = Pinned::of(registry);
    let before = diagnostics.len();
    diagnostics.extend(faults.iter().filter(|fault| fault.key == key).map(|fault| {
        diag_state_domain(
            written.span.clone(),
            &state.id,
            fault,
            &pinned,
            StateOrigin::Argument,
            None,
        )
    }));
    diagnostics.len() == before
}

/// The pinned target as a finding on a state reads it.
struct Pinned<'a> {
    label: String,
    stamped: Option<&'a StampedFile>,
}

impl<'a> Pinned<'a> {
    fn of(registry: &'a dyn TargetRegistry) -> Self {
        Self {
            label: registry
                .block_ids()
                .map_or_else(|| "the target".to_owned(), |ids| ids.label().to_owned()),
            stamped: registry.stamped_file(),
        }
    }

    /// The fix that builds at one of `versions` instead, `None` when nothing does.
    fn build_at(&self, versions: &[String]) -> Option<String> {
        match self.stamped {
            Some(file) => file.resave(versions),
            None => Some(format!("pass {} as `--target`", one_of(versions))),
        }
    }
}

/// Who wrote a state an `E_STATE_DOMAIN` is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StateOrigin {
    /// A state literal in the source.
    Literal,
    /// Lowering, for the member's geometry.
    Derived,
    /// A `key=` on the member's own line.
    Argument,
}

impl StateOrigin {
    fn kind(self) -> &'static str {
        match self {
            Self::Literal => "literal",
            Self::Derived => "derived",
            Self::Argument => "argument",
        }
    }
}

/// One pair of a state on block `id` that `target` does not take.
fn diag_state_domain(
    span: Span,
    id: &str,
    fault: &OutOfDomain,
    pinned: &Pinned<'_>,
    origin: StateOrigin,
    native: Option<&NativeAnswer<'_>>,
) -> Diagnostic {
    let target = pinned.label.as_str();
    let OutOfDomain {
        key,
        value,
        fault: kind,
        valid_at,
    } = fault;
    let valid = kind.valid();
    let listed = valid.join(", ");
    let (primary, suggestion) = match kind {
        DomainFault::UnknownProperty { .. } => {
            let takes = if valid.is_empty() {
                "it takes no state".to_owned()
            } else {
                format!("its states are {listed}")
            };
            (
                format!("`{id}` has no state `{key}` at {target}; {takes}"),
                nearest_match(key, valid.iter().map(String::as_str))
                    .map(|near| (near.to_owned(), format!("{near}={value}"))),
            )
        }
        DomainFault::ValueOutside { .. } => (
            format!("`{id}` takes no `{key}={value}` at {target}; `{key}` takes {listed}"),
            nearest_match(value, valid.iter().map(String::as_str))
                .map(|near| (near.to_owned(), format!("{key}={near}"))),
        ),
    };
    let mut notes = Vec::with_capacity(2);
    // A derived pair is lowering's, so the author has no value to correct.
    if origin != StateOrigin::Derived {
        notes.extend(suggestion.as_ref().map(|(_, pair)| did_you_mean_note(pair)));
    }
    let elsewhere = (!valid_at.is_empty())
        .then(|| format!("`{key}={value}` is valid at {}", valid_at.join(", ")));
    let build_at = pinned.build_at(valid_at);
    let fix = state_domain_fix(
        fault,
        target,
        origin,
        elsewhere.as_deref(),
        build_at.as_deref(),
    );
    if native.is_some() {
        notes.push(DiagnosticNote {
            span: None,
            message: format!(
                "`{key}` is {target}'s own name for a state of `{id}`, but a state literal names \
                 the block's canonical states, which the state map writes as {target}'s"
            ),
        });
    }
    let fix = match native.and_then(|native| native.replaced(id, key, value, target)) {
        Some((replacing, fix)) => {
            notes.extend(replacing);
            notes.extend(elsewhere.zip(build_at).map(|(at, build)| DiagnosticNote {
                span: None,
                message: format!("{at}: {build}"),
            }));
            fix
        }
        None => fix,
    };
    notes.push(DiagnosticNote {
        span: None,
        message: fix,
    });
    Diagnostic {
        code: DiagnosticCode::StateDomain,
        span,
        primary,
        notes,
        data: Some(DiagnosticData::StateDomain {
            id: id.to_owned(),
            key: key.clone(),
            value: value.clone(),
            registry: target.to_owned(),
            reason: kind.kind().to_owned(),
            valid: valid.to_vec(),
            origin: origin.kind().to_owned(),
            suggestion: suggestion.map(|(near, _)| near),
            valid_at: valid_at.clone(),
        }),
    }
}

/// The fix for the pair `fault` names, outside its block's states at `target`, where `elsewhere`
/// says which other versions take it and `build_at` how to build at one.
fn state_domain_fix(
    fault: &OutOfDomain,
    target: &str,
    origin: StateOrigin,
    elsewhere: Option<&str>,
    build_at: Option<&str>,
) -> String {
    let OutOfDomain {
        key, fault: kind, ..
    } = fault;
    let build = build_at.map_or_else(String::new, |build| format!("{build}, or "));
    let valid = kind.valid();
    let correct = match kind {
        DomainFault::UnknownProperty { .. } if valid.is_empty() => {
            format!("remove `{key}` from the state literal")
        }
        DomainFault::UnknownProperty { .. } => {
            format!("correct the state literal to a state {target} takes")
        }
        DomainFault::ValueOutside { .. } => {
            format!("correct the state literal to a value {target} takes")
        }
    };
    match (origin, elsewhere, kind) {
        (StateOrigin::Derived, elsewhere, _) => format!(
            "{}lowering derived this state for the member, so Cairn's derivation or the registry \
             pack's table for the block is wrong; bind the member's material to another block",
            elsewhere.map_or_else(String::new, |at| format!("{at}, but ")),
        ),
        (StateOrigin::Argument, Some(at), _) => {
            format!("{at}: {build}give `{key}=` a value {target} takes")
        }
        (StateOrigin::Argument, None, _) => {
            format!("give `{key}=` a value {target} takes, or leave `{key}=` out")
        }
        (StateOrigin::Literal, Some(at), _) => format!("{at}: {build}{correct}"),
        (StateOrigin::Literal, None, DomainFault::UnknownProperty { .. }) if valid.is_empty() => {
            correct
        }
        (StateOrigin::Literal, None, DomainFault::UnknownProperty { .. }) => format!(
            "remove `{key}` from the state literal, or correct it to a state {target} takes"
        ),
        (StateOrigin::Literal, None, DomainFault::ValueOutside { .. }) => {
            format!("{correct}, or leave `{key}` out for the block's default")
        }
    }
}

/// How a fix names the versions `valid_at` lists.
fn one_of(valid_at: &[String]) -> &'static str {
    if valid_at.len() == 1 {
        "that version"
    } else {
        "one of them"
    }
}

/// Warn that a state literal reaches the output unchecked, since `target` records no states for
/// its block.
fn diag_state_literal_unchecked(span: Span, state: &BlockState, target: &str) -> Diagnostic {
    let pairs = state.properties_text();
    Diagnostic {
        code: DiagnosticCode::StateLiteralUnchecked,
        span,
        primary: format!(
            "`{id}` is written with `{pairs}` unchecked: {target}'s registry pack records no \
             states for the block",
            id = state.id
        ),
        notes: vec![DiagnosticNote {
            span: None,
            message: "a property the block does not have, or a value outside its domain, \
                      reaches the structure file unchanged; check each one against the \
                      block's states in the target edition and version"
                .to_owned(),
        }],
        data: None,
    }
}

/// What named a material, which says how to name another.
#[derive(Debug, Clone, Copy)]
pub(super) enum NamedBy {
    /// The theme binding a member's `mat_slot=`, or the member's default.
    Binding,
    /// A raw member's `mat=`.
    RawMat,
    /// A walkway's `path=`.
    Path,
    /// A theme selector row's binding of a part.
    Part(BindingKey),
}

/// Report `state`, built at `span`, when the pinned target's state map has no form for it.
pub(super) fn diag_state_unmapped(
    span: Span,
    state: &BlockState,
    registry: &dyn TargetRegistry,
    named_by: NamedBy,
) -> Option<Diagnostic> {
    let UnmappedState {
        registry: target,
        reason,
        mapped_at,
    } = registry.unmapped_state(state)?;
    let states = state.properties_text();
    let (entry, carried) = if states.is_empty() {
        (state.id.clone(), "the block")
    } else {
        (format!("{}[{states}]", state.id), "these states")
    };
    let stamped = registry.stamped_file();
    let pinned = match (stamped, mapped_at.as_slice()) {
        (Some(file), _) => file.resave(&mapped_at).map_or_else(String::new, |save| {
            format!("{save}, whose state map carries {carried}, or ")
        }),
        (None, []) => String::new(),
        (None, [one]) => format!("pass `--target {one}`, whose state map carries {carried}, "),
        (None, [init @ .., last]) => format!(
            "pass `--target` {} or {last}, whose state maps carry {carried}, ",
            init.join(", ")
        ),
    };
    let other_edition = if stamped.is_some() {
        ""
    } else {
        ", or build for the other edition"
    };
    let choose = match named_by {
        NamedBy::Binding => "bind the material to".to_owned(),
        NamedBy::RawMat => "set `mat=` to".to_owned(),
        NamedBy::Path => "set `path=` to".to_owned(),
        NamedBy::Part(key) => format!("bind `{}=` to", key.key()),
    };
    Some(Diagnostic {
        code: DiagnosticCode::StateUnmapped,
        span,
        primary: format!("`{entry}` has no form at {target}: {reason}"),
        notes: vec![DiagnosticNote {
            span: None,
            message: format!("{pinned}{choose} a block {target} has a form for{other_edition}"),
        }],
        data: Some(DiagnosticData::StateUnmapped {
            id: state.id.clone(),
            states,
            registry: target,
        }),
    })
}

/// Where a block id was written, which decides what its finding may advise.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum IdSite {
    /// A `raw_block` or `raw_fill`'s `mat=`, which names an edition's own block.
    Raw,
    /// A semantic member's block, a selector binding's part, or a `connect` row's `path=`.
    Semantic(TokenSite),
}

/// Report a block id the compile's target does not declare: `E_PARITY_UNSUPPORTED` when a semantic
/// line named a block only the other edition has, and `E_UNKNOWN_ID` otherwise.
pub(super) fn diag_undeclared_id(
    span: Span,
    unknown: &UnknownId,
    site: IdSite,
    registry: Option<&dyn TargetRegistry>,
) -> Diagnostic {
    if let (IdSite::Semantic(token_site), IdOrigin::Authored, Some(absent)) =
        (site, &unknown.origin, &unknown.absent)
    {
        return diag_parity_unsupported(span, unknown, absent, token_site);
    }
    let stamped = registry.and_then(|registry| registry.stamped_file());
    diag_unknown_id(span, unknown, site, stamped)
}

/// Report a semantic line's block that only `absent.declared_by` has, with what the line can name
/// instead (`spec/versioning-editions` "A block only the other edition has").
fn diag_parity_unsupported(
    span: Span,
    unknown: &UnknownId,
    absent: &AbsentConcept,
    site: TokenSite,
) -> Diagnostic {
    let UnknownId { id, registry, .. } = unknown;
    let has = absent.declared_by;
    let lacks = has.other();
    let per_edition_theme = || {
        format!(
            "the semantic layer is edition-neutral: bind this slot from a `theme NAME_{has}` and \
             give `theme NAME_{lacks}` a block {} has",
            lacks.title(),
        )
    };
    let instead = match site {
        TokenSite::MemberSlot(_) => format!(
            "{}, or place the block with a `raw_block` under `@edition {has}`, which only a {} \
             build keeps",
            per_edition_theme(),
            has.title(),
        ),
        // A guard holds a line of the file, and none of the library def's lines is one.
        TokenSite::LibrarySlot => per_edition_theme(),
        TokenSite::WalkwayPath => "a walkway is laid alike for every edition, and its `site` body \
             binds no slot and builds nothing under a guard: set `path=` to a block both editions \
             have, or to an abstract token each edition's materials catalog maps"
            .to_owned(),
        TokenSite::Binding(key) => format!(
            "the semantic layer is edition-neutral: write this `{}=` row in a `theme NAME_{has}` \
             and give the same row in `theme NAME_{lacks}` a block {} has, or bind a block both \
             editions have",
            key.key(),
            lacks.title(),
        ),
    };
    Diagnostic {
        code: DiagnosticCode::ParityUnsupported,
        span,
        primary: format!(
            "`{id}` is a block only {} has, so `{registry}` cannot build it",
            has.title()
        ),
        notes: vec![
            DiagnosticNote {
                span: None,
                message: absent.reason.clone(),
            },
            DiagnosticNote {
                span: None,
                message: instead,
            },
        ],
        data: Some(DiagnosticData::ParityUnsupported {
            id: id.clone(),
            registry: registry.clone(),
            declared_by: has.as_str().to_owned(),
            reason: absent.reason.clone(),
        }),
    }
}

/// Report a block id the compile's target does not declare, worded for who chose the id and for
/// the file whose stamp pins the target.
fn diag_unknown_id(
    span: Span,
    unknown: &UnknownId,
    site: IdSite,
    stamped: Option<&StampedFile>,
) -> Diagnostic {
    let UnknownId {
        id,
        registry,
        origin,
        suggestion,
        aliases,
        retired,
        refused,
        mapped,
        elsewhere,
        absent,
        ..
    } = unknown;
    let mapped: Vec<String> = mapped.iter().map(BlockState::literal).collect();
    let mut notes = Vec::with_capacity(3);
    match origin {
        IdOrigin::Authored => {}
        IdOrigin::Catalog { token } => notes.push(DiagnosticNote {
            span: None,
            message: format!(
                "the registry pack maps `@{token}` onto it; the token is fine and the pack's mapping is not, so this is not a fix you make here",
            ),
        }),
        IdOrigin::Builtin { token } => notes.push(DiagnosticNote {
            span: None,
            message: format!(
                "the registry pack declares no `{token}`, so lowering fell back to the id compiled into the compiler; the pack needs that row",
            ),
        }),
    }
    let versions = elsewhere
        .as_ref()
        .map(|elsewhere| version_note(id, registry, origin, elsewhere, stamped));
    let candidate = candidate_note(unknown, &mapped, versions.is_some(), site);
    // A semantic site's token is respelled before its id is checked, so only a raw block's id
    // reaches here with its token written.
    let token = (unknown.token_writes && matches!(origin, IdOrigin::Authored)).then(|| {
        format!(
            "the canonical token `{}` writes this block at `{registry}`, where a raw block \
             cannot: bind it to a theme slot instead",
            token_of(id)
        )
    });
    let absence = absent.as_ref().map(|absent| {
        let has = absent.declared_by;
        let keep = match site {
            IdSite::Raw => format!(
                "; put this line under `@edition {has}`, so that only a {} build keeps it",
                has.title()
            ),
            IdSite::Semantic(_) => String::new(),
        };
        format!(
            "`{id}` is a block only {} has: {}{keep}",
            has.title(),
            absent.reason
        )
    });
    notes.extend(
        candidate
            .into_iter()
            .chain(token)
            .chain(versions)
            .chain(absence)
            .map(|message| DiagnosticNote {
                span: None,
                message,
            }),
    );
    Diagnostic {
        code: DiagnosticCode::UnknownId,
        span,
        primary: format!("`{id}` is not a block in `{registry}`"),
        notes,
        data: Some(DiagnosticData::UnknownId {
            id: id.clone(),
            registry: registry.clone(),
            origin: origin.kind().to_owned(),
            token: origin.token().map(str::to_owned),
            suggestion: suggestion.clone(),
            aliases: aliases.clone(),
            retired: *retired,
            refused: refused.iter().map(BlockState::literal).collect(),
            mapped,
            since: elsewhere
                .as_ref()
                .and_then(|e| e.since().map(str::to_owned)),
            until: elsewhere
                .as_ref()
                .and_then(|e| e.until().map(str::to_owned)),
            declared_by: absent
                .as_ref()
                .map(|absent| absent.declared_by.as_str().to_owned()),
        }),
    }
}

/// The note naming what the target writes in place of `unknown`'s id at `site`, `mapped` being its
/// state map spellings; with no note from a table, a version note, which `versioned` says follows,
/// or the token note [`UnknownId::token_writes`] calls for, stands in for the nearest spelling.
fn candidate_note(
    unknown: &UnknownId,
    mapped: &[String],
    versioned: bool,
    site: IdSite,
) -> Option<String> {
    let UnknownId {
        id,
        registry,
        suggestion,
        aliases,
        retired,
        shared,
        token_writes,
        absent,
        ..
    } = unknown;
    if absent.is_some() {
        return None;
    }
    if *retired && mapped.is_empty() && shared.is_none() && !token_writes {
        let successors = match aliases.as_slice() {
            [] => format!("no id in `{registry}` replaces it; pick a block this target has"),
            [spelling] => format!("the block it named is `{spelling}` in `{registry}`"),
            spellings => format!(
                "the blocks it named are {} in `{registry}`",
                candidate_list(spellings)
            ),
        };
        return Some(format!(
            "only releases older than any target used `{id}`, and {successors}"
        ));
    }
    match (mapped, aliases.as_slice(), shared, suggestion) {
        ([], [], Some(shared), _) => Some(shared_note(unknown, shared, site)),
        ([], [], None, _) if versioned || *token_writes => None,
        ([], [], None, None) => Some(format!(
            "no block in `{registry}` is near enough to suggest; pick a block this target has",
        )),
        ([], [], None, Some(candidate)) => Some(format!(
            "`{registry}` spells the nearest block `{candidate}`"
        )),
        ([], spellings, ..) => Some(format!(
            "`{registry}` spells this block {}, per the registry pack's alias table",
            candidate_list(spellings),
        )),
        (spellings, ..) => Some(format!(
            "`{registry}` spells this block {}, per the Bedrock state map",
            candidate_list(spellings),
        )),
    }
}

/// Why the target has no id for `unknown`'s, a block it writes as `shared` together with others,
/// and which material tokens build it, as a fix where the id was written at `site`.
fn shared_note(unknown: &UnknownId, shared: &SharedSpelling, site: IdSite) -> String {
    let UnknownId {
        id,
        registry,
        origin,
        ..
    } = unknown;
    let written = format!(
        "`{registry}` writes `{id}` as {} together with other blocks, so no block id there names \
         it alone",
        candidate_list(shared.blocks())
    );
    let tokens: Vec<String> = shared
        .tokens()
        .iter()
        .map(|token| format!("@{token}"))
        .collect();
    let (from, pick) = match tokens.as_slice() {
        [] => return format!("{written}, and no material token builds it there"),
        [_] => (
            format!("the material token {}", candidate_list(&tokens)),
            "that token",
        ),
        _ => (
            format!("one of the material tokens {}", candidate_list(&tokens)),
            "one of them",
        ),
    };
    // Only a `bed` member writes the block entity that tells one bed from another.
    let builds = if shared.blocks().iter().any(|block| is_bed(block)) {
        format!("a `bed` member builds it from {from}")
    } else {
        format!("{from} builds it")
    };
    match (origin, site) {
        (IdOrigin::Authored, IdSite::Raw) => {
            format!("{written}; a raw block cannot build it, but {builds}, bound to a theme slot")
        }
        (IdOrigin::Authored, IdSite::Semantic(_)) => {
            format!("{written}; {builds}: write {pick} in its place")
        }
        (IdOrigin::Catalog { .. } | IdOrigin::Builtin { .. }, _) => format!("{written}; {builds}"),
    }
}

/// Which targets of the edition write `id`, which `registry` does not, and how to clear the
/// finding: by building at one, the `@requires` floor offered only for an id the author named, or,
/// where the stamp of `stamped` pins the target, by another block or that file saved again.
fn version_note(
    id: &str,
    registry: &str,
    origin: &IdOrigin,
    elsewhere: &DeclaredElsewhere,
    stamped: Option<&StampedFile>,
) -> String {
    let edition = elsewhere.edition();
    let sides = elsewhere.sides();
    let written = match sides {
        Sides::Since(since) => {
            format!("the first target that writes `{id}` is {edition} {since}")
        }
        Sides::Until(until) => format!("the last target that writes `{id}` is {edition} {until}"),
        Sides::Both { until, since } => {
            format!("{edition} {until} writes `{id}` before this target and {since} after it")
        }
    };
    if let Some(file) = stamped {
        let save = file
            .resave(&elsewhere.versions())
            .map_or_else(String::new, |save| format!(", or {save}"));
        return format!(
            "{written}, and the source is built at the stamp of `{}`, {registry}: pick a block \
             {registry} has{save}",
            file.name
        );
    }
    let fix = match sides {
        Sides::Since(since) => {
            let floor = if matches!(origin, IdOrigin::Authored) {
                format!(
                    ", or declare `@requires {edition} version>=V`, with V the first release that \
                     writes it ({since} at the latest), so a target that does not write it is \
                     refused at the floor"
                )
            } else {
                String::new()
            };
            format!("build with `--target {since}` or another target that writes it{floor}")
        }
        Sides::Until(until) => format!(
            "build with `--target {until}` or another target that writes it, or pick a block \
             `{registry}` has"
        ),
        Sides::Both { .. } => {
            format!("build with one of them as `--target`, or pick a block `{registry}` has")
        }
    };
    format!("{written}: {fix}")
}

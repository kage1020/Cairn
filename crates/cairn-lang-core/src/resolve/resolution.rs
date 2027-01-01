//! What [`resolve`](super::resolve()) returns.

use indexmap::IndexMap;
use serde::Serialize;

use crate::diagnostic::Diagnostic;
use crate::edition::Edition;
use crate::error::Span;
use crate::ids::{PlaceId, PortId, SiteName};
use crate::intent::{StructIr, ValueWithSpan};

use super::binding::ThemeBinding;

/// Resolution of one whole [`IntentModule`](crate::intent::IntentModule).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct Resolution {
    /// One entry per theme defined in the module, keyed by theme name.
    pub themes: IndexMap<String, ThemeBinding>,
    /// Per struct, def and placement, keyed `struct::NAME`, `def::NAME` or `site::SITE::ID`.
    pub scopes: IndexMap<String, ScopeResolution>,
    /// Each `connect` row that resolved, in source order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub connects: Vec<ValidatedConnect>,
    /// Diagnostics found while resolving, in emission order.
    #[serde(skip)]
    pub diagnostics: Vec<Diagnostic>,
    /// The edition the theme variants were bound for, whose `@edition` guards resolution and
    /// lowering both read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) edition: Option<Edition>,
}

impl Resolution {
    /// The edition the theme variants were bound for, whose `@edition` guards resolution and
    /// lowering both read.
    #[must_use]
    pub fn edition(&self) -> Option<Edition> {
        self.edition
    }
}

/// One end of a `connect` row, resolved to a `(place, port)` pair.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PortRef {
    /// `place id=` value the port belongs to.
    pub place: PlaceId,
    /// Member `id=` exposed by the place's def.
    pub port: PortId,
    /// Byte range of the `place.port` token in source.
    #[serde(skip)]
    pub span: Span,
}

impl std::fmt::Display for PortRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}", self.place, self.port)
    }
}

/// One validated `connect` row: everything the walkway voxeliser needs.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ValidatedConnect {
    /// Bare site name (no `site::` IR-key prefix).
    pub site: SiteName,
    /// First port — `from.port`.
    pub from: PortRef,
    /// Second port — `to.port`.
    pub to: PortRef,
    /// The `path=@MATERIAL` value, lifted later as a `mat_slot=` value is.
    pub path: ValueWithSpan,
    /// Byte range of the originating `connect ...` line.
    #[serde(skip)]
    pub span: Span,
}

impl ValidatedConnect {
    /// The walkway this row asks for, ends sorted so `a to b` and `b to a` are one pair.
    pub(crate) fn walkway_pair(&self) -> (SiteName, PlaceId, PortId, PlaceId, PortId) {
        let mut ends = [
            (self.from.place.clone(), self.from.port.clone()),
            (self.to.place.clone(), self.to.port.clone()),
        ];
        ends.sort_unstable();
        let [(a_place, a_port), (b_place, b_port)] = ends;
        (self.site.clone(), a_place, a_port, b_place, b_port)
    }
}

/// Resolution outcome for a single struct/def/site body.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ScopeResolution {
    /// The theme applied to this scope: the module's only one, or a placement's `theme=`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bound_theme: Option<String>,
    /// Per-member resolved binding, keyed by `member.span.start`.
    pub members: IndexMap<usize, ResolvedMemberBinding>,
    /// The members of the `def` each `place` line of the body builds, resolved under this scope's
    /// theme, keyed by that line's `span.start`.
    #[serde(skip_serializing_if = "IndexMap::is_empty")]
    pub placed: IndexMap<usize, ScopeResolution>,
}

impl ScopeResolution {
    /// Whether an error refuses the `mat_slot=` of the member whose line starts at `start`, or of
    /// a line of the def a `place` there builds.
    pub(crate) fn refuses(&self, start: usize) -> bool {
        self.members
            .get(&start)
            .is_some_and(|binding| binding.refused)
            || self
                .placed
                .get(&start)
                .is_some_and(|placed| placed.members.values().any(|binding| binding.refused))
    }
}

/// Resolved data attached to a single [`Member`](crate::intent::Member).
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct ResolvedMemberBinding {
    /// The value the applied theme binds to this member's `mat_slot=`, `None` when it binds none.
    ///
    /// The resolver reports an unbound slot the member reads, unless only a sibling variant of the
    /// theme binds it and no `--edition` pin picks a variant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slot_value: Option<ValueWithSpan>,
    /// The arguments of the member form [`Self::slot_value`] names, if it names one.
    #[serde(skip_serializing_if = "IndexMap::is_empty")]
    pub slot_arguments: IndexMap<String, ValueWithSpan>,
    /// Bindings from matching theme selectors, the later row winning on a shared key.
    #[serde(skip_serializing_if = "IndexMap::is_empty")]
    pub selector_extras: IndexMap<String, ValueWithSpan>,
    /// Whether an error refuses the member's `mat_slot=`: the bound theme declares no such slot
    /// (`E_UNRESOLVED_SLOT`) or binds it to no material token (`E_UNKNOWN_SLOT_TARGET`).
    #[serde(skip)]
    pub refused: bool,
    /// The row that binds the slot of a furniture library def's line, `None` on a line of the
    /// file.
    #[serde(skip)]
    pub(crate) library_row: Option<LibraryRow>,
}

/// The row that binds a slot a furniture library def reads, which decides what a finding on the
/// binding can offer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LibraryRow {
    /// A row of the body's theme that no line of the file in the body reads.
    Own,
    /// A row of the body's theme that a line of the file in the body reads too.
    Shared,
    /// None: the library's own theme binds the slot.
    Absent,
}

pub(super) fn struct_key(s: &StructIr) -> String {
    format!("struct::{}", s.name)
}

/// IR-side key for a single `place` inside a `site`, `site::SITE::ID`.
#[must_use]
pub fn place_scope_key(site_name: &str, place_id: &str) -> String {
    format!("site::{site_name}::{place_id}")
}

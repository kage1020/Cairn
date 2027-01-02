//! [`Diagnostic`] payload used by every `check` pass.

mod agreement;
pub(crate) use agreement::{EditionFindings, agreed};

use std::collections::HashSet;

use serde::{Deserialize, Serialize, Serializer};

use crate::error::{Position, Span};
use crate::lines::{LineStarts, position_at};

/// Severity of a single [`Diagnostic`] (`spec/lint` "Error vs warning").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// Makes `cairn check` exit non-zero.
    Error,
    /// Advisory; leaves the exit code alone.
    Warning,
}

impl Severity {
    /// Lowercase rendering used in the gcc-style text format.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
        }
    }
}

/// Stable identifier for a kind of [`Diagnostic`]; its string form is what tooling matches on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
// `cfg(test)` keeps the proc macro out of shipped builds.
#[cfg_attr(test, derive(strum::EnumIter))]
#[non_exhaustive]
pub enum DiagnosticCode {
    /// The source did not parse; one code for every way it fails.
    Parse,
    /// More than one `size=` argument in a struct or def header.
    DuplicateSize,
    /// Repeated `slot NAME` line in a single `theme` block.
    DuplicateSlot,
    /// Two selector rows in one `theme` block select the same members and bind the same key.
    DuplicateSelector,
    /// Repeated `key=` in one argument list.
    DuplicateArg,
    /// Members of one body share an `id=`; two `place` rows are [`Self::DuplicatePlaceId`].
    DuplicateId,
    /// Two or more top-level items of the same kind share a name.
    DuplicateItem,
    /// A single-valued `@directive` header appears more than once.
    DuplicateHeader,
    /// A `struct` or `def` body holds more than one `circuit` line.
    DuplicateCircuit,
    /// A member carries an indented body that nothing reads, or a `level` with nothing under it
    /// stands inside another `level`.
    UnsupportedNesting,
    /// A known statement keyword whose enclosing body has no reader for it, or a `circuit` line
    /// under a `level`.
    MisplacedMember,
    /// A known member outside the escape-hatch layer, or a `logic` or `assert` line, under an
    /// `@edition` guard.
    SemanticInEditionGuard,
    /// An `nbt={...}` compound on a line no `@edition` guard holds.
    NbtOutsideEditionGuard,
    /// A statement keyword not in the known-keyword table.
    UnknownKeyword,
    /// A key outside the vocabulary of the member's role, or of a `struct` / `def` header.
    UnknownArgument,
    /// A `-> value` tail on a member that cannot emit a signal (`spec/redstone` "Signal binding").
    MisplacedBinding,
    /// Bare positional values in a form that takes none (`spec/syntax` "Lexical").
    UnexpectedPositional,
    /// An `@requires` expression that is not a version floor.
    InvalidRequires,
    /// The `@cairn` value is not a `YYYY.M[.PATCH]` language version.
    InvalidCairnVersion,
    /// The `@cairn` header names a language version later than the build reading it.
    FutureCairnVersion,
    /// A label-typed key (`id=`, `class=`, `mat_slot=`, `use=`, `theme=`) whose value is no label.
    TypeMismatchLabel,
    /// `size=` whose value is not a `WxH` literal.
    TypeMismatchSize,
    /// A member whose only route to what it builds is `mat_slot=` was written without one.
    MissingMaterial,
    /// `mat_slot=NAME` references a slot the applied theme does not declare.
    UnresolvedSlot,
    /// `slot NAME -> VALUE` whose VALUE is neither a canonical nor an abstract material token.
    UnknownSlotTarget,
    /// A `theme` selector rule that matches no member; a warning despite its `E_` prefix.
    ThemeSelectorUnmatched,
    /// An `edit` line that selects no member of a `struct` or `def` body.
    EditUnmatched,
    /// A key an `edit` line sets that the keyword it selects does not take, or its `id=`.
    EditUnknownKey,
    /// A member no `edit` selected whose resolved state the edits change.
    EditRipple,
    /// A member, or part of one, the block-array pass leaves out because another member did not
    /// build, because the pass does not lower what its line writes yet, or, with no edition
    /// pinned, because only a sibling variant of its theme binds its slot.
    DeferredMember,
    /// A member its own line keeps the block-array pass from building, whatever else builds.
    InvalidMember,
    /// In a Bedrock build, an `item_frame` that hangs in a cell a member built a block in, or
    /// another frame an earlier line hangs in.
    FrameCellTaken,
    /// A `key=` no pass read on the line it was written on.
    IgnoredArgument,
    /// A spelling, or a key left out, that a later release reads another way.
    Deprecated,
    /// A body with no theme in which a lowered member reads a `mat_slot=`.
    NoThemeBound,
    /// A `mat_slot=` resolved to an abstract token with no registry pack catalog to lift it.
    AbstractTokenDeferred,
    /// A `mat_slot=` resolved to an abstract token the registry pack's catalog does not declare.
    UnknownAbstractToken,
    /// A state literal (`@oak_log[axis=x]`) taken as written, since the pinned target's pack
    /// records no states for its block.
    StateLiteralUnchecked,
    /// A `mat_slot=` resolved to a block id the pinned target does not declare.
    UnknownId,
    /// A semantic member's `mat_slot=` or `connect … path=` resolved to a block only the other
    /// edition has (`spec/versioning-editions` "A block only the other edition has").
    ParityUnsupported,
    /// A member or a walkway's `path=` built a block state the pinned target's state map has no
    /// form for.
    StateUnmapped,
    /// A block state's property or value its block does not take at the pinned target.
    StateDomain,
    /// A member whose geometry attaches blockstates is bound to a material that cannot carry them,
    /// or a `pressure_plate` to a block that is no pressure plate.
    IncompatibleMaterial,
    /// A `struct` has no `size=WxH` header, so block-array lowering skips it.
    StructNoSize,
    /// A placed `def` has no `size=WxH` header, so the placement is skipped.
    DefNoSize,
    /// A `place use=`, `east_of=` / `north_of=` or `connect` endpoint names no such def or place.
    UnresolvedPlaceRef,
    /// A `site`'s `place theme=NAME` references a theme the module does not declare.
    UnresolvedThemeRef,
    /// No per-edition variant of a declared theme can bind under the pinned edition.
    ThemeVariantMissing,
    /// A `site`'s `place theme=` named one edition's variant and the pinned edition bound another.
    ThemeVariantRebound,
    /// A scope's extent exceeds [`crate::block_array::MAX_STRUCTURE_VOLUME`], so it is skipped.
    StructureTooLarge,
    /// A scope paints more states than [`crate::block_array::PALETTE_CAPACITY`], so it is skipped.
    PaletteTooLarge,
    /// A `site`'s `place` row omits `id=`, `use=` or `theme=`.
    IncompletePlace,
    /// A `place id=` that [`crate::ids::PlaceId`] refuses.
    InvalidPlaceId,
    /// A `struct` named after a device Windows reserves.
    InvalidStructName,
    /// A `site` named after a device Windows reserves.
    InvalidSiteName,
    /// Two `place` rows in the same site share an `id=`; the first wins.
    DuplicatePlaceId,
    /// Two scopes a build writes share a file name, ignoring case and Unicode normalization.
    OutputNameCollision,
    /// An artifact a build writes, or a site, named longer than a file name leaves once the
    /// longest extension and scratch suffix a build adds follow.
    OutputNameTooLong,
    /// A `site`'s `place` with no origin selector or more than one, an `at=` other than `origin`,
    /// or an `east_of=` / `north_of=` that is not a label.
    InvalidPlaceOrigin,
    /// Two `place` rows of one site whose boxes share a cell, or a walkway laid inside a
    /// placement it does not join.
    PlacementOverlap,
    /// A `def NAME` that no `place use=NAME` references.
    UnusedDef,
    /// A `connect` row names a port no door or window of the referenced def's body, or of a
    /// `level` directly in it, carries.
    UnresolvedPort,
    /// A `connect` port id matches more than one door or window of the referenced def, and the row
    /// is dropped.
    AmbiguousPort,
    /// A `connect` row carries no `path=`, or a `path=` that is not a material token.
    MissingPathMaterial,
    /// Walkway voxelisation hit a building cell between two ports, which is skipped, or the
    /// straight L is past the router's search-area cap, so the walkway is not laid.
    WalkwayBlocked,
    /// A `connect` row joins the same two ports, in either order, as an earlier row in the site
    /// that laid them.
    DuplicateWalkway,
    /// A `connect` row targets a `place` whose row was refused.
    DeferredConnect,
    /// A `place` positioned against an earlier row refused for its id, so not placed itself.
    DeferredPlace,
    /// A `connect` row whose ids would make its walkway scope key ambiguous; the row is dropped.
    InvalidWalkwayIdent,
    /// A `connect` row whose positional shape is not `FROM.PORT to TO.PORT`.
    ConnectArity,
    /// A `connect` row whose two ends name one port, which joins nothing.
    SelfConnect,
    /// Two members in one phase wrote one voxel to different blocks, or to one block with
    /// different block entities, or a member of a later phase other than `raw` took one of the two
    /// cells of a `door`.
    PhaseConflict,
    /// A member built a block that hangs on a face the cell it hangs on does not give whole, so
    /// the game drops it.
    NoAttachmentFace,
    /// A member built a block the cell under or over it does not hold, or a block that falls.
    UnsupportedBlock,
    /// A member holds water that flows into air the build leaves beside it.
    WaterSpill,
    /// An entity's box overlaps a full block, a door's cell or another entity's box.
    EntityClipping,
    /// An `assert truth(...)` with no rows, or none whose output is `0` or `1`.
    TruthTableEmpty,
    /// An `assert truth(...)` lists one signal as two or more of its inputs.
    TruthTableDuplicateInput,
    /// Two rows of one `assert truth(...)` assign the same inputs different outputs.
    TruthTableConflict,
    /// Two rows of one `assert truth(...)` assign the same inputs the same output.
    TruthTableDuplicateRow,
    /// An `assert truth(...)` whose rows leave input combinations unassigned.
    TruthTablePartial,
    /// Every version `@intended_targets` names is below a floor the same file declares.
    IntendedTargetCap,
    /// Some, not all, of the versions `@intended_targets` names are below a declared floor.
    IntendedTargetCapPartial,
    /// `@intended_targets` names a version no `--target` of the pinned edition can build.
    IntendedTargetUnsupported,
    /// The pinned target is below a version floor the build is held to.
    VersionCap,
    /// A version floor names no release of the pinned target's edition, so no target meets it.
    RequiresUnorderable,
}

impl DiagnosticCode {
    /// Stable string form for text and JSON output; changing one is a breaking change.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Parse => "E_PARSE",
            Self::DuplicateSize => "E_DUPLICATE_SIZE",
            Self::DuplicateSlot => "E_DUPLICATE_SLOT",
            Self::DuplicateSelector => "E_DUPLICATE_SELECTOR",
            Self::DuplicateArg => "E_DUPLICATE_ARG",
            Self::DuplicateId => "E_DUPLICATE_ID",
            Self::DuplicateItem => "E_DUPLICATE_ITEM",
            Self::DuplicateHeader => "E_DUPLICATE_HEADER",
            Self::DuplicateCircuit => "E_DUPLICATE_CIRCUIT",
            Self::UnsupportedNesting => "E_UNSUPPORTED_NESTING",
            Self::MisplacedMember => "E_MISPLACED_MEMBER",
            Self::SemanticInEditionGuard => "E_SEMANTIC_IN_EDITION_GUARD",
            Self::NbtOutsideEditionGuard => "E_NBT_OUTSIDE_EDITION_GUARD",
            Self::UnknownKeyword => "E_UNKNOWN_KEYWORD",
            Self::UnknownArgument => "E_UNKNOWN_ARGUMENT",
            Self::MisplacedBinding => "E_MISPLACED_BINDING",
            Self::UnexpectedPositional => "E_UNEXPECTED_POSITIONAL",
            Self::InvalidRequires => "E_INVALID_REQUIRES",
            Self::InvalidCairnVersion => "W_INVALID_CAIRN_VERSION",
            Self::FutureCairnVersion => "W_FUTURE_CAIRN_VERSION",
            Self::TypeMismatchLabel => "E_TYPE_MISMATCH_LABEL",
            Self::TypeMismatchSize => "E_TYPE_MISMATCH_SIZE",
            Self::MissingMaterial => "E_MISSING_MATERIAL",
            Self::UnresolvedSlot => "E_UNRESOLVED_SLOT",
            Self::UnknownSlotTarget => "E_UNKNOWN_SLOT_TARGET",
            Self::ThemeSelectorUnmatched => "E_THEME_SELECTOR_UNMATCHED",
            Self::EditUnmatched => "E_EDIT_UNMATCHED",
            Self::EditUnknownKey => "E_EDIT_UNKNOWN_KEY",
            Self::EditRipple => "W_EDIT_RIPPLE",
            Self::DeferredMember => "W_DEFERRED_MEMBER",
            Self::InvalidMember => "E_INVALID_MEMBER",
            Self::FrameCellTaken => "E_FRAME_CELL_TAKEN",
            Self::IgnoredArgument => "W_IGNORED_ARGUMENT",
            Self::Deprecated => "W_DEPRECATED",
            Self::NoThemeBound => "W_NO_THEME_BOUND",
            Self::AbstractTokenDeferred => "W_ABSTRACT_TOKEN_DEFERRED",
            Self::UnknownAbstractToken => "E_UNKNOWN_ABSTRACT_TOKEN",
            Self::StateLiteralUnchecked => "W_STATE_LITERAL_UNCHECKED",
            Self::UnknownId => "E_UNKNOWN_ID",
            Self::ParityUnsupported => "E_PARITY_UNSUPPORTED",
            Self::StateUnmapped => "E_STATE_UNMAPPED",
            Self::StateDomain => "E_STATE_DOMAIN",
            Self::IncompatibleMaterial => "E_INCOMPATIBLE_MATERIAL",
            Self::StructNoSize => "W_STRUCT_NO_SIZE",
            Self::DefNoSize => "W_DEF_NO_SIZE",
            Self::UnresolvedPlaceRef => "E_UNRESOLVED_PLACE_REF",
            Self::UnresolvedThemeRef => "E_UNRESOLVED_THEME_REF",
            Self::ThemeVariantMissing => "E_THEME_VARIANT_MISSING",
            Self::ThemeVariantRebound => "W_THEME_VARIANT_REBOUND",
            Self::StructureTooLarge => "W_STRUCTURE_TOO_LARGE",
            Self::PaletteTooLarge => "W_PALETTE_TOO_LARGE",
            Self::IncompletePlace => "E_INCOMPLETE_PLACE",
            Self::InvalidPlaceId => "E_INVALID_PLACE_ID",
            Self::InvalidStructName => "E_INVALID_STRUCT_NAME",
            Self::InvalidSiteName => "E_INVALID_SITE_NAME",
            Self::DuplicatePlaceId => "E_DUPLICATE_PLACE_ID",
            Self::OutputNameCollision => "E_OUTPUT_NAME_COLLISION",
            Self::OutputNameTooLong => "E_OUTPUT_NAME_TOO_LONG",
            Self::InvalidPlaceOrigin => "E_INVALID_PLACE_ORIGIN",
            Self::PlacementOverlap => "E_PLACEMENT_OVERLAP",
            Self::UnusedDef => "W_UNUSED_DEF",
            Self::UnresolvedPort => "E_UNRESOLVED_PORT",
            Self::AmbiguousPort => "E_AMBIGUOUS_PORT",
            Self::MissingPathMaterial => "E_MISSING_PATH_MATERIAL",
            Self::WalkwayBlocked => "W_WALKWAY_BLOCKED",
            Self::DuplicateWalkway => "W_DUPLICATE_WALKWAY",
            Self::DeferredConnect => "W_DEFERRED_CONNECT",
            Self::DeferredPlace => "W_DEFERRED_PLACE",
            Self::InvalidWalkwayIdent => "W_INVALID_WALKWAY_IDENT",
            Self::ConnectArity => "E_CONNECT_ARITY",
            Self::SelfConnect => "E_SELF_CONNECT",
            Self::PhaseConflict => "W_PHASE_CONFLICT",
            Self::NoAttachmentFace => "W_NO_ATTACHMENT_FACE",
            Self::UnsupportedBlock => "W_UNSUPPORTED_BLOCK",
            Self::WaterSpill => "W_WATER_SPILL",
            Self::EntityClipping => "W_ENTITY_CLIPPING",
            Self::TruthTableEmpty => "E_TRUTH_TABLE_EMPTY",
            Self::TruthTableDuplicateInput => "E_TRUTH_TABLE_DUPLICATE_INPUT",
            Self::TruthTableConflict => "E_TRUTH_TABLE_CONFLICT",
            Self::TruthTableDuplicateRow => "W_TRUTH_TABLE_DUPLICATE_ROW",
            Self::TruthTablePartial => "W_TRUTH_TABLE_PARTIAL",
            Self::IntendedTargetCap => "E_INTENDED_TARGET_CAP",
            Self::IntendedTargetCapPartial => "W_INTENDED_TARGET_CAP",
            Self::IntendedTargetUnsupported => "W_INTENDED_TARGET_UNSUPPORTED",
            Self::VersionCap => "E_VERSION_CAP",
            Self::RequiresUnorderable => "E_REQUIRES_UNORDERABLE",
        }
    }

    /// Severity of this code, decided here alone (`spec/lint` "Error vs warning").
    #[must_use]
    pub fn severity(self) -> Severity {
        match self {
            Self::Parse
            | Self::DuplicateSize
            | Self::DuplicateSlot
            | Self::DuplicateSelector
            | Self::DuplicateArg
            | Self::DuplicateId
            | Self::DuplicateCircuit
            | Self::MisplacedMember
            | Self::SemanticInEditionGuard
            | Self::NbtOutsideEditionGuard
            | Self::UnknownKeyword
            | Self::UnknownArgument
            | Self::MisplacedBinding
            | Self::UnexpectedPositional
            | Self::InvalidRequires
            | Self::TypeMismatchLabel
            | Self::TypeMismatchSize
            | Self::MissingMaterial
            | Self::UnresolvedSlot
            | Self::UnknownSlotTarget
            | Self::UnknownAbstractToken
            | Self::UnknownId
            | Self::ParityUnsupported
            | Self::StateUnmapped
            | Self::StateDomain
            | Self::IncompatibleMaterial
            | Self::InvalidMember
            | Self::FrameCellTaken
            | Self::UnresolvedPlaceRef
            | Self::UnresolvedThemeRef
            | Self::ThemeVariantMissing
            | Self::DuplicatePlaceId
            | Self::OutputNameCollision
            | Self::OutputNameTooLong
            | Self::IncompletePlace
            | Self::InvalidPlaceId
            | Self::InvalidStructName
            | Self::InvalidSiteName
            | Self::InvalidPlaceOrigin
            | Self::PlacementOverlap
            | Self::UnresolvedPort
            | Self::AmbiguousPort
            | Self::MissingPathMaterial
            | Self::ConnectArity
            | Self::SelfConnect
            | Self::DuplicateItem
            | Self::DuplicateHeader
            | Self::UnsupportedNesting
            | Self::TruthTableEmpty
            | Self::TruthTableDuplicateInput
            | Self::IntendedTargetCap
            | Self::EditUnmatched
            | Self::EditUnknownKey
            | Self::VersionCap
            | Self::RequiresUnorderable
            | Self::TruthTableConflict => Severity::Error,
            Self::InvalidCairnVersion
            | Self::FutureCairnVersion
            | Self::StructureTooLarge
            | Self::PaletteTooLarge
            | Self::ThemeSelectorUnmatched
            | Self::ThemeVariantRebound
            | Self::DeferredMember
            | Self::NoThemeBound
            | Self::IgnoredArgument
            | Self::Deprecated
            | Self::AbstractTokenDeferred
            | Self::StateLiteralUnchecked
            | Self::StructNoSize
            | Self::DefNoSize
            | Self::UnusedDef
            | Self::WalkwayBlocked
            | Self::DuplicateWalkway
            | Self::DeferredConnect
            | Self::DeferredPlace
            | Self::InvalidWalkwayIdent
            | Self::PhaseConflict
            | Self::NoAttachmentFace
            | Self::UnsupportedBlock
            | Self::WaterSpill
            | Self::EntityClipping
            | Self::TruthTableDuplicateRow
            | Self::IntendedTargetCapPartial
            | Self::IntendedTargetUnsupported
            | Self::EditRipple
            | Self::TruthTablePartial => Severity::Warning,
        }
    }
}

impl Serialize for DiagnosticCode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

/// Machine-readable payload attached to a [`Diagnostic`], tagged by `kind` (`spec/lint`
/// "Machine-readable payload").
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[non_exhaustive]
pub enum DiagnosticData {
    /// Companion payload for [`DiagnosticCode::WalkwayBlocked`].
    WalkwayBlocked {
        /// Cells skipped for overlapping a structure; at least 1.
        skipped: u64,
    },
    /// Companion payload for [`DiagnosticCode::IncompletePlace`].
    IncompletePlace {
        /// Missing key names (`id`, `use`, `theme`), in message order; never empty.
        missing: Vec<String>,
    },
    /// Companion payload for [`DiagnosticCode::InvalidRequires`].
    InvalidRequires {
        /// The failure's [`crate::resolve::RequirementError::kind`].
        reason: String,
        /// The fragment the reason is about, as written; empty when it names none.
        found: String,
    },
    /// Companion payload for [`DiagnosticCode::InvalidCairnVersion`].
    InvalidCairnVersion {
        /// The failure's [`crate::calver::LanguageVersionError::kind`].
        reason: String,
        /// The component the reason is about, as written; empty when it names none.
        found: String,
    },
    /// Companion payload for [`DiagnosticCode::FutureCairnVersion`].
    FutureCairnVersion {
        /// The `@cairn` value, as written.
        declared: String,
        /// [`crate::CAIRN_VERSION`], the build that reported this.
        compiler: String,
    },
    /// Companion payload for [`DiagnosticCode::DuplicateSelector`].
    DuplicateSelector {
        /// Keys this row rebinds from an earlier one (`frame`, `sill`); never empty.
        rebound: Vec<String>,
    },
    /// Companion payload for [`DiagnosticCode::UnknownKeyword`].
    UnknownKeyword {
        /// The keyword as written.
        keyword: String,
        /// The nearest keyword the line's body takes, when one is within the suggestion cap.
        #[serde(skip_serializing_if = "Option::is_none")]
        suggestion: Option<String>,
    },
    /// Companion payload for [`DiagnosticCode::UnknownArgument`].
    UnknownArgument {
        /// The key as written, without the trailing `=`.
        key: String,
        /// The nearest key the line accepts, when one is within the suggestion cap.
        #[serde(skip_serializing_if = "Option::is_none")]
        suggestion: Option<String>,
    },
    /// Companion payload for [`DiagnosticCode::UnknownId`].
    UnknownId {
        /// The fully namespaced id the target does not declare.
        id: String,
        /// The target it was checked against, as `"<edition> <version>"`.
        registry: String,
        /// Who chose the id, as [`crate::block_array::IdOrigin::kind`] names it.
        origin: String,
        /// The catalog token involved; absent for `authored`.
        #[serde(skip_serializing_if = "Option::is_none")]
        token: Option<String>,
        /// Nearest id the target does declare, when one is within the suggestion cap, no other
        /// version of the edition or older release writes the id, the id is not a block only the
        /// other edition has, `mapped` is empty, and the state map does not write it alongside
        /// other blocks.
        #[serde(skip_serializing_if = "Option::is_none")]
        suggestion: Option<String>,
        /// Ids the pack's alias table declares for the same block, or the retired spellings for
        /// the blocks the id named in older releases, less any the state map writes other blocks
        /// as too: facts, unlike `suggestion`.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        aliases: Vec<String>,
        /// Whether only releases older than any target used the id, so each of `aliases` is a block
        /// it named that may need a state to be the one meant.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        retired: bool,
        /// Each of `aliases` and `suggestion` that does not take every pair of the literal written
        /// after the id, as a state literal of the pairs it does not take.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        refused: Vec<String>,
        /// The blocks the Bedrock state map pairs with the id, each as a state literal the target
        /// declares the id of.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        mapped: Vec<String>,
        /// The first version of the edition after the target that writes the id.
        #[serde(skip_serializing_if = "Option::is_none")]
        since: Option<String>,
        /// The last version of the edition before the target that writes the id.
        #[serde(skip_serializing_if = "Option::is_none")]
        until: Option<String>,
        /// The other edition, when the id is a block only it has, as
        /// [`crate::edition::Edition::as_str`] spells it.
        #[serde(skip_serializing_if = "Option::is_none")]
        declared_by: Option<String>,
    },
    /// Companion payload for [`DiagnosticCode::ParityUnsupported`].
    ParityUnsupported {
        /// The fully namespaced id of the block.
        id: String,
        /// The target that cannot build it, as `"<edition> <version>"`.
        registry: String,
        /// The edition that has the block, as [`crate::edition::Edition::as_str`] spells it.
        declared_by: String,
        /// What the block is and why the target's edition has none, from the registry pack.
        reason: String,
    },
    /// Companion payload for [`DiagnosticCode::StateUnmapped`].
    StateUnmapped {
        /// The fully namespaced id of the block state.
        id: String,
        /// Its `key=value` pairs, comma-joined.
        states: String,
        /// The target it was mapped for, as `"<edition> <version>"`.
        registry: String,
    },
    /// Companion payload for [`DiagnosticCode::StateDomain`].
    StateDomain {
        /// The fully namespaced id of the block state.
        id: String,
        /// The property.
        key: String,
        /// The value the state gives it.
        value: String,
        /// The target it was checked against, as `"<edition> <version>"`.
        registry: String,
        /// `unknown_property` or `value_outside`.
        reason: String,
        /// The block's properties, or the property's values, at the target.
        valid: Vec<String>,
        /// `literal` for a state literal, `argument` for a state a member's own `key=` wrote, such
        /// as a `note_block`'s `instrument=`, or `derived` for a state lowering wrote.
        origin: String,
        /// The nearest of `valid`, when one is within the suggestion cap.
        #[serde(skip_serializing_if = "Option::is_none")]
        suggestion: Option<String>,
        /// The edition's other versions whose tables take the pair, oldest first.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        valid_at: Vec<String>,
    },
    /// Companion payload for [`DiagnosticCode::IncompatibleMaterial`].
    IncompatibleMaterial {
        /// The fully namespaced id the member was bound to.
        id: String,
        /// Family the member needs, as a bare noun: `stair`, `door`, `chest`, `button`, `trapdoor`,
        /// `pillar`, `sign`, `bed` or `pressure_plate`.
        required: String,
        /// `mat_slot=` name the member read, when it has one.
        #[serde(skip_serializing_if = "Option::is_none")]
        slot: Option<String>,
        /// The theme's slot value as written; a dotted one makes the pack's mapping the fix.
        #[serde(skip_serializing_if = "Option::is_none")]
        token: Option<String>,
    },
    /// Companion payload for [`DiagnosticCode::TruthTablePartial`].
    TruthTablePartial {
        /// Signals left of the `->`; the table has `2^inputs` combinations.
        inputs: u32,
        /// Distinct combinations the rows assign.
        covered: u64,
        /// The lowest few unassigned patterns, ascending; a sample, not the set.
        missing: Vec<String>,
    },
    /// Companion payload for the three `@intended_targets` codes.
    IntendedTargets {
        /// Edition that weighed the header, as [`crate::edition::Edition::as_str`] spells it.
        edition: String,
        /// The versions this finding is about, in the header's order. Never empty.
        targets: Vec<String>,
        /// The floor that refuses the first of them, as written, when a floor is involved.
        #[serde(skip_serializing_if = "Option::is_none")]
        floor: Option<String>,
    },
    /// Companion payload for [`DiagnosticCode::VersionCap`].
    VersionCap {
        /// The target's edition, as [`crate::edition::Edition::as_str`] spells it.
        edition: String,
        /// The target's version.
        target: String,
        /// The floor that refuses it as its line renders it after the keyword, such as
        /// `java version>=1.21.4`, ending in `>=` and the version.
        floor: String,
        /// The edition's targetable versions every floor admits, oldest first; may be empty.
        valid: Vec<String>,
    },
}

/// A note on a [`Diagnostic`], such as the "first declared here" of a duplicate.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
pub struct DiagnosticNote {
    /// Byte range the note refers to; `None` for a note with no location of its own.
    #[serde(skip)]
    pub span: Option<Span>,
    /// Human-readable note text.
    pub message: String,
}

/// One finding emitted by a `check` pass.
///
/// Passes deduplicate findings through `Eq + Hash`, so every field must implement both.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[non_exhaustive]
pub struct Diagnostic {
    /// Stable code identifying the kind of finding.
    pub code: DiagnosticCode,
    /// Byte range the primary message points at.
    #[serde(skip)]
    pub span: Span,
    /// Primary message, after the code on the text output's first line.
    pub primary: String,
    /// Further notes, rendered as indented `note:` lines.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<DiagnosticNote>,
    /// Structured payload for machine-readable consumers, when the code has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<DiagnosticData>,
}

impl Diagnostic {
    /// Whether the primary span or a note's span lies inside one of `lines`.
    #[must_use]
    pub fn touches(&self, lines: &[&Span]) -> bool {
        std::iter::once(&self.span)
            .chain(self.notes.iter().filter_map(|note| note.span.as_ref()))
            .any(|span| {
                lines
                    .iter()
                    .any(|line| line.start <= span.start && span.end <= line.end)
            })
    }

    /// Severity of this finding, read from [`DiagnosticCode::severity`].
    #[must_use]
    pub fn severity(&self) -> Severity {
        self.code.severity()
    }

    /// The primary span's start as a 1-based [`Position`]; use one [`LineStarts`] for many.
    #[must_use]
    pub fn position(&self, source: &str) -> Position {
        position_at(source, self.span.start)
    }

    /// Render against `source`, with 1-based positions for the primary span and each located note.
    #[must_use]
    pub fn render(&self, source: &str, lines: &LineStarts) -> RenderedDiagnostic {
        RenderedDiagnostic {
            data: self.data.clone(),
            ..RenderedDiagnostic::new(
                self.code.as_str(),
                self.severity(),
                &self.span,
                &self.primary,
                &self.notes,
                source,
                lines,
            )
        }
    }
}

/// Drop each finding within one of `lines` that repeats an earlier one exactly, as a value an
/// `edit` line sets does when it is judged on each member the edit selected.
pub(crate) fn drop_repeats_within(diagnostics: &mut Vec<Diagnostic>, lines: &[Span]) {
    if lines.is_empty() {
        return;
    }
    let mut seen = HashSet::new();
    diagnostics.retain(|d| {
        let within = lines
            .iter()
            .any(|line| line.start <= d.span.start && d.span.end <= line.end);
        !within || seen.insert(d.clone())
    });
}

/// Point each finding on a member line an `edit` set a key on at the edits that set one, since
/// what the finding quotes may be an edit's and not the line's; `edited` pairs each such line with
/// its edit's.
pub(crate) fn note_edits(diagnostics: &mut [Diagnostic], edited: &[(Span, Span)]) {
    for d in diagnostics {
        for (line, edit) in edited {
            if *line == d.span {
                d.notes.push(DiagnosticNote {
                    span: Some(edit.clone()),
                    message: "this edit sets a key of this member".to_owned(),
                });
            }
        }
    }
}

/// Sort `diagnostics` stably into source order by primary span.
pub(crate) fn sort_by_position(diagnostics: &mut [Diagnostic]) {
    diagnostics.sort_by_key(|d| (d.span.start, d.span.end));
}

/// JSON-friendly rendering of a [`Diagnostic`] with line/col populated.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RenderedDiagnostic {
    /// Stable code identifying the kind of finding, as its `E_*`/`W_*` string.
    pub code: &'static str,
    /// Severity of the finding.
    pub severity: Severity,
    /// 1-based line of the primary span's first byte.
    pub line: u32,
    /// 1-based column of the primary span's first byte, in Unicode scalar values.
    pub col: u32,
    /// 1-based line of the primary span's end.
    pub end_line: u32,
    /// 1-based column of the primary span's end.
    pub end_col: u32,
    /// Primary message string.
    pub primary: String,
    /// Notes, each with line/col when it has a location.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<RenderedNote>,
    /// [`Diagnostic::data`], carried over.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<DiagnosticData>,
}

impl RenderedDiagnostic {
    /// A finding coded `code` at `span` in `source`, with no payload; a pass whose codes are not
    /// [`DiagnosticCode`]s renders its findings through this.
    #[must_use]
    pub fn new(
        code: &'static str,
        severity: Severity,
        span: &Span,
        primary: &str,
        notes: &[DiagnosticNote],
        source: &str,
        lines: &LineStarts,
    ) -> Self {
        let start = lines.position(source, span.start);
        let end = lines.position(source, span.end);
        Self {
            code,
            severity,
            line: start.line.get(),
            col: start.col.get(),
            end_line: end.line.get(),
            end_col: end.col.get(),
            primary: primary.to_owned(),
            notes: notes
                .iter()
                .map(|n| {
                    let at = n.span.as_ref().map(|s| lines.position(source, s.start));
                    RenderedNote {
                        line: at.map(|p| p.line.get()),
                        col: at.map(|p| p.col.get()),
                        message: n.message.clone(),
                    }
                })
                .collect(),
            data: None,
        }
    }
}

/// JSON-friendly rendering of a [`DiagnosticNote`].
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RenderedNote {
    /// 1-based line of the note's location, when it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// 1-based column of the note's source position.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub col: Option<u32>,
    /// Note message text.
    pub message: String,
}

#[cfg(test)]
mod tests;

//! Validation passes over a parsed [`Module`] and its [`IntentModule`], collected by [`check`].
//! Block-array lowering and [`weigh_intended_targets`] raise codes [`check`] never sees:
//! [`check_with_intended_targets`] merges the latter in, and a caller merges lowering's itself.

mod arguments;
mod binding;
mod cairn_version;
mod connect_arity;
mod device_name;
mod duplicate;
mod edit;
mod edition_guard;
mod intended_targets;
mod keyword_allowlist;
mod material;
mod member_scope;
mod nesting;
mod positional;
mod requires;
mod sink;
mod target_floors;
mod truth;
mod type_mismatch;

pub use crate::diagnostic::{
    Diagnostic, DiagnosticCode, DiagnosticData, DiagnosticNote, RenderedDiagnostic, RenderedNote,
    Severity,
};
pub use crate::lines::{LineStarts, position_at};
pub use intended_targets::{
    check_with_intended_targets, intended_target_findings, weigh_intended_targets,
};
pub use sink::DiagnosticSink;
pub use target_floors::weigh_target;

use crate::ast::Module;
use crate::diagnostic::{EditionFindings, agreed, drop_repeats_within, note_edits};
use crate::edition::Edition;
use crate::intent::IntentModule;
use crate::version::VersionOrder;

/// Each edition's version table and the versions its pack builds, as a front end's packs give
/// them, for the passes that weigh a version.
pub struct VersionTables<'a> {
    /// The edition's version order.
    pub order_of: &'a dyn Fn(Edition) -> VersionOrder,
    /// The versions the edition's pack builds, ascending.
    pub targetable_of: &'a dyn Fn(Edition) -> Vec<String>,
}

/// Every pass's findings, [`crate::resolve::resolve`]'s included, sorted by span.
///
/// `edition` picks theme variants; `None` unions slot names across them
/// (`spec/versioning-editions` "Java / Bedrock portability").
#[must_use]
pub fn check(module: &Module, ir: &IntentModule, edition: Option<Edition>) -> Vec<Diagnostic> {
    let mut sink = DiagnosticSink::new();
    cairn_version::run(module, &mut sink);
    duplicate::run(module, ir, &mut sink);
    edition_guard::run(module, ir, &mut sink);
    keyword_allowlist::run(ir, &mut sink);
    arguments::run(module, ir, &mut sink);
    edit::run(ir, &mut sink);
    binding::run(ir, &mut sink);
    material::run(ir, &mut sink);
    member_scope::run(ir, &mut sink);
    connect_arity::run(ir, &mut sink);
    nesting::run(ir, &mut sink);
    positional::run(module, ir, &mut sink);
    requires::run(module, &mut sink);
    device_name::run(module, &mut sink);
    truth::run(ir, &mut sink);
    type_mismatch::run(module, &mut sink);
    for d in resolver_findings(ir, edition) {
        sink.push(d);
    }
    let mut found = sink.into_sorted();
    drop_repeats_within(&mut found, &ir.edit_lines());
    note_edits(&mut found, &ir.edited_members());
    found
}

/// The resolver's findings on `ir` under `edition`, or with none pinned and some line under an
/// `@edition` guard, those [`agreed`] keeps of each edition's branch resolved with no variant pinned
/// (`spec/lint` "Error vs warning").
fn resolver_findings(ir: &IntentModule, edition: Option<Edition>) -> Vec<Diagnostic> {
    if edition.is_some() || !ir.has_edition_guards() {
        return crate::resolve::resolve(ir, edition).diagnostics;
    }
    agreed(
        [Edition::Java, Edition::Bedrock]
            .into_iter()
            .map(|edition| EditionFindings {
                found: crate::resolve::findings_on_branch(ir, edition),
                own_lines: ir.lines_read_only_by(edition),
                themes: Vec::new(),
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use strum::IntoEnumIterator;

    use super::{DiagnosticCode, DiagnosticCode as C, Severity};

    /// Which pass raises a code, and therefore whether [`check`] can see it.
    #[derive(Debug, PartialEq, Eq)]
    enum RaisedBy {
        Parser,
        Syntactic,
        Resolver,
        ResolverAndLowering,
        LoweringOnly,
        NeedsVersionTable,
        NeedsTarget,
    }

    /// No wildcard arm, so a new code must say which pass raises it.
    fn raised_by(code: DiagnosticCode) -> RaisedBy {
        match code {
            C::Parse => RaisedBy::Parser,
            C::DuplicateSize
            | C::DuplicateSlot
            | C::DuplicateSelector
            | C::DuplicateArg
            | C::DuplicateId
            | C::DuplicateItem
            | C::DuplicateHeader
            | C::DuplicateCircuit
            | C::UnsupportedNesting
            | C::MisplacedMember
            | C::SemanticInEditionGuard
            | C::NbtOutsideEditionGuard
            | C::UnknownKeyword
            | C::UnknownArgument
            | C::MisplacedBinding
            | C::UnexpectedPositional
            | C::InvalidRequires
            | C::InvalidCairnVersion
            | C::FutureCairnVersion
            | C::TypeMismatchLabel
            | C::TypeMismatchSize
            | C::ConnectArity
            | C::InvalidStructName
            | C::InvalidSiteName
            | C::TruthTableEmpty
            | C::TruthTableDuplicateInput
            | C::TruthTableConflict
            | C::TruthTableDuplicateRow
            | C::TruthTablePartial
            | C::EditUnmatched
            | C::EditUnknownKey
            | C::MissingMaterial => RaisedBy::Syntactic,
            C::UnresolvedSlot
            | C::ThemeSelectorUnmatched
            | C::UnresolvedPlaceRef
            | C::UnresolvedThemeRef
            | C::DuplicatePlaceId
            | C::OutputNameCollision
            | C::OutputNameTooLong
            | C::InvalidPlaceOrigin
            | C::UnusedDef
            | C::UnresolvedPort
            | C::AmbiguousPort
            | C::MissingPathMaterial
            | C::InvalidPlaceId
            | C::IncompletePlace
            | C::DeferredConnect
            | C::DeferredPlace
            | C::ThemeVariantMissing
            | C::ThemeVariantRebound => RaisedBy::Resolver,
            C::UnknownSlotTarget => RaisedBy::ResolverAndLowering,
            C::DeferredMember
            | C::IgnoredArgument
            | C::NoThemeBound
            | C::AbstractTokenDeferred
            | C::StateLiteralUnchecked
            | C::UnknownAbstractToken
            | C::UnknownId
            | C::ParityUnsupported
            | C::StateDomain
            | C::StateUnmapped
            | C::IncompatibleMaterial
            | C::InvalidMember
            | C::FrameCellTaken
            | C::StructNoSize
            | C::DefNoSize
            | C::WalkwayBlocked
            | C::DuplicateWalkway
            | C::StructureTooLarge
            | C::PaletteTooLarge
            | C::InvalidWalkwayIdent
            | C::EditRipple
            | C::PlacementOverlap
            | C::PhaseConflict
            | C::NoAttachmentFace
            | C::UnsupportedBlock
            | C::WaterSpill
            | C::EntityClipping => RaisedBy::LoweringOnly,
            C::IntendedTargetCap | C::IntendedTargetCapPartial | C::IntendedTargetUnsupported => {
                RaisedBy::NeedsVersionTable
            }
            C::VersionCap | C::RequiresUnorderable => RaisedBy::NeedsTarget,
        }
    }

    fn codes_where(predicate: impl Fn(DiagnosticCode) -> bool) -> Vec<&'static str> {
        let mut names: Vec<&'static str> = DiagnosticCode::iter()
            .filter(|c| predicate(*c))
            .map(DiagnosticCode::as_str)
            .collect();
        names.sort_unstable();
        names
    }

    #[test]
    fn the_intended_target_codes_are_the_ones_check_cannot_reach() {
        assert_eq!(
            codes_where(|c| raised_by(c) == RaisedBy::NeedsVersionTable),
            [
                "E_INTENDED_TARGET_CAP",
                "W_INTENDED_TARGET_CAP",
                "W_INTENDED_TARGET_UNSUPPORTED",
            ],
            "these codes are invisible to `check`",
        );
    }

    #[test]
    fn the_floor_refusals_are_the_codes_only_a_pinned_target_reaches() {
        assert_eq!(
            codes_where(|c| raised_by(c) == RaisedBy::NeedsTarget),
            ["E_REQUIRES_UNORDERABLE", "E_VERSION_CAP"],
            "`weigh_target` raises these, for a front end that pins a target",
        );
    }

    #[test]
    fn the_syntactic_error_codes_are_the_ones_the_cli_parity_table_lists() {
        assert_eq!(
            codes_where(|c| raised_by(c) == RaisedBy::Syntactic && c.severity() == Severity::Error),
            [
                "E_CONNECT_ARITY",
                "E_DUPLICATE_ARG",
                "E_DUPLICATE_CIRCUIT",
                "E_DUPLICATE_HEADER",
                "E_DUPLICATE_ID",
                "E_DUPLICATE_ITEM",
                "E_DUPLICATE_SELECTOR",
                "E_DUPLICATE_SIZE",
                "E_DUPLICATE_SLOT",
                "E_EDIT_UNKNOWN_KEY",
                "E_EDIT_UNMATCHED",
                "E_INVALID_REQUIRES",
                "E_INVALID_SITE_NAME",
                "E_INVALID_STRUCT_NAME",
                "E_MISPLACED_BINDING",
                "E_MISPLACED_MEMBER",
                "E_MISSING_MATERIAL",
                "E_NBT_OUTSIDE_EDITION_GUARD",
                "E_SEMANTIC_IN_EDITION_GUARD",
                "E_TRUTH_TABLE_CONFLICT",
                "E_TRUTH_TABLE_DUPLICATE_INPUT",
                "E_TRUTH_TABLE_EMPTY",
                "E_TYPE_MISMATCH_LABEL",
                "E_TYPE_MISMATCH_SIZE",
                "E_UNEXPECTED_POSITIONAL",
                "E_UNKNOWN_ARGUMENT",
                "E_UNKNOWN_KEYWORD",
                "E_UNSUPPORTED_NESTING",
            ],
            "change `SYNTACTIC_FIXTURES` in cairn-lang-cli's tests/cli/check/parity.rs to match",
        );
    }

    #[test]
    fn exactly_one_code_belongs_to_the_parser() {
        assert_eq!(
            codes_where(|c| raised_by(c) == RaisedBy::Parser),
            ["E_PARSE"],
            "a parse failure renders under one code",
        );
    }

    #[test]
    fn check_sees_every_error_code_except_the_lowering_only_ones() {
        let escapes = codes_where(|c| {
            raised_by(c) == RaisedBy::LoweringOnly && c.severity() == Severity::Error
        });
        assert_eq!(
            escapes,
            [
                "E_FRAME_CELL_TAKEN",
                "E_INCOMPATIBLE_MATERIAL",
                "E_INVALID_MEMBER",
                "E_PARITY_UNSUPPORTED",
                "E_PLACEMENT_OVERLAP",
                "E_STATE_DOMAIN",
                "E_STATE_UNMAPPED",
                "E_UNKNOWN_ABSTRACT_TOKEN",
                "E_UNKNOWN_ID",
            ],
            "`check` cannot raise these, so a front end reports them only by lowering too",
        );
    }
}

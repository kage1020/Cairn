//! What `cairn info` reports (`spec/versioning-editions`): the declared and inferred registry
//! ranges, per-edition portability, semantic-sensitive members, the buildable targets, and the
//! versions worth testing a build in.

use std::collections::{HashMap, HashSet};

use serde::Serialize;

use crate::ast::{Arg, Header, Item, ItemKind, Module, RawRequirement, Statement};
use crate::diagnostic::RenderedDiagnostic;
use crate::edition::Edition;
use crate::error::{Position, Span};
use crate::intent::{EditIr, IntentModule, Member, MemberRole, guarded_lines, lower};
use crate::version::{FloorVerdict, VersionOrder, compare_versions, parse_min_version};

use super::theme_variant::{bound_theme_name, pick_variant, single_logical_theme};

/// What `cairn info` answers to "which version is this `.crn` for?", short of the third axis, the
/// verified lock target, which [`crate::lock::LockReading`] reads from the lockfile.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct VersionAxes {
    /// Axis 1: the version range the file declares.
    pub registry_compat: RegistryRange,
    /// Axis 1 again, per edition in `edition_portability` order: the range the packs imply.
    pub inferred_range: Vec<InferredRange>,
    /// Per-edition portability counts, in the caller's order (the CLI's `--editions`).
    pub edition_portability: Vec<EditionPortability>,
    /// Per edition, in `edition_portability` order, the canonical tokens written under another id.
    pub respelled: Vec<EditionRespellings>,
    /// Axis 2: members whose meaning shifts at a boundary version, per edition in
    /// `edition_portability` order.
    pub semantic_sensitive: Vec<SemanticSensitiveFinding>,
    /// Per edition, in `edition_portability` order, the supported versions that build the source.
    pub buildable_targets: Vec<BuildableTargets>,
    /// The versions the first `@intended_targets` names, verbatim and in source order.
    pub intended_targets: Vec<String>,
    /// Per edition in `edition_portability` order, the buildable versions worth testing a build in.
    pub recommended_test_targets: Vec<RecommendedTestTargets>,
}

/// Everything one requested edition contributes to [`VersionAxes`].
#[derive(Debug, Clone, PartialEq)]
pub struct EditionReport {
    /// Target edition this report describes.
    pub edition: Edition,
    /// Palette entries that compile straight through.
    pub portable: u32,
    /// Palette entries with no representable form on this edition.
    pub unsupported_entries: Vec<UnsupportedEntry>,
    /// Palette entries that compile but lose detail, and what each lost.
    pub degraded_entries: Vec<DegradedEntry>,
    /// Versions from [`Self::considered`] a build would accept.
    pub buildable: Vec<String>,
    /// Every version the edition's registry pack declares.
    pub considered: Vec<String>,
    /// Why [`Self::buildable`] is empty, when it is.
    pub refusal: Option<BuildableRefusal>,
    /// The interval from the latest version first declaring an id the build paints to the earliest
    /// last declaring one.
    pub inferred_range: InferredRange,
    /// The canonical tokens a version the floors admit writes under another id, in source order.
    pub respelled: Vec<RespelledToken>,
    /// The members the constraint catalog lists as meaning something else across one of this
    /// edition's boundary versions.
    pub semantic_sensitive: Vec<SemanticSensitiveFinding>,
}

/// Which supported versions of one edition can build the source.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BuildableTargets {
    /// Target edition this row describes.
    pub edition: Edition,
    /// The versions in [`Self::considered`] that pass `cairn compile --target`'s source gates.
    pub buildable: Vec<String>,
    /// Every version the edition's registry pack declares, in ascending release order.
    pub considered: Vec<String>,
    /// Why [`Self::buildable`] is empty, when it is. Omitted from the wire when a version builds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<BuildableRefusal>,
}

/// Why no supported version of one edition can build the source.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BuildableRefusal {
    /// Floors this edition's version table cannot place, in source order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unplaceable_floors: Vec<DeclaredFloor>,
    /// Scopes and walkways that produced no voxels, as keys opaque to this crate.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub dropped_scopes: Vec<String>,
    /// Palette entries, as `id[states]`, whose states this edition's writer cannot carry.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub states_unmapped: Vec<String>,
    /// Versions refused for a reason of their own, a subsequence of `considered`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub versions: Vec<RefusedTarget>,
}

/// One supported version that cannot build the source, and why.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RefusedTarget {
    /// The version, as the registry pack spells it.
    pub version: String,
    /// What refused it.
    #[serde(flatten)]
    pub refusal: TargetRefusal,
}

/// Why one supported version cannot build the source.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "refusal", rename_all = "snake_case")]
pub enum TargetRefusal {
    /// The version is below a floor the source declares.
    BelowFloor {
        /// The floors that refuse this version, in source order.
        floors: Vec<DeclaredFloor>,
    },
    /// The lowering pinned to this version raised errors.
    LoweringRefused {
        /// Its findings, shaped as `spec/lint` "Machine-readable payload" says.
        findings: Vec<RenderedDiagnostic>,
    },
}

/// A version floor as a reader acts on it: what it says, where, and which part declared it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DeclaredFloor {
    /// The floor as the author wrote it ([`VersionFloor::rendered`]).
    pub declared: String,
    /// Where the `@requires` directive or `requires` line is written.
    #[serde(flatten)]
    pub position: Position,
    /// The part that declared it; absent for a floor on the file itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub declared_by: Option<FloorDeclarer>,
}

/// The part a floor was inherited from.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FloorDeclarer {
    /// The kind of part, by its surface keyword.
    pub keyword: FloorPart,
    /// The part's name.
    pub name: String,
}

/// The kinds of part a floor can be inherited from, spelled as [`ItemKind::keyword`] spells them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FloorPart {
    /// `def NAME`, inherited by every `place use=NAME`.
    Def,
    /// `theme NAME`, inherited by every scope that binds the theme.
    Theme,
}

/// The version range the file declares, per `spec/versioning-editions` "The `registry
/// compatibility` row".
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RegistryRange {
    /// Lower bound (inclusive).
    pub min: String,
    /// Upper bound (inclusive), always `"latest"`.
    pub max: String,
}

/// One edition's interval from the latest version first declaring an id a build paints to the
/// earliest last declaring one, per `spec/versioning-editions` "The `inferred range` row".
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct InferredRange {
    /// Target edition this row describes.
    pub edition: Edition,
    /// Lower edge (inclusive): a version label, or `"0.0"` when no id bounds it.
    pub min: String,
    /// Upper edge (inclusive): a version label, or `"latest"` when no id bounds it.
    pub max: String,
    /// Whether no version can lie in the range: an id no version declares, or `min` above `max`.
    pub empty: bool,
    /// The ids whose first declaring version is `min`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub min_ids: Vec<PaintedId>,
    /// The ids whose last declaring version is `max`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub max_ids: Vec<PaintedId>,
    /// The ids no version the edition's pack carries declares.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub undeclared: Vec<PaintedId>,
    /// The floors above `max` that a carried version meets, each `E_REQUIRES_CONFLICT`, in source
    /// order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub conflicts: Vec<RequiresConflict>,
}

/// A block id a build paints, at the first place the source names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PaintedId {
    /// The fully namespaced id.
    pub id: String,
    /// Where the source first names it.
    #[serde(flatten)]
    pub position: Position,
}

/// A declared floor above the last version that declares some id the build paints, while a
/// carried version meets it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RequiresConflict {
    /// The floor.
    pub floor: DeclaredFloor,
    /// The ids last written below it, the earliest `last_declared` first; never empty.
    pub ids: Vec<LastDeclaredId>,
}

/// A painted id with the last version of its edition that writes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LastDeclaredId {
    /// The fully namespaced id.
    pub id: String,
    /// The last version that writes it.
    pub last_declared: String,
    /// Where the source first names it.
    #[serde(flatten)]
    pub position: Position,
}

/// One edition's canonical tokens written under another id, per `spec/versioning-editions` "The
/// `respelled` row".
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EditionRespellings {
    /// Target edition this row describes.
    pub edition: Edition,
    /// The tokens, in source order.
    pub tokens: Vec<RespelledToken>,
}

/// A canonical token some version of an edition writes under another id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RespelledToken {
    /// The id the token spells.
    pub id: String,
    /// Where a theme slot, a selector row or a `path=` binds it.
    #[serde(flatten)]
    pub position: Position,
    /// Each version that writes another id, in ascending release order.
    pub written: Vec<WrittenSpelling>,
}

/// The id one version's structure file names for a canonical token, and the table that maps it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WrittenSpelling {
    /// The version, as the registry pack spells it.
    pub version: String,
    /// The fully namespaced id written.
    pub id: String,
    /// The registry pack table that maps the token onto [`Self::id`].
    pub through: SpellingTable,
}

/// The registry pack table that writes a canonical token under another id
/// (`spec/materials-themes` "Mappings across version and edition").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SpellingTable {
    /// `aliases`: the version declares the one other spelling of the block's group, a rename
    /// across the edition's versions.
    Aliases,
    /// The Bedrock state map, which writes the canonical block as one of the version's own.
    StateMap,
    /// `meanings`: the token's meaning value picks one of the blocks a split made.
    Meanings,
}

/// Per-edition portability counts.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EditionPortability {
    /// Target edition this row's counts describe.
    pub edition: Edition,
    /// Palette entries that compile straight through.
    pub portable: u32,
    /// Palette entries that compile but lose detail at some version of the edition.
    pub degraded: u32,
    /// Palette entries with no representable form on this edition.
    pub unsupported: u32,
    /// The entries [`Self::unsupported`] counts, each with why it has no form here.
    pub unsupported_entries: Vec<UnsupportedEntry>,
    /// The entries [`Self::degraded`] counts, each with what it lost.
    pub degraded_entries: Vec<DegradedEntry>,
}

/// One palette entry that compiles into an edition and loses detail doing it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DegradedEntry {
    /// The palette entry's block id, verbatim as the lowering interned it.
    pub id: String,
    /// The entry's `key=value` pairs, comma-joined; an id appears once per state combination.
    pub states: String,
    /// What the edition does not carry, one per intent dropped.
    pub dropped: Vec<DroppedIntent>,
}

/// One piece of intent some versions of an edition cannot represent, in parts a consumer reads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DroppedIntent {
    /// The canonical state those versions do not carry (`shape`).
    pub key: String,
    /// The value asked for and not written (`outer_left`).
    pub value: String,
    /// The versions of the edition that drop it, in table order.
    pub mc_versions: Vec<String>,
    /// Why it is lost, as the registry pack words it; a consumer reads `key` instead.
    #[serde(skip)]
    pub reason: String,
}

/// One palette entry an edition has no form for, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UnsupportedEntry {
    /// The palette entry's block id, verbatim as the lowering interned it.
    pub id: String,
    /// The entry's `key=value` pairs, comma-joined; an id appears once per state combination.
    pub states: String,
    /// Why this entry has no form on the edition.
    #[serde(flatten)]
    pub reason: UnsupportedReason,
}

/// Why one palette entry counts as unsupported.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "reason", rename_all = "snake_case")]
pub enum UnsupportedReason {
    /// No supported version of the edition declares the block, so there are no states to ask about.
    AbsentFromEdition {
        /// The nearest id the edition declares, when close enough to be a plausible typo.
        suggestion: Option<String>,
        /// The ids this edition declares for the same block, from the registry pack's alias table,
        /// or for the blocks a retired spelling named, less any in `shared`, which stand for
        /// other blocks too.
        aliases: Vec<String>,
        /// The blocks the Bedrock state map pairs with the entry, each as a state literal this
        /// edition declares the id of.
        mapped: Vec<String>,
        /// The ids the Bedrock state map writes the block as when they stand for other blocks in
        /// every form of it, as every dyed bed is `bed`; empty when it writes a form apart, or none.
        shared: Vec<String>,
    },
    /// The block is the other edition's, and this edition has no counterpart for it under any id.
    NoCounterpart {
        /// What the block is and why this edition has none, as the registry pack words it.
        detail: String,
    },
    /// The edition has the block, but no version's state map has a form for these states.
    StatesUnmapped {
        /// Why, as the newest version's state map says it.
        detail: String,
    },
}

/// The versions of one edition worth testing a build in (`spec/versioning-editions` "The
/// `recommended test targets` row").
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RecommendedTestTargets {
    /// Target edition this row describes.
    pub edition: Edition,
    /// The recommended versions, oldest first, each one of the edition's buildable targets.
    pub versions: Vec<String>,
}

/// A member whose blocks mean something else across a boundary version of one edition
/// (`spec/versioning-editions` "The `semantic-sensitive` row").
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SemanticSensitiveFinding {
    /// The edition whose versions the boundary is one of.
    pub edition: Edition,
    /// The member's `id=`, or its address when it carries none (`yard_water`, `walls[0]`).
    pub member: String,
    /// What changes at the boundary, as the catalog words it (`"cauldron split"`).
    pub reason: String,
    /// The first version that reads the member the new way.
    pub boundary_version: String,
}

/// The version axes for `cairn info`, from `module` and the caller's per-edition reports.
#[must_use]
pub fn compute_axes(module: &Module, editions: Vec<EditionReport>) -> VersionAxes {
    let mut inferred_range = Vec::with_capacity(editions.len());
    let mut edition_portability = Vec::with_capacity(editions.len());
    let mut respelled = Vec::with_capacity(editions.len());
    let mut buildable_targets = Vec::with_capacity(editions.len());
    let mut semantic_sensitive = Vec::new();
    let mut recommended_test_targets = Vec::with_capacity(editions.len());
    for report in editions {
        debug_assert_eq!(report.inferred_range.edition, report.edition);
        inferred_range.push(report.inferred_range);
        respelled.push(EditionRespellings {
            edition: report.edition,
            tokens: report.respelled,
        });
        recommended_test_targets.push(RecommendedTestTargets {
            edition: report.edition,
            versions: worth_testing(&report.buildable, &report.semantic_sensitive),
        });
        semantic_sensitive.extend(report.semantic_sensitive);
        edition_portability.push(EditionPortability {
            edition: report.edition,
            portable: report.portable,
            degraded: named_count(report.degraded_entries.len()),
            unsupported: named_count(report.unsupported_entries.len()),
            unsupported_entries: report.unsupported_entries,
            degraded_entries: report.degraded_entries,
        });
        buildable_targets.push(BuildableTargets {
            edition: report.edition,
            buildable: report.buildable,
            considered: report.considered,
            reason: report.refusal,
        });
    }
    VersionAxes {
        registry_compat: RegistryRange {
            min: derive_min_version(module),
            max: "latest".to_owned(),
        },
        inferred_range,
        edition_portability,
        respelled,
        semantic_sensitive,
        buildable_targets,
        intended_targets: declared_intended_targets(module),
        recommended_test_targets,
    }
}

/// The versions of `buildable`, which is ascending, worth testing a build in: the oldest, the
/// newest, and the nearest on each side of every boundary of `sensitive`.
fn worth_testing(buildable: &[String], sensitive: &[SemanticSensitiveFinding]) -> Vec<String> {
    let Some(newest) = buildable.len().checked_sub(1) else {
        return Vec::new();
    };
    let mut picked: HashSet<usize> = HashSet::from([0, newest]);
    for finding in sensitive {
        // A boundary is a row of the edition's version table, whose labels sort as its keys do.
        let before =
            |version: &String| compare_versions(version, &finding.boundary_version).is_lt();
        picked.extend(
            buildable
                .iter()
                .rposition(before)
                .into_iter()
                .chain(buildable.iter().position(|version| !before(version))),
        );
    }
    buildable
        .iter()
        .enumerate()
        .filter(|(at, _)| picked.contains(at))
        .map(|(_, version)| version.clone())
        .collect()
}

/// A list's length as its figure; `PALETTE_CAPACITY` keeps the clamp unreachable.
fn named_count(len: usize) -> u32 {
    u32::try_from(len).unwrap_or(u32::MAX)
}

/// The versions the first `@intended_targets` header names, in source order.
fn declared_intended_targets(module: &Module) -> Vec<String> {
    module
        .headers
        .iter()
        .find_map(|header| match header {
            Header::IntendedTargets { targets, .. } => Some(targets.clone()),
            Header::Cairn { .. } | Header::Requires { .. } => None,
        })
        .unwrap_or_default()
}

/// The `registry compatibility` row's lower edge: the strictest floor that names no edition.
///
/// Picked by label comparison, which is sound only because this row decides no build.
fn derive_min_version(module: &Module) -> String {
    unscoped_version_floors(module)
        .into_iter()
        .reduce(|best, next| {
            if compare_versions(&next.version, &best.version).is_gt() {
                next
            } else {
                best
            }
        })
        .map_or_else(|| "0.0".to_owned(), |floor| floor.version)
}

/// Every version floor a build of `edition` is held to, unfolded and in source order.
///
/// Covers the headers and every part the build instantiates, per `spec/versioning-editions`
/// "Fail-loud and minimum-version inference". Requirements the grammar refuses are skipped.
#[must_use]
pub fn declared_version_floors(module: &Module, edition: Edition) -> Vec<VersionFloor> {
    collect_floors(module, FloorScope::Pinned(edition))
}

/// The floors that constrain the file without naming an edition.
///
/// A `theme` contributes only when both editions bind the same one.
#[must_use]
pub fn unscoped_version_floors(module: &Module) -> Vec<VersionFloor> {
    collect_floors(module, FloorScope::Neutral)
}

/// Which build is asking for a module's floors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FloorScope {
    /// A build of one edition: its own floors and the unscoped ones.
    Pinned(Edition),
    /// The edition-neutral row: unscoped floors, from parts both editions inherit alike.
    Neutral,
}

impl FloorScope {
    /// Whether a floor scoped to `declared` constrains this build; another edition's is inert.
    fn keeps(self, declared: Option<Edition>) -> bool {
        match self {
            Self::Pinned(edition) => declared.is_none_or(|declared| declared == edition),
            Self::Neutral => declared.is_none(),
        }
    }
}

/// The floors `scope` accepts, headers first, in source order.
fn collect_floors(module: &Module, scope: FloorScope) -> Vec<VersionFloor> {
    let edited = lower(module);
    let instantiated = InstantiatedParts::of(module, &edited, scope);
    let mut floors = Vec::new();
    let mut push = |requirement: &RawRequirement, span: &Span, origin: &FloorOrigin| {
        if let Some(parsed) = parse_min_version(requirement.as_str())
            && scope.keeps(parsed.edition)
        {
            let edits = match origin {
                FloorOrigin::Def(name) => instantiated.edits.get(name.as_str()).cloned(),
                _ => None,
            };
            floors.push(VersionFloor {
                version: parsed.version.to_owned(),
                edition: parsed.edition,
                origin: origin.clone(),
                span: span.clone(),
                edits: edits.unwrap_or_default(),
            });
        }
    };
    for header in &module.headers {
        if let Header::Requires { requirement, span } = header {
            push(requirement, span, &FloorOrigin::Module);
        }
    }
    for item in &module.items {
        // A part declared twice is `E_DUPLICATE_ITEM`, so walking both copies decides nothing.
        let origin = match item {
            Item::Def { name, .. } if instantiated.defs.contains(name.as_str()) => {
                FloorOrigin::Def(name.clone())
            }
            Item::Theme { name, .. } if instantiated.themes.contains(name.as_str()) => {
                FloorOrigin::Theme(name.clone())
            }
            _ => continue,
        };
        for line in item.requires() {
            push(&line.requirement, &line.span, &origin);
        }
    }
    floors
}

/// The parts of a module a build actually instantiates, by declared name.
struct InstantiatedParts<'a> {
    /// Defs some `place use=NAME` names in a `site`, or in a `struct` or site-placed def's body
    /// once every `edit` is applied.
    defs: HashSet<&'a str>,
    /// For each of [`Self::defs`], the last `edit` to set `use=` on each body `place` one moved to
    /// it, in source order.
    edits: HashMap<&'a str, Vec<Span>>,
    /// Themes some scope binds.
    themes: HashSet<&'a str>,
}

impl<'a> InstantiatedParts<'a> {
    /// The parts `module`'s placements and its module-level auto-pick bind, a body's placements
    /// read from `edited`, its members after every `edit`.
    ///
    /// A theme's floor applies once it is bound, whether or not a slot is read from it.
    /// The auto-pick is read only for a `struct`, since an unplaced `def` builds nothing.
    fn of(module: &'a Module, edited: &IntentModule, scope: FloorScope) -> Self {
        let declared_defs: HashSet<&str> = module
            .items
            .iter()
            .filter(|item| item.kind() == ItemKind::Def)
            .map(Item::name)
            .collect();
        let declared_themes: Vec<&str> = module
            .items
            .iter()
            .filter(|item| item.kind() == ItemKind::Theme)
            .map(Item::name)
            .collect();

        let mut parts = Self {
            defs: HashSet::new(),
            edits: HashMap::new(),
            themes: HashSet::new(),
        };
        let declares_a_struct = module
            .items
            .iter()
            .any(|item| item.kind() == ItemKind::Struct);
        if declares_a_struct
            && let Some(logical) = single_logical_theme(declared_themes.iter().copied())
            && let Some(name) = bound_alike(
                &declared_themes,
                logical,
                scope,
                |names, logical, edition| pick_variant(names.iter().copied(), logical, edition),
            )
        {
            parts.themes.insert(name);
        }
        for item in &module.items {
            let Item::Site { body, .. } = item else {
                continue;
            };
            parts.walk(body, &declared_defs, &declared_themes, scope);
        }
        // A body's `place` builds a def one level down, and its `theme=` binds nothing.
        let placed_from_sites = parts.defs.clone();
        let bodies = edited.structs.iter().map(|s| &s.members).chain(
            edited
                .defs
                .iter()
                .filter(|d| placed_from_sites.contains(d.name.as_str()))
                .map(|d| &d.members),
        );
        let edits = PlaceEdits::of(edited);
        for members in bodies {
            parts.place_members(members, &declared_defs, &edits);
        }
        for spans in parts.edits.values_mut() {
            spans.sort_by_key(|span| span.start);
            spans.dedup();
        }
        parts
    }

    /// Collects the defs the `place` members of one edited body and the bodies under it name.
    fn place_members(
        &mut self,
        members: &[Member],
        declared_defs: &HashSet<&'a str>,
        edits: &PlaceEdits<'_>,
    ) {
        for member in members {
            self.place_members(&member.children.members, declared_defs, edits);
            if matches!(member.role, MemberRole::Place)
                && let Some(name) = member.used_def()
                && let Some(declared) = declared_defs.get(name)
            {
                self.defs.insert(declared);
                if let Some(edit) = edits.moving(member, name) {
                    self.edits
                        .entry(declared)
                        .or_default()
                        .push(edit.span.clone());
                }
            }
        }
    }

    /// Collects the `place` lines of one site body and the bodies under it, and the themes their
    /// `theme=` binds among `declared_themes` under `scope`.
    fn walk(
        &mut self,
        body: &'a [Statement],
        declared_defs: &HashSet<&'a str>,
        declared_themes: &[&'a str],
        scope: FloorScope,
    ) {
        for (_, statement) in guarded_lines(body) {
            let Statement::Generic {
                keyword,
                args,
                children,
                ..
            } = statement
            else {
                continue;
            };
            self.walk(children, declared_defs, declared_themes, scope);
            if keyword != "place" {
                continue;
            }
            if let Some(name) = label_arg(args, "use")
                && let Some(declared) = declared_defs.get(name)
            {
                self.defs.insert(declared);
            }
            if let Some(written) = label_arg(args, "theme")
                && let Some(bound) = bound_alike(
                    declared_themes,
                    written,
                    scope,
                    |names, written, edition| {
                        bound_theme_name(names.iter().copied(), written, edition)
                    },
                )
            {
                self.themes.insert(bound);
            }
        }
    }
}

/// A module's `edit` lines beside the `use=` each body `place` has as written.
struct PlaceEdits<'m> {
    edits: &'m [EditIr],
    /// Each `place` member's `use=` as written, by the start of its line.
    written: HashMap<usize, Option<&'m str>>,
}

impl<'m> PlaceEdits<'m> {
    fn of(edited: &'m IntentModule) -> Self {
        fn collect<'m>(members: &'m [Member], written: &mut HashMap<usize, Option<&'m str>>) {
            for member in members {
                collect(&member.children.members, written);
                if matches!(member.role, MemberRole::Place) {
                    written.insert(member.span.start, member.used_def());
                }
            }
        }
        let mut written = HashMap::new();
        if let Some(as_written) = edited.as_written.as_deref() {
            let bodies = as_written.structs.iter().map(|s| &s.members);
            for members in bodies.chain(as_written.defs.iter().map(|d| &d.members)) {
                collect(members, &mut written);
            }
        }
        Self {
            edits: &edited.edits,
            written,
        }
    }

    /// The last `edit` to set `use=` on `place`, when its line names a def other than `def`.
    fn moving(&self, place: &Member, def: &str) -> Option<&'m EditIr> {
        if self.written.get(&place.span.start).copied().flatten() == Some(def) {
            return None;
        }
        self.edits.iter().rev().find(|edit| {
            edit.set.contains_key("use")
                && edit
                    .selected
                    .iter()
                    .any(|line| line.start == place.span.start)
        })
    }
}

/// The theme `bind` selects under `scope`; a neutral scope keeps it only when both editions agree.
fn bound_alike<'a>(
    names: &[&'a str],
    written: &str,
    scope: FloorScope,
    bind: impl Fn(&[&'a str], &str, Option<Edition>) -> Option<&'a str>,
) -> Option<&'a str> {
    match scope {
        FloorScope::Pinned(edition) => bind(names, written, Some(edition)),
        FloorScope::Neutral => {
            let java = bind(names, written, Some(Edition::Java))?;
            let bedrock = bind(names, written, Some(Edition::Bedrock))?;
            (java == bedrock).then_some(java)
        }
    }
}

/// The label value of `key` among `args`; `None` also for a non-label value (`use=3`).
fn label_arg<'a>(args: &'a [Arg], key: &str) -> Option<&'a str> {
    args.iter()
        .find(|arg| arg.key == key)
        .and_then(|arg| arg.value.as_label_str())
}

/// A version floor a module declares, with the directive it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct VersionFloor {
    /// The version label as written, already known to be version-shaped.
    pub version: String,
    /// The edition the directive scoped the floor to, when it named one.
    pub edition: Option<Edition>,
    /// Which part of the module declared it.
    pub origin: FloorOrigin,
    /// Byte range of the `@requires` directive or `requires` line.
    pub span: Span,
    /// For each body `place` an `edit` moves to the def declaring the floor, the last `edit` line
    /// that set its `use=`, in source order.
    pub edits: Vec<Span>,
}

impl VersionFloor {
    /// The floor as the author wrote it, scope and all.
    #[must_use]
    pub fn rendered(&self) -> String {
        match self.edition {
            Some(edition) => format!("{edition} version>={}", self.version),
            None => format!("version>={}", self.version),
        }
    }

    /// Who declared the floor, as a sentence's subject: "this file" or the part.
    #[must_use]
    pub fn declarer(&self) -> String {
        self.origin.part().map_or_else(
            || "this file".to_owned(),
            |(keyword, name)| format!("`{keyword} {name}`"),
        )
    }

    /// The line that declared the floor, as a quoted keyword: `` `@requires` `` or `` `requires` ``.
    #[must_use]
    pub fn keyword(&self) -> &'static str {
        match self.origin {
            FloorOrigin::Module => "`@requires`",
            FloorOrigin::Def(_) | FloorOrigin::Theme(_) => "`requires`",
        }
    }

    /// Which part declared the floor and what inherits it, as a sentence; `None` for an
    /// `@requires` header.
    #[must_use]
    pub fn inheritance(&self) -> Option<String> {
        let inherited_by = match &self.origin {
            FloorOrigin::Module => return None,
            FloorOrigin::Def(name) => format!("every `place use={name}` inherits it"),
            FloorOrigin::Theme(_) => "every scope that binds the theme inherits it".to_owned(),
        };
        Some(format!(
            "{} declares it, and {inherited_by}",
            self.declarer()
        ))
    }
}

/// The versions in `considered` that are below no floor
/// (`spec/versioning-editions` "The hint is weighed against the floor").
///
/// A floor this edition's table cannot place keeps every one: its repair is on its own line.
#[must_use]
pub fn versions_satisfying<'a>(
    order: &VersionOrder,
    floors: &[VersionFloor],
    considered: &'a [String],
) -> Vec<&'a str> {
    considered
        .iter()
        .filter(|label| {
            order.key_of(label).is_some_and(|key| {
                floors
                    .iter()
                    .all(|floor| order.verdict(&floor.version, key) != FloorVerdict::Below)
            })
        })
        .map(String::as_str)
        .collect()
}

/// Which part of a module a [`VersionFloor`] came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FloorOrigin {
    /// An `@requires` header: a floor on the file itself.
    Module,
    /// A `requires` line in `def NAME`, inherited by every `place use=NAME`.
    Def(String),
    /// A `requires` line in `theme NAME`, inherited by every scope that binds the theme.
    Theme(String),
}

impl FloorOrigin {
    /// The part as `(keyword, name)`, or `None` for a module-level floor.
    #[must_use]
    pub fn part(&self) -> Option<(&'static str, &str)> {
        match self {
            Self::Module => None,
            Self::Def(name) => Some((ItemKind::Def.keyword(), name)),
            Self::Theme(name) => Some((ItemKind::Theme.keyword(), name)),
        }
    }
}

#[cfg(test)]
mod tests;

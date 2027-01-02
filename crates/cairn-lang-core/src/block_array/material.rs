//! Translate a resolved theme-slot value into a [`BlockState`], and the pinned target's answers
//! about its id and its states.

use std::num::NonZeroU32;

use indexmap::IndexMap;

use crate::Edition;
use crate::ast::{Value, ValueKind};
use crate::error::Span;
use crate::intent::{BindingKey, ValueWithSpan};
use crate::resolve::{Resolution, TokenKind, classify_token};
use crate::state_literal::split_folded;
use crate::suggest::{TokenVocabulary, nearest_match, nearest_namespaced_id};

use super::constraint::{Constraint, Contents, EntityBox};
use super::joins::{Face, Joins};
use super::stamped::StampedFile;
use super::{BlockEntityData, BlockState, Entity, Trade};

/// A block state the pinned target's state map has no form for, as
/// [`TargetRegistry::unmapped_state`] reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnmappedState {
    /// The target, as a diagnostic names it, such as `"bedrock 1.21.40"`.
    pub registry: String,
    /// Why, as a clause.
    pub reason: String,
    /// The edition's other targetable versions whose state maps have a form for it, oldest first.
    pub mapped_at: Vec<String>,
}

/// What a member keeps strings in, for [`TargetRegistry::overlong_strings`] to measure.
#[derive(Debug, Clone, Copy)]
pub enum Kept<'a> {
    /// The block entity beside its block.
    BlockEntity(&'a BlockEntityData),
    /// An entity, apart from the trades a villager offers.
    Entity(&'a Entity),
    /// A trade a villager offers.
    Trade(&'a Trade),
}

/// A string longer than a target's NBT holds, as [`TargetRegistry::overlong_strings`] finds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverlongString {
    /// The string, before the target quotes it.
    pub text: String,
    /// The bytes it takes as the target saves it.
    pub bytes: usize,
    /// The encoding of those bytes, `"Modified UTF-8"` or `"UTF-8"`.
    pub encoding: &'static str,
    /// Whether the target saves it as a JSON string, whose quotes and escapes `bytes` counts.
    pub as_json: bool,
}

/// What the registry pack tells lowering, for one compile.
///
/// [`Self::lookup`] runs once per `mat_slot=` value, so it must be cheap.
pub trait TargetRegistry {
    /// Lift `token`, the `@TOKEN` literal without its `@`, into a canonical [`BlockState`].
    fn lookup(&self, token: &str) -> Option<BlockState>;

    /// Every token this registry knows, for the suggestion after a [`Self::lookup`] miss.
    fn known_tokens(&self) -> Vec<String>;

    /// The block ids valid in the pinned target, or `None` when no id table applies.
    fn block_ids(&self) -> Option<BlockIdSet<'_>>;

    /// The ids the pinned target declares that name the same block as `id`, in registry order.
    fn aliases_for(&self, id: &str) -> Vec<String> {
        let _ = id;
        Vec::new()
    }

    /// The ids the pinned target declares for the blocks `id` named in releases older than any
    /// target, in registry order; `None` when `id` is no such retired spelling.
    fn retired_spellings(&self, id: &str) -> Option<Vec<String>> {
        let _ = id;
        None
    }

    /// For `state`, whose id the pinned target does not declare, each block the Bedrock state map
    /// pairs with it whose id the target declares, spelled with its states as a line for the
    /// target writes it (`spec/versioning-editions` "Which registry an unknown ID is unknown to");
    /// empty when there is none.
    fn mapped_spellings(&self, state: &BlockState) -> Vec<BlockState> {
        let _ = state;
        Vec::new()
    }

    /// For the state literal `state`, whose pairs `faults` fall outside its block's canonical
    /// states, what the pinned target makes of each pair whose key its own block table gives the
    /// block (`spec/versioning-editions` "A state is checked against its block's states at the
    /// target"); `None` when the table gives none of those keys.
    fn native_state(&self, state: &BlockState, faults: &[OutOfDomain]) -> Option<NativeState> {
        let _ = (state, faults);
        None
    }

    /// For `id`, which the pinned target does not declare, the blocks the Bedrock state map writes
    /// it as when they stand for other blocks in every form, as every dyed bed is `bed`, with the
    /// tokens that build it (`spec/materials-themes` "Mappings across version and edition");
    /// `None` when the map writes any form of it apart, or none.
    fn shared_spelling(&self, id: &str) -> Option<SharedSpelling> {
        let _ = id;
        None
    }

    /// The block that `state`, the block a token names, picks through a meaning token, a property
    /// its block lacks whose value picks one of the blocks it split into (`@cauldron[fluid=water]`
    /// is `water_cauldron`), with that property dropped; `None` when it carries none, or a value
    /// that names no block.
    fn meant(&self, state: &BlockState) -> Option<BlockState> {
        let _ = state;
        None
    }

    /// The state the palette holds for `state`, the block a token names, when the target does not
    /// declare its id for that block but writes it under another spelling (`spec/materials-themes`
    /// "Mappings across version and edition"): `state` itself where its state map writes the block
    /// apart; `None` otherwise, and unpinned unless every version writes it under that one spelling.
    fn respelled(&self, state: &BlockState) -> Option<BlockState> {
        let _ = state;
        None
    }

    /// The block a raw member names to place `state`, the block a token names, by the id every
    /// target writes it under; `None` when no one id does.
    fn raw_form(&self, state: &BlockState) -> Option<BlockState> {
        let meant = self.meant(state).unwrap_or_else(|| state.clone());
        let written = self.respelled(&meant).unwrap_or(meant);
        let declared = match self.block_ids() {
            Some(ids) => ids.contains(&written.id),
            None => self.may_declare(&written.id),
        };
        declared.then_some(written)
    }

    /// Why the pinned target's state map has no form for `state`, or `None` when it has one, the
    /// registry keeps no state map, or `state` is not one of its block's states
    /// (`spec/versioning-editions` "Java / Bedrock portability").
    fn unmapped_state(&self, state: &BlockState) -> Option<UnmappedState> {
        let _ = state;
        None
    }

    /// The structure file whose stamp pins the target, which a fix naming another target saves
    /// again; `None` when `--target` pins it.
    fn stamped_file(&self) -> Option<&StampedFile> {
        None
    }

    /// The id the target spells `state` with when its states make it another block there, as
    /// Bedrock spells an unlit wall torch `unlit_redstone_torch`; `None` keeps `state.id`.
    fn spelling(&self, state: &BlockState) -> Option<String> {
        let _ = state;
        None
    }

    /// The nearest targetable versions of the pinned target's edition on either side of it that
    /// write `id`: they declare it, and their state map, where the registry keeps one, has a form
    /// for it; asked only for an id the target does not declare, and `None` when none does, or no
    /// version is pinned.
    fn declared_elsewhere(&self, id: &str) -> Option<DeclaredElsewhere> {
        let _ = id;
        None
    }

    /// The other edition's block `id` names, when the pinned target's edition has no counterpart
    /// for it; asked only for an id the target does not declare.
    fn absent_concept(&self, id: &str) -> Option<AbsentConcept> {
        let _ = id;
        None
    }

    /// What the pinned target's tables say about `state`'s properties, [`StateDomain::Unrecorded`]
    /// unless the registry overrides it
    /// (`spec/versioning-editions` "A state is checked against its block's states at the target").
    fn state_domain(&self, state: &BlockState) -> StateDomain {
        let _ = state;
        StateDomain::Unrecorded
    }

    /// [`Self::state_domain`] for a block a canonical token names: its own block's states where its
    /// id names one, even where the target writes other blocks under that id, with the meaning
    /// token [`Self::meant`] reads (`spec/versioning-editions` "A state is checked against its
    /// block's states at the target").
    fn token_state_domain(&self, state: &BlockState) -> StateDomain {
        self.state_domain(state)
    }

    /// What `state` is to the rules joining panes, fences, walls and chests to their neighbours
    /// at the pinned target (`spec/blockstate` "Connections"), or `None` when the registry cannot
    /// say.
    fn joins(&self, state: &BlockState) -> Option<Joins> {
        let _ = state;
        None
    }

    /// Whether `state` can hold water at the pinned target, so water overlapping it waterlogs it
    /// (`spec/blockstate` "`waterlogged`"), or `None` when the registry cannot say.
    fn holds_water(&self, state: &BlockState) -> Option<bool> {
        let _ = state;
        None
    }

    /// Whether the game builds `state` waterlogged because it leaves `waterlogged` out, where
    /// `waterlogged=false` would build it dry, at the pinned target or at every version alike
    /// unpinned, or `None` when the registry cannot say.
    fn waterlogged_by_default(&self, state: &BlockState) -> Option<bool> {
        let _ = state;
        None
    }

    /// Whether `state` is leaves the game lets decay because it leaves `persistent` out, at the
    /// pinned target or at every version alike unpinned, or `None` when the registry cannot say.
    fn decays_by_default(&self, state: &BlockState) -> Option<bool> {
        let _ = state;
        None
    }

    /// Each property `state` leaves out, other than `waterlogged`, whose default differs between the
    /// edition's targets, with the value lowering writes so that every target builds one block
    /// (`spec/blockstate` "Defaults that move between targets").
    fn moved_defaults(&self, state: &BlockState) -> Vec<(String, String)> {
        let _ = state;
        Vec::new()
    }

    /// What `state` needs of the cells beside it for the game to keep it at the pinned target
    /// (`spec/lint` "Constraint checks"), or `None` when it needs nothing or the registry cannot
    /// say.
    fn constraint(&self, state: &BlockState) -> Option<Constraint> {
        let _ = state;
        None
    }

    /// Whether `host`, the block in the cell [`Self::constraint`] names for `state`, holds `state`
    /// there, or `None` when the registry cannot say.
    fn holds(&self, state: &BlockState, host: &BlockState) -> Option<bool> {
        let _ = (state, host);
        None
    }

    /// Whether `face` of `state` keeps in the water `state` holds, or `None` when the registry
    /// cannot say.
    fn keeps_water(&self, state: &BlockState, face: Face) -> Option<bool> {
        let _ = (state, face);
        None
    }

    /// Whether every face of `state` is whole, so an entity in its cell stands inside it, or
    /// `None` when the registry cannot say.
    fn solid(&self, state: &BlockState) -> Option<bool> {
        let _ = state;
        None
    }

    /// Whether `state` conducts redstone power at the target, so power given it whole reaches each
    /// block next to it (`spec/redstone` "Place-and-route"), or `None` when the registry cannot
    /// say.
    fn conducts(&self, state: &BlockState) -> Option<bool> {
        let _ = state;
        None
    }

    /// The box of the entity `id` at the pinned target (`spec/lint` "Entity AABB"), or `None`
    /// when the registry gives it none.
    fn entity_box(&self, id: &str) -> Option<EntityBox> {
        let _ = id;
        None
    }

    /// The first string of `kept` that is longer than an NBT string holds, as each edition this
    /// registry stands for saves it (`spec/entities` "Two tiers"); empty when some target holds
    /// them all or the registry measures none.
    fn overlong_strings(&self, kept: Kept<'_>) -> Vec<OverlongString> {
        let _ = kept;
        Vec::new()
    }

    /// What a cell holding `state` holds at the pinned target, or `None` when the registry cannot
    /// say.
    fn contents(&self, state: &BlockState) -> Option<Contents> {
        Some(Contents::of_id(&state.id))
    }

    /// Whether a version this registry covers may declare `id`, asked only when
    /// [`Self::block_ids`] is `None`. Lowering paints an id this denies as a stand-in, which no
    /// structure file can hold, so a registry whose lowering is written out denies none.
    fn may_declare(&self, id: &str) -> bool {
        let _ = id;
        true
    }

    /// Whether a version this registry covers may write `id`, the block a token names, under that
    /// id or another, or `id` is a stand-in [`Self::lookup`] returned, asked only when
    /// [`Self::block_ids`] is `None`; a block this denies is a stand-in, as for
    /// [`Self::may_declare`], which it answers unless the registry overrides it.
    fn may_write_token(&self, id: &str) -> bool {
        self.may_declare(id)
    }

    /// The canonical block `token` stands for where the target spells several canonical blocks
    /// as the one it resolves to, as Bedrock's `bed` is every dyed bed; `None` otherwise.
    fn canonical_block(&self, token: &str) -> Option<String> {
        let _ = token;
        None
    }

    /// What the target's painting table says of `variant`, a name without its namespace
    /// (`spec/entities` "Hanging entities").
    fn painting(&self, variant: &str) -> PaintingLookup {
        let _ = variant;
        PaintingLookup::Unrecorded
    }

    /// The other edition's entity `id` names, when the target's edition has none; `None` when it
    /// has one or the registry cannot say.
    fn absent_entity(&self, id: &str) -> Option<AbsentEntity> {
        let _ = id;
        None
    }

    /// Why the target's edition can have no entity, item or enchantment of `id`, going by the
    /// characters it is written with (`spec/entities` "Two tiers"); `None` when it can.
    fn inadmissible_id(&self, id: &str) -> Option<InadmissibleId> {
        let _ = id;
        None
    }
}

/// What a target's painting table says of one variant, as [`TargetRegistry::painting`] answers.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PaintingLookup {
    /// The target has the variant.
    Known(PaintingVariant),
    /// The target has no such variant.
    Unknown {
        /// The target, as a diagnostic names it, such as `"java 1.20.4"`.
        registry: String,
        /// The variants the target has, in table order.
        known: Vec<String>,
        /// The edition's other targetable versions that have it, oldest first.
        elsewhere: Vec<String>,
    },
    /// No table answers, so the variant is not checked and hangs as one cell.
    Unrecorded,
}

/// One painting variant of a target's table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaintingVariant {
    /// The variant as the target's entity data spells it, as `minecraft:kebab` or `Kebab`.
    pub spelling: String,
    /// Its width in blocks.
    pub width: NonZeroU32,
    /// Its height in blocks.
    pub height: NonZeroU32,
}

/// An entity of one edition that the other has no counterpart for, as
/// [`TargetRegistry::absent_entity`] answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbsentEntity {
    /// The target that lacks it, as a diagnostic names it, such as `"bedrock 1.21.60"`.
    pub registry: String,
    /// The edition that has it.
    pub declared_by: Edition,
    /// What the entity is and why the target's edition has none, as the registry pack words it.
    pub reason: String,
}

/// An id no entity, item or enchantment of one edition is written with, as
/// [`TargetRegistry::inadmissible_id`] answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InadmissibleId {
    /// The target that can have none, as a diagnostic names it, such as `"java 26.3"`.
    pub registry: String,
    /// The edition that can.
    pub admitted_by: Edition,
    /// The rule of the target's edition the id breaks, as the registry words it.
    pub reason: String,
}

/// What the versions of an edition make of a block id, as a lowering with no target weighs it,
/// in ascending order of standing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum IdStanding {
    /// No version declares it, nor writes it as the block a token names.
    Unknown,
    /// No version declares it, but some version writes it, as the block a token names, under
    /// another id (`spec/materials-themes` "Mappings across version and edition").
    Respelled,
    /// Some version declares it.
    Declared,
}

/// What the shipped versions of each edition answer a lowering that pins none of them
/// (`spec/lint` "Error vs warning"), and the material tokens they name.
pub trait EditionTables: TokenVocabulary {
    /// What the versions of `edition` make of block `id`.
    fn id_standing(&self, edition: Edition, id: &str) -> IdStanding;

    /// What `edition`'s versions together answer [`TargetRegistry::raw_form`] for `state`.
    fn raw_form(&self, edition: Edition, state: &BlockState) -> Option<BlockState> {
        (self.id_standing(edition, &state.id) == IdStanding::Declared).then(|| state.clone())
    }

    /// What `edition`'s painting table, read across its versions, says of `variant`.
    fn painting(&self, edition: Edition, variant: &str) -> PaintingLookup;

    /// The other edition's entity `id` names, when no version of `edition` has one.
    fn absent_entity(&self, edition: Edition, id: &str) -> Option<AbsentEntity>;

    /// Why `edition` can have no entity, item or enchantment of `id`, going by the characters it is
    /// written with; `None` when it can.
    fn inadmissible_id(&self, edition: Edition, id: &str) -> Option<InadmissibleId> {
        let _ = (edition, id);
        None
    }

    /// The first string of `kept` that is longer than an NBT string holds, as the version of
    /// `edition` that saves it shortest does; `None` when some version holds them all.
    fn overlong_string(&self, edition: Edition, kept: Kept<'_>) -> Option<OverlongString> {
        let _ = (edition, kept);
        None
    }
}

/// The registry of a lowering with no target. It lifts every abstract token, block id no version
/// of the edition declares, and canonical token none writes to a stand-in rather than a canonical
/// state, which is safe because nothing it lowers leaves
/// [`findings_without_target`](super::findings_without_target).
pub(crate) struct NoTarget<'a> {
    /// The editions the lowering stands for, the first answering for paintings and entities.
    pub(crate) editions: &'a [Edition],
    /// What the versions of each edition answer.
    pub(crate) tables: &'a dyn EditionTables,
}

impl NoTarget<'_> {
    /// The least standing any of the editions gives `id`.
    fn standing(&self, id: &str) -> IdStanding {
        self.editions
            .iter()
            .map(|edition| self.tables.id_standing(*edition, id))
            .min()
            .unwrap_or(IdStanding::Declared)
    }
}

impl TargetRegistry for NoTarget<'_> {
    fn lookup(&self, token: &str) -> Option<BlockState> {
        Some(stand_in(token))
    }

    fn known_tokens(&self) -> Vec<String> {
        Vec::new()
    }

    fn block_ids(&self) -> Option<BlockIdSet<'_>> {
        None
    }

    fn may_declare(&self, id: &str) -> bool {
        id.starts_with(STAND_IN_MARK) || self.standing(id) == IdStanding::Declared
    }

    fn may_write_token(&self, id: &str) -> bool {
        id.starts_with(STAND_IN_MARK) || self.standing(id) > IdStanding::Unknown
    }

    fn raw_form(&self, state: &BlockState) -> Option<BlockState> {
        let mut forms = (self.editions.iter()).map(|edition| self.tables.raw_form(*edition, state));
        let first = forms.next()??;
        forms
            .all(|form| form.as_ref() == Some(&first))
            .then_some(first)
    }

    fn state_domain(&self, _state: &BlockState) -> StateDomain {
        StateDomain::Unpinned
    }

    fn painting(&self, variant: &str) -> PaintingLookup {
        self.editions
            .first()
            .map_or(PaintingLookup::Unrecorded, |edition| {
                self.tables.painting(*edition, variant)
            })
    }

    fn absent_entity(&self, id: &str) -> Option<AbsentEntity> {
        self.editions
            .first()
            .and_then(|edition| self.tables.absent_entity(*edition, id))
    }

    fn inadmissible_id(&self, id: &str) -> Option<InadmissibleId> {
        let refused: Option<Vec<InadmissibleId>> = self
            .editions
            .iter()
            .map(|edition| self.tables.inadmissible_id(*edition, id))
            .collect();
        refused?.into_iter().next()
    }

    fn overlong_strings(&self, kept: Kept<'_>) -> Vec<OverlongString> {
        self.editions
            .iter()
            .map(|edition| self.tables.overlong_string(*edition, kept))
            .collect::<Option<_>>()
            .unwrap_or_default()
    }
}

/// What a registry's tables say about one block state's properties at the pinned target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StateDomain {
    /// No version is pinned, so a build that pins one answers.
    Unpinned,
    /// The pinned target's pack records no states for the block.
    Unrecorded,
    /// The block's id, or its state map, is another code's to answer: `E_UNKNOWN_ID` or
    /// `E_STATE_UNMAPPED`.
    AnsweredElsewhere,
    /// Each property or value outside the block's states at the target, in the state's order;
    /// empty when there is none.
    Checked(Vec<OutOfDomain>),
}

/// Which blocks a block id is read as, where the target writes several under one id
/// (`spec/versioning-editions` "A state is checked against its block's states at the target").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum IdReading {
    /// Its canonical token's own block, for a block a canonical token names.
    Token,
    /// Every block the target writes under it, for any other block.
    Entry,
}

impl IdReading {
    /// How the block `value`, a token or block id as written, names is read.
    pub(crate) fn of(value: &Value) -> Self {
        match classify_token(value) {
            TokenKind::Canonical => Self::Token,
            TokenKind::Abstract | TokenKind::NotAToken => Self::Entry,
        }
    }

    /// What `registry`'s tables say about `state`'s properties at the pinned target, read this way.
    pub(crate) fn domain(self, state: &BlockState, registry: &dyn TargetRegistry) -> StateDomain {
        match self {
            Self::Token => registry.token_state_domain(state),
            Self::Entry => registry.state_domain(state),
        }
    }
}

/// One property or value of a block state that its block does not take at the pinned target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutOfDomain {
    /// The property.
    pub key: String,
    /// The value the state gives it.
    pub value: String,
    /// Whether the block lacks the property or only the value, with what it takes instead.
    pub fault: DomainFault,
    /// The edition's other versions whose tables take `key=value` on the block, oldest first.
    pub valid_at: Vec<String>,
}

/// How a pair falls outside its block's states.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainFault {
    /// The block has no such property.
    UnknownProperty {
        /// The properties it has, in its table's order.
        properties: Vec<String>,
    },
    /// The block has the property, but it takes no such value.
    ValueOutside {
        /// The values it takes, on Bedrock in the order Java's table lists them and on Java in its
        /// own table's.
        values: Vec<String>,
    },
}

impl DomainFault {
    /// Stable wire name for the diagnostic payload.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Self::UnknownProperty { .. } => "unknown_property",
            Self::ValueOutside { .. } => "value_outside",
        }
    }

    /// The properties or values the target takes instead.
    #[must_use]
    pub fn valid(&self) -> &[String] {
        match self {
            Self::UnknownProperty { properties } => properties,
            Self::ValueOutside { values } => values,
        }
    }
}

/// What a stand-in's id starts with; no block id or abstract token can.
const STAND_IN_MARK: char = '@';

/// A stand-in for the block a target's pack names for `name`, an abstract token or a block id.
pub(crate) fn stand_in(name: &str) -> BlockState {
    BlockState::bare(format!("{STAND_IN_MARK}{name}"))
}

/// Whether `state` is a [`stand_in`], whose block only a target's pack can name.
pub(crate) fn is_stand_in(state: &BlockState) -> bool {
    state.id.starts_with(STAND_IN_MARK)
}

/// The block ids valid in one pinned `(edition, version)` target.
#[derive(Debug, Clone, Copy)]
pub struct BlockIdSet<'a> {
    /// How the target reads in a diagnostic — `"bedrock 1.21.60"`.
    label: &'a str,
    /// Fully namespaced ids in ascending order.
    ids: &'a [String],
}

impl<'a> BlockIdSet<'a> {
    /// Wrap a sorted, fully namespaced id list.
    ///
    /// # Panics
    ///
    /// In a debug build, when `ids` is not ascending.
    #[must_use]
    pub fn new(label: &'a str, ids: &'a [String]) -> Self {
        debug_assert!(
            ids.is_sorted(),
            "BlockIdSet expects a sorted id list; `{label}` is not sorted",
        );
        Self { label, ids }
    }

    /// How the target reads in a diagnostic.
    #[must_use]
    pub fn label(&self) -> &'a str {
        self.label
    }

    /// Whether the target declares `id`.
    #[must_use]
    pub fn contains(&self, id: &str) -> bool {
        self.ids
            .binary_search_by(|known| known.as_str().cmp(id))
            .is_ok()
    }

    /// Every declared id, ascending.
    pub fn iter(&self) -> impl Iterator<Item = &'a str> {
        self.ids.iter().map(String::as_str)
    }

    /// Number of declared ids.
    #[must_use]
    pub fn len(&self) -> usize {
        self.ids.len()
    }

    /// `true` when the target declares no ids at all.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }
}

/// Namespace of a bare `@name` token.
const VANILLA_NAMESPACE: &str = "minecraft";

/// Why a slot value could not be lowered to a [`BlockState`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MaterialDeferred {
    /// An abstract token with no [`TargetRegistry`] offered; carries the token without its `@`.
    Abstract(String),
    /// An abstract token the offered registry does not declare.
    UnknownAbstract {
        /// Inner token text (no leading `@`).
        token: String,
        /// Closest declared token, when one is within the suggestion cap.
        suggestion: Option<String>,
    },
    /// Not a `@TOKEN` at all; the resolver already reported `E_UNKNOWN_SLOT_TARGET`.
    AlreadyDiagnosed,
    /// An undeclared id (`spec/versioning-editions` "Fail-loud and minimum-version inference").
    UnknownId(Box<UnknownId>),
}

/// An id that resolved cleanly but does not exist in the pinned target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownId {
    /// The fully namespaced id that was refused.
    pub id: String,
    /// How the target reads in the message — `"bedrock 1.21.60"`.
    pub registry: String,
    /// Whether the author named the id or the pack's catalog did.
    pub origin: IdOrigin,
    /// Closest id the target does declare, within `nearest_match`'s edit cap; `None` when another
    /// version of the edition writes the id, the id is a block only the other edition has,
    /// [`Self::mapped`] or [`Self::shared`] names a block, or [`Self::token_writes`] or
    /// [`Self::retired`] is set.
    pub suggestion: Option<String>,
    /// The ids this target declares for the same block, from the registry's alias table, or for
    /// the blocks a [`Self::retired`] id named, less any [`Self::shared`] names, which stand for
    /// other blocks too; empty when [`Self::token_writes`] is set.
    pub aliases: Vec<String>,
    /// Whether only releases older than any target used the id, as they did `minecraft:grass`.
    pub retired: bool,
    /// Each block of [`Self::aliases`] and [`Self::suggestion`] that does not take every pair of
    /// the literal the author wrote after the id, holding only the pairs it does not take.
    pub refused: Vec<BlockState>,
    /// The blocks the Bedrock state map pairs with the id, spelled for this target; empty when
    /// `absent` is set.
    pub mapped: Vec<BlockState>,
    /// The blocks the Bedrock state map writes the id as alongside others, with the tokens that
    /// build it; `None` when it writes the id apart or not at all, or `absent` is set.
    pub shared: Option<SharedSpelling>,
    /// Whether the target's state map writes the canonical token naming the id apart, under a
    /// state [`Self::mapped`] cannot spell for a raw block (`spec/materials-themes` "Raw blocks");
    /// `false` when `absent` is set.
    pub token_writes: bool,
    /// The edition's versions nearest the target that write the id.
    pub elsewhere: Option<DeclaredElsewhere>,
    /// Set when the id names a block only the other edition has.
    pub absent: Option<AbsentConcept>,
}

/// What the pinned target makes of the pairs of a state literal whose keys its own block table
/// gives the block but its canonical states do not, as [`TargetRegistry::native_state`] answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeState {
    /// Each such pair's key with how the pair stands, in the literal's order.
    pub pairs: Vec<(String, NativePair)>,
    /// The canonical blocks the target writes as the id in every form, carrying each
    /// [`NativePair::Picks`] pair in each, whose canonical tokens it writes, such as
    /// `minecraft:mossy_stone_bricks` for Bedrock 1.21.0's `stonebrick[stone_brick_type=mossy]`;
    /// empty when no block carries them all.
    pub blocks: Vec<String>,
}

/// How one pair of a [`NativeState`] stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NativePair {
    /// The literal's canonical pairs alone are written with the pair, so dropping it builds the
    /// same block, as bare `sand` is `sand[sand_type=normal]`.
    Default,
    /// Some block whose canonical token the target writes carries the pair in every form.
    Picks,
    /// No such block carries the pair in every form, as no button holds one `facing_direction`.
    Unpicked,
    /// The table gives the key no value the pair spells.
    Outside {
        /// The values the table gives the key, in its order.
        values: Vec<String>,
    },
}

/// The blocks a target writes a block id it does not declare as, where they stand for other
/// blocks too, and the material tokens that build it there, as
/// [`TargetRegistry::shared_spelling`] answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharedSpelling {
    blocks: Vec<String>,
    tokens: Vec<String>,
}

impl SharedSpelling {
    /// The answer for a block written as `blocks`, which `tokens` build; `None` when `blocks` is
    /// empty, since a block written as nothing is not written alongside anything.
    #[must_use]
    pub fn new(blocks: Vec<String>, tokens: Vec<String>) -> Option<Self> {
        (!blocks.is_empty()).then_some(Self { blocks, tokens })
    }

    /// The ids the target writes the block as, such as `minecraft:bed`; never empty.
    #[must_use]
    pub fn blocks(&self) -> &[String] {
        &self.blocks
    }

    /// The material tokens whose catalog entry stands for the block and builds an id the target
    /// declares, such as `bed.red`, in catalog order.
    #[must_use]
    pub fn tokens(&self) -> &[String] {
        &self.tokens
    }
}

/// A block of one edition that the other has no counterpart for
/// (`spec/versioning-editions` "A block only the other edition has").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbsentConcept {
    /// The edition that has the block.
    pub declared_by: Edition,
    /// What the block is and why the other edition has none, as the registry pack words it.
    pub reason: String,
}

/// The versions of the pinned edition nearest the target that write an id it does not declare, at
/// least one of them (`spec/versioning-editions` "Which registry an unknown ID is unknown to").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredElsewhere {
    edition: Edition,
    before: Vec<String>,
    after: Vec<String>,
}

/// Which sides of the target a version writing the id lies on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sides<'a> {
    /// Only before it: the last version that does.
    Until(&'a str),
    /// Only after it: the first version that does.
    Since(&'a str),
    /// Both: the last before and the first after.
    Both { until: &'a str, since: &'a str },
}

impl DeclaredElsewhere {
    /// The answer for an id `until`, the last version before the target, and `since`, the first
    /// after it, write; `None` when neither does.
    #[must_use]
    pub fn new(edition: Edition, until: Option<String>, since: Option<String>) -> Option<Self> {
        Self::among(
            edition,
            until.into_iter().collect(),
            since.into_iter().collect(),
        )
    }

    /// The answer for an id each version of `before` the target and of `after` it writes, both
    /// oldest first; `None` when both are empty.
    #[must_use]
    pub fn among(edition: Edition, before: Vec<String>, after: Vec<String>) -> Option<Self> {
        (!before.is_empty() || !after.is_empty()).then_some(Self {
            edition,
            before,
            after,
        })
    }

    /// The pinned target's edition.
    #[must_use]
    pub fn edition(&self) -> Edition {
        self.edition
    }

    /// The last version before the target that writes the id.
    #[must_use]
    pub fn until(&self) -> Option<&str> {
        self.before.last().map(String::as_str)
    }

    /// The first version after the target that writes the id.
    #[must_use]
    pub fn since(&self) -> Option<&str> {
        self.after.first().map(String::as_str)
    }

    pub(crate) fn sides(&self) -> Sides<'_> {
        match (self.until(), self.since()) {
            (Some(until), Some(since)) => Sides::Both { until, since },
            (Some(until), None) => Sides::Until(until),
            (None, since) => Sides::Since(since.expect("some version writes the id")),
        }
    }

    /// Every version that writes the id, oldest first.
    pub(crate) fn versions(&self) -> Vec<String> {
        self.before.iter().chain(&self.after).cloned().collect()
    }
}

/// Who chose the id that turned out not to exist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdOrigin {
    /// The author wrote the id as a canonical token.
    Authored,
    /// The pack's materials catalog mapped an abstract token onto it.
    Catalog {
        /// The abstract token the author actually wrote, without the `@`.
        token: String,
    },
    /// Nobody chose it: lowering fell back to an id built into `cairn-lang-core`.
    Builtin {
        /// The catalog token the pack is missing a row for.
        token: &'static str,
    },
}

impl IdOrigin {
    /// Stable wire name for the diagnostic payload.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Authored => "authored",
            Self::Catalog { .. } => "catalog",
            Self::Builtin { .. } => "builtin",
        }
    }

    /// The catalog token involved, when the origin names one.
    #[must_use]
    pub fn token(&self) -> Option<&str> {
        match self {
            Self::Authored => None,
            Self::Catalog { token } => Some(token),
            Self::Builtin { token } => Some(token),
        }
    }
}

/// Convert a resolved slot value into a canonical [`BlockState`].
///
/// # Errors
///
/// The [`MaterialDeferred`] that says why the value has no usable block state.
pub fn resolve_block_state(
    slot: &ValueWithSpan,
    registry: Option<&dyn TargetRegistry>,
) -> Result<BlockState, MaterialDeferred> {
    match classify_token(&slot.value) {
        TokenKind::Canonical => {
            let ValueKind::Token(inner) = &slot.value.kind else {
                unreachable!("classify_token reports Canonical only for ValueKind::Token");
            };
            validated_token(canonical_to_block_state(inner), registry)
                .map_err(MaterialDeferred::UnknownId)
        }
        TokenKind::Abstract => {
            let ValueKind::Token(inner) = &slot.value.kind else {
                unreachable!("classify_token reports Abstract only for ValueKind::Token");
            };
            let Some(registry) = registry else {
                return Err(MaterialDeferred::Abstract(inner.clone()));
            };
            if let Some(state) = registry.lookup(inner) {
                return validated_spelling(
                    state,
                    Some(registry),
                    &IdOrigin::Catalog {
                        token: inner.clone(),
                    },
                )
                .map_err(MaterialDeferred::UnknownId);
            }
            let pool = registry.known_tokens();
            let suggestion =
                nearest_match(inner, pool.iter().map(String::as_str)).map(str::to_owned);
            Err(MaterialDeferred::UnknownAbstract {
                token: inner.clone(),
                suggestion,
            })
        }
        TokenKind::NotAToken => Err(MaterialDeferred::AlreadyDiagnosed),
    }
}

/// Each canonical token `resolution` binds to a member's `mat_slot=`, to a part a theme selector
/// row lays, or to a walkway's `path=`, once per place it is written, in source order, as the
/// block state it spells.
#[must_use]
pub fn bound_canonical_tokens(resolution: &Resolution) -> Vec<(Span, BlockState)> {
    // A def a body's `place` builds is resolved under that body, one level down.
    let bindings = || {
        resolution
            .scopes
            .values()
            .flat_map(|scope| std::iter::once(scope).chain(scope.placed.values()))
            .flat_map(|scope| scope.members.values())
    };
    let slots = bindings().filter_map(|binding| binding.slot_value.as_ref());
    let parts = bindings()
        .flat_map(|binding| &binding.selector_extras)
        .filter(|(key, _)| BindingKey::from_key(key).is_some())
        .map(|(_, value)| value);
    let paths = resolution.connects.iter().map(|connect| &connect.path);
    let mut tokens: Vec<(Span, BlockState)> = slots
        .chain(parts)
        .chain(paths)
        .filter_map(
            |value| match (&value.value.kind, classify_token(&value.value)) {
                (ValueKind::Token(inner), TokenKind::Canonical) => {
                    Some((value.span.clone(), canonical_to_block_state(inner)))
                }
                _ => None,
            },
        )
        .collect();
    tokens.sort_by_key(|(span, _)| span.start);
    // The library's slots are all written at the `place` line that reads them.
    let mut kept: Vec<(Span, BlockState)> = Vec::with_capacity(tokens.len());
    for token in tokens {
        let written = kept
            .iter()
            .rev()
            .take_while(|(span, _)| span.start == token.0.start)
            .any(|(_, state)| *state == token.1);
        if !written {
            kept.push(token);
        }
    }
    kept
}

/// [`validated_id`] for a canonical token, which the target may spell another way.
///
/// # Errors
///
/// The [`UnknownId`] the pinned target refuses.
pub(crate) fn validated_token(
    state: BlockState,
    registry: Option<&dyn TargetRegistry>,
) -> Result<BlockState, Box<UnknownId>> {
    validated_spelling(state, registry, &IdOrigin::Authored)
}

/// [`validated_id`] for a block a token names, which the target reads through its meaning, alias
/// and state-map tables first (`spec/materials-themes` "Mappings across version and edition").
///
/// # Errors
///
/// The [`UnknownId`] the pinned target refuses.
pub(crate) fn validated_spelling(
    state: BlockState,
    registry: Option<&dyn TargetRegistry>,
    origin: &IdOrigin,
) -> Result<BlockState, Box<UnknownId>> {
    let Some(registry) = registry else {
        return Ok(state);
    };
    let state = registry.meant(&state).unwrap_or(state);
    if let Some(written) = registry.respelled(&state) {
        return Ok(written);
    }
    if registry.block_ids().is_none() {
        if registry.may_write_token(&state.id) {
            return Ok(state);
        }
        return Ok(stand_in(&state.id));
    }
    let reading = match origin {
        IdOrigin::Authored => IdReading::Token,
        IdOrigin::Catalog { .. } | IdOrigin::Builtin { .. } => IdReading::Entry,
    };
    validated_id(state, Some(registry), origin, reading)
}

/// Refuse `state`, whose id is read as `reading`, when the pinned target does not declare the id;
/// pass it when none is pinned, as a stand-in when no version the registry covers declares it.
///
/// # Errors
///
/// The [`UnknownId`] the pinned target refuses.
pub(crate) fn validated_id(
    state: BlockState,
    registry: Option<&dyn TargetRegistry>,
    origin: &IdOrigin,
    reading: IdReading,
) -> Result<BlockState, Box<UnknownId>> {
    let Some(registry) = registry else {
        return Ok(state);
    };
    let Some(ids) = registry.block_ids() else {
        if registry.may_declare(&state.id) {
            return Ok(state);
        }
        // Every target refuses the id itself, so nothing may be said about its state literal.
        return Ok(stand_in(&state.id));
    };
    if ids.contains(&state.id) {
        return Ok(state);
    }
    // An id a version or older release writes, the other edition declares or the state map pairs
    // with a block is no typo, so it gets no nearest spelling; aliases answer it either way. A
    // block only the other edition has is no respelling.
    let elsewhere = registry.declared_elsewhere(&state.id);
    let absent = registry.absent_concept(&state.id);
    let (mapped, shared) = if absent.is_some() {
        (Vec::new(), None)
    } else {
        (
            registry.mapped_spellings(&state),
            registry.shared_spelling(&state.id),
        )
    };
    let token_writes = absent.is_none()
        && mapped.is_empty()
        && registry
            .respelled(&BlockState::bare(state.id.clone()))
            .is_some_and(|respelled| respelled.id == state.id);
    // An alias names an id the token is written under, which without the state builds another
    // block.
    let retired = registry.retired_spellings(&state.id);
    let is_retired = retired.is_some();
    let mut aliases = if token_writes {
        Vec::new()
    } else {
        retired.unwrap_or_else(|| registry.aliases_for(&state.id))
    };
    if let Some(shared) = &shared {
        aliases.retain(|alias| !shared.blocks().contains(alias));
    }
    let suggestion = (elsewhere.is_none()
        && absent.is_none()
        && mapped.is_empty()
        && shared.is_none()
        && !token_writes
        && !is_retired)
        .then(|| nearest_namespaced_id(&state.id, ids.iter()))
        .flatten();
    let refused = if matches!(origin, IdOrigin::Authored) {
        refused_pairs(
            aliases.iter().chain(&suggestion),
            &state.properties,
            registry,
            reading,
        )
    } else {
        Vec::new()
    };
    Err(Box::new(UnknownId {
        suggestion,
        aliases,
        refused,
        retired: is_retired,
        mapped,
        shared,
        token_writes,
        elsewhere,
        absent,
        registry: ids.label().to_owned(),
        origin: origin.clone(),
        id: state.id,
    }))
}

/// Each of `blocks`, read as `reading`, with the pairs of `properties` it does not take at the
/// target of `registry`, leaving out a block that takes them all.
fn refused_pairs<'a>(
    blocks: impl Iterator<Item = &'a String>,
    properties: &IndexMap<String, String>,
    registry: &dyn TargetRegistry,
    reading: IdReading,
) -> Vec<BlockState> {
    blocks
        .filter_map(|id| {
            let mut block = BlockState {
                id: id.clone(),
                properties: properties.clone(),
            };
            let read = match reading {
                IdReading::Token => {
                    let meant = registry.meant(&block).unwrap_or_else(|| block.clone());
                    registry.respelled(&meant).unwrap_or(meant)
                }
                IdReading::Entry => block.clone(),
            };
            match reading.domain(&read, registry) {
                StateDomain::Checked(outside) => block
                    .properties
                    .retain(|key, _| outside.iter().any(|fault| fault.key == *key)),
                // The target has no form for the block with any pair.
                StateDomain::AnsweredElsewhere => {}
                StateDomain::Unpinned | StateDomain::Unrecorded => return None,
            }
            (!block.properties.is_empty()).then_some(block)
        })
        .collect()
}

/// The state a block id names as written, `minecraft:light[level=15]` with its literal's
/// properties (`spec/materials-themes` "Raw blocks").
pub(crate) fn block_id_state(id: &str) -> BlockState {
    canonical_to_block_state(id)
}

/// Turn a canonical token body (`oak_planks`, `minecraft:oak_log[axis=x]`) into a [`BlockState`].
fn canonical_to_block_state(inner: &str) -> BlockState {
    debug_assert!(
        inner.find('[').is_none_or(|i| {
            let tail = &inner[i + 1..];
            tail.ends_with(']')
                && tail[..tail.len() - 1]
                    .split(',')
                    .all(|pair| !pair.is_empty() && pair.contains('='))
        }),
        "a state literal reaches the material layer as the parser folds it, `[key=value,...]`, \
         got `{inner}`"
    );
    let (head, mut properties) = split_folded(inner);
    let id = if head.contains(':') {
        head.to_owned()
    } else {
        format!("{VANILLA_NAMESPACE}:{head}")
    };
    properties.sort_unstable_keys();
    BlockState { id, properties }
}

#[cfg(test)]
mod tests;

//! Loads a [`RegistryPack`] from the packs embedded at compile time, or from a directory, and the
//! constraint catalog checked against a pair of them.

use std::borrow::Cow;
use std::collections::HashSet;
use std::path::{self, Path, PathBuf};
use std::sync::OnceLock;

use cairn_lang_core::Edition;
use cairn_lang_core::block_array::{
    AbsentConcept, AbsentEntity, BlockArrayIr, BlockIdSet, BlockState, Constraint, Contents,
    DeclaredElsewhere, DomainFault, EditionTables, EntityBox, Face, Faces, IdStanding,
    InadmissibleId, JoinKind, Joins, Kept, NativePair, NativeState, OutOfDomain, OverlongString,
    PaintingLookup, PaintingVariant, SharedSpelling, StampedFile, StateDomain, Support,
    TargetRegistry, UnmappedState,
};
use cairn_lang_core::check::VersionTables;
use cairn_lang_core::lock::{HashHex, unrecordable_label_char};
use cairn_lang_core::resolve::{
    RequirementError, SemanticSensitiveFinding, SpellingTable, VersionOrder, compare_versions,
    validate_version_label,
};
use cairn_lang_core::suggest::{IdReading, TokenVocabulary, nearest_match};
use indexmap::IndexMap;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use thiserror::Error;

use super::absent::{AbsentError, AbsentIndex, SUPPORTED_ABSENT_SCHEMA};
use super::aliases::{AliasError, AliasIndex, SUPPORTED_ALIASES_SCHEMA};
use super::blocks::{BlockStates, BlocksError, BlocksIndex, SUPPORTED_BLOCKS_SCHEMA};
use super::conductors::{ConductorIndex, ConductorsError, SUPPORTED_CONDUCTORS_SCHEMA};
use super::connections::{ConnectionIndex, ConnectionsError, SUPPORTED_CONNECTIONS_SCHEMA};
use super::constraints::{
    ConstraintIndex, ConstraintsCatalog, ConstraintsError, SUPPORTED_CONSTRAINTS_SCHEMA,
};
use super::data_versions::{
    BedrockTarget, DataVersionEntry, DataVersionTable, JavaTarget, UnsupportedTarget,
};
use super::defaults::{DefaultIndex, DefaultsError, SUPPORTED_DEFAULTS_SCHEMA};
use super::hash::pack_hash;
use super::manifest::PackManifest;
use super::materials::{MaterialsError, MaterialsIndex, SUPPORTED_MATERIALS_SCHEMA};
use super::meanings::{MeaningIndex, MeaningsError, SUPPORTED_MEANINGS_SCHEMA};
use super::paintings::{PaintingIndex, PaintingsError, SUPPORTED_PAINTINGS_SCHEMA};
use super::renames::{RenameIndex, RenamesError, SUPPORTED_RENAMES_SCHEMA};
use super::respelled::{Respelled, respelled_at};
use super::retired::retired_spellings;
use super::states::{
    SUPPORTED_SENSITIVITY_SCHEMA, SUPPORTED_STATES_SCHEMA, StateMapIndex, StateRefusal,
    StatesError, VersionStates, WATER_LAYER_STATE,
};
use crate::nbt_text::{Saving, overlong_string};

/// The state of a slab that fills its cell, which the game never lets hold water although its
/// block takes `waterlogged=true`.
const DOUBLE_SLAB: (&str, &str) = ("type", "double");

/// The state that keeps leaves from decaying, which no other block takes together with
/// [`LEAVES_DISTANCE_STATE`].
const LEAVES_KEPT_STATE: &str = "persistent";

/// The state in which leaves count the steps to the nearest log.
const LEAVES_DISTANCE_STATE: &str = "distance";

#[derive(Clone, Copy)]
struct BuiltinFiles {
    manifest: &'static str,
    data_versions: &'static str,
    materials: &'static str,
    blocks: &'static str,
    aliases: &'static str,
    absent: &'static str,
    meanings: &'static str,
    connections: &'static str,
    conductors: &'static str,
    paintings: &'static str,
    states: Option<&'static str>,
    sensitivity: Option<&'static str>,
    defaults: Option<&'static str>,
    renames: Option<&'static str>,
}

macro_rules! builtin_files {
    ($dir:literal, defaults) => {
        builtin_files!(
            $dir,
            None,
            None,
            Some(include_str!(concat!(
                "../../registry-data/",
                $dir,
                "/defaults.json"
            ))),
            Some(include_str!(concat!(
                "../../registry-data/",
                $dir,
                "/renames.json"
            )))
        )
    };
    ($dir:literal, states) => {
        builtin_files!(
            $dir,
            Some(include_str!(concat!(
                "../../registry-data/",
                $dir,
                "/states.json"
            ))),
            Some(include_str!(concat!(
                "../../registry-data/",
                $dir,
                "/sensitivity.json"
            ))),
            None,
            None
        )
    };
    ($dir:literal, $states:expr, $sensitivity:expr, $defaults:expr, $renames:expr) => {
        BuiltinFiles {
            manifest: include_str!(concat!("../../registry-data/", $dir, "/pack.json")),
            data_versions: include_str!(concat!(
                "../../registry-data/",
                $dir,
                "/data_versions.json"
            )),
            materials: include_str!(concat!("../../registry-data/", $dir, "/materials.json")),
            blocks: include_str!(concat!("../../registry-data/", $dir, "/blocks.json")),
            aliases: include_str!(concat!("../../registry-data/", $dir, "/aliases.json")),
            absent: include_str!(concat!("../../registry-data/", $dir, "/absent.json")),
            meanings: include_str!(concat!("../../registry-data/", $dir, "/meanings.json")),
            connections: include_str!(concat!("../../registry-data/", $dir, "/connections.json")),
            conductors: include_str!(concat!("../../registry-data/", $dir, "/conductors.json")),
            paintings: include_str!(concat!("../../registry-data/", $dir, "/paintings.json")),
            states: $states,
            sensitivity: $sensitivity,
            defaults: $defaults,
            renames: $renames,
        }
    };
}

const BUILTIN_JAVA: BuiltinFiles = builtin_files!("java", defaults);
const BUILTIN_BEDROCK: BuiltinFiles = builtin_files!("bedrock", states);

/// The highest manifest `schema_version` this build reads.
pub const SUPPORTED_MANIFEST_SCHEMA: u32 = 1;
/// The highest `data_versions.schema_version` this build reads. Version 2 adds `targetable` and
/// version 3 `block_version`, which every targetable Bedrock row needs, so a Bedrock table only
/// loads from version 3.
pub const SUPPORTED_DATA_VERSIONS_SCHEMA: u32 = 3;

/// Where a [`RegistryPack`] came from, for diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PackSource {
    /// The pack embedded in the binary.
    Builtin,
    /// A pack directory on disk.
    Path(PathBuf),
}

/// A loaded and validated registry pack, built only by the loader and read-only after.
#[derive(Debug, Clone)]
pub struct RegistryPack {
    manifest: PackManifest,
    data_versions: DataVersionTable,
    materials: MaterialsIndex,
    blocks: BlocksIndex,
    aliases: AliasIndex,
    absent: AbsentIndex,
    meanings: MeaningIndex,
    states: Option<StateMapIndex>,
    connections: ConnectionIndex,
    conductors: ConductorIndex,
    paintings: PaintingIndex,
    defaults: DefaultIndex,
    renames: RenameIndex,
    bytes_hash: HashHex,
    source: PackSource,
}

/// A registry pack seen through the one version a compile pinned, whose ids it checks against.
#[derive(Debug, Clone)]
pub struct PackView<'a> {
    edition: Edition,
    /// The editions whose builds the lowering answers for, which refuse an id or a painting only
    /// together.
    stands_for: Vec<Edition>,
    materials: &'a MaterialsIndex,
    blocks: &'a BlocksIndex,
    /// Edition-wide; `ids` narrows a group to the spellings this target declares.
    aliases: &'a AliasIndex,
    absent: &'a AbsentIndex,
    meanings: &'a MeaningIndex,
    mc_version: Option<&'a str>,
    /// The structure file whose stamp pins [`Self::mc_version`].
    stamped: Option<StampedFile>,
    /// How the pinned version saves a string; `None` unpinned.
    saving: Option<Saving>,
    /// The pinned version's sorted ids; `None` unpinned or without a `blocks` component.
    ids: Option<&'a [String]>,
    /// The pinned version's state map; `None` unpinned or without a `states` component.
    states: Option<VersionStates<'a>>,
    /// Every version's state map, read for the other versions that take or carry a state.
    state_maps: Option<&'a StateMapIndex>,
    /// The targetable versions, which alone a note may offer as a `--target`.
    targetable: Vec<&'a str>,
    connections: &'a ConnectionIndex,
    conductors: &'a ConductorIndex,
    paintings: &'a PaintingIndex,
    defaults: &'a DefaultIndex,
    /// The constraint catalog the view's checks read; `None` runs none.
    constraints: Option<&'a ConstraintIndex>,
    /// The target as a diagnostic names it, such as `"bedrock 1.21.60"` or `"bedrock"`.
    label: String,
}

impl TargetRegistry for PackView<'_> {
    fn lookup(&self, token: &str) -> Option<BlockState> {
        self.materials
            .lookup_id_for(token, self.mc_version)
            .map(BlockState::bare)
    }

    fn known_tokens(&self) -> Vec<String> {
        self.materials.tokens().map(str::to_owned).collect()
    }

    fn canonical_block(&self, token: &str) -> Option<String> {
        self.materials.canonical_id(token).map(str::to_owned)
    }

    fn block_ids(&self) -> Option<BlockIdSet<'_>> {
        self.ids.map(|ids| BlockIdSet::new(&self.label, ids))
    }

    fn unmapped_state(&self, state: &BlockState) -> Option<UnmappedState> {
        let pinned = self.states?;
        // A pair outside the block's states here is `E_STATE_DOMAIN`'s to answer.
        if matches!(self.state_domain(state), StateDomain::Checked(outside) if !outside.is_empty())
        {
            return None;
        }
        // An unknown property or value is not the map's to answer: it is not the block's state.
        let reason = match pinned.resolve(state) {
            Err(StateRefusal::Unmapped { reason }) => reason,
            Ok(_)
            | Err(StateRefusal::UnknownProperty { .. } | StateRefusal::UnknownValue { .. }) => {
                return None;
            }
        };
        let mapped_at = self
            .state_maps
            .into_iter()
            .flat_map(|maps| maps.versions_writing(state))
            .filter(|version| *version != pinned.mc_version() && self.targetable.contains(version))
            .map(str::to_owned)
            .collect();
        Some(UnmappedState {
            registry: self.label.clone(),
            reason,
            mapped_at,
        })
    }

    fn spelling(&self, state: &BlockState) -> Option<String> {
        if let Some(pinned) = &self.states {
            return pinned.spelling(state).map(str::to_owned);
        }
        // Unpinned: the spelling every targetable version agrees on.
        let maps = self.state_maps?;
        let mut spellings = self
            .targetable
            .iter()
            .map(|version| maps.at(version).and_then(|map| map.spelling(state)));
        let first = spellings.next()??;
        spellings
            .all(|other| other == Some(first))
            .then(|| first.to_owned())
    }

    fn declared_elsewhere(&self, id: &str) -> Option<DeclaredElsewhere> {
        self.ids?;
        let pinned = self.mc_version?;
        // A `--target` the note offers must be one `resolve_target` accepts.
        let at = self
            .targetable
            .iter()
            .position(|version| *version == pinned)?;
        let bare = BlockState::bare(id);
        // A version whose palette lists the id but whose map has no form for it refuses the block
        // as `E_STATE_UNMAPPED`, so it does not write the id and is no target to offer.
        let writes = |version: &&&str| {
            self.blocks
                .ids_for(version)
                .is_some_and(|ids| contains(ids, id))
                && self
                    .state_maps
                    .and_then(|maps| maps.at(version))
                    .is_none_or(|map| {
                        !matches!(map.resolve(&bare), Err(StateRefusal::Unmapped { .. }))
                    })
        };
        let writing = |versions: &[&str]| -> Vec<String> {
            let written = versions.iter().filter(writes);
            written.map(|version| (*version).to_owned()).collect()
        };
        DeclaredElsewhere::among(
            self.edition,
            writing(&self.targetable[..at]),
            writing(&self.targetable[at + 1..]),
        )
    }

    fn stamped_file(&self) -> Option<&StampedFile> {
        self.stamped.as_ref()
    }

    fn absent_concept(&self, id: &str) -> Option<AbsentConcept> {
        self.absent.reason_for(id).map(|reason| AbsentConcept {
            declared_by: self.edition.other(),
            reason: reason.to_owned(),
        })
    }

    fn state_domain(&self, state: &BlockState) -> StateDomain {
        self.domain_check(state, Reading::Entry)
    }

    fn token_state_domain(&self, state: &BlockState) -> StateDomain {
        self.domain_check(state, Reading::Token)
    }

    fn joins(&self, state: &BlockState) -> Option<Joins> {
        if let Some(version) = self.mc_version {
            return self.joins_at(version, state);
        }
        // Unpinned, each thing the rules ask is read as every version that can say agrees on it.
        let mut said = self
            .connections
            .versions()
            .filter_map(|version| self.joins_at(version, state));
        let first = said.next()?;
        said.try_fold(first, agreed)
    }

    fn waterlogged_by_default(&self, state: &BlockState) -> Option<bool> {
        self.agreed_default(|version| self.waterlogged_by_default_at(version, state))
    }

    fn decays_by_default(&self, state: &BlockState) -> Option<bool> {
        self.agreed_default(|version| self.decays_by_default_at(version, state))
    }

    fn moved_defaults(&self, state: &BlockState) -> Vec<(String, String)> {
        // `None` for a target that declares the block and gives it no default, which takes none.
        let by_target: Option<Vec<_>> = self
            .targetable
            .iter()
            .filter_map(|version| {
                let domain = self.domain_at(version, &state.id, Reading::Entry);
                let declared = domain.is_some()
                    || self
                        .blocks
                        .ids_for(version)
                        .is_some_and(|ids| contains(ids, &state.id));
                declared.then(|| Some((self.defaults_at(version, state)?, domain?)))
            })
            .collect();
        let by_target = by_target.unwrap_or_default();
        let Some((oldest, _)) = by_target.first() else {
            return Vec::new();
        };
        oldest
            .iter()
            .filter(|(key, value)| {
                key.as_str() != WATER_LAYER_STATE
                    && !state.properties.contains_key(*key)
                    && by_target
                        .iter()
                        .any(|(defaults, _)| defaults.get(*key) != Some(*value))
                    && by_target.iter().all(|(_, domain)| {
                        domain.get(*key).is_some_and(|held| held.contains(value))
                    })
            })
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect()
    }

    fn holds_water(&self, state: &BlockState) -> Option<bool> {
        let (key, filled) = DOUBLE_SLAB;
        let fills_its_cell = self.agreed_of(state, |read| {
            read.properties
                .get(key)
                .is_some_and(|value| value == filled)
        });
        let holds_at = |version: &str| {
            let domain = self.domain_at(version, &state.id, Reading::Entry)?;
            Some(
                !fills_its_cell?
                    && domain
                        .get(WATER_LAYER_STATE)
                        .is_some_and(|values| values.iter().any(|value| value == "true")),
            )
        };
        if let Some(version) = self.mc_version {
            return holds_at(version);
        }
        // Unpinned, a block is read only as every version that declares it agrees on it.
        let versions: Vec<&str> = match self.edition {
            Edition::Java => self.blocks.versions().collect(),
            Edition::Bedrock => self
                .state_maps
                .map_or_else(Vec::new, |maps| maps.versions().collect()),
        };
        let mut said = versions.into_iter().filter_map(holds_at);
        let first = said.next()?;
        said.all(|holds| holds == first).then_some(first)
    }

    fn conducts(&self, state: &BlockState) -> Option<bool> {
        if let Some(version) = self.mc_version {
            return self.conduction_at(version, state).settled();
        }
        // Unpinned, a state is read as every version that gives it agrees, and one that leaves it
        // unsettled agrees with none (`spec/redstone` "Place-and-route").
        let mut said = self
            .conductors
            .versions()
            .map(|version| self.conduction_at(version, state))
            .filter(|said| *said != Conduction::Undeclared);
        let first = said.next()?;
        said.all(|other| other == first).then_some(first)?.settled()
    }

    fn meant(&self, state: &BlockState) -> Option<BlockState> {
        self.meanings.meant(state)
    }

    fn respelled(&self, state: &BlockState) -> Option<BlockState> {
        let spelling = match self.mc_version {
            Some(version) => match self.respelled_here(version, &state.id)? {
                Respelled::Renamed(spelling) | Respelled::Displaced(spelling) => spelling,
                Respelled::Apart => return Some(state.clone()),
            },
            None => self.displaced_everywhere(&state.id)?,
        };
        Some(BlockState {
            id: spelling.to_owned(),
            properties: state.properties.clone(),
        })
    }

    fn aliases_for(&self, id: &str) -> Vec<String> {
        // Unfiltered, a group would suggest spellings from other versions and editions.
        let Some(ids) = self.ids else {
            return Vec::new();
        };
        self.aliases
            .spellings_of(id)
            .iter()
            .filter(|spelling| contains(ids, spelling))
            .cloned()
            .collect()
    }

    fn retired_spellings(&self, id: &str) -> Option<Vec<String>> {
        let ids = self.ids?;
        let mut spellings = retired_spellings(id)?;
        spellings.retain(|spelling| contains(ids, spelling));
        Some(spellings)
    }

    fn mapped_spellings(&self, state: &BlockState) -> Vec<BlockState> {
        let (Some(version), Some(ids)) = (self.mc_version, self.ids) else {
            return Vec::new();
        };
        match self.edition {
            Edition::Bedrock => self
                .states
                .and_then(|map| map.spelled_for(state))
                .into_iter()
                .collect(),
            // Bedrock's spellings are its pack's; the built-in one is the state map Cairn ships.
            Edition::Java => builtin_pack(Edition::Bedrock)
                .states()
                .map_or_else(Vec::new, |maps| {
                    maps.written_as(&state.id, &state.properties)
                })
                .into_iter()
                .filter(|block| {
                    contains(ids, &block.id)
                        && self
                            .domain_at(version, &block.id, Reading::Entry)
                            .is_none_or(|domain| gives(&domain, &block.properties))
                })
                .collect(),
        }
    }

    fn native_state(&self, state: &BlockState, faults: &[OutOfDomain]) -> Option<NativeState> {
        let version = self.mc_version?;
        let states = self.states?;
        let table = self.blocks.states_of(version, &state.id)?;
        let id = state.id.as_str();
        let canonical = BlockState {
            id: state.id.clone(),
            properties: state
                .properties
                .iter()
                .filter(|(key, _)| faults.iter().all(|fault| fault.key != **key))
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect(),
        };
        let bare = states.resolve(&canonical).ok().filter(|form| form.id == id);
        let writes = |java: &&str| {
            self.ids.is_some_and(|ids| contains(ids, java))
                || self.respelled_here(version, java).is_some()
        };
        let mut pairs = Vec::new();
        let mut picked: Option<Vec<&str>> = None;
        for fault in faults {
            let (DomainFault::UnknownProperty { .. }, Some(domain)) =
                (&fault.fault, table.domain(&fault.key))
            else {
                continue;
            };
            let key = fault.key.as_str();
            let pair = match domain.iter().find(|held| held.is_spelled(&fault.value)) {
                None => NativePair::Outside {
                    values: domain.iter().map(ToString::to_string).collect(),
                },
                Some(held)
                    if bare.as_ref().is_some_and(|form| {
                        form.states
                            .iter()
                            .any(|(state, value)| state == key && value == held)
                    }) =>
                {
                    NativePair::Default
                }
                Some(held) => {
                    let carrying: Vec<&str> = states
                        .written_with(id, key, held)
                        .into_iter()
                        .filter(writes)
                        .collect();
                    if carrying.is_empty() {
                        NativePair::Unpicked
                    } else {
                        picked = Some(match picked {
                            None => carrying,
                            Some(seen) => seen
                                .into_iter()
                                .filter(|block| carrying.contains(block))
                                .collect(),
                        });
                        NativePair::Picks
                    }
                }
            };
            pairs.push((fault.key.clone(), pair));
        }
        (!pairs.is_empty()).then(|| NativeState {
            pairs,
            blocks: picked
                .unwrap_or_default()
                .into_iter()
                .map(str::to_owned)
                .collect(),
        })
    }

    fn shared_spelling(&self, id: &str) -> Option<SharedSpelling> {
        let ids = self.ids?;
        let blocks: Vec<String> = self
            .states?
            .written_with_others(id)
            .into_iter()
            .filter(|block| contains(ids, block))
            .map(str::to_owned)
            .collect();
        let tokens: Vec<String> = self
            .materials
            .canonicals()
            .filter(|(token, canonical)| {
                *canonical == id
                    && self
                        .materials
                        .lookup_id_for(token, self.mc_version)
                        .is_some_and(|block| contains(ids, block))
            })
            .map(|(token, _)| token.to_owned())
            .collect();
        SharedSpelling::new(blocks, tokens)
    }

    fn constraint(&self, state: &BlockState) -> Option<Constraint> {
        // What holds a block is one version's answer, so an unpinned view judges none.
        self.mc_version?;
        let catalog = self.constraints?;
        self.agreed_of(state, |read| catalog.constraint(&read.id, &read.properties))?
    }

    fn holds(&self, state: &BlockState, host: &BlockState) -> Option<bool> {
        let catalog = self.constraints?;
        let (toward, needs) = match self.constraint(state)? {
            Constraint::Hangs { host } => (host, Support::Sturdy),
            Constraint::Rests { host, needs } => (host.face(), needs),
            Constraint::Falls => return None,
        };
        let face = toward.opposite();
        if self.sturdy(host)?.contains(face) {
            return Some(true);
        }
        let on_any_face = self.agreed_of(host, |host| {
            self.agreed_of(state, |read| {
                catalog.rests_on_any_face(&read.id, &read.properties, &host.id)
            })
        })??;
        if on_any_face || needs == Support::Sturdy {
            return Some(on_any_face);
        }
        let post = matches!(face, Face::Down | Face::Up)
            && matches!(
                self.joins(host)?.kind,
                Some(JoinKind::Pane | JoinKind::Wall | JoinKind::Fence { .. })
            );
        let centre = self.agreed_of(host, |host| {
            catalog.gives_centre(&host.id, &host.properties, face)
        })?;
        Some(post || centre)
    }

    fn keeps_water(&self, state: &BlockState, face: Face) -> Option<bool> {
        self.constraints?;
        Some(self.closed_faces(state)?.contains(face))
    }

    fn solid(&self, state: &BlockState) -> Option<bool> {
        self.constraints?;
        Some(self.closed_faces(state)? == Faces::ALL)
    }

    fn overlong_strings(&self, kept: Kept<'_>) -> Vec<OverlongString> {
        self.saving
            .and_then(|saving| overlong_string(kept, saving))
            .into_iter()
            .collect()
    }

    fn entity_box(&self, id: &str) -> Option<EntityBox> {
        self.mc_version?;
        let shape = self.constraints?.entity_box(id)?;
        Some(EntityBox {
            width: shape.width,
            height: shape.height,
            depth: shape.depth,
        })
    }

    fn painting(&self, variant: &str) -> PaintingLookup {
        let mut unknown = None;
        for edition in &self.stands_for {
            let answer = if *edition == self.edition {
                self.painting_here(variant)
            } else {
                builtin_pack(*edition).view(None).painting_here(variant)
            };
            if !matches!(answer, PaintingLookup::Unknown { .. }) {
                return answer;
            }
            unknown.get_or_insert(answer);
        }
        unknown.unwrap_or_else(|| self.painting_here(variant))
    }

    fn absent_entity(&self, id: &str) -> Option<AbsentEntity> {
        self.absent
            .entity_reason_for(id)
            .map(|reason| AbsentEntity {
                registry: self.label.clone(),
                declared_by: self.edition.other(),
                reason: reason.to_owned(),
            })
    }

    fn inadmissible_id(&self, id: &str) -> Option<InadmissibleId> {
        let java_alone = self.stands_for.iter().all(|e| *e == Edition::Java);
        (java_alone && id.contains(|c: char| c.is_ascii_uppercase())).then(|| InadmissibleId {
            registry: self.label.clone(),
            admitted_by: Edition::Bedrock,
            reason: "a Java identifier holds no upper-case letter, and a Bedrock add-on's may"
                .to_owned(),
        })
    }

    fn contents(&self, state: &BlockState) -> Option<Contents> {
        self.agreed_of(state, |read| Contents::of_id(&read.id))
    }
}

/// A block's canonical states at one version: each property with the values it takes.
type Domain = IndexMap<String, Vec<String>>;

/// Whether `domain` gives each property `properties` names the value it names.
fn gives(domain: &Domain, properties: &IndexMap<String, String>) -> bool {
    properties
        .iter()
        .all(|(key, value)| domain.get(key).is_some_and(|values| values.contains(value)))
}

/// What a state's domain is read for, where one Bedrock id may write several Java blocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reading {
    /// A palette entry, which may be any block written under its id.
    Entry,
    /// A block a canonical token names, which is its own Java block where its id is one, with the
    /// meaning token and the values it takes.
    Token,
}

/// What one version's tables say of whether a block state conducts redstone power.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Conduction {
    /// The version gives no such block, or not this state of it.
    Undeclared,
    /// The version gives the state, and its tables do not settle whether it conducts.
    Unsettled,
    /// Whether it conducts.
    Settled(bool),
}

impl Conduction {
    fn settled(self) -> Option<bool> {
        match self {
            Self::Settled(conducts) => Some(conducts),
            Self::Undeclared | Self::Unsettled => None,
        }
    }
}

impl<'a> PackView<'a> {
    /// The version the view is pinned to, `None` unpinned.
    #[must_use]
    pub fn mc_version(&self) -> Option<&'a str> {
        self.mc_version
    }

    /// This view, with `catalog`'s checks run on what it lowers (`spec/lint` "Constraint checks").
    #[must_use]
    pub fn with_constraints(self, catalog: &'a ConstraintIndex) -> Self {
        Self {
            constraints: Some(catalog),
            ..self
        }
    }

    /// This view, for a lowering that answers for the builds of each of `editions`: it refuses only
    /// an entity, item or enchantment id that none of them can have, and a painting none of them
    /// has.
    #[must_use]
    pub fn standing_for(self, editions: &[Edition]) -> Self {
        Self {
            stands_for: editions.to_vec(),
            ..self
        }
    }

    /// What the view's own edition says of the painting `variant`.
    fn painting_here(&self, variant: &str) -> PaintingLookup {
        if self.paintings.is_empty() {
            return PaintingLookup::Unrecorded;
        }
        let known = |painting: &super::paintings::Painting| {
            PaintingLookup::Known(PaintingVariant {
                spelling: painting.spelling.clone(),
                width: painting.width,
                height: painting.height,
            })
        };
        if let Some(version) = self.mc_version {
            if let Some(painting) = self.paintings.at(version, variant) {
                return known(painting);
            }
            return PaintingLookup::Unknown {
                registry: self.label.clone(),
                known: self
                    .paintings
                    .variants_at(version)
                    .map(str::to_owned)
                    .collect(),
                elsewhere: self
                    .paintings
                    .everywhere(variant)
                    .map(|(version, _)| version.to_owned())
                    .collect(),
            };
        }
        // Unpinned, a variant some version has hangs as every version that has it agrees.
        let mut found = self
            .paintings
            .everywhere(variant)
            .map(|(_, painting)| painting);
        let Some(first) = found.next() else {
            return PaintingLookup::Unknown {
                registry: self.label.clone(),
                known: self
                    .paintings
                    .every_variant()
                    .into_iter()
                    .map(str::to_owned)
                    .collect(),
                elsewhere: Vec::new(),
            };
        };
        if found.all(|other| other == first) {
            known(first)
        } else {
            PaintingLookup::Unrecorded
        }
    }

    /// This view, pinned by the stamp of `file`, whose findings' fixes save the file again.
    #[must_use]
    pub(crate) fn stamped_by(self, file: StampedFile) -> Self {
        Self {
            stamped: Some(file),
            ..self
        }
    }

    /// The findings of each member of `block_ir` whose blocks `catalog` lists as meaning something
    /// else across a boundary version of this view's edition, one per boundary, member by member.
    #[must_use]
    pub fn semantic_sensitive(
        &self,
        catalog: &ConstraintIndex,
        block_ir: &BlockArrayIr,
    ) -> Vec<Vec<SemanticSensitiveFinding>> {
        let mut members = Vec::new();
        for member in block_ir.members.values().flatten() {
            let name = member
                .id
                .clone()
                .or_else(|| member.address.as_ref().map(ToString::to_string))
                .unwrap_or_else(|| member.role.clone());
            let mut found: Vec<SemanticSensitiveFinding> = Vec::new();
            for block in &member.resolved_state {
                for read in self.canonical_blocks(&block.state) {
                    for boundary in catalog.boundaries_of(self.edition, &read.id) {
                        let finding = SemanticSensitiveFinding {
                            edition: self.edition,
                            member: name.clone(),
                            reason: boundary.reason.to_owned(),
                            boundary_version: boundary.version.to_owned(),
                        };
                        if !found.contains(&finding) {
                            found.push(finding);
                        }
                    }
                }
            }
            if !found.is_empty() {
                members.push(found);
            }
        }
        members
    }

    /// The id the pinned version writes for the canonical token `token` when it is not the
    /// token's own, with the table that maps it there (`spec/materials-themes` "Mappings across
    /// version and edition"); `None` when the version writes the token's own id, refuses its id or
    /// states, or no version is pinned.
    #[must_use]
    pub fn respelling(&self, token: &BlockState) -> Option<Respelling> {
        let (written, through) = self.written(token)?;
        let through = through?;
        (written != token.id).then_some(Respelling { written, through })
    }

    /// The id the pinned version writes the canonical token `token` under; `None` when it refuses
    /// the token's block or states, or no version is pinned.
    #[must_use]
    pub fn written_id(&self, token: &BlockState) -> Option<String> {
        self.written(token).map(|(id, _)| id)
    }

    /// [`Self::written_id`] with the table that maps the token there, `None` where it is the
    /// token's own block under its own id.
    fn written(&self, token: &BlockState) -> Option<(String, Option<SpellingTable>)> {
        let (palette, through) = self.palette_entry(token)?;
        let domain = self.token_state_domain(&palette);
        if matches!(domain, StateDomain::Checked(outside) if !outside.is_empty()) {
            return None;
        }
        let id = match self.states {
            Some(map) => map.resolve(&palette).ok()?.id,
            None => palette.id,
        };
        Some((id, through))
    }

    /// The palette entry the pinned version holds for the canonical token `token`, with the table
    /// that maps the token there, `None` where it is the token's own block under its own id.
    fn palette_entry(&self, token: &BlockState) -> Option<(BlockState, Option<SpellingTable>)> {
        let version = self.mc_version?;
        let meant = self.meanings.meant(token);
        let through_meaning = meant.is_some().then_some(SpellingTable::Meanings);
        let state = meant.unwrap_or_else(|| token.clone());
        let under = |spelling: &str, table| {
            let entry = BlockState {
                id: spelling.to_owned(),
                properties: state.properties.clone(),
            };
            Some((entry, Some(table)))
        };
        match self.respelled_here(version, &state.id) {
            Some(Respelled::Renamed(spelling)) => under(spelling, SpellingTable::Aliases),
            Some(Respelled::Displaced(spelling)) => under(spelling, SpellingTable::StateMap),
            Some(Respelled::Apart) => Some((state, Some(SpellingTable::StateMap))),
            None if self.ids.is_none_or(|ids| contains(ids, &state.id)) => {
                Some((state, through_meaning))
            }
            None => None,
        }
    }

    /// The default state of the block `id` at the pinned version, each of its properties with the
    /// value the game builds where a structure's palette entry leaves the property out; `None`
    /// unpinned, on Bedrock, or where the pack gives `id` none there.
    #[must_use]
    pub fn default_state(&self, id: &str) -> Option<&'a IndexMap<String, String>> {
        self.defaults.default_state(self.mc_version?, id)
    }

    /// How `version` writes the canonical block `id` names when it is not under `id`.
    fn respelled_here(&self, version: &str, id: &str) -> Option<Respelled<'a>> {
        respelled_at(self.blocks, self.aliases, self.state_maps, version, id)
    }

    /// The one id every targetable version writes the canonical block `id` names under because
    /// `id` is another block's there; `None` when any version writes it otherwise.
    fn displaced_everywhere(&self, id: &str) -> Option<&'a str> {
        let mut spellings =
            self.targetable
                .iter()
                .map(|version| match self.respelled_here(version, id) {
                    Some(Respelled::Displaced(spelling)) => Some(spelling),
                    _ => None,
                });
        let first = spellings.next()??;
        spellings.all(|other| other == Some(first)).then_some(first)
    }

    /// What the pinned version's tables say about `state`'s properties read as `reading`.
    fn domain_check(&self, state: &BlockState, reading: Reading) -> StateDomain {
        let Some(version) = self.mc_version else {
            return StateDomain::Unpinned;
        };
        let id = state.id.as_str();
        let recorded = match self.edition {
            // An id the target does not declare is `E_UNKNOWN_ID`'s to answer.
            Edition::Java => self.ids.is_some_and(|ids| {
                !contains(ids, id) || self.blocks.states_of(version, id).is_some()
            }),
            Edition::Bedrock => self.states.is_some(),
        };
        if !recorded {
            return StateDomain::Unrecorded;
        }
        let Some(mut domain) = self.domain_at(version, id, reading) else {
            return StateDomain::AnsweredElsewhere;
        };
        if let (Reading::Token, Some((meaning, values))) = (reading, self.meanings.meaning_of(id)) {
            domain.insert(meaning.to_owned(), values);
        }
        let outside = state.properties.iter().filter_map(|(key, value)| {
            let fault = match domain.get(key) {
                None => DomainFault::UnknownProperty {
                    properties: domain.keys().cloned().collect(),
                },
                Some(values) if !values.contains(value) => DomainFault::ValueOutside {
                    values: match &self.states {
                        Some(map) => in_java_order(map, id, reading == Reading::Entry, key, values),
                        None => values.clone(),
                    },
                },
                Some(_) => return None,
            };
            Some(OutOfDomain {
                key: key.clone(),
                value: value.clone(),
                fault,
                valid_at: self.valid_at(version, id, reading, key, value),
            })
        });
        StateDomain::Checked(outside.collect())
    }

    /// The canonical states `state` is read as at the pinned version, or at any version unpinned.
    fn canonical_blocks(&self, state: &BlockState) -> Vec<BlockState> {
        let versions: Vec<&str> = match (self.mc_version, self.edition, self.state_maps) {
            (Some(version), _, _) => vec![version],
            (None, Edition::Java, _) => return vec![state.clone()],
            (None, Edition::Bedrock, Some(maps)) => maps.versions().collect(),
            (None, Edition::Bedrock, None) => return Vec::new(),
        };
        let mut read: Vec<BlockState> = Vec::new();
        for canonical in versions
            .into_iter()
            .flat_map(|version| self.canonical_at(version, state))
        {
            if !read.contains(&canonical) {
                read.push(canonical);
            }
        }
        read
    }

    /// The canonical states `state` is read as at `version`: `state` on Java, and on Bedrock each
    /// state [`VersionStates::canonical_states`] gives.
    fn canonical_at(&self, version: &str, state: &BlockState) -> Vec<BlockState> {
        let Edition::Bedrock = self.edition else {
            return vec![state.clone()];
        };
        self.state_maps
            .and_then(|maps| maps.at(version))
            .map_or_else(Vec::new, |states| {
                states
                    .canonical_states(&state.id, &state.properties)
                    .into_iter()
                    .map(|(id, properties)| BlockState {
                        id: id.to_owned(),
                        properties,
                    })
                    .collect()
            })
    }

    /// The default state of the block `state` names at `version`: Java's from the `defaults` table,
    /// Bedrock's from the state map; `None` when neither gives it one.
    fn defaults_at(
        &self,
        version: &'a str,
        state: &BlockState,
    ) -> Option<&'a IndexMap<String, String>> {
        match self.edition {
            Edition::Java => self.defaults.default_state(version, &state.id),
            Edition::Bedrock => self
                .state_maps?
                .at(version)?
                .default_state(&state.id, &state.properties),
        }
    }

    /// What `ask` answers of the pinned version or, unpinned, what every version with default states
    /// that answers agrees on.
    fn agreed_default(&self, ask: impl Fn(&'a str) -> Option<bool>) -> Option<bool> {
        if let Some(version) = self.mc_version {
            return ask(version);
        }
        let versions: Vec<&'a str> = match self.edition {
            Edition::Java => self.defaults.versions().collect(),
            Edition::Bedrock => self
                .state_maps
                .map_or_else(Vec::new, |maps| maps.versions().collect()),
        };
        let mut said = versions.into_iter().filter_map(ask);
        let first = said.next()?;
        said.all(|answer| answer == first).then_some(first)
    }

    /// Whether `version` places `state`, which leaves `persistent` out, as leaves that decay; `None`
    /// when the version's tables do not give the block.
    fn decays_by_default_at(&self, version: &'a str, state: &BlockState) -> Option<bool> {
        if state.properties.contains_key(LEAVES_KEPT_STATE) {
            return Some(false);
        }
        let defaults = self.defaults_at(version, state)?;
        Some(
            defaults.contains_key(LEAVES_DISTANCE_STATE)
                && defaults
                    .get(LEAVES_KEPT_STATE)
                    .is_some_and(|value| value == "false"),
        )
    }

    /// Whether `version` places `state`, which leaves `waterlogged` out, waterlogged where
    /// `waterlogged=false` would place it dry: Java at the block's default state, Bedrock at its
    /// family's default in the state map; `None` when the version's tables do not give the block.
    fn waterlogged_by_default_at(&self, version: &str, state: &BlockState) -> Option<bool> {
        if state.properties.contains_key(WATER_LAYER_STATE) {
            return Some(false);
        }
        match self.edition {
            Edition::Java => {
                let defaults = self.defaults.default_state(version, &state.id)?;
                Some(
                    defaults
                        .get(WATER_LAYER_STATE)
                        .is_some_and(|value| value == "true"),
                )
            }
            Edition::Bedrock => {
                let map = self.state_maps?.at(version)?;
                // An id the map has no form for is still written bare, which says nothing of it.
                map.canonical_domain(&state.id)?;
                let left_out = map.resolve(state).ok()?;
                let mut dry = state.clone();
                dry.properties
                    .insert(WATER_LAYER_STATE.to_owned(), "false".to_owned());
                // A block that always stands in water takes no `waterlogged=false` to keep it dry.
                let written_dry = map.resolve(&dry).is_ok_and(|form| !form.waterlogged);
                Some(left_out.waterlogged && written_dry)
            }
        }
    }

    /// What `ask` answers of each canonical state `state` is read as, or `None` when they disagree
    /// or it is read as none.
    fn agreed_of<T: PartialEq>(
        &self,
        state: &BlockState,
        ask: impl Fn(&BlockState) -> T,
    ) -> Option<T> {
        let mut answers = self
            .canonical_blocks(state)
            .into_iter()
            .map(|read| ask(&read));
        let first = answers.next()?;
        answers.all(|other| other == first).then_some(first)
    }

    /// The faces of `state` nothing passes through at the pinned version; `None` unpinned or when
    /// the tables cannot say.
    fn closed_faces(&self, state: &BlockState) -> Option<Faces> {
        let joins = self.joins_at(self.mc_version?, state)?;
        // A block never joined by a face fills its cell, leaves too, which are sturdy on no face.
        Some(if joins.never_joined_by_face {
            Faces::ALL
        } else {
            joins.sturdy
        })
    }

    /// The sturdy faces of `state` at the pinned version, or at every version alike unpinned;
    /// `None` when the tables cannot say or the versions disagree.
    fn sturdy(&self, state: &BlockState) -> Option<Faces> {
        if let Some(version) = self.mc_version {
            return Some(self.joins_at(version, state)?.sturdy);
        }
        let mut said = self
            .connections
            .versions()
            .filter_map(|version| self.joins_at(version, state))
            .map(|joins| joins.sturdy);
        let first = said.next()?;
        said.all(|other| other == first).then_some(first)
    }

    /// What `state` is to the connection rules at `version`, read as its canonical states there,
    /// or `None` when the version's tables do not declare it or those states disagree.
    fn joins_at(&self, version: &str, state: &BlockState) -> Option<Joins> {
        let canonical = match self.edition {
            Edition::Java
                if self
                    .blocks
                    .ids_for(version)
                    .is_some_and(|ids| !contains(ids, &state.id)) =>
            {
                Vec::new()
            }
            _ => self.canonical_at(version, state),
        };
        let mut joins = canonical
            .iter()
            .map(|read| self.connections.joins(version, &read.id, &read.properties));
        let first = joins.next()??;
        joins.all(|other| other == Some(first)).then_some(first)
    }

    /// What `version`'s tables say of whether `state` conducts, read as its canonical states there.
    fn conduction_at(&self, version: &str, state: &BlockState) -> Conduction {
        let id = state.id.as_str();
        if self.conductors.ids_at(version).is_none() {
            return Conduction::Unsettled;
        }
        let declared = self.blocks.ids_for(version).map(|ids| contains(ids, id));
        let outside = self
            .domain_at(version, id, Reading::Entry)
            .is_some_and(|domain| !gives(&domain, &state.properties));
        // A Bedrock id its own table does not declare may still spell a canonical block.
        if outside || (self.edition == Edition::Java && declared == Some(false)) {
            return Conduction::Undeclared;
        }
        let canonical = match self.edition {
            Edition::Java if declared.is_none() && !self.conductors.describes(version, id) => {
                Vec::new()
            }
            _ => self.canonical_at(version, state),
        };
        if canonical.is_empty() && declared == Some(false) {
            return Conduction::Undeclared;
        }
        let mut answers = canonical.iter().map(|read| {
            self.conductors
                .conducts(version, &read.id, &read.properties)
        });
        match answers.next().flatten() {
            Some(first) if answers.all(|other| other == Some(first)) => Conduction::Settled(first),
            _ => Conduction::Unsettled,
        }
    }

    /// The canonical states `id` takes at `version` read as `reading`, or `None` when the tables
    /// give it none to check against there.
    fn domain_at(&self, version: &str, id: &str, reading: Reading) -> Option<Domain> {
        match (self.edition, reading) {
            (Edition::Java, _) => self.blocks.states_of(version, id).map(domain_of),
            (Edition::Bedrock, Reading::Entry) => {
                self.state_maps?.at(version)?.canonical_domain(id)
            }
            (Edition::Bedrock, Reading::Token) => self.state_maps?.at(version)?.token_domain(id),
        }
    }

    /// The targetable versions other than `pinned` whose tables take `key=value` on `id` read as
    /// `reading`.
    fn valid_at(
        &self,
        pinned: &str,
        id: &str,
        reading: Reading,
        key: &str,
        value: &str,
    ) -> Vec<String> {
        self.targetable
            .iter()
            .copied()
            .filter(|version| *version != pinned)
            .filter(|version| {
                self.domain_at(version, id, reading).is_some_and(|domain| {
                    domain
                        .get(key)
                        .is_some_and(|values| values.iter().any(|held| held == value))
                })
            })
            .map(str::to_owned)
            .collect()
    }
}

/// The id a pinned version writes for a canonical token under an id other than its own, and the
/// table that maps it there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Respelling {
    /// The id the structure file names.
    pub written: String,
    /// The table that maps the token onto [`Self::written`].
    pub through: SpellingTable,
}

/// Whether the sorted `ids` hold `id`.
fn contains(ids: &[String], id: &str) -> bool {
    ids.binary_search_by(|known| known.as_str().cmp(id)).is_ok()
}

/// The values `states` gives each property, as text.
fn domain_of(states: &BlockStates) -> Domain {
    states
        .properties()
        .map(|(property, values)| {
            let values = values.iter().map(ToString::to_string).collect();
            (property.to_owned(), values)
        })
        .collect()
}

/// A registry pack that could not be read or failed validation.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum RegistryError {
    /// The manifest failed to deserialise.
    #[error("registry pack manifest: {source}")]
    Manifest {
        /// The serde error.
        #[source]
        source: serde_json::Error,
    },
    /// A component file failed to deserialise.
    #[error("registry pack `{file}`: {source}")]
    File {
        /// The component, such as `"data_versions"`.
        file: String,
        /// The serde error.
        #[source]
        source: serde_json::Error,
    },
    /// Reading a pack directory failed.
    #[error("registry pack i/o at `{path}`: {source}")]
    Io {
        /// The path.
        path: PathBuf,
        /// The I/O error.
        #[source]
        source: std::io::Error,
    },
    /// The manifest names a component file that is not inside the pack directory.
    #[error(
        "registry pack manifest: `files.{key}` = `{}` is outside the pack directory; name a file \
         inside it, such as `{key}.json`",
        .file.escape_debug()
    )]
    FileOutsidePack {
        /// The component's key under `files`, such as `"aliases"`.
        key: &'static str,
        /// The path the manifest gives it.
        file: String,
    },
    /// The path the manifest gives a component leads out of the pack directory through a link.
    #[error(
        "registry pack manifest: `files.{key}` = `{}` is a link out of the pack directory; put \
         the file itself inside it",
        .file.escape_debug()
    )]
    FileLinkedOutsidePack {
        /// The component's key under `files`, such as `"aliases"`.
        key: &'static str,
        /// The path the manifest gives it.
        file: String,
    },
    /// The manifest or a component declared a schema newer than this build reads.
    #[error(
        "unsupported registry pack {kind} schema_version {got}; this Cairn supports up to {supported}"
    )]
    UnsupportedSchemaVersion {
        /// `"manifest"`, or the component, such as `"data_versions"`.
        kind: &'static str,
        /// The declared version.
        got: u32,
        /// The highest version this build reads.
        supported: u32,
    },
    /// `data_versions.versions` was empty.
    #[error("registry pack `data_versions.versions` is empty")]
    EmptyVersionTable,
    /// `data_versions.latest` named no targetable row.
    #[error(
        "registry pack `data_versions.latest` = `{}` is not a targetable version",
        .latest.escape_debug()
    )]
    LatestNotInTable {
        /// The `latest` value.
        latest: String,
    },
    /// No row of `data_versions.versions` is targetable.
    #[error("registry pack `data_versions.versions` has no targetable version")]
    NoTargetableVersion,
    /// The version table's rows do not ascend by both `data_version` and label.
    #[error("registry pack `data_versions.versions` is not a usable ordering: {reason}")]
    VersionOrderBroken {
        /// Which rows disagree, and about what.
        reason: String,
    },
    /// A targetable Bedrock row lacks `block_version`.
    #[error(
        "registry pack `data_versions` row `{mc_version}` is a targetable Bedrock row and needs the `block_version` its structures write"
    )]
    BlockVersionMissing {
        /// The row.
        mc_version: String,
    },
    /// A row no structure is written for carries a `block_version`: a Java row, or a Bedrock row
    /// `--target` cannot name.
    #[error(
        "registry pack `data_versions` row `{mc_version}` gives a `block_version`, which only a targetable Bedrock row writes"
    )]
    BlockVersionMisplaced {
        /// The row.
        mc_version: String,
    },
    /// A row's label holds a character outside printable ASCII, which a lock cannot record.
    #[error(
        "registry pack `data_versions` row `{}` holds {}, which is not printable ASCII; spell it as a version, as in `1.21.4`, which a lock can record",
        .mc_version.escape_debug(),
        quoted_char(*.found)
    )]
    LabelNotPrintable {
        /// The row.
        mc_version: String,
        /// The first character outside printable ASCII.
        found: char,
    },
    /// A row's label is not shaped as a version, so no floor and no `--target` names it.
    #[error("registry pack `data_versions` row `{}`: {reason}", .mc_version.escape_debug())]
    LabelNotAVersion {
        /// The row.
        mc_version: String,
        /// What of the label no version has.
        reason: RequirementError,
    },
    /// A row's version number is below 1, which no release has.
    #[error(
        "registry pack `data_versions` row `{mc_version}` has {key} {value}; every release's is above 0"
    )]
    VersionNumberNotPositive {
        /// The row.
        mc_version: String,
        /// `"data_version"` or `"block_version"`.
        key: &'static str,
        /// The number it gives.
        value: i32,
    },
    /// The manifest's edition is not the one the pack was loaded as.
    #[error("registry pack edition `{got:?}` does not match expected `{expected:?}`")]
    EditionMismatch {
        /// The expected edition.
        expected: Edition,
        /// The manifest's edition.
        got: Edition,
    },
    /// The pack's `materials` catalog failed to validate.
    #[error("registry pack `materials`: {source}")]
    Materials {
        /// The validation error.
        #[source]
        source: MaterialsError,
    },
    /// A `materials` override named a version outside `data_versions`.
    #[error(
        "registry pack materials token `{token}` overrides `{mc_version}`, which `data_versions` does not declare"
    )]
    MaterialOverrideUnknownVersion {
        /// The token carrying the override.
        token: String,
        /// The version it named.
        mc_version: String,
    },
    /// A Java pack's `materials` names a `canonical`, though its blocks are the canonical ones.
    #[error(
        "registry pack materials token `{token}` names `canonical` for java, whose blocks are the canonical ones; only a bedrock pack names one"
    )]
    CanonicalOnJava {
        /// The token naming it.
        token: String,
    },
    /// A Bedrock pack's `materials` names a `canonical` its state map does not map onto the
    /// token's block.
    #[error(
        "registry pack materials token `{token}` names `canonical` `{canonical}`, which `states` does not map onto `{block}` at `{mc_version}`"
    )]
    CanonicalUnmapped {
        /// The token naming it.
        token: String,
        /// The canonical block it names.
        canonical: String,
        /// The block the token resolves to at `mc_version`.
        block: String,
        /// The version whose map lacks it.
        mc_version: String,
    },
    /// A Bedrock pack's `materials` names a `canonical` with no state map to check it against.
    #[error(
        "registry pack materials token `{token}` names `canonical`, but the pack names no `states` to map it onto the token's block"
    )]
    CanonicalWithoutStates {
        /// The token naming it.
        token: String,
    },
    /// The pack's `blocks` table failed to validate.
    #[error("registry pack `blocks`: {source}")]
    Blocks {
        /// The validation error.
        #[source]
        source: BlocksError,
    },
    /// The pack's `states` or `sensitivity` component failed to validate.
    #[error(transparent)]
    States {
        /// The validation error.
        #[from]
        source: StatesError,
    },
    /// The pack's `connections` component failed to validate.
    #[error(transparent)]
    Connections {
        /// The validation error.
        #[from]
        source: ConnectionsError,
    },
    /// The pack's `paintings` component failed to validate.
    #[error(transparent)]
    Paintings {
        /// The validation error.
        #[from]
        source: PaintingsError,
    },
    /// The pack's `conductors` component failed to validate.
    #[error(transparent)]
    Conductors {
        /// The validation error.
        #[from]
        source: ConductorsError,
    },
    /// The pack's `defaults` component failed to validate.
    #[error(transparent)]
    Defaults {
        /// The validation error.
        #[from]
        source: DefaultsError,
    },
    /// A Bedrock pack names a `defaults` component, though its state maps give its defaults.
    #[error(
        "registry pack names `defaults` for bedrock, whose state maps give each block's default \
         state; only a java pack names one"
    )]
    DefaultsOnBedrock,
    /// The pack's `renames` component failed to validate.
    #[error(transparent)]
    Renames {
        /// The validation error.
        #[from]
        source: RenamesError,
    },
    /// A Bedrock pack names a `renames` component, whose rows Java `DataVersion`s key.
    #[error(
        "registry pack names `renames` for bedrock, whose files carry no Java DataVersion to read \
         its rows by; only a java pack names one"
    )]
    RenamesOnBedrock,
    /// `defaults` lacks a table for a targetable version, or has one for a version not in the
    /// table.
    #[error(
        "registry pack `defaults` and `data_versions` disagree: no table for [{missing}], and a table for unsupported [{extra}]"
    )]
    DefaultsVersionMismatch {
        /// Versions only `data_versions` declares, comma-joined.
        missing: String,
        /// Versions only `defaults` describes, comma-joined.
        extra: String,
    },
    /// `defaults` gives a default state to a block `blocks` does not declare at the version.
    #[error(
        "registry pack `defaults` gives `{id}` a default state, but `blocks` does not declare it at \
         `{mc_version}`"
    )]
    DefaultsUnknownBlock {
        /// The version.
        mc_version: String,
        /// The id.
        id: String,
    },
    /// `defaults` gives a block a property, or a value of one, that `blocks` does not give it.
    #[error(
        "registry pack `defaults` gives `{id}` the default `{state}`, which `blocks` does not give \
         it at `{mc_version}`"
    )]
    DefaultsUnknownState {
        /// The version.
        mc_version: String,
        /// The id.
        id: String,
        /// The state, `property=value`.
        state: String,
    },
    /// `defaults` leaves out a property `blocks` gives the block.
    #[error(
        "registry pack `defaults` gives `{id}` no default `{property}` at `{mc_version}`, though \
         `blocks` gives it that property there; a default state holds every property of its block"
    )]
    DefaultsMissingProperty {
        /// The version.
        mc_version: String,
        /// The id.
        id: String,
        /// The first property `blocks` gives the block that its default state leaves out.
        property: String,
    },
    /// A connection or conductor row gives a block a default its default state does not hold.
    #[error(
        "registry pack `{component}` gives `{id}` the default `{state}` at `{mc_version}`, but \
         `defaults` gives it `{default}`"
    )]
    DefaultsDisagree {
        /// `"connections"` or `"conductors"`.
        component: &'static str,
        /// The version.
        mc_version: String,
        /// The id.
        id: String,
        /// The row's default, `property=value`.
        state: String,
        /// The default state's value of the property, `property=value`.
        default: String,
    },
    /// `defaults` gives no default state to a block that takes a property at the version.
    #[error(
        "registry pack `defaults` gives `{id}` no default state at `{mc_version}`, though `blocks` \
         gives it properties there; every block that takes a property has one"
    )]
    DefaultsMissingBlock {
        /// The version.
        mc_version: String,
        /// The id.
        id: String,
    },
    /// `conductors` lacks a table for a targetable version, or has one for a version not in the
    /// table.
    #[error(
        "registry pack `conductors` and `data_versions` disagree: no table for [{missing}], and a table for unsupported [{extra}]"
    )]
    ConductorsVersionMismatch {
        /// Versions only `data_versions` declares, comma-joined.
        missing: String,
        /// Versions only `conductors` describes, comma-joined.
        extra: String,
    },
    /// `conductors` describes a block that the table it is checked against, `blocks` on Java and
    /// `states` on Bedrock, does not declare at the version.
    #[error(
        "registry pack `conductors` describes `{id}`, which `{table}` does not declare at `{mc_version}`"
    )]
    ConductorsUnknownBlock {
        /// The version.
        mc_version: String,
        /// The id.
        id: String,
        /// `"blocks"` or `"states"`.
        table: &'static str,
    },
    /// `conductors` names a state that the table it is checked against does not give the block.
    #[error(
        "registry pack `conductors` names `{state}` of `{id}`, which `{table}` does not give it at `{mc_version}`"
    )]
    ConductorsUnknownState {
        /// The version.
        mc_version: String,
        /// The id.
        id: String,
        /// The state, `property=value`.
        state: String,
        /// `"blocks"` or `"states"`.
        table: &'static str,
    },
    /// `conductors` looks a block up by state with a map that holds no key for a state the table
    /// it is checked against gives the block.
    #[error(
        "registry pack `conductors` maps no `{state}` of `{id}`, which `{table}` gives it at \
         `{mc_version}`; a lookup maps every state of the properties it reads"
    )]
    ConductorsUnmappedState {
        /// The version.
        mc_version: String,
        /// The id.
        id: String,
        /// The state, each property the lookup reads as `property=value`, comma-joined.
        state: String,
        /// `"blocks"` or `"states"`.
        table: &'static str,
    },
    /// `connections` lacks a table for a targetable version, or has one for a version not in the
    /// table.
    #[error(
        "registry pack `connections` and `data_versions` disagree: no table for [{missing}], and a table for unsupported [{extra}]"
    )]
    ConnectionsVersionMismatch {
        /// Versions only `data_versions` declares, comma-joined.
        missing: String,
        /// Versions only `connections` describes, comma-joined.
        extra: String,
    },
    /// A Java pack's `connections` describes a block its `blocks` does not declare at the version.
    #[error(
        "registry pack `connections` describes `{id}`, which `blocks` does not declare at `{mc_version}`"
    )]
    ConnectionsUnknownBlock {
        /// The version.
        mc_version: String,
        /// The id.
        id: String,
    },
    /// A Java pack's `connections` names a state its `blocks` does not give the block there.
    #[error(
        "registry pack `connections` names `{state}` of `{id}`, which `blocks` does not give it at `{mc_version}`"
    )]
    ConnectionsUnknownState {
        /// The version.
        mc_version: String,
        /// The id.
        id: String,
        /// The state, `property=value`.
        state: String,
    },
    /// `states` has no map for a targetable version.
    #[error("registry pack `states` has no map for the targetable [{missing}]")]
    StatesMissVersion {
        /// The versions, comma-joined.
        missing: String,
    },
    /// A Java pack names a state map, though the canonical vocabulary's states are Java's.
    #[error(
        "registry pack names `states` or `sensitivity` for java, whose states are the canonical vocabulary's; only a bedrock pack maps them"
    )]
    StatesOnJava,
    /// A Bedrock pack with block tables names no state map, which its `.mcstructure` writer needs.
    #[error(
        "registry pack for bedrock has block tables but names no `states`, which the `.mcstructure` writer needs to write them"
    )]
    StatesMissing,
    /// A file the manifest names is not embedded in the binary.
    #[error("registry pack names `{file}`, which the built-in pack does not embed")]
    NotEmbedded {
        /// The component.
        file: &'static str,
    },
    /// The pack's `aliases` catalog failed to validate.
    #[error("registry pack `aliases`: {source}")]
    Aliases {
        /// The validation error.
        #[source]
        source: AliasError,
    },
    /// The pack's `absent` catalog failed to validate.
    #[error("registry pack `absent`: {source}")]
    Absent {
        /// The validation error.
        #[source]
        source: AbsentError,
    },
    /// The pack's `meanings` catalog failed to validate.
    #[error("registry pack `meanings`: {source}")]
    Meanings {
        /// The validation error.
        #[source]
        source: MeaningsError,
    },
    /// A `meanings` row's token is a block no version of the edition writes.
    #[error(
        "registry pack meanings token `{token}` is no block any version of `blocks` declares or its state map writes"
    )]
    MeaningTokenUnwritten {
        /// The token.
        token: String,
    },
    /// A `meanings` row names a block no version of the edition writes.
    #[error(
        "registry pack meanings token `{token}` names `{block}`, which no version of `blocks` declares or its state map writes"
    )]
    MeaningUnwritten {
        /// The token.
        token: String,
        /// The block it names.
        block: String,
    },
    /// A `meanings` row's meaning token is a state its block has, which it would hide.
    #[error(
        "registry pack meanings token `{token}` takes `{meaning}`, a state the block has at `{mc_version}`"
    )]
    MeaningIsAState {
        /// The token.
        token: String,
        /// The meaning token.
        meaning: String,
        /// The first version whose block has it.
        mc_version: String,
    },
    /// An `absent` id, or a spelling of it in `aliases`, is one the pack's own `blocks` declares,
    /// so the edition has the block.
    #[error(
        "registry pack `absent` lists `{id}`, but `blocks` declares `{declared}` at `{mc_version}`"
    )]
    AbsentDeclared {
        /// The listed id.
        id: String,
        /// The id or alias spelling a version declares.
        declared: String,
        /// The first version declaring it.
        mc_version: String,
    },
    /// An alias group names no id any version of the pack's `blocks` declares, so it never answers.
    #[error(
        "registry pack aliases group [{spellings}] names no id any version of `blocks` declares"
    )]
    AliasGroupUnanswerable {
        /// The group's spellings, comma-joined.
        spellings: String,
    },
    /// `blocks` resolves a version after a newer one.
    #[error(
        "registry pack `blocks` resolves `{version}` after `{follows}`, which `data_versions` orders after it; list the tables oldest first"
    )]
    BlocksOutOfOrder {
        /// The version resolved too late.
        version: String,
        /// The newer version resolved before it.
        follows: String,
    },
    /// `blocks` lacks a table for a targetable version, or has one for a version not in the table.
    #[error(
        "registry pack `blocks` and `data_versions` disagree: no id table for [{missing}], and an id table for unsupported [{extra}]"
    )]
    BlocksVersionMismatch {
        /// Versions only `data_versions` declares, comma-joined.
        missing: String,
        /// Versions only `blocks` declares, comma-joined.
        extra: String,
    },
}

impl From<MaterialsError> for RegistryError {
    fn from(source: MaterialsError) -> Self {
        Self::Materials { source }
    }
}

impl From<BlocksError> for RegistryError {
    fn from(source: BlocksError) -> Self {
        Self::Blocks { source }
    }
}

impl From<AliasError> for RegistryError {
    fn from(source: AliasError) -> Self {
        Self::Aliases { source }
    }
}

impl From<MeaningsError> for RegistryError {
    fn from(source: MeaningsError) -> Self {
        Self::Meanings { source }
    }
}

impl From<AbsentError> for RegistryError {
    fn from(source: AbsentError) -> Self {
        Self::Absent { source }
    }
}

/// The targetable row `mc_version` names: `1.21.0` names `1.21` (`spec/versioning-editions`
/// "The target is a compile-time parameter").
fn targetable_row_for<'a>(
    table: &'a DataVersionTable,
    mc_version: &str,
) -> Option<&'a DataVersionEntry> {
    table
        .versions
        .iter()
        .filter(|e| e.targetable)
        .find(|e| compare_versions(&e.mc_version, mc_version).is_eq())
}

impl RegistryPack {
    /// The `pack.json` body, of the edition the pack was loaded as.
    #[must_use]
    pub fn manifest(&self) -> &PackManifest {
        &self.manifest
    }

    /// The version table, its rows strictly ascending by `data_version` and label.
    #[must_use]
    pub fn data_versions(&self) -> &DataVersionTable {
        &self.data_versions
    }

    /// The materials catalog, empty without the component.
    #[must_use]
    pub fn materials(&self) -> &MaterialsIndex {
        &self.materials
    }

    /// The block-id tables; empty without the component, which turns id checks off.
    #[must_use]
    pub fn blocks(&self) -> &BlocksIndex {
        &self.blocks
    }

    /// The alias groups, empty without the component.
    #[must_use]
    pub fn aliases(&self) -> &AliasIndex {
        &self.aliases
    }

    /// The other edition's blocks this edition has no counterpart for, empty without the
    /// component.
    #[must_use]
    pub fn absent(&self) -> &AbsentIndex {
        &self.absent
    }

    /// The canonical tokens whose block split, with the meaning token that picks one, empty
    /// without the component.
    #[must_use]
    pub fn meanings(&self) -> &MeaningIndex {
        &self.meanings
    }

    /// The state maps, which a Bedrock pack with block tables carries and a Java pack never does.
    #[must_use]
    pub fn states(&self) -> Option<&StateMapIndex> {
        self.states.as_ref()
    }

    /// The state map of `mc_version`, or `None` when the pack carries none for it.
    #[must_use]
    pub fn states_at<'a>(&'a self, mc_version: &'a str) -> Option<VersionStates<'a>> {
        self.states.as_ref()?.at(mc_version)
    }

    /// The connection tables, empty without the component.
    #[must_use]
    pub fn connections(&self) -> &ConnectionIndex {
        &self.connections
    }

    /// The conductor tables, empty without the component.
    #[must_use]
    pub fn conductors(&self) -> &ConductorIndex {
        &self.conductors
    }

    /// The painting tables, empty without the component.
    #[must_use]
    pub fn paintings(&self) -> &PaintingIndex {
        &self.paintings
    }

    /// Each block's default state per version, empty without the component.
    #[must_use]
    pub fn defaults(&self) -> &DefaultIndex {
        &self.defaults
    }

    /// How the game respells the blocks older releases saved, empty without the component.
    #[must_use]
    pub fn renames(&self) -> &RenameIndex {
        &self.renames
    }

    /// The pack hash the lockfile records as `inputs.registry_pack_hash`.
    #[must_use]
    pub fn bytes_hash(&self) -> &HashHex {
        &self.bytes_hash
    }

    /// Where the pack came from.
    #[must_use]
    pub fn source(&self) -> &PackSource {
        &self.source
    }

    /// The targetable row `requested` names, `"latest"` included.
    ///
    /// # Panics
    ///
    /// When the pack is not of `edition`, whose integer would look valid and be wrong.
    fn resolve_target_row(
        &self,
        edition: Edition,
        requested: &str,
    ) -> Result<&DataVersionEntry, UnsupportedTarget> {
        assert_eq!(
            self.manifest.edition, edition,
            "{edition:?} target resolution against a non-{edition:?} pack is a caller bug",
        );
        if requested == "latest" {
            return Ok(
                targetable_row_for(&self.data_versions, &self.data_versions.latest)
                    .expect("latest validated at load time"),
            );
        }
        targetable_row_for(&self.data_versions, requested).ok_or_else(|| UnsupportedTarget {
            edition: self.manifest.edition,
            requested: requested.to_owned(),
            suggestion: self.suggestion_for(requested),
            supported: self.supported_list(),
        })
    }

    /// Resolves a `--target` value to a Java target.
    ///
    /// # Errors
    ///
    /// [`UnsupportedTarget`] when `requested` is neither `"latest"` nor a targetable version.
    ///
    /// # Panics
    ///
    /// When the pack is not a Java pack.
    pub fn resolve_java_target(&self, requested: &str) -> Result<JavaTarget, UnsupportedTarget> {
        let row = self.resolve_target_row(Edition::Java, requested)?;
        Ok(JavaTarget {
            mc_version: row.mc_version.clone(),
            data_version: row.data_version,
        })
    }

    /// Resolves a `--target` value to a Bedrock target.
    ///
    /// # Errors
    ///
    /// [`UnsupportedTarget`] when `requested` is neither `"latest"` nor a targetable version.
    ///
    /// # Panics
    ///
    /// When the pack is not a Bedrock pack.
    pub fn resolve_bedrock_target(
        &self,
        requested: &str,
    ) -> Result<BedrockTarget, UnsupportedTarget> {
        let row = self.resolve_target_row(Edition::Bedrock, requested)?;
        Ok(BedrockTarget {
            mc_version: row.mc_version.clone(),
            order_key: row.data_version,
            block_version: row
                .block_version
                .expect("a targetable Bedrock row's block_version is validated at load time"),
        })
    }

    /// The targetable version or `"latest"` closest to `requested`, if any is close enough.
    fn suggestion_for(&self, requested: &str) -> Option<String> {
        let pool = self
            .targetable()
            .into_iter()
            .map(|e| e.mc_version.as_str())
            .chain(std::iter::once("latest"));
        nearest_match(requested, pool).map(str::to_owned)
    }

    /// The rows `--target` may name, ascending by `data_version`.
    #[must_use]
    pub fn targetable(&self) -> Vec<&DataVersionEntry> {
        self.data_versions
            .versions
            .iter()
            .filter(|entry| entry.targetable)
            .collect()
    }

    /// The versions `--target` may name, ascending by `data_version`.
    #[must_use]
    pub fn targetable_versions(&self) -> Vec<String> {
        self.targetable()
            .into_iter()
            .map(|entry| entry.mc_version.clone())
            .collect()
    }

    /// Every row, targetable or not, as the ordering an `@requires` floor is placed against
    /// (`spec/versioning-editions` "The target is a compile-time parameter").
    #[must_use]
    pub fn version_order(&self) -> VersionOrder {
        VersionOrder::new(
            self.data_versions
                .versions
                .iter()
                .map(|entry| (entry.mc_version.clone(), i64::from(entry.data_version))),
        )
    }

    /// What the pack's versions make of `id`, which any version may declare without block tables
    /// (`spec/lint` "Error vs warning").
    #[must_use]
    pub fn id_standing(&self, id: &str) -> IdStanding {
        if self.blocks.declared_by_some_version(id) != Some(false) {
            return IdStanding::Declared;
        }
        let states = self.states.as_ref();
        let respelled = self.targetable().into_iter().any(|entry| {
            respelled_at(&self.blocks, &self.aliases, states, &entry.mc_version, id).is_some()
        });
        if respelled {
            IdStanding::Respelled
        } else {
            IdStanding::Unknown
        }
    }

    /// How the version of `row` saves a string.
    fn saving(&self, row: &DataVersionEntry) -> Saving {
        match self.manifest.edition {
            Edition::Bedrock => Saving::Bedrock,
            Edition::Java => Saving::Java(row.data_version),
        }
    }

    /// The view block-array lowering consults for `mc_version`; `None` skips the id and state
    /// checks.
    ///
    /// # Panics
    ///
    /// When the pack has block tables but none, or an unsorted one, for `mc_version`.
    #[must_use]
    pub fn view<'a>(&'a self, mc_version: Option<&'a str>) -> PackView<'a> {
        let ids = mc_version.and_then(|version| {
            let ids = self.blocks.ids_for(version);
            // INVARIANT(blocks-cover-versions): the loader refuses tables that miss a version.
            // Asserted in release too, since a skipped id check looks like a clean build.
            assert!(
                ids.is_some() || self.blocks.is_empty(),
                "pack `{}` has block tables but none for `{version}`",
                self.manifest.name,
            );
            // `BlockIdSet::contains` binary-searches.
            assert!(
                ids.is_none_or(<[String]>::is_sorted),
                "pack `{}` block table for `{version}` is not sorted",
                self.manifest.name,
            );
            ids
        });
        PackView {
            edition: self.manifest.edition,
            stands_for: vec![self.manifest.edition],
            materials: &self.materials,
            blocks: &self.blocks,
            aliases: &self.aliases,
            absent: &self.absent,
            meanings: &self.meanings,
            mc_version,
            stamped: None,
            saving: mc_version.and_then(|version| {
                let mut rows = self.data_versions.versions.iter();
                rows.find(|row| row.mc_version == version)
                    .map(|row| self.saving(row))
            }),
            ids,
            states: mc_version.and_then(|version| self.states.as_ref()?.at(version)),
            state_maps: self.states.as_ref(),
            targetable: self
                .targetable()
                .into_iter()
                .map(|e| e.mc_version.as_str())
                .collect(),
            connections: &self.connections,
            conductors: &self.conductors,
            paintings: &self.paintings,
            defaults: &self.defaults,
            constraints: None,
            label: match mc_version {
                Some(version) => format!("{} {version}", self.manifest.edition.as_str()),
                None => self.manifest.edition.as_str().to_owned(),
            },
        }
    }

    /// The targetable versions, then `"latest"`, comma-joined for an error message.
    #[must_use]
    pub fn supported_list(&self) -> String {
        let mut entries: Vec<&str> = self
            .targetable()
            .into_iter()
            .map(|e| e.mc_version.as_str())
            .collect();
        entries.push("latest");
        entries.join(", ")
    }
}

/// The built-in pack for `edition`, parsed once per process.
///
/// # Panics
///
/// When the embedded pack fails to load, which means the build itself is broken.
pub fn builtin_pack(edition: Edition) -> &'static RegistryPack {
    static JAVA: OnceLock<RegistryPack> = OnceLock::new();
    static BEDROCK: OnceLock<RegistryPack> = OnceLock::new();
    let cell = match edition {
        Edition::Java => &JAVA,
        Edition::Bedrock => &BEDROCK,
    };
    cell.get_or_init(|| {
        load_builtin_pack(edition)
            .expect("built-in registry pack failed to load — this is a build invariant")
    })
}

/// `values`, those `key` takes on `id` in `map`, as the built-in Java pack's newest table with each
/// of [`VersionStates::java_families`] lists them, one block after another.
pub(crate) fn in_java_order(
    map: &VersionStates<'_>,
    id: &str,
    with_sharers: bool,
    key: &str,
    values: &[String],
) -> Vec<String> {
    // A state map gives one Java block's values over several families, in no order of its own.
    let read_as = map.java_families(id, with_sharers).unwrap_or_default();
    let java = builtin_pack(Edition::Java).blocks();
    let listed = read_as.iter().flat_map(|(block, _)| {
        java.versions()
            .filter_map(|version| java.states_of(version, block)?.domain(key))
            .last()
            .into_iter()
            .flatten()
            .map(ToString::to_string)
    });
    let mut ordered: Vec<String> = Vec::with_capacity(values.len());
    for value in listed.chain(values.iter().cloned()) {
        if values.contains(&value) && !ordered.contains(&value) {
            ordered.push(value);
        }
    }
    ordered
}

/// The built-in packs' version tables, for the core passes that weigh a version.
#[must_use]
pub fn builtin_version_tables() -> VersionTables<'static> {
    VersionTables {
        order_of: &builtin_version_order,
        targetable_of: &builtin_targetable_versions,
    }
}

fn builtin_version_order(edition: Edition) -> VersionOrder {
    builtin_pack(edition).version_order()
}

fn builtin_targetable_versions(edition: Edition) -> Vec<String> {
    builtin_pack(edition).targetable_versions()
}

/// Parses the built-in pack for `edition`, returning the error [`builtin_pack`] panics on.
///
/// # Errors
///
/// [`RegistryError`] when the embedded files are corrupt.
pub fn load_builtin_pack(edition: Edition) -> Result<RegistryPack, RegistryError> {
    let files = match edition {
        Edition::Java => BUILTIN_JAVA,
        Edition::Bedrock => BUILTIN_BEDROCK,
    };
    load_pack(&files, edition)
}

/// The built-in constraint catalog's text.
const BUILTIN_CONSTRAINTS: &str = include_str!("../../registry-data/constraints.json");

/// Parse and validate `text` as a constraint catalog against the registry packs.
///
/// # Errors
///
/// [`ConstraintsError`] when `text` does not parse or validate.
pub fn parse_constraints(
    text: &str,
    java: &RegistryPack,
    bedrock: &RegistryPack,
) -> Result<ConstraintIndex, ConstraintsError> {
    let catalog: ConstraintsCatalog = serde_json::from_str(text).map_err(|err| {
        newer_schema(text, SUPPORTED_CONSTRAINTS_SCHEMA).map_or_else(
            || ConstraintsError::Parse {
                message: err.to_string(),
            },
            |got| ConstraintsError::UnsupportedSchemaVersion {
                got,
                supported: SUPPORTED_CONSTRAINTS_SCHEMA,
            },
        )
    })?;
    ConstraintIndex::from_catalog(
        catalog,
        HashHex::from_bytes(text.as_bytes()),
        java.blocks(),
        [&java.version_order(), &bedrock.version_order()],
    )
}

/// Parse the built-in catalog against the built-in packs, returning the error
/// [`builtin_constraints`] panics on.
///
/// # Errors
///
/// [`ConstraintsError`] when the embedded catalog is corrupt.
pub fn load_builtin_constraints() -> Result<ConstraintIndex, ConstraintsError> {
    parse_constraints(
        BUILTIN_CONSTRAINTS,
        builtin_pack(Edition::Java),
        builtin_pack(Edition::Bedrock),
    )
}

/// The built-in constraint catalog, parsed once per process.
///
/// # Panics
///
/// When the embedded catalog fails to load, which means the build itself is broken.
pub fn builtin_constraints() -> &'static ConstraintIndex {
    static CATALOG: OnceLock<ConstraintIndex> = OnceLock::new();
    CATALOG.get_or_init(|| {
        load_builtin_constraints()
            .expect("built-in constraint catalog failed to load — this is a build invariant")
    })
}

/// The built-in pack of `edition` seen through `pinned`, running the built-in catalog's checks
/// (`spec/lint` "Constraint checks").
#[must_use]
pub fn builtin_view(edition: Edition, pinned: Option<&str>) -> PackView<'_> {
    builtin_pack(edition)
        .view(pinned)
        .with_constraints(builtin_constraints())
}

/// Both editions' built-in packs, as a check with no target reads them (`spec/lint` "Error vs
/// warning").
#[derive(Debug, Clone, Copy, Default)]
pub struct BuiltinEditions;

impl TokenVocabulary for BuiltinEditions {
    fn names(&self, token: &str) -> bool {
        static NAMED: OnceLock<HashSet<String>> = OnceLock::new();
        NAMED
            .get_or_init(|| {
                let blocks = builtin_pack(Edition::Java).blocks();
                blocks
                    .declared_ids()
                    .filter_map(|id| id.strip_prefix("minecraft:"))
                    .map(str::to_owned)
                    .chain(self.abstract_tokens().iter().cloned())
                    .collect()
            })
            .contains(token)
    }

    fn abstract_tokens(&self) -> &[String] {
        static TOKENS: OnceLock<Vec<String>> = OnceLock::new();
        TOKENS.get_or_init(|| {
            let mut tokens: Vec<String> = [Edition::Java, Edition::Bedrock]
                .into_iter()
                .flat_map(|edition| builtin_pack(edition).materials().tokens())
                .map(str::to_owned)
                .collect();
            tokens.sort_unstable();
            tokens.dedup();
            tokens
        })
    }

    fn readings(&self, id: &str, states: &IndexMap<String, String>) -> Vec<IdReading> {
        let Some(path) = id.strip_prefix("minecraft:") else {
            return Vec::new();
        };
        let java = java_takes(id, states).then(|| token_text(path, states));
        let bedrock = bedrock_reading(id, path, states).filter(|read| java.as_ref() != Some(read));
        [(Edition::Java, java), (Edition::Bedrock, bedrock)]
            .into_iter()
            .filter_map(|(edition, token)| token.map(|token| IdReading { edition, token }))
            .collect()
    }
}

/// Whether some version of the built-in Java pack declares `id` with every pair of `states`.
fn java_takes(id: &str, states: &IndexMap<String, String>) -> bool {
    let blocks = builtin_pack(Edition::Java).blocks();
    blocks.versions().any(|version| {
        blocks
            .ids_for(version)
            .is_some_and(|ids| ids.binary_search_by(|known| known.as_str().cmp(id)).is_ok())
            && states.iter().all(|(key, value)| {
                blocks
                    .states_of(version, id)
                    .and_then(|declared| declared.domain(key))
                    .is_some_and(|domain| domain.iter().any(|held| held.to_string() == *value))
            })
    })
}

/// The token the built-in Bedrock pack reads `id` with `states` as: the one Java block its newest
/// state map that maps `id` reads it as, else, with no states, `id` itself where some version
/// declares it.
fn bedrock_reading(id: &str, path: &str, states: &IndexMap<String, String>) -> Option<String> {
    let pack = builtin_pack(Edition::Bedrock);
    let mapped = pack.states().and_then(|maps| {
        let versions: Vec<&str> = maps.versions().collect();
        versions.iter().rev().find_map(|version| {
            let at = maps.at(version)?;
            (!at.java_ids(id, &IndexMap::new()).is_empty()).then(|| at.token_states(id, states))
        })
    });
    match mapped.as_deref() {
        Some([one]) => {
            let path = one.id.strip_prefix("minecraft:")?;
            Some(token_text(path, &one.properties))
        }
        _ => (states.is_empty() && pack.blocks().declared_by_some_version(id) == Some(true))
            .then(|| path.to_owned()),
    }
}

/// `path` written as a token with `states` as its state literal, without the `@`.
fn token_text(path: &str, states: &IndexMap<String, String>) -> String {
    if states.is_empty() {
        return path.to_owned();
    }
    let pairs: Vec<String> = states
        .iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect();
    format!("{path}[{}]", pairs.join(","))
}

impl EditionTables for BuiltinEditions {
    fn id_standing(&self, edition: Edition, id: &str) -> IdStanding {
        builtin_pack(edition).id_standing(id)
    }

    fn raw_form(&self, edition: Edition, state: &BlockState) -> Option<BlockState> {
        let pack = builtin_pack(edition);
        (pack.view(None).raw_form(state))
            .filter(|written| pack.id_standing(&written.id) == IdStanding::Declared)
    }

    fn painting(&self, edition: Edition, variant: &str) -> PaintingLookup {
        builtin_pack(edition).view(None).painting(variant)
    }

    fn absent_entity(&self, edition: Edition, id: &str) -> Option<AbsentEntity> {
        builtin_pack(edition).view(None).absent_entity(id)
    }

    fn inadmissible_id(&self, edition: Edition, id: &str) -> Option<InadmissibleId> {
        builtin_pack(edition).view(None).inadmissible_id(id)
    }

    fn overlong_string(&self, edition: Edition, kept: Kept<'_>) -> Option<OverlongString> {
        let pack = builtin_pack(edition);
        pack.targetable()
            .into_iter()
            .map(|row| overlong_string(kept, pack.saving(row)))
            .collect::<Option<Vec<_>>>()?
            .into_iter()
            .min_by_key(|found| found.bytes)
    }
}

/// Loads a Java pack from a directory holding `pack.json` and the files it names.
///
/// # Errors
///
/// [`RegistryError`] when a file cannot be read, parsed or validated.
pub fn load_from_dir(dir: &Path) -> Result<RegistryPack, RegistryError> {
    load_pack(&PackDir(dir), Edition::Java)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Component {
    Manifest,
    DataVersions,
    Materials,
    Blocks,
    Aliases,
    Absent,
    Meanings,
    States,
    Sensitivity,
    Connections,
    Conductors,
    Paintings,
    Defaults,
    Renames,
}

impl Component {
    /// The component's key under `files`, or `manifest` for `pack.json` itself.
    fn key(self) -> &'static str {
        match self {
            Self::Manifest => "manifest",
            Self::DataVersions => "data_versions",
            Self::Materials => "materials",
            Self::Blocks => "blocks",
            Self::Aliases => "aliases",
            Self::Absent => "absent",
            Self::Meanings => "meanings",
            Self::States => "states",
            Self::Sensitivity => "sensitivity",
            Self::Connections => "connections",
            Self::Conductors => "conductors",
            Self::Paintings => "paintings",
            Self::Defaults => "defaults",
            Self::Renames => "renames",
        }
    }

    /// The highest `schema_version` this build reads the component at.
    fn supported_schema(self) -> u32 {
        match self {
            Self::Manifest => SUPPORTED_MANIFEST_SCHEMA,
            Self::DataVersions => SUPPORTED_DATA_VERSIONS_SCHEMA,
            Self::Materials => SUPPORTED_MATERIALS_SCHEMA,
            Self::Blocks => SUPPORTED_BLOCKS_SCHEMA,
            Self::Aliases => SUPPORTED_ALIASES_SCHEMA,
            Self::Absent => SUPPORTED_ABSENT_SCHEMA,
            Self::Meanings => SUPPORTED_MEANINGS_SCHEMA,
            Self::States => SUPPORTED_STATES_SCHEMA,
            Self::Sensitivity => SUPPORTED_SENSITIVITY_SCHEMA,
            Self::Connections => SUPPORTED_CONNECTIONS_SCHEMA,
            Self::Conductors => SUPPORTED_CONDUCTORS_SCHEMA,
            Self::Paintings => SUPPORTED_PAINTINGS_SCHEMA,
            Self::Defaults => SUPPORTED_DEFAULTS_SCHEMA,
            Self::Renames => SUPPORTED_RENAMES_SCHEMA,
        }
    }

    /// The refusal of `text`, which `source` says does not deserialise.
    fn parse_error(self, text: &str, source: serde_json::Error) -> RegistryError {
        let kind = self.key();
        let supported = self.supported_schema();
        match newer_schema(text, supported) {
            Some(got) => RegistryError::UnsupportedSchemaVersion {
                kind,
                got,
                supported,
            },
            None if self == Self::Manifest => RegistryError::Manifest { source },
            None => RegistryError::File {
                file: kind.to_owned(),
                source,
            },
        }
    }
}

/// The `schema_version` of `text`, a table that does not deserialise, when it is newer than
/// `supported`, since a newer schema may declare the key the error is about.
fn newer_schema(text: &str, supported: u32) -> Option<u32> {
    #[derive(Deserialize)]
    struct Schema {
        schema_version: u32,
    }
    serde_json::from_str::<Schema>(text)
        .ok()
        .map(|schema| schema.schema_version)
        .filter(|got| *got > supported)
}

/// Where [`load_pack`] reads each file from, so embedded and on-disk packs share one validation.
trait ComponentSource {
    /// Text of `component`, which the manifest names `file`.
    fn read_text(&self, component: Component, file: &str) -> Result<Cow<'_, str>, RegistryError>;

    /// The [`PackSource`] a pack read from here reports.
    fn provenance(&self) -> PackSource;
}

impl ComponentSource for BuiltinFiles {
    fn read_text(&self, component: Component, _file: &str) -> Result<Cow<'_, str>, RegistryError> {
        let embedded =
            |text: Option<&'static str>, file| text.ok_or(RegistryError::NotEmbedded { file });
        Ok(Cow::Borrowed(match component {
            Component::Manifest => self.manifest,
            Component::DataVersions => self.data_versions,
            Component::Materials => self.materials,
            Component::Blocks => self.blocks,
            Component::Aliases => self.aliases,
            Component::Absent => self.absent,
            Component::Meanings => self.meanings,
            Component::States => embedded(self.states, "states")?,
            Component::Sensitivity => embedded(self.sensitivity, "sensitivity")?,
            Component::Connections => self.connections,
            Component::Conductors => self.conductors,
            Component::Paintings => self.paintings,
            Component::Defaults => embedded(self.defaults, "defaults")?,
            Component::Renames => embedded(self.renames, "renames")?,
        }))
    }

    fn provenance(&self) -> PackSource {
        PackSource::Builtin
    }
}

/// A pack directory: `pack.json` plus the files it names.
struct PackDir<'a>(&'a Path);

impl ComponentSource for PackDir<'_> {
    fn read_text(&self, component: Component, file: &str) -> Result<Cow<'_, str>, RegistryError> {
        let inside = Path::new(file)
            .components()
            .all(|part| matches!(part, path::Component::Normal(_) | path::Component::CurDir));
        if !inside {
            return Err(RegistryError::FileOutsidePack {
                key: component.key(),
                file: file.to_owned(),
            });
        }
        let path = self.0.join(file);
        let unread = |source| RegistryError::Io {
            path: path.clone(),
            source,
        };
        let followed = path.canonicalize().map_err(unread)?;
        let pack = self.0.canonicalize().map_err(unread)?;
        // The manifest is the file the caller named, wherever a link keeps it.
        if component != Component::Manifest && !followed.starts_with(&pack) {
            return Err(RegistryError::FileLinkedOutsidePack {
                key: component.key(),
                file: file.to_owned(),
            });
        }
        let bytes = std::fs::read(&followed).map_err(unread)?;
        String::from_utf8(bytes)
            .map(Cow::Owned)
            .map_err(|err| RegistryError::Io {
                path,
                source: std::io::Error::new(std::io::ErrorKind::InvalidData, err.utf8_error()),
            })
    }

    fn provenance(&self) -> PackSource {
        PackSource::Path(self.0.to_path_buf())
    }
}

/// Parse, validate and hash one pack from `source`.
fn load_pack(
    source: &impl ComponentSource,
    expected_edition: Edition,
) -> Result<RegistryPack, RegistryError> {
    let manifest_text = source.read_text(Component::Manifest, "pack.json")?;
    let manifest: PackManifest = parse_component(&manifest_text, Component::Manifest)?;
    validate_manifest(&manifest, expected_edition)?;

    let data_versions_text =
        source.read_text(Component::DataVersions, &manifest.files.data_versions)?;
    let data_versions: DataVersionTable =
        parse_component(&data_versions_text, Component::DataVersions)?;
    validate_data_versions(&data_versions, expected_edition)?;

    let (materials, materials_text) = optional_component(
        source,
        Component::Materials,
        manifest.files.materials.as_deref(),
        MaterialsIndex::from_catalog,
        MaterialsIndex::empty,
    )?;
    let (blocks, blocks_text) = optional_component(
        source,
        Component::Blocks,
        manifest.files.blocks.as_deref(),
        |catalog| BlocksIndex::from_catalog(catalog, expected_edition),
        BlocksIndex::empty,
    )?;
    let (aliases, aliases_text) = optional_component(
        source,
        Component::Aliases,
        manifest.files.aliases.as_deref(),
        AliasIndex::from_catalog,
        AliasIndex::empty,
    )?;
    validate_material_overrides(&materials, &data_versions)?;
    validate_blocks_cover_versions(&blocks, &data_versions)?;
    validate_blocks_order(&blocks, &data_versions)?;
    validate_aliases_answerable(&aliases, &blocks)?;
    let (absent, absent_text) = optional_component(
        source,
        Component::Absent,
        manifest.files.absent.as_deref(),
        AbsentIndex::from_catalog,
        AbsentIndex::empty,
    )?;
    validate_absent_undeclared(&absent, &aliases, &blocks)?;
    let (meanings, meanings_text) = optional_component(
        source,
        Component::Meanings,
        manifest.files.meanings.as_deref(),
        MeaningIndex::from_catalog,
        MeaningIndex::empty,
    )?;
    let (states, states_text, sensitivity_text) = state_maps(source, &manifest, &blocks)?;
    validate_meanings(&meanings, &blocks, states.as_ref())?;
    validate_material_canonicals(&materials, states.as_ref(), expected_edition)?;
    validate_states(states.as_ref(), &data_versions, &blocks, expected_edition)?;
    let (connections, connections_text) =
        connection_tables(source, &manifest, &data_versions, &blocks)?;
    let (conductors, conductors_text) =
        conductor_tables(source, &manifest, &data_versions, &blocks, states.as_ref())?;
    let (paintings, paintings_text) = painting_tables(source, &manifest, &data_versions)?;
    let (defaults, defaults_text) = default_states(source, &manifest, &data_versions, &blocks)?;
    validate_row_defaults(&defaults, &connections, &conductors)?;
    let (renames, renames_text) = rename_rows(source, &manifest, &data_versions)?;

    let bytes_hash = texts_hash(
        &manifest_text,
        (&manifest.files.data_versions, &data_versions_text),
        &[
            (&manifest.files.materials, &materials_text),
            (&manifest.files.blocks, &blocks_text),
            (&manifest.files.aliases, &aliases_text),
            (&manifest.files.absent, &absent_text),
            (&manifest.files.meanings, &meanings_text),
            (&manifest.files.states, &states_text),
            (&manifest.files.sensitivity, &sensitivity_text),
            (&manifest.files.connections, &connections_text),
            (&manifest.files.conductors, &conductors_text),
            (&manifest.files.paintings, &paintings_text),
            (&manifest.files.defaults, &defaults_text),
            (&manifest.files.renames, &renames_text),
        ],
    );
    Ok(RegistryPack {
        manifest,
        data_versions,
        materials,
        blocks,
        aliases,
        absent,
        meanings,
        states,
        connections,
        conductors,
        paintings,
        defaults,
        renames,
        bytes_hash,
        source: source.provenance(),
    })
}

/// A component's text, `None` when the manifest names no such component.
type ComponentText<'s> = Option<Cow<'s, str>>;

/// The pack hash of the manifest's text and of each component text read, under its file name.
fn texts_hash(
    manifest_text: &str,
    (data_versions_file, data_versions_text): (&str, &str),
    optional: &[(&Option<String>, &ComponentText<'_>)],
) -> HashHex {
    let mut components = vec![(data_versions_file, data_versions_text.as_bytes())];
    for (file, text) in optional {
        if let (Some(file), Some(text)) = (file, text) {
            components.push((file.as_str(), text.as_bytes()));
        }
    }
    pack_hash(manifest_text.as_bytes(), &components)
}

/// The state map index, if the pack names one, and the texts of its two components, which a pack
/// names both or neither of.
fn state_maps<'s>(
    source: &'s impl ComponentSource,
    manifest: &PackManifest,
    blocks: &BlocksIndex,
) -> Result<(Option<StateMapIndex>, ComponentText<'s>, ComponentText<'s>), RegistryError> {
    let files = &manifest.files;
    let (states_file, sensitivity_file) = match (&files.states, &files.sensitivity) {
        (None, None) => return Ok((None, None, None)),
        (Some(states), Some(sensitivity)) => (states, sensitivity),
        (Some(_), None) => {
            return Err(StatesError::Unpaired {
                present: "states",
                missing: "sensitivity",
            }
            .into());
        }
        (None, Some(_)) => {
            return Err(StatesError::Unpaired {
                present: "sensitivity",
                missing: "states",
            }
            .into());
        }
    };
    let states_text = source.read_text(Component::States, states_file)?;
    let sensitivity_text = source.read_text(Component::Sensitivity, sensitivity_file)?;
    let index = StateMapIndex::from_catalogs(
        parse_component(&states_text, Component::States)?,
        parse_component(&sensitivity_text, Component::Sensitivity)?,
        blocks,
    )?;
    Ok((Some(index), Some(states_text), Some(sensitivity_text)))
}

/// The painting tables, and the text they came from.
fn painting_tables<'s>(
    source: &'s impl ComponentSource,
    manifest: &PackManifest,
    data_versions: &DataVersionTable,
) -> Result<(PaintingIndex, ComponentText<'s>), RegistryError> {
    optional_component(
        source,
        Component::Paintings,
        manifest.files.paintings.as_deref(),
        |catalog| PaintingIndex::from_catalog(catalog, data_versions),
        PaintingIndex::empty,
    )
}

/// The renames, and the text they came from.
fn rename_rows<'s>(
    source: &'s impl ComponentSource,
    manifest: &PackManifest,
    data_versions: &DataVersionTable,
) -> Result<(RenameIndex, ComponentText<'s>), RegistryError> {
    optional_component(
        source,
        Component::Renames,
        manifest.files.renames.as_deref(),
        |catalog| RenameIndex::from_catalog(catalog, data_versions),
        RenameIndex::empty,
    )
}

/// An optional component's index and text, or its empty index when the manifest names none.
fn optional_component<'s, C, I, E>(
    source: &'s impl ComponentSource,
    component: Component,
    file: Option<&str>,
    index: impl FnOnce(C) -> Result<I, E>,
    empty: impl FnOnce() -> I,
) -> Result<(I, Option<Cow<'s, str>>), RegistryError>
where
    C: DeserializeOwned,
    RegistryError: From<E>,
{
    let Some(file) = file else {
        return Ok((empty(), None));
    };
    let text = source.read_text(component, file)?;
    let catalog: C = parse_component(&text, component)?;
    Ok((index(catalog)?, Some(text)))
}

fn parse_component<T: DeserializeOwned>(
    text: &str,
    component: Component,
) -> Result<T, RegistryError> {
    serde_json::from_str(text).map_err(|source| component.parse_error(text, source))
}

/// Refuses an alias group no version declares a single spelling of. One is enough, since a group
/// exists to hold the spellings this edition does not use.
fn validate_aliases_answerable(
    aliases: &AliasIndex,
    blocks: &BlocksIndex,
) -> Result<(), RegistryError> {
    if blocks.is_empty() {
        return Ok(());
    }
    for group in aliases.groups() {
        if group
            .iter()
            .any(|id| blocks.declared_by_some_version(id) == Some(true))
        {
            continue;
        }
        return Err(RegistryError::AliasGroupUnanswerable {
            spellings: group.join(", "),
        });
    }
    Ok(())
}

/// Refuses an `absent` id that the edition declares at some version, under its own spelling or
/// another in its alias group: the edition has that block, so a build of it is no parity gap.
fn validate_absent_undeclared(
    absent: &AbsentIndex,
    aliases: &AliasIndex,
    blocks: &BlocksIndex,
) -> Result<(), RegistryError> {
    for id in absent.ids() {
        let declared = std::iter::once(id)
            .chain(aliases.spellings_of(id).iter().map(String::as_str))
            .find_map(|spelling| Some((spelling, blocks.since(spelling)?)));
        if let Some((declared, mc_version)) = declared {
            return Err(RegistryError::AbsentDeclared {
                id: id.to_owned(),
                declared: declared.to_owned(),
                mc_version: mc_version.to_owned(),
            });
        }
    }
    Ok(())
}

/// Refuses a `meanings` row whose token, or a block it names, no version writes, or whose meaning
/// token is a state of its token's block, which the row would hide; a pack without block tables
/// has nothing to check a row against.
fn validate_meanings(
    meanings: &MeaningIndex,
    blocks: &BlocksIndex,
    states: Option<&StateMapIndex>,
) -> Result<(), RegistryError> {
    fn maps<'a>(states: Option<&'a StateMapIndex>, version: &'a str) -> Option<VersionStates<'a>> {
        states.and_then(|states| states.at(version))
    }
    if blocks.is_empty() {
        return Ok(());
    }
    let written = |id: &str| {
        blocks.declared_by_some_version(id) == Some(true)
            || blocks
                .versions()
                .any(|version| maps(states, version).is_some_and(|map| map.writes_apart(id)))
    };
    for (token, meaning, named) in meanings.rows() {
        if !written(token) {
            return Err(RegistryError::MeaningTokenUnwritten {
                token: token.to_owned(),
            });
        }
        for block in named {
            if !written(block) {
                return Err(RegistryError::MeaningUnwritten {
                    token: token.to_owned(),
                    block: block.to_owned(),
                });
            }
        }
        let has_state = |version: &str| match maps(states, version) {
            Some(map) => map
                .token_domain(token)
                .is_some_and(|domain| domain.contains_key(meaning)),
            None => blocks
                .states_of(version, token)
                .is_some_and(|states| states.properties().any(|(key, _)| key == meaning)),
        };
        if let Some(version) = blocks.versions().find(|version| has_state(version)) {
            return Err(RegistryError::MeaningIsAState {
                token: token.to_owned(),
                meaning: meaning.to_owned(),
                mc_version: version.to_owned(),
            });
        }
    }
    Ok(())
}

/// Refuses a state map that misses a targetable version, or a Bedrock pack with block tables and
/// no state map.
fn validate_states(
    states: Option<&StateMapIndex>,
    data_versions: &DataVersionTable,
    blocks: &BlocksIndex,
    expected_edition: Edition,
) -> Result<(), RegistryError> {
    match states {
        Some(states) => validate_states_cover_versions(states, data_versions),
        None if expected_edition == Edition::Bedrock && !blocks.is_empty() => {
            Err(RegistryError::StatesMissing)
        }
        None => Ok(()),
    }
}

/// Refuses a state map that misses a targetable version, whose build would have none to write by.
fn validate_states_cover_versions(
    states: &StateMapIndex,
    data_versions: &DataVersionTable,
) -> Result<(), RegistryError> {
    let missing: Vec<&str> = data_versions
        .versions
        .iter()
        .filter(|e| e.targetable && states.at(&e.mc_version).is_none())
        .map(|e| e.mc_version.as_str())
        .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(RegistryError::StatesMissVersion {
            missing: missing.join(", "),
        })
    }
}

/// The pack's connection tables and their text.
fn connection_tables<'s>(
    source: &'s impl ComponentSource,
    manifest: &PackManifest,
    data_versions: &DataVersionTable,
    blocks: &BlocksIndex,
) -> Result<(ConnectionIndex, ComponentText<'s>), RegistryError> {
    let (connections, text) = optional_component(
        source,
        Component::Connections,
        manifest.files.connections.as_deref(),
        ConnectionIndex::from_catalog,
        ConnectionIndex::empty,
    )?;
    validate_connections(&connections, data_versions, blocks, manifest.edition)?;
    Ok((connections, text))
}

/// Refuses connection tables that miss a targetable version or describe one `data_versions` lacks,
/// and, on Java, a block a version's `blocks` does not declare.
fn validate_connections(
    connections: &ConnectionIndex,
    data_versions: &DataVersionTable,
    blocks: &BlocksIndex,
    edition: Edition,
) -> Result<(), RegistryError> {
    if connections.is_empty() {
        return Ok(());
    }
    let missing: Vec<&str> = data_versions
        .versions
        .iter()
        .filter(|e| e.targetable && connections.ids_at(&e.mc_version).is_none())
        .map(|e| e.mc_version.as_str())
        .collect();
    let extra: Vec<&str> = connections
        .versions()
        .filter(|v| !data_versions.versions.iter().any(|e| e.mc_version == *v))
        .collect();
    if !missing.is_empty() || !extra.is_empty() {
        return Err(RegistryError::ConnectionsVersionMismatch {
            missing: missing.join(", "),
            extra: extra.join(", "),
        });
    }
    if edition == Edition::Bedrock {
        // A Bedrock pack's tables name the canonical blocks, which its own tables do not declare.
        return Ok(());
    }
    for version in connections.versions() {
        let (Some(ids), Some(described)) = (blocks.ids_for(version), connections.ids_at(version))
        else {
            continue;
        };
        if let Some(unknown) = described.into_iter().find(|id| !contains(ids, id)) {
            return Err(RegistryError::ConnectionsUnknownBlock {
                mc_version: version.to_owned(),
                id: unknown.to_owned(),
            });
        }
        for (id, key, value) in connections.named_states(version) {
            let Some(states) = blocks.states_of(version, id) else {
                continue;
            };
            let held = states
                .properties()
                .find(|(property, _)| *property == key)
                .is_some_and(|(_, values)| values.iter().any(|held| held.to_string() == value));
            if !held {
                return Err(RegistryError::ConnectionsUnknownState {
                    mc_version: version.to_owned(),
                    id: id.to_owned(),
                    state: format!("{key}={value}"),
                });
            }
        }
    }
    Ok(())
}

/// The pack's conductor tables and their text.
fn conductor_tables<'s>(
    source: &'s impl ComponentSource,
    manifest: &PackManifest,
    data_versions: &DataVersionTable,
    blocks: &BlocksIndex,
    states: Option<&StateMapIndex>,
) -> Result<(ConductorIndex, ComponentText<'s>), RegistryError> {
    let (conductors, text) = optional_component(
        source,
        Component::Conductors,
        manifest.files.conductors.as_deref(),
        ConductorIndex::from_catalog,
        ConductorIndex::empty,
    )?;
    validate_conductors(&conductors, data_versions, blocks, states, manifest.edition)?;
    Ok((conductors, text))
}

/// Refuses conductor tables that miss a targetable version or describe one `data_versions` lacks,
/// that name a block or a state the tables they are read against do not give at the version, or
/// whose lookup maps no key for a state those tables give.
fn validate_conductors(
    conductors: &ConductorIndex,
    data_versions: &DataVersionTable,
    blocks: &BlocksIndex,
    states: Option<&StateMapIndex>,
    edition: Edition,
) -> Result<(), RegistryError> {
    if conductors.is_empty() {
        return Ok(());
    }
    let missing: Vec<&str> = data_versions
        .versions
        .iter()
        .filter(|e| e.targetable && conductors.ids_at(&e.mc_version).is_none())
        .map(|e| e.mc_version.as_str())
        .collect();
    let extra: Vec<&str> = conductors
        .versions()
        .filter(|v| !data_versions.versions.iter().any(|e| e.mc_version == *v))
        .collect();
    if !missing.is_empty() || !extra.is_empty() {
        return Err(RegistryError::ConductorsVersionMismatch {
            missing: missing.join(", "),
            extra: extra.join(", "),
        });
    }
    // A Bedrock pack's tables name the canonical blocks, which only its state map knows.
    let (table, states) = match (edition, states) {
        (Edition::Java, _) if blocks.is_empty() => return Ok(()),
        (Edition::Java, _) => ("blocks", None),
        (Edition::Bedrock, Some(states)) => ("states", Some(states)),
        (Edition::Bedrock, None) => return Ok(()),
    };
    let domain = |version: &str, id: &str| -> Option<Domain> {
        if let Some(states) = states {
            return states.at(version)?.canonical_domain(id);
        }
        contains(blocks.ids_for(version)?, id).then(|| {
            blocks
                .states_of(version, id)
                .map_or_else(Domain::new, domain_of)
        })
    };
    for version in conductors.versions() {
        let Some(described) = conductors.ids_at(version) else {
            continue;
        };
        if let Some(unknown) = described
            .into_iter()
            .find(|id| domain(version, id).is_none())
        {
            return Err(RegistryError::ConductorsUnknownBlock {
                mc_version: version.to_owned(),
                id: unknown.to_owned(),
                table,
            });
        }
        for (id, key, value) in conductors.named_states(version) {
            let held = domain(version, id).is_some_and(|domain| {
                domain
                    .get(key)
                    .is_some_and(|values| values.iter().any(|held| held == value))
            });
            if !held {
                return Err(RegistryError::ConductorsUnknownState {
                    mc_version: version.to_owned(),
                    id: id.to_owned(),
                    state: format!("{key}={value}"),
                    table,
                });
            }
        }
        if let Some((id, state)) = conductors.unmapped(version, |id| domain(version, id)) {
            return Err(RegistryError::ConductorsUnmappedState {
                mc_version: version.to_owned(),
                id: id.to_owned(),
                state,
                table,
            });
        }
    }
    Ok(())
}

/// The pack's default states and their text.
fn default_states<'s>(
    source: &'s impl ComponentSource,
    manifest: &PackManifest,
    data_versions: &DataVersionTable,
    blocks: &BlocksIndex,
) -> Result<(DefaultIndex, ComponentText<'s>), RegistryError> {
    let (defaults, text) = optional_component(
        source,
        Component::Defaults,
        manifest.files.defaults.as_deref(),
        DefaultIndex::from_catalog,
        DefaultIndex::empty,
    )?;
    validate_defaults(&defaults, data_versions, blocks)?;
    Ok((defaults, text))
}

/// Refuses default states that miss a targetable version or describe one `data_versions` lacks,
/// and, checked against `blocks` where the pack has them, a block the version does not declare, a
/// property or value it does not give the block, and a property of a block, or a block that takes
/// one, given no default.
fn validate_defaults(
    defaults: &DefaultIndex,
    data_versions: &DataVersionTable,
    blocks: &BlocksIndex,
) -> Result<(), RegistryError> {
    if defaults.is_empty() {
        return Ok(());
    }
    let missing: Vec<&str> = data_versions
        .versions
        .iter()
        .filter(|e| e.targetable && defaults.states_at(&e.mc_version).is_none())
        .map(|e| e.mc_version.as_str())
        .collect();
    let extra: Vec<&str> = defaults
        .versions()
        .filter(|v| !data_versions.versions.iter().any(|e| e.mc_version == *v))
        .collect();
    if !missing.is_empty() || !extra.is_empty() {
        return Err(RegistryError::DefaultsVersionMismatch {
            missing: missing.join(", "),
            extra: extra.join(", "),
        });
    }
    if blocks.is_empty() {
        return Ok(());
    }
    for version in defaults.versions() {
        // A version with no block table declares no block, so any block it describes is unknown.
        let ids = blocks.ids_for(version);
        let described = defaults
            .states_at(version)
            .expect("a version the index lists has a table");
        for (id, state) in described {
            let (mc_version, id) = (version.to_owned(), id.to_owned());
            if !ids.is_some_and(|ids| contains(ids, &id)) {
                return Err(RegistryError::DefaultsUnknownBlock { mc_version, id });
            }
            let domain = blocks
                .states_of(version, &id)
                .map_or_else(Domain::new, domain_of);
            if let Some((key, value)) = state.iter().find(|(key, value)| {
                domain
                    .get(*key)
                    .is_none_or(|values| !values.contains(value))
            }) {
                let state = format!("{key}={value}");
                return Err(RegistryError::DefaultsUnknownState {
                    mc_version,
                    id,
                    state,
                });
            }
            if let Some(property) = domain.keys().find(|key| !state.contains_key(*key)) {
                let property = property.clone();
                return Err(RegistryError::DefaultsMissingProperty {
                    mc_version,
                    id,
                    property,
                });
            }
        }
        if let Some(id) = ids.into_iter().flatten().find(|id| {
            defaults.default_state(version, id).is_none()
                && blocks
                    .states_of(version, id)
                    .is_some_and(|states| !states.is_empty())
        }) {
            return Err(RegistryError::DefaultsMissingBlock {
                mc_version: version.to_owned(),
                id: id.clone(),
            });
        }
    }
    Ok(())
}

/// Refuses a default a connection or conductor row gives a block that its default state, which
/// `defaults` gives, does not hold.
fn validate_row_defaults(
    defaults: &DefaultIndex,
    connections: &ConnectionIndex,
    conductors: &ConductorIndex,
) -> Result<(), RegistryError> {
    for version in defaults.versions() {
        let rows = (connections
            .defaults_at(version)
            .map(|row| ("connections", row)))
        .chain(
            conductors
                .defaults_at(version)
                .map(|row| ("conductors", row)),
        );
        for (component, (id, key, value)) in rows {
            let held = defaults
                .default_state(version, id)
                .and_then(|state| state.get(key));
            if let Some(held) = held.filter(|held| *held != value) {
                return Err(RegistryError::DefaultsDisagree {
                    component,
                    mc_version: version.to_owned(),
                    id: id.to_owned(),
                    state: format!("{key}={value}"),
                    default: format!("{key}={held}"),
                });
            }
        }
    }
    Ok(())
}

/// Refuses a materials override naming a version `data_versions` lacks, which would never fire.
fn validate_material_overrides(
    materials: &MaterialsIndex,
    data_versions: &DataVersionTable,
) -> Result<(), RegistryError> {
    for (token, mc_version) in materials.overrides() {
        if !data_versions
            .versions
            .iter()
            .any(|e| e.mc_version == mc_version)
        {
            return Err(RegistryError::MaterialOverrideUnknownVersion {
                token: token.to_owned(),
                mc_version: mc_version.to_owned(),
            });
        }
    }
    Ok(())
}

/// Refuses a materials `canonical` in a Java pack, and one in a Bedrock pack that a version of
/// `states` does not map onto the block the token resolves to there.
fn validate_material_canonicals(
    materials: &MaterialsIndex,
    states: Option<&StateMapIndex>,
    edition: Edition,
) -> Result<(), RegistryError> {
    for (token, canonical) in materials.canonicals() {
        let token = token.to_owned();
        if edition == Edition::Java {
            return Err(RegistryError::CanonicalOnJava { token });
        }
        let Some(states) = states else {
            return Err(RegistryError::CanonicalWithoutStates { token });
        };
        for mc_version in states.versions() {
            let map = states
                .at(mc_version)
                .expect("a version the index lists has a map");
            let block = materials
                .lookup_id_for(&token, Some(mc_version))
                .expect("a token the catalog lists resolves");
            if !map.java_ids(block, &IndexMap::new()).contains(&canonical) {
                return Err(RegistryError::CanonicalUnmapped {
                    token,
                    canonical: canonical.to_owned(),
                    block: block.to_owned(),
                    mc_version: mc_version.to_owned(),
                });
            }
        }
    }
    Ok(())
}

/// Refuses `blocks` tables that miss a targetable version, or cover one `data_versions` lacks.
fn validate_blocks_cover_versions(
    blocks: &BlocksIndex,
    data_versions: &DataVersionTable,
) -> Result<(), RegistryError> {
    if blocks.is_empty() {
        return Ok(());
    }
    let missing: Vec<&str> = data_versions
        .versions
        .iter()
        .filter(|e| e.targetable)
        .map(|e| e.mc_version.as_str())
        .filter(|v| blocks.ids_for(v).is_none())
        .collect();
    let extra: Vec<&str> = blocks
        .versions()
        .filter(|v| {
            !data_versions
                .versions
                .iter()
                .any(|e| e.mc_version.as_str() == *v)
        })
        .collect();
    if missing.is_empty() && extra.is_empty() {
        return Ok(());
    }
    Err(RegistryError::BlocksVersionMismatch {
        missing: missing.join(", "),
        extra: extra.join(", "),
    })
}

/// Requires `blocks` to resolve its versions oldest first, so its first and last tables to declare
/// an id are the versions it first and last appears in.
fn validate_blocks_order(
    blocks: &BlocksIndex,
    data_versions: &DataVersionTable,
) -> Result<(), RegistryError> {
    let key = |version: &str| {
        data_versions
            .versions
            .iter()
            .find(|e| e.mc_version == version)
            .map(|e| e.data_version)
    };
    let mut previous: Option<(&str, i32)> = None;
    for version in blocks.versions() {
        let this = key(version).expect("`validate_blocks_cover_versions` refused a table it lacks");
        if let Some((follows, before)) = previous
            && this <= before
        {
            return Err(RegistryError::BlocksOutOfOrder {
                version: version.to_owned(),
                follows: follows.to_owned(),
            });
        }
        previous = Some((version, this));
    }
    Ok(())
}

fn validate_manifest(manifest: &PackManifest, expected: Edition) -> Result<(), RegistryError> {
    if manifest.schema_version > SUPPORTED_MANIFEST_SCHEMA {
        return Err(RegistryError::UnsupportedSchemaVersion {
            kind: "manifest",
            got: manifest.schema_version,
            supported: SUPPORTED_MANIFEST_SCHEMA,
        });
    }
    if manifest.edition != expected {
        return Err(RegistryError::EditionMismatch {
            expected,
            got: manifest.edition,
        });
    }
    let maps_states = manifest.files.states.is_some() || manifest.files.sensitivity.is_some();
    if expected == Edition::Java && maps_states {
        return Err(RegistryError::StatesOnJava);
    }
    if expected == Edition::Bedrock && manifest.files.defaults.is_some() {
        return Err(RegistryError::DefaultsOnBedrock);
    }
    if expected == Edition::Bedrock && manifest.files.renames.is_some() {
        return Err(RegistryError::RenamesOnBedrock);
    }
    Ok(())
}

/// `c` quoted with its code point, or by code point alone when it would not read as itself.
fn quoted_char(c: char) -> String {
    let code = u32::from(c);
    if c.escape_debug().eq([c]) {
        format!("`{c}` (U+{code:04X})")
    } else {
        format!("U+{code:04X}")
    }
}

fn validate_data_versions(table: &DataVersionTable, edition: Edition) -> Result<(), RegistryError> {
    if table.schema_version > SUPPORTED_DATA_VERSIONS_SCHEMA {
        return Err(RegistryError::UnsupportedSchemaVersion {
            kind: "data_versions",
            got: table.schema_version,
            supported: SUPPORTED_DATA_VERSIONS_SCHEMA,
        });
    }
    if table.versions.is_empty() {
        return Err(RegistryError::EmptyVersionTable);
    }
    for entry in &table.versions {
        if let Some(found) = unrecordable_label_char(&entry.mc_version) {
            return Err(RegistryError::LabelNotPrintable {
                mc_version: entry.mc_version.clone(),
                found,
            });
        }
        validate_version_label(&entry.mc_version).map_err(|reason| {
            RegistryError::LabelNotAVersion {
                mc_version: entry.mc_version.clone(),
                reason,
            }
        })?;
        for (key, value) in [
            ("data_version", Some(entry.data_version)),
            ("block_version", entry.block_version),
        ] {
            if let Some(value) = value.filter(|value| *value <= 0) {
                return Err(RegistryError::VersionNumberNotPositive {
                    mc_version: entry.mc_version.clone(),
                    key,
                    value,
                });
            }
        }
    }
    if !table
        .versions
        .iter()
        .any(|e| e.targetable && e.mc_version == table.latest)
    {
        return Err(RegistryError::LatestNotInTable {
            latest: table.latest.clone(),
        });
    }
    if !table.versions.iter().any(|e| e.targetable) {
        return Err(RegistryError::NoTargetableVersion);
    }
    validate_block_versions(table, edition)?;
    validate_version_order(table)?;
    Ok(())
}

/// Requires a `block_version` on each targetable Bedrock row, the integer its structures write,
/// and refuses one on any other row, which nothing writes.
fn validate_block_versions(
    table: &DataVersionTable,
    edition: Edition,
) -> Result<(), RegistryError> {
    for entry in &table.versions {
        let written = edition == Edition::Bedrock && entry.targetable;
        let mc_version = entry.mc_version.clone();
        match (written, entry.block_version) {
            (true, None) => return Err(RegistryError::BlockVersionMissing { mc_version }),
            (false, Some(_)) => return Err(RegistryError::BlockVersionMisplaced { mc_version }),
            (true, Some(_)) | (false, None) => {}
        }
    }
    Ok(())
}

/// Requires keys and labels both strictly ascending. A floor outside the table is placed by
/// label, so labels must agree with keys; `1.21` and `1.21.0` count as one label.
fn validate_version_order(table: &DataVersionTable) -> Result<(), RegistryError> {
    let mut previous: Option<&super::data_versions::DataVersionEntry> = None;
    for entry in &table.versions {
        if let Some(previous) = previous {
            // `RegistryPack::targetable` returns the rows in this order, unsorted.
            if entry.data_version <= previous.data_version {
                return Err(RegistryError::VersionOrderBroken {
                    reason: format!(
                        "`{}` has data_version {} but follows `{}` with {}; keys must ascend and be unique",
                        entry.mc_version,
                        entry.data_version,
                        previous.mc_version,
                        previous.data_version,
                    ),
                });
            }
            if !compare_versions(&entry.mc_version, &previous.mc_version).is_gt() {
                return Err(RegistryError::VersionOrderBroken {
                    reason: format!(
                        "`{}` does not sort above `{}` by label, but its data_version is higher; placing a floor outside the table reads the labels",
                        entry.mc_version, previous.mc_version,
                    ),
                });
            }
        }
        previous = Some(entry);
    }
    Ok(())
}

/// What `a` and `b` agree on, each thing they disagree on read as nothing, or `None` when they
/// are different kinds of connecting block.
fn agreed(a: Joins, b: Joins) -> Option<Joins> {
    fn same<T: PartialEq + Default + Copy>(a: T, b: T) -> T {
        if a == b { a } else { T::default() }
    }
    (a.kind == b.kind).then(|| Joins {
        kind: a.kind,
        sturdy: same(a.sturdy, b.sturdy),
        covers: same(a.covers, b.covers),
        never_joined_by_face: same(a.never_joined_by_face, b.never_joined_by_face),
        raises_post: same(a.raises_post, b.raises_post),
        dust: same(a.dust, b.dust),
    })
}

#[cfg(test)]
mod tests;

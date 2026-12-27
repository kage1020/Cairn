//! The `states` and `sensitivity` components of a Bedrock registry pack: each version's map from
//! the canonical vocabulary's block states, which are Java's, to the edition's own, and what a
//! Java state no Bedrock state carries costs when it is dropped (`spec/versioning-editions`
//! "Folding the `(edition, version)` matrix").

use std::collections::{HashMap, HashSet};
use std::slice;

use cairn_lang_core::block_array::BlockState;
use indexmap::IndexMap;
use serde::Deserialize;

use super::blocks::{BlockStates, BlocksIndex, StateValue};
use crate::block_id::namespaced;
use inverse::Reading;

/// The highest `states.schema_version` this build reads.
pub const SUPPORTED_STATES_SCHEMA: u32 = 1;
/// The highest `sensitivity.schema_version` this build reads.
pub const SUPPORTED_SENSITIVITY_SCHEMA: u32 = 1;

/// The Java state that says a block holds water, which the `.mcstructure` writer carries as the
/// water layer rather than as a state.
pub const WATER_LAYER_STATE: &str = "waterlogged";

/// The body of `states.json`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatesCatalog {
    /// The catalog's schema version.
    pub schema_version: u32,
    /// The namespace of every id the catalog names.
    pub namespace: String,
    /// Per version, the pairs whose Bedrock states that version's palette does not declare.
    #[serde(default)]
    pub refused: IndexMap<String, Vec<String>>,
    /// The Java blocks that always stand in water, though they have no `waterlogged` state.
    #[serde(default)]
    pub in_water: Vec<String>,
    /// The families, each with the versions and pairs it maps.
    pub families: Vec<FamilyRow>,
}

/// One row of [`StatesCatalog::families`]: the Java states of one block that become one Bedrock
/// block, and how their states map.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FamilyRow {
    /// The versions the row maps.
    pub mc_versions: Vec<String>,
    /// The pairs it maps: a Bedrock id, `=` the Java id when the two are spelled apart.
    pub ids: Vec<String>,
    /// Every property of the Java block, with the values the family holds, in Java's order.
    pub java: IndexMap<String, Vec<String>>,
    /// The Java block's default state.
    pub defaults: IndexMap<String, String>,
    /// Each Bedrock state the family writes, and the rule that sets it.
    pub states: IndexMap<String, RuleRow>,
    /// The properties held at more than one value that no Bedrock state reads, but the water
    /// layer's.
    #[serde(default)]
    pub dropped: Vec<String>,
}

/// How a [`FamilyRow`] sets one Bedrock state.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum RuleRow {
    /// Looked up from the Java values a [`LookupRow`] reads.
    Lookup(LookupRow),
    /// The same value for every state of the family.
    Constant(ConstantRow),
}

/// A [`RuleRow::Lookup`]: the Bedrock value for each combination of the Java values it reads.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LookupRow {
    /// The Java properties read, in order.
    pub reads: Vec<String>,
    /// Their values, comma-joined, to the Bedrock value.
    pub map: IndexMap<String, StateValue>,
}

/// A [`RuleRow::Constant`]: one Bedrock value for every state of the family.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConstantRow {
    /// The value.
    pub value: StateValue,
}

/// The body of `sensitivity.json`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SensitivityCatalog {
    /// The catalog's schema version.
    pub schema_version: u32,
    /// The namespace of every Java id the catalog names.
    pub namespace: String,
    /// Per Java property some family drops, what dropping it costs.
    pub dropped_states: IndexMap<String, Vec<SensitivityRow>>,
}

/// One classification of a dropped Java property, for the blocks it names or for every other.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SensitivityRow {
    /// The Java blocks the row covers; without it, every block no other row of the key names.
    #[serde(default)]
    pub java: Option<Vec<String>>,
    /// What dropping it costs.
    pub kind: SensitivityKind,
    /// Why, as `W_INTENT_DEGRADED` prints it.
    pub reason: String,
}

/// What dropping a Java property costs on Bedrock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SensitivityKind {
    /// Bedrock does not carry it, so a value other than the Java default is lost.
    MissingState,
    /// Bedrock works it out itself, so nothing is lost.
    Derived,
    /// Bedrock keeps it in the block's block entity, which the writer fills from it.
    BlockEntity,
}

/// The validated state maps of a Bedrock pack.
#[derive(Debug, Clone, Default)]
pub struct StateMapIndex {
    families: Vec<Family>,
    by_version: IndexMap<String, VersionMap>,
    sensitivity: HashMap<String, KeyRows>,
    in_water: HashSet<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Family {
    java: IndexMap<String, Vec<String>>,
    defaults: IndexMap<String, String>,
    states: Vec<(String, Rule)>,
    dropped: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Rule {
    Lookup {
        reads: Vec<String>,
        map: HashMap<String, StateValue>,
    },
    Constant(StateValue),
}

/// One version's pairs, both ways, with the ids of the pairs its palette refused.
#[derive(Debug, Clone, Default)]
struct VersionMap {
    /// Bedrock id to each Java block mapped onto it, with the family.
    onto: HashMap<String, Vec<(String, usize)>>,
    /// Java id to each Bedrock block it maps to, with the family.
    from: HashMap<String, Vec<(String, usize)>>,
    refused_onto: HashSet<String>,
    refused_from: HashSet<String>,
}

impl VersionMap {
    /// Whether `id` names its own Java block here, not a Bedrock spelling others map onto.
    fn reads_as_java(&self, id: &str) -> bool {
        self.refused_from.contains(id)
            || self
                .onto
                .get(id)
                .is_some_and(|forms| forms.iter().any(|(java, _)| java == id))
            || (!self.onto.contains_key(id) && self.from.contains_key(id))
    }

    /// The Bedrock ids the Java block `java` is written as where `java` spells other Java blocks
    /// here; `None` where it spells its own block or none.
    fn displaced(&self, java: &str) -> Option<Vec<&str>> {
        let forms = self.from.get(java).filter(|_| !self.reads_as_java(java))?;
        Some(forms.iter().map(|(bedrock, _)| bedrock.as_str()).collect())
    }
}

/// How a Java block's forms stand against those of the other Java blocks written as the same
/// Bedrock ids at one version.
struct Sharing<'a> {
    /// The Bedrock ids its forms are written as, in the map's order.
    ids: Vec<&'a str>,
    /// Whether some form of it is one no other of those Java blocks takes.
    apart: bool,
    /// Whether some form of it is one another of those Java blocks takes too.
    shared: bool,
}

#[derive(Debug, Clone, Default)]
struct KeyRows {
    named: HashMap<String, (SensitivityKind, String)>,
    other: Option<(SensitivityKind, String)>,
}

impl KeyRows {
    fn row(&self, java_id: &str) -> Option<&(SensitivityKind, String)> {
        self.named.get(java_id).or(self.other.as_ref())
    }
}

/// Why a state map component does not validate.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[non_exhaustive]
pub enum StatesError {
    /// A component's `schema_version` is newer than this build reads.
    #[error(
        "unsupported registry pack {component} schema_version {got}; this Cairn supports up to {supported}"
    )]
    UnsupportedSchemaVersion {
        /// `"states"` or `"sensitivity"`.
        component: &'static str,
        /// The declared version.
        got: u32,
        /// The highest version this build reads.
        supported: u32,
    },
    /// The pack has one of the two components without the other.
    #[error("registry pack names `{present}` without `{missing}`; a state map needs both")]
    Unpaired {
        /// The component named.
        present: &'static str,
        /// The component missing.
        missing: &'static str,
    },
    /// A row or `refused` names a version the pack's block tables do not describe.
    #[error("registry pack `states` maps `{mc_version}`, which `blocks` has no table for")]
    UnknownVersion {
        /// The version.
        mc_version: String,
    },
    /// A pair's Bedrock id is not in its version's block table.
    #[error(
        "registry pack `states` maps onto `{id}`, which `blocks` does not declare at `{mc_version}`"
    )]
    UnknownBlock {
        /// The version.
        mc_version: String,
        /// The Bedrock id.
        id: String,
    },
    /// Two rows map one pair at one version.
    #[error("registry pack `states` maps `{pair}` twice at `{mc_version}`")]
    DuplicatePair {
        /// The version.
        mc_version: String,
        /// The pair, as `ids` names it.
        pair: String,
    },
    /// A pair is both mapped and refused at one version.
    #[error("registry pack `states` both maps and refuses `{pair}` at `{mc_version}`")]
    RefusedAndMapped {
        /// The version.
        mc_version: String,
        /// The pair, as `refused` names it.
        pair: String,
    },
    /// A family is malformed: it maps no pair or version, a property holds no value, an int is
    /// past `TAG_Int`, or a rule, its defaults or what it drops disagree with its properties.
    #[error("registry pack `states` family of `{pair}`: {problem}")]
    MalformedFamily {
        /// The family's first pair, or its place in `families` when it names none.
        pair: String,
        /// What is wrong.
        problem: String,
    },
    /// A family leaves out a state its Bedrock block declares.
    #[error(
        "registry pack `states` maps onto `{id}` without writing its `{state}`, which `blocks` declares at `{mc_version}`"
    )]
    StateUnwritten {
        /// The version.
        mc_version: String,
        /// The Bedrock id.
        id: String,
        /// The state.
        state: String,
    },
    /// A family writes a Bedrock state or value its block does not declare.
    #[error(
        "registry pack `states` writes `{state}={value}` on `{id}`, which `blocks` does not declare at `{mc_version}`"
    )]
    OutsidePalette {
        /// The version.
        mc_version: String,
        /// The Bedrock id.
        id: String,
        /// The state.
        state: String,
        /// The value.
        value: String,
    },
    /// Two families of one Java block hold one of its states at one version.
    #[error(
        "registry pack `states` maps a state of `{java}` both onto `{first}` and onto `{second}` at `{mc_version}`"
    )]
    Overlap {
        /// The version.
        mc_version: String,
        /// The Java id.
        java: String,
        /// One Bedrock id.
        first: String,
        /// The other.
        second: String,
    },
    /// A Java block whose id spells another Java block at one version has no Bedrock id of its own
    /// there.
    #[error(
        "registry pack `states` maps another block onto `{java}` at `{mc_version}`, so it must map \
         the java block `{java}` onto one id that no other block maps onto"
    )]
    Displaced {
        /// The version.
        mc_version: String,
        /// The Java id.
        java: String,
    },
    /// Two families of one Java block at one version give it different properties or defaults.
    #[error(
        "registry pack `states` maps `{java}` onto `{first}` and onto `{second}` at `{mc_version}` with different properties or defaults"
    )]
    Disagree {
        /// The version.
        mc_version: String,
        /// The Java id.
        java: String,
        /// One Bedrock id.
        first: String,
        /// The other.
        second: String,
    },
    /// An `in_water` block no family maps.
    #[error("registry pack `states` puts `{java}` in water, but no family maps it")]
    InWaterUnmapped {
        /// The Java id.
        java: String,
    },
    /// A dropped property `sensitivity` gives no classification for.
    #[error(
        "registry pack `sensitivity` does not classify `{key}` on `{java}`, which `states` drops"
    )]
    Unclassified {
        /// The property.
        key: String,
        /// The Java id.
        java: String,
    },
    /// A property `sensitivity` classifies twice for one block, or with two unnamed rows.
    #[error("registry pack `sensitivity` classifies `{key}` twice for one block")]
    ClassifiedTwice {
        /// The property.
        key: String,
    },
}

/// A pair name of `ids` or `refused`, split into its Bedrock and Java ids.
fn split_pair(namespace: &str, pair: &str) -> (String, String) {
    let (bedrock, java) = pair.split_once('=').unwrap_or((pair, pair));
    (namespaced(namespace, bedrock), namespaced(namespace, java))
}

fn malformed(pair: &str, problem: String) -> StatesError {
    StatesError::MalformedFamily {
        pair: pair.to_owned(),
        problem,
    }
}

impl StateMapIndex {
    /// Validates `states` and `sensitivity` against the pack's block tables into an index.
    ///
    /// # Errors
    ///
    /// [`StatesError`] for the first schema, pair, family, block or dropped property that fails.
    pub fn from_catalogs(
        states: StatesCatalog,
        sensitivity: SensitivityCatalog,
        blocks: &BlocksIndex,
    ) -> Result<Self, StatesError> {
        if states.schema_version > SUPPORTED_STATES_SCHEMA {
            return Err(StatesError::UnsupportedSchemaVersion {
                component: "states",
                got: states.schema_version,
                supported: SUPPORTED_STATES_SCHEMA,
            });
        }
        if sensitivity.schema_version > SUPPORTED_SENSITIVITY_SCHEMA {
            return Err(StatesError::UnsupportedSchemaVersion {
                component: "sensitivity",
                got: sensitivity.schema_version,
                supported: SUPPORTED_SENSITIVITY_SCHEMA,
            });
        }
        let mut index = Self {
            sensitivity: key_rows(sensitivity)?,
            ..Self::default()
        };
        let namespace = states.namespace.as_str();
        let known = |version: &str| -> Result<(), StatesError> {
            match blocks.ids_for(version) {
                Some(_) => Ok(()),
                None => Err(StatesError::UnknownVersion {
                    mc_version: version.to_owned(),
                }),
            }
        };
        for (place, row) in states.families.into_iter().enumerate() {
            let first = row
                .ids
                .first()
                .cloned()
                .unwrap_or_else(|| format!("families[{place}]"));
            if row.ids.is_empty() || row.mc_versions.is_empty() {
                return Err(malformed(
                    &first,
                    "it maps no pair or no version".to_owned(),
                ));
            }
            let family = family_of(&first, row.java, row.defaults, row.states, row.dropped)?;
            let at = index.families.len();
            for version in &row.mc_versions {
                known(version)?;
                let map = index.by_version.entry(version.clone()).or_default();
                for pair in &row.ids {
                    let (bedrock, java) = split_pair(namespace, pair);
                    check_palette(blocks, version, &bedrock, &family)?;
                    let onto = map.onto.entry(bedrock.clone()).or_default();
                    if onto.iter().any(|(seen, _)| *seen == java) {
                        return Err(StatesError::DuplicatePair {
                            mc_version: version.clone(),
                            pair: pair.clone(),
                        });
                    }
                    onto.push((java.clone(), at));
                    map.from.entry(java).or_default().push((bedrock, at));
                }
            }
            index.families.push(family);
        }
        for (version, pairs) in states.refused {
            known(&version)?;
            let map = index.by_version.entry(version.clone()).or_default();
            for pair in &pairs {
                // Unchecked against `blocks`: a pair is often refused for a Bedrock id its
                // version's palette no longer declares.
                let (bedrock, java) = split_pair(namespace, pair);
                let mapped = map
                    .onto
                    .get(&bedrock)
                    .is_some_and(|forms| forms.iter().any(|(seen, _)| *seen == java));
                if mapped {
                    return Err(StatesError::RefusedAndMapped {
                        mc_version: version,
                        pair: pair.clone(),
                    });
                }
                map.refused_onto.insert(bedrock.clone());
                map.refused_from.insert(java.clone());
            }
        }
        for java in &states.in_water {
            let java = namespaced(namespace, java);
            if !index
                .by_version
                .values()
                .any(|map| map.from.contains_key(&java))
            {
                return Err(StatesError::InWaterUnmapped { java });
            }
            index.in_water.insert(java);
        }
        let order: HashMap<&str, usize> =
            blocks.versions().enumerate().map(|(i, v)| (v, i)).collect();
        index
            .by_version
            .sort_by(|a, _, b, _| order[a.as_str()].cmp(&order[b.as_str()]));
        index.check_partitions()?;
        index.check_classified()?;
        index.check_displaced()?;
        Ok(index)
    }

    /// The map of `mc_version`, or `None` when the pack carries none for it.
    #[must_use]
    pub fn at(&self, mc_version: &str) -> Option<VersionStates<'_>> {
        self.by_version
            .get_key_value(mc_version)
            .map(|(mc_version, map)| VersionStates {
                index: self,
                mc_version,
                map,
            })
    }

    /// Every version the index maps, oldest first as the block tables order them.
    pub fn versions(&self) -> impl DoubleEndedIterator<Item = &str> {
        self.by_version.keys().map(String::as_str)
    }

    /// The versions whose map writes `state` as a form of a block it maps, oldest first.
    pub fn versions_writing<'a>(&'a self, state: &'a BlockState) -> impl Iterator<Item = &'a str> {
        self.by_version.iter().filter_map(move |(version, map)| {
            let states = VersionStates {
                index: self,
                mc_version: version,
                map,
            };
            let names = map.onto.contains_key(&state.id) || states.writes_apart(&state.id);
            (names && states.resolve_here(state).is_ok()).then_some(version.as_str())
        })
    }

    /// Each Java block some version writes as the Bedrock `id`, newest version first, spelled with
    /// the states that pick `id` among the block's Bedrock forms and those `given`, Java's or
    /// Bedrock's, fixes, where that spelling reads back as `id` there; only the blocks whose family
    /// takes the most of `given` that any does.
    #[must_use]
    pub fn written_as(&self, id: &str, given: &IndexMap<String, String>) -> Vec<BlockState> {
        let writing = || {
            self.by_version.iter().rev().flat_map(|(version, map)| {
                let forms = map.onto.get(id).into_iter().flatten();
                forms.map(move |(java, at)| (version, map, java, *at))
            })
        };
        let mut readings: HashMap<usize, Reading> = HashMap::new();
        for (_, _, _, at) in writing() {
            readings
                .entry(at)
                .or_insert_with(|| inverse::reading(&self.families[at], given));
        }
        let most = readings.values().map(|reading| reading.taken).max();
        let mut blocks: Vec<BlockState> = Vec::new();
        for (version, map, java, at) in writing() {
            let reading = &readings[&at];
            if Some(reading.taken) != most || blocks.iter().any(|block| block.id == *java) {
                continue;
            }
            let block = self.picked(map, java, id, at, &reading.states);
            let reads_back = self
                .at(version)
                .is_some_and(|states| states.resolve_same(&block).is_ok_and(|form| form.id == id));
            if reads_back {
                blocks.push(block);
            }
        }
        blocks
    }

    /// The Java block `java`, which `map` writes as `bedrock` through family `at`, spelled with
    /// each state the family holds at one value that the block's other Bedrock forms hold at
    /// another or holds apart from the block's default, and with those of `given` it holds.
    fn picked(
        &self,
        map: &VersionMap,
        java: &str,
        bedrock: &str,
        at: usize,
        given: &IndexMap<String, String>,
    ) -> BlockState {
        let family = &self.families[at];
        let others: Vec<&Family> = map
            .from
            .get(java)
            .map_or(&[][..], Vec::as_slice)
            .iter()
            .filter(|(other, _)| other != bedrock)
            .map(|(_, other)| &self.families[*other])
            .collect();
        let mut block = BlockState::bare(java);
        for (key, held) in &family.java {
            let picks = !held.contains(&family.defaults[key])
                || match held.as_slice() {
                    [value] => others.iter().any(|other| {
                        other
                            .java
                            .get(key)
                            .is_some_and(|theirs| theirs.iter().any(|their| their != value))
                    }),
                    _ => false,
                };
            let value = match given.get(key) {
                Some(value) if held.contains(value) => value,
                _ if picks => &held[0],
                _ => continue,
            };
            block.properties.insert(key.clone(), value.clone());
        }
        block.properties.sort_keys();
        block
    }

    /// Whether some family `map` writes the Java block `java` through holds `key`, at `value`
    /// when one is given.
    fn holds(&self, map: &VersionMap, java: &str, key: &str, value: Option<&str>) -> bool {
        map.from.get(java).is_some_and(|forms| {
            forms.iter().any(|(_, at)| {
                self.families[*at]
                    .java
                    .get(key)
                    .is_some_and(|held| value.is_none_or(|value| held.iter().any(|h| h == value)))
            })
        })
    }

    /// Refuses two families of one Java block that disagree on its properties or defaults, or that
    /// hold one state, which would make the family an entry belongs to depend on reading order.
    fn check_partitions(&self) -> Result<(), StatesError> {
        for (version, map) in &self.by_version {
            for (java, forms) in &map.from {
                for (i, (first, a)) in forms.iter().enumerate() {
                    for (second, b) in &forms[i + 1..] {
                        let (a, b) = (&self.families[*a], &self.families[*b]);
                        let same_keys = a.java.len() == b.java.len()
                            && a.java.keys().all(|key| b.java.contains_key(key));
                        if !same_keys || a.defaults != b.defaults {
                            return Err(StatesError::Disagree {
                                mc_version: version.clone(),
                                java: java.clone(),
                                first: first.clone(),
                                second: second.clone(),
                            });
                        }
                        let apart = a.java.iter().any(|(key, held)| {
                            b.java
                                .get(key)
                                .is_some_and(|other| held.iter().all(|v| !other.contains(v)))
                        });
                        if !apart {
                            return Err(StatesError::Overlap {
                                mc_version: version.clone(),
                                java: java.clone(),
                                first: first.clone(),
                                second: second.clone(),
                            });
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// Refuses a Java block whose id spells another at a version and that the version writes as
    /// several Bedrock blocks, or as one that spells another Java block too, since no one id would
    /// stand for it in a palette.
    fn check_displaced(&self) -> Result<(), StatesError> {
        for (version, map) in &self.by_version {
            for java in map.from.keys() {
                let Some(written) = map.displaced(java) else {
                    continue;
                };
                let alone = written.iter().all(|id| {
                    *id == written[0] && map.onto[*id].iter().all(|(own, _)| own == java)
                });
                if !alone {
                    return Err(StatesError::Displaced {
                        mc_version: version.clone(),
                        java: java.clone(),
                    });
                }
            }
        }
        Ok(())
    }

    /// Refuses a dropped property no `sensitivity` row covers for its Java block.
    fn check_classified(&self) -> Result<(), StatesError> {
        for map in self.by_version.values() {
            for (java, forms) in &map.from {
                for (_, at) in forms {
                    for key in &self.families[*at].dropped {
                        if self
                            .sensitivity
                            .get(key)
                            .and_then(|rows| rows.row(java))
                            .is_none()
                        {
                            return Err(StatesError::Unclassified {
                                key: key.clone(),
                                java: java.clone(),
                            });
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

fn key_rows(sensitivity: SensitivityCatalog) -> Result<HashMap<String, KeyRows>, StatesError> {
    let namespace = sensitivity.namespace;
    let mut by_key = HashMap::with_capacity(sensitivity.dropped_states.len());
    for (key, rows) in sensitivity.dropped_states {
        let mut classified = KeyRows::default();
        for row in rows {
            let cost = (row.kind, row.reason);
            let twice = match row.java {
                Some(java) => java.into_iter().any(|id| {
                    classified
                        .named
                        .insert(namespaced(&namespace, &id), cost.clone())
                        .is_some()
                }),
                None => classified.other.replace(cost).is_some(),
            };
            if twice {
                return Err(StatesError::ClassifiedTwice { key });
            }
        }
        by_key.insert(key, classified);
    }
    Ok(by_key)
}

fn family_of(
    pair: &str,
    java: IndexMap<String, Vec<String>>,
    defaults: IndexMap<String, String>,
    states: IndexMap<String, RuleRow>,
    dropped: Vec<String>,
) -> Result<Family, StatesError> {
    if java.values().any(Vec::is_empty) {
        return Err(malformed(pair, "a property holds no value".to_owned()));
    }
    if defaults.len() != java.len() || defaults.keys().any(|key| !java.contains_key(key)) {
        return Err(malformed(
            pair,
            "`defaults` does not name exactly the block's properties".to_owned(),
        ));
    }
    if let Some(key) = dropped.iter().find(|key| !java.contains_key(*key)) {
        return Err(malformed(
            pair,
            format!("it drops `{key}`, which it does not hold"),
        ));
    }
    let mut rules = Vec::with_capacity(states.len());
    for (state, rule) in states {
        let values: Vec<&StateValue> = match &rule {
            RuleRow::Constant(row) => vec![&row.value],
            RuleRow::Lookup(row) => row.map.values().collect(),
        };
        if values
            .iter()
            .any(|value| matches!(value, StateValue::Int(n) if i32::try_from(*n).is_err()))
        {
            return Err(malformed(
                pair,
                format!("`{state}` holds an int past `TAG_Int`"),
            ));
        }
        let rule = match rule {
            RuleRow::Constant(ConstantRow { value }) => Rule::Constant(value),
            RuleRow::Lookup(LookupRow { reads, map }) => {
                let combinations = combinations(&java, &reads).ok_or_else(|| {
                    malformed(pair, format!("`{state}` reads a property it does not hold"))
                })?;
                if map.len() != combinations.len()
                    || combinations.iter().any(|c| !map.contains_key(c))
                {
                    return Err(malformed(
                        pair,
                        format!("`{state}` does not map exactly the values its reads hold"),
                    ));
                }
                Rule::Lookup {
                    reads,
                    map: map.into_iter().collect(),
                }
            }
        };
        rules.push((state, rule));
    }
    let read = |key: &str| {
        rules.iter().any(|(_, rule)| match rule {
            Rule::Lookup { reads, .. } => reads.iter().any(|r| r == key),
            Rule::Constant(_) => false,
        })
    };
    if let Some(key) = dropped.iter().find(|key| read(key)) {
        return Err(malformed(
            pair,
            format!("it drops `{key}`, which a state reads"),
        ));
    }
    let lost = java.iter().find(|(key, held)| {
        held.len() > 1 && *key != WATER_LAYER_STATE && !read(key) && !dropped.contains(key)
    });
    if let Some((key, _)) = lost {
        return Err(malformed(
            pair,
            format!(
                "it holds `{key}` at several values, which no state reads and it does not drop"
            ),
        ));
    }
    Ok(Family {
        java,
        defaults,
        states: rules,
        dropped,
    })
}

/// Every comma-joined combination of the values `reads` hold in `java`, or `None` when it reads a
/// property `java` lacks.
fn combinations(java: &IndexMap<String, Vec<String>>, reads: &[String]) -> Option<Vec<String>> {
    let mut joined = vec![String::new()];
    for (i, key) in reads.iter().enumerate() {
        let held = java.get(key)?;
        joined = joined
            .iter()
            .flat_map(|prefix| {
                held.iter().map(move |value| {
                    if i == 0 {
                        value.clone()
                    } else {
                        format!("{prefix},{value}")
                    }
                })
            })
            .collect();
    }
    Some(joined)
}

/// Whether the block tables declare `bedrock` at `version`.
fn declares(blocks: &BlocksIndex, version: &str, bedrock: &str) -> bool {
    blocks
        .ids_for(version)
        .is_some_and(|ids| ids.binary_search_by(|id| id.as_str().cmp(bedrock)).is_ok())
}

/// Refuses a family that writes a state or value the Bedrock block does not declare at `version`,
/// or leaves out a state it declares.
fn check_palette(
    blocks: &BlocksIndex,
    version: &str,
    bedrock: &str,
    family: &Family,
) -> Result<(), StatesError> {
    if !declares(blocks, version, bedrock) {
        return Err(StatesError::UnknownBlock {
            mc_version: version.to_owned(),
            id: bedrock.to_owned(),
        });
    }
    let domains = blocks.states_of(version, bedrock);
    let unwritten = domains
        .into_iter()
        .flat_map(BlockStates::properties)
        .map(|(name, _)| name)
        .find(|name| !family.states.iter().any(|(state, _)| state == name));
    if let Some(state) = unwritten {
        return Err(StatesError::StateUnwritten {
            mc_version: version.to_owned(),
            id: bedrock.to_owned(),
            state: state.to_owned(),
        });
    }
    for (state, rule) in &family.states {
        let values: Vec<&StateValue> = match rule {
            Rule::Constant(value) => vec![value],
            Rule::Lookup { map, .. } => map.values().collect(),
        };
        let domain = domains.and_then(|domains| domains.domain(state));
        for value in values {
            if !domain.is_some_and(|domain| domain.contains(value)) {
                return Err(StatesError::OutsidePalette {
                    mc_version: version.to_owned(),
                    id: bedrock.to_owned(),
                    state: state.clone(),
                    value: value.to_string(),
                });
            }
        }
    }
    Ok(())
}

/// One version's state map, as [`StateMapIndex::at`] returns it.
#[derive(Debug, Clone, Copy)]
pub struct VersionStates<'a> {
    index: &'a StateMapIndex,
    mc_version: &'a str,
    map: &'a VersionMap,
}

/// What a palette entry is written as on Bedrock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BedrockForm {
    /// The Bedrock id, which a state can spell as another block (`oak_slab[type=double]` is
    /// `oak_double_slab`).
    pub id: String,
    /// Each Bedrock state the family writes, by name; empty for an entry written bare.
    pub states: Vec<(String, StateValue)>,
    /// Whether the cell also holds water, which the writer carries as the water layer.
    pub waterlogged: bool,
    /// Each state the entry asks for that Bedrock does not carry.
    pub dropped: Vec<DroppedState>,
    /// Each state the entry names that Bedrock does not carry because it works the state out
    /// itself, which is lost where a member wrote it.
    pub rederived: Vec<DroppedState>,
    /// What Bedrock keeps of the entry in the block's block entity, `None` when the entry asks for
    /// nothing there other than the Java default.
    pub in_entity: Option<EntityStates>,
}

/// The states a [`BedrockForm`] keeps in its block's block entity, which the writer fills.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntityStates {
    /// Each `(key, value)` Bedrock keeps there, at a value other than the Java default.
    pub kept: Vec<(String, String)>,
    /// Every Java state of the entry, each default filled in, which the entity's other fields read.
    pub states: IndexMap<String, String>,
}

/// One Java state value a [`BedrockForm`] does not carry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DroppedState {
    /// The property.
    pub key: String,
    /// The value asked for.
    pub value: String,
    /// Why it is lost, from the pack's `sensitivity`.
    pub reason: String,
}

/// Why a palette entry has no [`BedrockForm`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StateRefusal {
    /// The version's map has no form for the entry's states; `reason` says why.
    Unmapped {
        /// Why, as a clause, which may name the other versions whose map writes the states.
        reason: String,
    },
    /// The entry carries a property its Java block does not have.
    UnknownProperty {
        /// The property.
        key: String,
        /// The block's properties.
        valid: Vec<String>,
    },
    /// The entry carries a value outside its Java property's values.
    UnknownValue {
        /// The property.
        key: String,
        /// The value.
        value: String,
        /// The values the property takes.
        valid: Vec<String>,
    },
}

impl<'a> VersionStates<'a> {
    /// The canonical blocks `id` with the states `given` names here: its own Java block, or each
    /// Java block mapped onto it that takes `given`, as [`Self::resolve`] narrows them.
    #[must_use]
    pub fn java_ids<'s>(&self, id: &'s str, given: &IndexMap<String, String>) -> Vec<&'s str>
    where
        'a: 's,
    {
        let mut ids: Vec<&'s str> = Vec::new();
        for (java, _) in self.read_as(id, given) {
            if !ids.contains(&java) {
                ids.push(java);
            }
        }
        ids
    }

    /// The canonical states of each block [`Self::java_ids`] reads `id` with the states `given`
    /// as: `given` for its own Java block, else `given` with each state it leaves out at the Java
    /// default where the block's family holds it, else at each value the family holds.
    #[must_use]
    pub fn canonical_states<'s>(
        &self,
        id: &'s str,
        given: &IndexMap<String, String>,
    ) -> Vec<(&'s str, IndexMap<String, String>)>
    where
        'a: 's,
    {
        let mut states = Vec::new();
        for (java, family) in self.read_as(id, given) {
            match family {
                Some(family) => states.extend(
                    family
                        .whole_states(given)
                        .into_iter()
                        .map(|whole| (java, whole)),
                ),
                None => states.push((java, given.clone())),
            }
        }
        states
    }

    /// The default state of the canonical block `id` with the states `given` is read as, that of
    /// each where one family writes several; `None` where [`Self::resolve`] cannot fill in a state
    /// they leave out.
    #[must_use]
    pub fn default_state(
        &self,
        id: &str,
        given: &IndexMap<String, String>,
    ) -> Option<&'a IndexMap<String, String>> {
        let index: &'a StateMapIndex = self.index;
        let family = if self.reads_as_own(id, given) {
            let &(_, at) = self.map.from.get(id)?.first()?;
            &index.families[at]
        } else {
            let forms = self.map.onto.get(id)?;
            let mut fitting = forms
                .iter()
                .map(|(_, at)| &index.families[*at])
                .filter(|family| family.takes(given));
            let family = fitting.next()?;
            if fitting.any(|other| other != family) {
                return None;
            }
            family.filled(given)?;
            family
        };
        Some(&family.defaults)
    }

    /// Each Java block [`Self::java_ids`] reads `id` with the states `given` as, as the canonical
    /// state a token writes to name it: `given`, and each other state every family mapping it onto
    /// `id` holds at one value off the Java default. Its own Java block is left out where no family
    /// of it takes `given`.
    #[must_use]
    pub fn token_states(&self, id: &str, given: &IndexMap<String, String>) -> Vec<BlockState> {
        let mut read: Vec<BlockState> = Vec::new();
        for (java, family) in self.read_as(id, given) {
            let properties = match family {
                Some(family) => {
                    let mut pinned = given.clone();
                    for (key, held) in &family.java {
                        if let [value] = held.as_slice()
                            && !given.contains_key(key)
                            && family.defaults.get(key) != Some(value)
                        {
                            pinned.insert(key.clone(), value.clone());
                        }
                    }
                    pinned
                }
                None if self.own_takes(java, given) => given.clone(),
                None => continue,
            };
            match read.iter_mut().find(|state| state.id == java) {
                Some(seen) => seen
                    .properties
                    .retain(|key, value| properties.get(key) == Some(value)),
                None => read.push(BlockState {
                    id: java.to_owned(),
                    properties,
                }),
            }
        }
        for state in &mut read {
            state.properties.sort_unstable_keys();
        }
        read
    }

    /// Whether some family of the Java block `java` takes `given`, or `given` is empty.
    fn own_takes(&self, java: &str, given: &IndexMap<String, String>) -> bool {
        given.is_empty()
            || self
                .map
                .from
                .get(java)
                .is_some_and(|forms| forms.iter().any(|(_, at)| self.family(*at).takes(given)))
    }

    /// Each Java block `id` with the states `given` is read as here, with the family that maps it
    /// onto `id`, or no family where `id` reads as its own Java block.
    fn read_as<'s>(
        &self,
        id: &'s str,
        given: &IndexMap<String, String>,
    ) -> Vec<(&'s str, Option<&'a Family>)>
    where
        'a: 's,
    {
        if self.reads_as_own(id, given) {
            return vec![(id, None)];
        }
        let index: &'a StateMapIndex = self.index;
        self.map
            .onto
            .get(id)
            .map_or(&[][..], Vec::as_slice)
            .iter()
            .map(|(java, at)| (java.as_str(), &index.families[*at]))
            .filter(|(_, family)| family.takes(given))
            .map(|(java, family)| (java, Some(family)))
            .collect()
    }

    /// Whether this version writes the Java block `java` as Bedrock blocks of its own: `java` is
    /// no Bedrock spelling here, the palette refuses none of its pairs, and no other Java block
    /// mapped onto the ids it is written as takes any of its forms, so what is written still says
    /// which block it was (`spec/materials-themes` "Mappings across version and edition").
    #[must_use]
    pub fn writes_apart(&self, java: &str) -> bool {
        self.sharing(java).is_some_and(|sharing| !sharing.shared)
    }

    /// The Bedrock id this version writes the Java block `java` under, where `java` spells other
    /// Java blocks here, as `stone_stairs` is Java's cobblestone stairs and Java's own are
    /// `normal_stone_stairs`; `None` where `java` spells its own block or none.
    #[must_use]
    pub fn displaced(&self, java: &str) -> Option<&'a str> {
        let map: &'a VersionMap = self.map;
        map.displaced(java).and_then(|forms| forms.first().copied())
    }

    /// Each Java block this version writes as the Bedrock `id` in every form it takes, carrying
    /// `key` at `value` in each, as `mossy_stone_bricks` is always
    /// `stonebrick[stone_brick_type=mossy]`; empty where a block written as `id` holds `key` at
    /// several values there, since the key then says how a block stands, not which it is.
    #[must_use]
    pub fn written_with(&self, id: &str, key: &str, value: &StateValue) -> Vec<&'a str> {
        let map: &'a VersionMap = self.map;
        let mut held: Vec<(&'a str, Option<StateValue>)> = Vec::new();
        for (java, at) in map.onto.get(id).map_or(&[][..], Vec::as_slice) {
            let family = self.family(*at);
            for full in family.full_states() {
                let here = family
                    .bedrock_states(&full)
                    .into_iter()
                    .find_map(|(state, held)| (state == key).then_some(held));
                match held.iter().find(|(seen, _)| *seen == java) {
                    Some((_, seen)) if *seen != here => return Vec::new(),
                    Some(_) => {}
                    None => held.push((java, here)),
                }
            }
        }
        held.into_iter()
            .filter(|(java, here)| {
                here.as_ref() == Some(value)
                    && !map.refused_from.contains(*java)
                    && map
                        .from
                        .get(*java)
                        .is_some_and(|forms| forms.iter().all(|(bedrock, _)| bedrock == id))
            })
            .map(|(java, _)| java)
            .collect()
    }

    /// The Bedrock ids this version writes the Java block `java` as, where every form of it is one
    /// another Java block mapped onto them takes too, so no id names it alone, as every dyed bed is
    /// `bed`; empty when it writes any form apart, `java` is a Bedrock spelling here, the palette
    /// refuses one of its pairs, or the map has no Java block `java`.
    #[must_use]
    pub fn written_with_others(&self, java: &str) -> Vec<&'a str> {
        self.sharing(java)
            .filter(|sharing| !sharing.apart)
            .map(|sharing| sharing.ids)
            .unwrap_or_default()
    }

    /// How the forms of the Java block `java` stand against those of the other Java blocks mapped
    /// onto the Bedrock ids it is written as; `None` when `java` is a Bedrock spelling here, the
    /// palette refuses one of its pairs, or the map has no Java block `java`.
    fn sharing(&self, java: &str) -> Option<Sharing<'a>> {
        let map: &'a VersionMap = self.map;
        if map.onto.contains_key(java) || map.refused_from.contains(java) {
            return None;
        }
        let forms = map.from.get(java)?;
        let mut theirs: HashSet<String> = HashSet::new();
        for (bedrock, _) in forms {
            for (other, at) in map.onto.get(bedrock).map_or(&[][..], Vec::as_slice) {
                if other != java {
                    theirs.extend(self.form_keys(bedrock, other, *at));
                }
            }
        }
        let mut sharing = Sharing {
            ids: Vec::new(),
            apart: false,
            shared: false,
        };
        for (bedrock, at) in forms {
            if !sharing.ids.contains(&bedrock.as_str()) {
                sharing.ids.push(bedrock);
            }
            for key in self.form_keys(bedrock, java, *at) {
                if theirs.contains(&key) {
                    sharing.shared = true;
                } else {
                    sharing.apart = true;
                }
            }
        }
        Some(sharing)
    }

    /// The Bedrock id that writes `state` here when no family of its own id holds its states but
    /// one of the Java block its properties name does, as `redstone_torch[facing=north,lit=false]`
    /// is the unlit wall torch, `unlit_redstone_torch`; `None` otherwise.
    #[must_use]
    pub fn spelling(&self, state: &BlockState) -> Option<&'a str> {
        if self.resolve_here(state).is_ok() {
            return None;
        }
        self.spelled_apart(state).map(|(_, bedrock)| bedrock)
    }

    /// The Bedrock block this version writes the Java block `state` names as, spelled with the
    /// states of `state` where they read back as that block alone and else with its whole state,
    /// leaving out each pair outside the block's states; `None` when `state.id` names no such Java
    /// block here, the map has no form for the states, or no spelling reads back as it.
    #[must_use]
    pub fn spelled_for(&self, state: &BlockState) -> Option<BlockState> {
        let java = state.id.as_str();
        if !self.map.reads_as_java(java) {
            return None;
        }
        let mut state = state.clone();
        let form = loop {
            match self.resolve(&state) {
                Ok(form) => break form,
                Err(
                    StateRefusal::UnknownProperty { key, .. }
                    | StateRefusal::UnknownValue { key, .. },
                ) => {
                    state.properties.shift_remove(&key)?;
                }
                Err(StateRefusal::Unmapped { .. }) => return None,
            }
        };
        if form.id == java {
            return None;
        }
        let &(_, at) = self
            .map
            .from
            .get(java)?
            .iter()
            .find(|(bedrock, _)| *bedrock == form.id)?;
        let mut whole = self.family(at).defaults.clone();
        whole.extend(state.properties.iter().map(|(k, v)| (k.clone(), v.clone())));
        whole.sort_keys();
        [state.properties.clone(), whole]
            .into_iter()
            .map(|properties| BlockState {
                id: form.id.clone(),
                properties,
            })
            .find(|spelled| {
                self.java_ids(&spelled.id, &spelled.properties) == [java]
                    && self.resolve(spelled).is_ok_and(|again| {
                        (&again.id, &again.states, again.waterlogged)
                            == (&form.id, &form.states, form.waterlogged)
                    })
            })
    }

    /// The one Java block mapped onto `state`'s id that has every property `state` names, with
    /// the Bedrock id this version writes that block's `state` as; `None` when no one block has
    /// them or no family of it holds the states.
    fn spelled_apart(&self, state: &BlockState) -> Option<(&'a str, &'a str)> {
        let given = &state.properties;
        let map: &'a VersionMap = self.map;
        let mut named = map
            .onto
            .get(state.id.as_str())?
            .iter()
            .filter(|(_, at)| {
                given
                    .keys()
                    .all(|key| self.family(*at).java.contains_key(key))
            })
            .map(|(java, _)| java.as_str());
        let java = named.next()?;
        if named.any(|other| other != java) {
            return None;
        }
        let forms = map.from.get(java)?;
        let &(_, first) = forms.first()?;
        let mut full = self.family(first).defaults.clone();
        full.extend(given.iter().map(|(k, v)| (k.clone(), v.clone())));
        forms
            .iter()
            .find(|(_, at)| self.family(*at).holds(&full))
            .map(|(bedrock, _)| (java, bedrock.as_str()))
    }

    /// The Java blocks [`Self::canonical_domain`] reads `id` as here, or [`Self::token_domain`]
    /// without `with_sharers`, each with a family of it; `None` as those are.
    pub(super) fn java_families(
        &self,
        id: &str,
        with_sharers: bool,
    ) -> Option<Vec<(&'a str, usize)>> {
        let map: &'a VersionMap = self.map;
        let own = self.map.reads_as_java(id);
        let mut families: Vec<(&'a str, usize)> = Vec::new();
        if own {
            let (java, forms) = map
                .from
                .get_key_value(id)
                .filter(|_| !map.refused_from.contains(id))?;
            families.extend(forms.iter().map(|(_, at)| (java.as_str(), *at)));
        }
        if (with_sharers || !own) && !map.refused_onto.contains(id) {
            let onto = map.onto.get(id).into_iter().flatten();
            families.extend(
                onto.filter(|(java, _)| !own || java != id)
                    .map(|(java, at)| (java.as_str(), *at)),
            );
        }
        (!families.is_empty()).then_some(families)
    }
}

impl VersionStates<'_> {
    /// The version this map is for.
    #[must_use]
    pub fn mc_version(&self) -> &str {
        self.mc_version
    }

    /// The Bedrock form of `state`, read as the Java block of its id or else as the one Java block
    /// mapped onto the id that holds its properties. A property left out takes that block's
    /// default, and a bare Bedrock spelling several blocks answer is written bare.
    ///
    /// # Errors
    ///
    /// [`StateRefusal`] when the map has no form for the states, or they are not the block's.
    pub fn resolve(&self, state: &BlockState) -> Result<BedrockForm, StateRefusal> {
        self.resolve_here(state)
            .map_err(|unresolved| match unresolved {
                Unresolved::Refused(refusal) => refusal,
                Unresolved::Outside(outside) => {
                    let Outside {
                        java,
                        key,
                        value,
                        refusal,
                    } = *outside;
                    self.elsewhere(state, &java, &key, value.as_deref())
                        .unwrap_or(refusal)
                }
            })
    }

    /// [`Self::resolve`] with this version's map alone.
    fn resolve_here(&self, state: &BlockState) -> Result<BedrockForm, Unresolved> {
        let id = state.id.as_str();
        if self.reads_as_own(id, &state.properties) {
            self.resolve_same(state)
        } else {
            self.resolve_onto(state)
        }
    }

    /// Every canonical property `id` takes here with the values it holds, those of each block
    /// [`Self::resolve`] may read the id as, or `None` when the map has no form for it, as a Java
    /// block or a Bedrock spelling, or the palette refuses some of its states, so the map cannot
    /// tell which states it takes.
    #[must_use]
    pub fn canonical_domain(&self, id: &str) -> Option<IndexMap<String, Vec<String>>> {
        self.domain(id, true)
    }

    /// Every canonical property the canonical token `id` takes here with the values it holds: its
    /// own Java block's where `id` writes that block here, even where other Java blocks are written
    /// under `id` too, and otherwise those of the blocks written under it, as
    /// [`Self::canonical_domain`].
    #[must_use]
    pub fn token_domain(&self, id: &str) -> Option<IndexMap<String, Vec<String>>> {
        self.domain(id, false)
    }

    fn domain(&self, id: &str, with_sharers: bool) -> Option<IndexMap<String, Vec<String>>> {
        let mut domain: IndexMap<String, Vec<String>> = IndexMap::new();
        for (_, at) in self.java_families(id, with_sharers)? {
            for (key, held) in &self.family(at).java {
                let values = domain.entry(key.clone()).or_default();
                for value in held {
                    if !values.contains(value) {
                        values.push(value.clone());
                    }
                }
            }
        }
        Some(domain)
    }

    /// Every form the Java block `java` takes as `bedrock` through family `at`, as keys equal for
    /// one form whatever order a family keeps its states in.
    fn form_keys(&self, bedrock: &str, java: &str, at: usize) -> Vec<String> {
        let family = self.family(at);
        family
            .full_states()
            .iter()
            .map(|full| {
                let form = self.form(bedrock, java, family, full, full);
                let mut states = form.states;
                states.sort_by(|(a, _), (b, _)| a.cmp(b));
                format!("{}|{states:?}|{}", form.id, form.waterlogged)
            })
            .collect()
    }

    /// Whether an entry of `id` with the states `given` reads as `id`'s own Java block: `id` names
    /// one here, and that block has every property `given` carries or no other block mapped onto
    /// `id` has them.
    fn reads_as_own(&self, id: &str, given: &IndexMap<String, String>) -> bool {
        if !self.map.reads_as_java(id) {
            return false;
        }
        let own_takes = self
            .map
            .from
            .get(id)
            .and_then(|forms| forms.first())
            .is_none_or(|(_, at)| {
                let defaults = &self.family(*at).defaults;
                given.keys().all(|key| defaults.contains_key(key))
            });
        own_takes
            || !self.map.onto.get(id).is_some_and(|forms| {
                forms.iter().any(|(java, at)| {
                    java != id
                        && given
                            .keys()
                            .all(|key| self.family(*at).java.contains_key(key))
                })
            })
    }

    fn family(&self, at: usize) -> &Family {
        &self.index.families[at]
    }

    fn resolve_same(&self, state: &BlockState) -> Result<BedrockForm, Unresolved> {
        let (id, given) = (state.id.as_str(), &state.properties);
        let forms = self.map.from.get(id).map_or(&[][..], Vec::as_slice);
        let Some(&(_, first)) = forms.first() else {
            return Err(StateRefusal::Unmapped {
                reason: refused(id),
            }
            .into());
        };
        let defaults = &self.family(first).defaults;
        let unknown = given.keys().find(|key| !defaults.contains_key(*key));
        let mut full = defaults.clone();
        full.extend(given.iter().map(|(k, v)| (k.clone(), v.clone())));
        if unknown.is_none()
            && let Some((bedrock, at)) = forms.iter().find(|(_, at)| self.family(*at).holds(&full))
        {
            return Ok(self.form(bedrock, id, self.family(*at), &full, given));
        }
        // The refused pairs may hold these states, so no family's domain can rule them out.
        if self.map.refused_from.contains(id) {
            return Err(StateRefusal::Unmapped {
                reason: refused(id),
            }
            .into());
        }
        let held = |key: &str| -> Vec<String> {
            let mut values: Vec<String> = Vec::new();
            for (_, at) in forms {
                for value in &self.family(*at).java[key] {
                    if !values.contains(value) {
                        values.push(value.clone());
                    }
                }
            }
            values
        };
        // A pair outside every block written as `id` is refused as `E_STATE_DOMAIN` refuses it,
        // ahead of a pair only another of those blocks holds, wherever each sorts.
        let domain = self.canonical_domain(id).unwrap_or_default();
        let in_domain = |key: &str, value: &str| {
            domain
                .get(key)
                .is_some_and(|held| held.iter().any(|h| h == value))
        };
        if let Some((key, _)) = given
            .iter()
            .find(|(key, value)| !defaults.contains_key(*key) && !in_domain(key, value))
        {
            return Err(Unresolved::outside(
                vec![id.to_owned()],
                key,
                None,
                StateRefusal::UnknownProperty {
                    key: key.clone(),
                    valid: defaults.keys().cloned().collect(),
                },
            ));
        }
        if let Some((key, value)) = full.iter().find(|(key, value)| !in_domain(key, value)) {
            return Err(Unresolved::outside(
                vec![id.to_owned()],
                key,
                Some(value),
                StateRefusal::UnknownValue {
                    key: key.clone(),
                    value: value.clone(),
                    valid: held(key),
                },
            ));
        }
        if let Some(key) = unknown {
            return Err(Unresolved::outside(
                vec![id.to_owned()],
                key,
                None,
                StateRefusal::Unmapped {
                    reason: held_by_sharers(id, key, &self.sharers_holding(id, key, None)),
                },
            ));
        }
        let outside = full.iter().find(|(key, value)| !held(key).contains(*value));
        Err(match outside {
            Some((key, value)) => Unresolved::outside(
                vec![id.to_owned()],
                key,
                Some(value),
                StateRefusal::Unmapped {
                    reason: held_by_sharers(
                        id,
                        &format!("{key}={value}"),
                        &self.sharers_holding(id, key, Some(value)),
                    ),
                },
            ),
            // Each value is some family's, but no family holds them together.
            None => StateRefusal::Unmapped {
                reason: held_apart(id),
            }
            .into(),
        })
    }

    /// The refusal naming the other versions whose map writes `state` and holds `key`, at `value`
    /// when one is given, on a block of `java` whose families here lack it; `None` when every
    /// block of `java` holds it here or no such version exists.
    fn elsewhere(
        &self,
        state: &BlockState,
        java: &[String],
        key: &str,
        value: Option<&str>,
    ) -> Option<StateRefusal> {
        let lacking: Vec<&String> = java
            .iter()
            .filter(|java| !self.index.holds(self.map, java, key, value))
            .collect();
        if lacking.is_empty() {
            return None;
        }
        let writing: Vec<VersionStates<'_>> = self
            .index
            .by_version
            .iter()
            .filter(|(version, _)| *version != self.mc_version)
            .map(|(version, map)| VersionStates {
                index: self.index,
                mc_version: version,
                map,
            })
            .filter(|other| other.resolve_here(state).is_ok())
            .collect();
        let pair = value.map_or_else(|| key.to_owned(), |value| format!("{key}={value}"));
        lacking.into_iter().find_map(|java| {
            let versions: Vec<&str> = writing
                .iter()
                .filter(|other| self.index.holds(other.map, java, key, value))
                .map(|other| other.mc_version)
                .collect();
            (!versions.is_empty()).then(|| StateRefusal::Unmapped {
                reason: format!(
                    "its state map there is read from a Java release whose `{java}` has no \
                     `{pair}`, which the map of {} holds",
                    and_list(&versions)
                ),
            })
        })
    }

    /// The Java blocks other than `id` that this version's map writes as `id` and whose states
    /// hold `key`, at `value` when one is given.
    fn sharers_holding(&self, id: &str, key: &str, value: Option<&str>) -> Vec<&str> {
        self.map
            .onto
            .get(id)
            .into_iter()
            .flatten()
            .filter(|(java, at)| {
                java != id
                    && self.family(*at).java.get(key).is_some_and(|held| {
                        value.is_none_or(|value| held.iter().any(|h| h == value))
                    })
            })
            .map(|(java, _)| java.as_str())
            .collect()
    }

    /// Whether [`Self::canonical_domain`] holds `key=value` on `id`, so `E_STATE_DOMAIN` passes
    /// the pair and a refusal of it is no form, not a value outside the block's states.
    fn domain_holds(&self, id: &str, key: &str, value: &str) -> bool {
        self.canonical_domain(id).is_some_and(|domain| {
            domain
                .get(key)
                .is_some_and(|held| held.iter().any(|h| h == value))
        })
    }

    fn resolve_onto(&self, state: &BlockState) -> Result<BedrockForm, Unresolved> {
        let (id, given) = (state.id.as_str(), &state.properties);
        let forms = self.map.onto.get(id).map_or(&[][..], Vec::as_slice);
        if forms.is_empty() {
            if self.map.refused_onto.contains(id) {
                return Err(StateRefusal::Unmapped {
                    reason: refused(id),
                }
                .into());
            }
            return bare_or(
                id,
                given,
                format!(
                    "no Java block maps onto `{id}` there, so the canonical vocabulary names none \
                     of its states"
                ),
            )
            .map_err(Unresolved::from);
        }
        let fitting: Vec<&(String, usize)> = forms
            .iter()
            .filter(|(_, at)| self.family(*at).takes(given))
            .collect();
        let Some(&&(ref java, at)) = fitting.first() else {
            if self.map.refused_onto.contains(id) {
                return Err(StateRefusal::Unmapped {
                    reason: refused(id),
                }
                .into());
            }
            return Err(self.not_taken(state, forms));
        };
        let family = self.family(at);
        if fitting
            .iter()
            .any(|(_, other)| self.family(*other) != family)
        {
            return bare_or(id, given, several(id, &fitting)).map_err(Unresolved::from);
        }
        let Some(full) = family.filled(given) else {
            return bare_or(id, given, several(id, &fitting)).map_err(Unresolved::from);
        };
        Ok(self.form(id, java, family, &full, given))
    }

    /// Why no Java block mapped onto `state`'s id takes its states: a property or value none has,
    /// else that several do and these states do not say which.
    fn not_taken(&self, state: &BlockState, forms: &[(String, usize)]) -> Unresolved {
        let (id, given) = (state.id.as_str(), &state.properties);
        let families = || forms.iter().map(|(_, at)| self.family(*at));
        let mut java: Vec<String> = Vec::with_capacity(forms.len());
        for (name, _) in forms {
            if !java.contains(name) {
                java.push(name.clone());
            }
        }
        let mut unwritten = None;
        for (key, value) in given {
            let mut valid: Vec<String> = Vec::new();
            for family in families() {
                for held in family.java.get(key).into_iter().flatten() {
                    if !valid.contains(held) {
                        valid.push(held.clone());
                    }
                }
            }
            if valid.is_empty() {
                let mut keys: Vec<String> = Vec::new();
                for family in families() {
                    for key in family.java.keys() {
                        if !keys.contains(key) {
                            keys.push(key.clone());
                        }
                    }
                }
                return Unresolved::outside(
                    java,
                    key,
                    None,
                    StateRefusal::UnknownProperty {
                        key: key.clone(),
                        valid: keys,
                    },
                );
            }
            if !valid.contains(value) {
                if self.domain_holds(id, key, value) {
                    unwritten.get_or_insert((key, value));
                    continue;
                }
                let refusal = StateRefusal::UnknownValue {
                    key: key.clone(),
                    value: value.clone(),
                    valid,
                };
                return Unresolved::outside(java, key, Some(value), refusal);
            }
        }
        // `E_STATE_DOMAIN` passes every pair, so the refusal is that the map has no form.
        if let Some((key, value)) = unwritten {
            let reason = match self.spelled_apart(state) {
                Some((java, bedrock)) => {
                    format!("its state map there writes `{java}` with these states as `{bedrock}`")
                }
                None => held_apart(id),
            };
            return Unresolved::outside(java, key, Some(value), StateRefusal::Unmapped { reason });
        }
        let all: Vec<&(String, usize)> = forms.iter().collect();
        StateRefusal::Unmapped {
            reason: several(id, &all),
        }
        .into()
    }

    fn form(
        &self,
        bedrock: &str,
        java: &str,
        family: &Family,
        full: &IndexMap<String, String>,
        given: &IndexMap<String, String>,
    ) -> BedrockForm {
        let states = family.bedrock_states(full);
        let mut dropped = Vec::new();
        let mut rederived = Vec::new();
        let mut kept = Vec::new();
        for key in &family.dropped {
            // INVARIANT(dropped-classified): the loader refuses a dropped key without a row.
            let Some((kind, reason)) = self.index.sensitivity.get(key).and_then(|k| k.row(java))
            else {
                continue;
            };
            let state = || DroppedState {
                key: key.clone(),
                value: full[key].clone(),
                reason: reason.clone(),
            };
            match kind {
                SensitivityKind::MissingState if full[key] != family.defaults[key] => {
                    dropped.push(state());
                }
                SensitivityKind::Derived if given.contains_key(key) => rederived.push(state()),
                SensitivityKind::BlockEntity if full[key] != family.defaults[key] => {
                    kept.push((key.clone(), full[key].clone()));
                }
                SensitivityKind::MissingState
                | SensitivityKind::Derived
                | SensitivityKind::BlockEntity => {}
            }
        }
        BedrockForm {
            id: bedrock.to_owned(),
            states,
            waterlogged: full.get(WATER_LAYER_STATE).is_some_and(|v| v == "true")
                || self.index.in_water.contains(java),
            dropped,
            rederived,
            in_entity: (!kept.is_empty()).then(|| EntityStates {
                kept,
                states: full.clone(),
            }),
        }
    }
}

/// Why [`VersionStates::resolve_here`] has no form for an entry.
enum Unresolved {
    /// A refusal this version's map gives alone.
    Refused(StateRefusal),
    /// A property, at a value when one is given, that none of the families the entry reads as
    /// holds here.
    Outside(Box<Outside>),
}

/// The property of an [`Unresolved::Outside`], on the Java blocks `java`, which another version's
/// map may write; `refusal` when none does.
struct Outside {
    java: Vec<String>,
    key: String,
    value: Option<String>,
    refusal: StateRefusal,
}

impl Unresolved {
    /// The refusal this version's map gives alone.
    fn here(self) -> StateRefusal {
        match self {
            Self::Refused(refusal) => refusal,
            Self::Outside(outside) => outside.refusal,
        }
    }

    /// The [`Self::Outside`] of `key`, at `value` when one is given, on the Java blocks `java`.
    fn outside(java: Vec<String>, key: &str, value: Option<&str>, refusal: StateRefusal) -> Self {
        Self::Outside(Box::new(Outside {
            java,
            key: key.to_owned(),
            value: value.map(str::to_owned),
            refusal,
        }))
    }
}

impl From<StateRefusal> for Unresolved {
    fn from(refusal: StateRefusal) -> Self {
        Self::Refused(refusal)
    }
}

/// Why `id` has no form for states each of whose values a block `id` may read as holds, but no
/// family holds together.
fn held_apart(id: &str) -> String {
    format!(
        "no family of `{id}` there holds these states together, so the pack carries no form for \
         them"
    )
}

/// Why the Java block `id` has no form for states holding `pair`, a property or `key=value` it
/// lacks that only `holders`, other Java blocks written as `id`, hold.
fn held_by_sharers(id: &str, pair: &str, holders: &[&str]) -> String {
    let quoted: Vec<String> = holders.iter().map(|holder| format!("`{holder}`")).collect();
    let quoted: Vec<&str> = quoted.iter().map(String::as_str).collect();
    let held = match quoted.as_slice() {
        [one] => format!("only {one}, written as `{id}` too, has it"),
        // The loader gives every family of a Java block one key set, so a pair the domain holds
        // and the block's own lacks is some sharer's.
        several => format!("only {}, written as `{id}` too, have it", and_list(several)),
    };
    format!(
        "its state map there reads these states as the Java block `{id}`, which has no \
         `{pair}`: {held}"
    )
}

/// Why `id` has no form at a version whose palette refuses the states it maps to.
fn refused(id: &str) -> String {
    format!(
        "its palette does not declare the states GeyserMC maps `{id}` to, so the pack carries no \
         form for them"
    )
}

/// Why `id`, the Bedrock spelling of each Java block in `forms`, has no form for given states.
fn several(id: &str, forms: &[&(String, usize)]) -> String {
    let mut java: Vec<&str> = Vec::with_capacity(forms.len());
    for (name, _) in forms {
        if !java.contains(&name.as_str()) {
            java.push(name);
        }
    }
    format!(
        "`{id}` is {} there, and these states do not say which",
        and_or_list(&java)
    )
}

impl Rule {
    /// Whether the rule looks its value up by the Java property `key`.
    fn reads(&self, key: &str) -> bool {
        match self {
            Self::Constant(_) => false,
            Self::Lookup { reads, .. } => reads.iter().any(|read| read == key),
        }
    }

    /// Each value the rule gives some state of its family.
    fn values(&self) -> impl Iterator<Item = &StateValue> {
        let (constant, looked_up) = match self {
            Self::Constant(value) => (Some(value), None),
            Self::Lookup { map, .. } => (None, Some(map.values())),
        };
        constant.into_iter().chain(looked_up.into_iter().flatten())
    }

    /// The value the rule gives `full`, a whole state of its family's Java block, or `None` where a
    /// lookup maps no value for the combination its reads hold there.
    fn value(&self, full: &IndexMap<String, String>) -> Option<&StateValue> {
        match self {
            Self::Constant(value) => Some(value),
            Self::Lookup { reads, map } => {
                let joined: Vec<&str> = reads.iter().map(|k| full[k].as_str()).collect();
                map.get(&joined.join(","))
            }
        }
    }
}

impl Family {
    /// Every whole state of the Java block the family holds.
    fn full_states(&self) -> Vec<IndexMap<String, String>> {
        let mut states: Vec<IndexMap<String, String>> = vec![IndexMap::new()];
        for (key, held) in &self.java {
            states = states
                .into_iter()
                .flat_map(|state| {
                    held.iter().map(move |value| {
                        let mut next = state.clone();
                        next.insert(key.clone(), value.clone());
                        next
                    })
                })
                .collect();
        }
        states
    }

    /// The Bedrock states the family writes for `full`, a whole state of the Java block it holds.
    fn bedrock_states(&self, full: &IndexMap<String, String>) -> Vec<(String, StateValue)> {
        self.states
            .iter()
            .map(|(name, rule)| {
                // INVARIANT(rules-cover-holds): the loader refuses a lookup that does not map every
                // combination its reads hold, and `full` is one of them.
                let value = rule.value(full).expect("a lookup maps what its reads hold");
                (name.clone(), value.clone())
            })
            .collect()
    }

    /// Whether every property of `full`, a whole state of the Java block, holds a value it holds.
    fn holds(&self, full: &IndexMap<String, String>) -> bool {
        self.java
            .iter()
            .all(|(key, held)| full.get(key).is_some_and(|value| held.contains(value)))
    }

    /// Whether each property of `given`, part of a state, is one it has at a value it holds.
    fn takes(&self, given: &IndexMap<String, String>) -> bool {
        given
            .iter()
            .all(|(key, value)| self.java.get(key).is_some_and(|held| held.contains(value)))
    }

    /// The whole state `given`, part of one it takes, names, or `None` when the family leaves a
    /// property open.
    fn filled(&self, given: &IndexMap<String, String>) -> Option<IndexMap<String, String>> {
        let mut whole = self.whole_states(given);
        (whole.len() == 1).then(|| whole.remove(0))
    }

    /// Each whole state `given`, part of one it takes, may name: each other property at the Java
    /// default where the family holds it, else at each value it holds.
    fn whole_states(&self, given: &IndexMap<String, String>) -> Vec<IndexMap<String, String>> {
        let mut whole = vec![IndexMap::new()];
        for (key, held) in &self.java {
            let values = match (given.get(key), &self.defaults[key]) {
                (Some(value), _) => slice::from_ref(value),
                (None, default) if held.contains(default) => slice::from_ref(default),
                (None, _) => held.as_slice(),
            };
            whole = whole
                .into_iter()
                .flat_map(|state| {
                    values.iter().map(move |value| {
                        let mut state = state.clone();
                        state.insert(key.clone(), value.clone());
                        state
                    })
                })
                .collect();
        }
        whole
    }
}

/// `id`, which no Java block's states answer for, written bare when the entry names no state,
/// else the refusal `reason` gives.
fn bare_or(
    id: &str,
    given: &IndexMap<String, String>,
    reason: String,
) -> Result<BedrockForm, StateRefusal> {
    if given.is_empty() {
        Ok(BedrockForm {
            id: id.to_owned(),
            states: Vec::new(),
            waterlogged: false,
            dropped: Vec::new(),
            rederived: Vec::new(),
            in_entity: None,
        })
    } else {
        Err(StateRefusal::Unmapped { reason })
    }
}

/// `a`, `a and b`, `a, b and c`.
pub(crate) fn and_list(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [init @ .., last] => format!("{} and {last}", init.join(", ")),
    }
}

/// `a`, `a or b`, `a, b or c`, each backticked; past four names, the first three and a count.
fn and_or_list(names: &[&str]) -> String {
    let quoted: Vec<String> = names.iter().map(|n| format!("`{n}`")).collect();
    match quoted.as_slice() {
        [] => String::new(),
        [one] => one.clone(),
        [init @ .., last] if quoted.len() <= 4 => format!("{} or {last}", init.join(", ")),
        _ => format!(
            "{} or {} other Java blocks",
            quoted[..3].join(", "),
            quoted.len() - 3
        ),
    }
}

mod inverse;
#[cfg(test)]
mod tests;

pub(crate) use inverse::MOST_COMBINATIONS;
pub use inverse::{CanonicalSpelling, NoCanonicalSpelling};

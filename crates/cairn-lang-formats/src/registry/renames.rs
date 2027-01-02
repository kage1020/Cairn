//! The renames component of a Java registry pack: how the game respells a block an older release
//! saved, by the `DataVersion` each respelling came in, which an import applies to a file as the
//! game does on loading it (`spec/ecosystem-interop` "Import stamping and pitfalls").

use cairn_lang_core::block_array::BlockState;
use indexmap::IndexMap;
use serde::Deserialize;

use super::data_versions::DataVersionTable;
use crate::block_id::namespaced;

/// The highest `renames.schema_version` this build reads.
pub const SUPPORTED_RENAMES_SCHEMA: u32 = 1;

/// The body of `renames.json`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RenamesCatalog {
    /// The catalog's schema version.
    pub schema_version: u32,
    /// The namespace of every id the catalog names.
    pub namespace: String,
    /// Where the rows came from, for a human reader; the compiler ignores it.
    #[serde(default)]
    pub source: Option<String>,
    /// The oldest `DataVersion` whose files the rows read, since an id older ones hold, such as
    /// `grass`, can name another block.
    pub since: i32,
    /// The rows, oldest first.
    pub rows: Vec<RenameRow>,
}

/// One row of a [`RenamesCatalog`]: blocks the game respells the same way at one `DataVersion`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RenameRow {
    /// The first release that saves the new spelling.
    pub mc_version: String,
    /// The first `DataVersion` that saves it.
    pub data_version: i32,
    /// The ids an older file spells the blocks by.
    pub ids: Vec<String>,
    /// The id every state of them takes, in place of `states`.
    #[serde(default)]
    pub becomes: Option<String>,
    /// The states that change, each read against the block as the file stores it.
    #[serde(default)]
    pub states: Vec<StateChange>,
}

/// One change a [`RenameRow`] makes to a block in some of its states.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StateChange {
    /// The values of the states it applies at.
    pub when: IndexMap<String, String>,
    /// The id the block takes, its own when absent.
    #[serde(default)]
    pub becomes: Option<String>,
    /// The states the block loses.
    #[serde(default)]
    pub drop: Vec<String>,
    /// The states the block takes, with their values.
    #[serde(default)]
    pub set: IndexMap<String, String>,
}

/// The validated rows of a pack, empty for a pack without the component.
#[derive(Debug, Clone, Default)]
pub struct RenameIndex {
    since: i32,
    rows: Vec<Row>,
}

/// One row, its ids in full.
#[derive(Debug, Clone)]
struct Row {
    mc_version: String,
    data_version: i32,
    ids: Vec<String>,
    change: Change,
}

/// What a row does to a block it names.
#[derive(Debug, Clone)]
enum Change {
    /// Every state keeps its values under this id.
    Id(String),
    /// Each of these changes applies where its states hold.
    States(Vec<StateChange>),
}

/// A block as one release first saved it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Renamed<'a> {
    /// The release.
    pub mc_version: &'a str,
    /// The block.
    pub state: BlockState,
}

impl RenameIndex {
    /// An index with no row, for a pack without the component.
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }

    /// Validates `catalog` against the releases `data_versions` lists.
    ///
    /// # Errors
    ///
    /// [`RenamesError`] for the first fault in the catalog.
    pub fn from_catalog(
        catalog: RenamesCatalog,
        data_versions: &DataVersionTable,
    ) -> Result<Self, RenamesError> {
        if catalog.schema_version > SUPPORTED_RENAMES_SCHEMA {
            return Err(RenamesError::UnsupportedSchemaVersion {
                got: catalog.schema_version,
                supported: SUPPORTED_RENAMES_SCHEMA,
            });
        }
        if catalog.rows.is_empty() {
            return Err(RenamesError::NoRows);
        }
        let full = |id: &str| namespaced(&catalog.namespace, id);
        let mut last = catalog.since;
        let mut rows = Vec::with_capacity(catalog.rows.len());
        for (index, row) in catalog.rows.into_iter().enumerate() {
            if row.data_version < last {
                return Err(RenamesError::OutOfOrder { index, after: last });
            }
            last = row.data_version;
            let release = data_versions
                .versions
                .iter()
                .find(|release| release.data_version >= row.data_version);
            if release.is_none_or(|release| release.mc_version != row.mc_version) {
                return Err(RenamesError::Misplaced {
                    index,
                    mc_version: row.mc_version,
                    data_version: row.data_version,
                });
            }
            let change = match (row.becomes, row.states.as_slice()) {
                (Some(id), []) => Change::Id(full(&id)),
                (None, [_, ..]) => Change::States(
                    row.states
                        .into_iter()
                        .map(|change| StateChange {
                            becomes: change.becomes.as_deref().map(full),
                            ..change
                        })
                        .collect(),
                ),
                _ => return Err(RenamesError::OneChange { index }),
            };
            if row.ids.is_empty() {
                return Err(RenamesError::NoBlock { index });
            }
            rows.push(Row {
                mc_version: row.mc_version,
                data_version: row.data_version,
                ids: row.ids.iter().map(|id| full(id)).collect(),
                change,
            });
        }
        Ok(Self {
            since: catalog.since,
            rows,
        })
    }

    /// Each spelling the block `state` of a file saved at `saved` took on the way to
    /// `data_version`, oldest first; empty when the file's is still current there.
    #[must_use]
    pub fn renamed(&self, state: &BlockState, saved: i32, data_version: i32) -> Vec<Renamed<'_>> {
        let mut steps: Vec<Renamed<'_>> = Vec::new();
        if saved < self.since {
            return steps;
        }
        for row in &self.rows {
            if row.data_version <= saved || row.data_version > data_version {
                continue;
            }
            let spelled = steps.last().map_or(state, |step| &step.state);
            if let Some(state) = row.renamed(spelled) {
                steps.push(Renamed {
                    mc_version: &row.mc_version,
                    state,
                });
            }
        }
        steps
    }
}

impl Row {
    /// `state` as the row respells it, `None` when it leaves it alone.
    fn renamed(&self, state: &BlockState) -> Option<BlockState> {
        if !self.ids.contains(&state.id) {
            return None;
        }
        let changes = match &self.change {
            Change::Id(id) => {
                return Some(BlockState {
                    id: id.clone(),
                    properties: state.properties.clone(),
                });
            }
            Change::States(changes) => changes,
        };
        let holds = |change: &&StateChange| {
            change
                .when
                .iter()
                .all(|(key, value)| state.properties.get(key) == Some(value))
        };
        let mut renamed = state.clone();
        for change in changes.iter().filter(holds) {
            if let Some(id) = &change.becomes {
                renamed.id.clone_from(id);
            }
            renamed
                .properties
                .retain(|key, _| !change.drop.contains(key));
            renamed.properties.extend(change.set.clone());
        }
        (renamed != *state).then_some(renamed)
    }
}

/// Why a `renames` component does not validate.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[non_exhaustive]
pub enum RenamesError {
    /// The component's `schema_version` is newer than this build reads.
    #[error(
        "unsupported registry pack renames schema_version {got}; this Cairn supports up to {supported}"
    )]
    UnsupportedSchemaVersion {
        /// The declared version.
        got: u32,
        /// The highest version this build reads.
        supported: u32,
    },
    /// The component has no rows; a pack without renames names no `renames` file.
    #[error("registry pack `renames` has no rows; a pack without renames names no `renames` file")]
    NoRows,
    /// A row is older than the row before it, or than `since`.
    #[error(
        "registry pack `renames` `rows[{index}]` comes before DataVersion {after}, the one before \
         it or `since`; rows go oldest first"
    )]
    OutOfOrder {
        /// The row's place in `rows`, from 0.
        index: usize,
        /// The `DataVersion` it has to follow.
        after: i32,
    },
    /// A row's `mc_version` is not the first release `data_versions` lists at or after its
    /// `data_version`.
    #[error(
        "registry pack `renames` `rows[{index}]` gives DataVersion {data_version} to \
         `{mc_version}`, which is not the first release at or after it in `data_versions`"
    )]
    Misplaced {
        /// The row's place in `rows`, from 0.
        index: usize,
        /// The release the row names.
        mc_version: String,
        /// Its `data_version`.
        data_version: i32,
    },
    /// A row gives both `becomes` and `states`, or neither.
    #[error("registry pack `renames` `rows[{index}]` needs either `becomes` or `states`")]
    OneChange {
        /// The row's place in `rows`, from 0.
        index: usize,
    },
    /// A row names no block.
    #[error("registry pack `renames` `rows[{index}]` names no block")]
    NoBlock {
        /// The row's place in `rows`, from 0.
        index: usize,
    },
}

#[cfg(test)]
mod tests;

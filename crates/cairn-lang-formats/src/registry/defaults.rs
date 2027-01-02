//! The `defaults` component of a Java registry pack: each block's default state per version, the
//! value the game builds for a property a structure's palette entry leaves out
//! (`spec/versioning-editions` "Backend = data tables"), which `cairn diff-blocks` reads such a
//! property at and lowering reads a block's `waterlogged` and leaves' `persistent` at
//! (`spec/blockstate` "`waterlogged`" and "Leaves that stay").

use indexmap::IndexMap;
use serde::Deserialize;

use crate::block_id::namespaced;

/// The highest `defaults.schema_version` this build reads.
pub const SUPPORTED_DEFAULTS_SCHEMA: u32 = 1;

/// The body of `defaults.json`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DefaultsCatalog {
    /// The catalog's schema version.
    pub schema_version: u32,
    /// The namespace of every id the catalog names.
    pub namespace: String,
    /// The rows, each with the versions and blocks it describes.
    pub rows: Vec<DefaultRow>,
}

/// One row of [`DefaultsCatalog::rows`]: blocks that share one default state at some versions.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DefaultRow {
    /// The versions the row describes.
    pub mc_versions: Vec<String>,
    /// The canonical ids of the blocks it describes.
    pub ids: Vec<String>,
    /// Each state property of those blocks, with the value their default state holds.
    pub defaults: IndexMap<String, String>,
}

/// Why a `defaults` component does not validate.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[non_exhaustive]
pub enum DefaultsError {
    /// The component's `schema_version` is newer than this build reads.
    #[error(
        "unsupported registry pack defaults schema_version {got}; this Cairn supports up to {supported}"
    )]
    UnsupportedSchemaVersion {
        /// The declared version.
        got: u32,
        /// The highest version this build reads.
        supported: u32,
    },
    /// The component has no rows; a pack without default states names no `defaults` file.
    #[error(
        "registry pack `defaults` has no rows; a pack without default states names no `defaults` \
         file"
    )]
    NoRows,
    /// A row names no block, no version or no property, and so describes nothing.
    #[error("registry pack `defaults` `rows[{index}]` names no {missing}, so it describes nothing")]
    EmptyRow {
        /// The row's place in `rows`, from 0.
        index: usize,
        /// `"block"`, `"version"` or `"property"`.
        missing: &'static str,
    },
    /// One version describes one block twice, in two rows or twice in one.
    #[error("registry pack `defaults` describes `{id}` twice at `{mc_version}`")]
    DuplicateId {
        /// The version.
        mc_version: String,
        /// The id.
        id: String,
    },
}

/// The validated default states of a pack, empty for a pack without the component.
#[derive(Debug, Clone, Default)]
pub struct DefaultIndex {
    /// Each row's default state.
    rows: Vec<IndexMap<String, String>>,
    /// Per version, each id to its row, in the order the component names them.
    by_version: IndexMap<String, IndexMap<String, usize>>,
}

impl DefaultIndex {
    /// An index with no table, for a pack without the component.
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }

    /// Validate `catalog` into an index.
    ///
    /// # Errors
    ///
    /// [`DefaultsError`] when the schema is too new, the catalog has no rows, a row is empty, or
    /// one version describes one block twice.
    pub fn from_catalog(catalog: DefaultsCatalog) -> Result<Self, DefaultsError> {
        if catalog.schema_version > SUPPORTED_DEFAULTS_SCHEMA {
            return Err(DefaultsError::UnsupportedSchemaVersion {
                got: catalog.schema_version,
                supported: SUPPORTED_DEFAULTS_SCHEMA,
            });
        }
        if catalog.rows.is_empty() {
            return Err(DefaultsError::NoRows);
        }
        let mut index = Self::default();
        for (at, row) in catalog.rows.into_iter().enumerate() {
            let missing = if row.ids.is_empty() {
                Some("block")
            } else if row.mc_versions.is_empty() {
                Some("version")
            } else if row.defaults.is_empty() {
                Some("property")
            } else {
                None
            };
            if let Some(missing) = missing {
                return Err(DefaultsError::EmptyRow { index: at, missing });
            }
            for version in &row.mc_versions {
                let ids = index.by_version.entry(version.clone()).or_default();
                for id in &row.ids {
                    let id = namespaced(&catalog.namespace, id);
                    if ids.insert(id.clone(), at).is_some() {
                        return Err(DefaultsError::DuplicateId {
                            mc_version: version.clone(),
                            id,
                        });
                    }
                }
            }
            index.rows.push(row.defaults);
        }
        Ok(index)
    }

    /// Whether the pack carries no default states.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.by_version.is_empty()
    }

    /// The versions the tables describe, in the order the component first names them.
    pub fn versions(&self) -> impl Iterator<Item = &str> {
        self.by_version.keys().map(String::as_str)
    }

    /// The blocks `mc_version`'s table gives a default state, each with that state, or `None`
    /// when there is no table for it.
    pub fn states_at(
        &self,
        mc_version: &str,
    ) -> Option<impl Iterator<Item = (&str, &IndexMap<String, String>)>> {
        let table = self.by_version.get(mc_version)?;
        Some(table.iter().map(|(id, &at)| (id.as_str(), &self.rows[at])))
    }

    /// The default state of the canonical block `id` at `mc_version`, each of its properties with
    /// its value; `None` when the version's table gives it none, or there is no table.
    #[must_use]
    pub fn default_state(&self, mc_version: &str, id: &str) -> Option<&IndexMap<String, String>> {
        let &at = self.by_version.get(mc_version)?.get(id)?;
        Some(&self.rows[at])
    }
}

#[cfg(test)]
mod tests;

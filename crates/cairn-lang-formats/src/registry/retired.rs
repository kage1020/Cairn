//! The table of retired spellings: ids releases older than any target used and no version of
//! either edition declares, such as `grass`, each with the ids the blocks it named go by since
//! (`spec/versioning-editions` "Which registry an unknown ID is unknown to"). One table serves both
//! editions, and it only answers a refused id, so no hash covers it.

use cairn_lang_core::Edition;
use indexmap::IndexMap;
use serde::Deserialize;

use super::blocks::BlocksIndex;
use crate::block_id::namespaced;

/// The highest `retired.schema_version` this build reads.
pub const SUPPORTED_RETIRED_SCHEMA: u32 = 1;

/// The body of `retired.json`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RetiredCatalog {
    /// The catalog's schema version.
    pub schema_version: u32,
    /// The namespace of every id the catalog names without one.
    pub namespace: String,
    /// Each family's members, which a spelling holding the family's name in braces stands for one
    /// by one: `{color}_wool`.
    #[serde(default)]
    pub families: IndexMap<String, Vec<String>>,
    /// The retired ids.
    pub retired: Vec<RetiredRow>,
}

/// One row of [`RetiredCatalog::retired`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RetiredRow {
    /// The retired id.
    pub id: String,
    /// The ids of the blocks it named, in either edition's spelling, in the order an answer lists
    /// them.
    pub spellings: Vec<String>,
}

/// Validated retired spellings, ready for lookup.
#[derive(Debug, Clone)]
pub struct RetiredIndex {
    /// Each retired id's spellings, all namespaced.
    by_id: IndexMap<String, Vec<String>>,
}

impl RetiredIndex {
    /// Validates `catalog` against the block tables of each edition's pack.
    ///
    /// # Errors
    ///
    /// [`RetiredError`] for the first fault in the catalog.
    pub fn from_catalog(
        catalog: RetiredCatalog,
        tables: [(Edition, &BlocksIndex); 2],
    ) -> Result<Self, RetiredError> {
        if catalog.schema_version > SUPPORTED_RETIRED_SCHEMA {
            return Err(RetiredError::UnsupportedSchemaVersion {
                got: catalog.schema_version,
                supported: SUPPORTED_RETIRED_SCHEMA,
            });
        }
        let namespace = catalog.namespace.as_str();
        let mut by_id: IndexMap<String, Vec<String>> =
            IndexMap::with_capacity(catalog.retired.len());
        for row in catalog.retired {
            let id = namespaced(namespace, &row.id);
            if let Some((edition, version)) = tables
                .iter()
                .find_map(|(edition, blocks)| Some((*edition, blocks.since(&id)?)))
            {
                return Err(RetiredError::Declared {
                    id,
                    edition,
                    version: version.to_owned(),
                });
            }
            let mut spellings = Vec::new();
            for written in &row.spellings {
                for spelling in members(&catalog.families, written)? {
                    let spelling = namespaced(namespace, &spelling);
                    if !tables
                        .iter()
                        .any(|(_, blocks)| blocks.since(&spelling).is_some())
                    {
                        return Err(RetiredError::UndeclaredSpelling { id, spelling });
                    }
                    spellings.push(spelling);
                }
            }
            if spellings.is_empty() {
                return Err(RetiredError::NoSpelling { id });
            }
            if by_id.insert(id.clone(), spellings).is_some() {
                return Err(RetiredError::DuplicateId { id });
            }
        }
        Ok(Self { by_id })
    }

    /// The ids of the blocks `id` named, in declared order; `None` when `id` is not retired.
    #[must_use]
    pub fn spellings_of(&self, id: &str) -> Option<&[String]> {
        self.by_id.get(id).map(Vec::as_slice)
    }

    /// Every retired id, in declared order.
    pub fn ids(&self) -> impl Iterator<Item = &str> {
        self.by_id.keys().map(String::as_str)
    }
}

/// The spellings `written` stands for: one for each member of the family it names in braces, or
/// itself.
///
/// # Errors
///
/// [`RetiredError::UnknownFamily`] when `families` has none by that name.
fn members(
    families: &IndexMap<String, Vec<String>>,
    written: &str,
) -> Result<Vec<String>, RetiredError> {
    let Some((head, (family, tail))) = written
        .split_once('{')
        .and_then(|(head, rest)| Some((head, rest.split_once('}')?)))
    else {
        return Ok(vec![written.to_owned()]);
    };
    let Some(members) = families.get(family) else {
        return Err(RetiredError::UnknownFamily {
            family: family.to_owned(),
        });
    };
    Ok(members
        .iter()
        .map(|member| format!("{head}{member}{tail}"))
        .collect())
}

/// Why a table of retired spellings does not load.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[non_exhaustive]
pub enum RetiredError {
    /// The text is not the table's JSON.
    #[error("the retired spellings do not parse: {message}")]
    Parse {
        /// The parser's message.
        message: String,
    },
    /// The table's `schema_version` is newer than this build reads.
    #[error(
        "unsupported retired spellings schema_version {got}; this Cairn supports up to {supported}"
    )]
    UnsupportedSchemaVersion {
        /// The declared version.
        got: u32,
        /// The highest version this build reads.
        supported: u32,
    },
    /// A spelling names a family the table does not define.
    #[error("the retired spellings define no family `{family}`")]
    UnknownFamily {
        /// The name in braces.
        family: String,
    },
    /// A target declares the id, so it is not retired.
    #[error("the retired spellings list `{id}`, which {edition} {version} declares")]
    Declared {
        /// The id, namespaced.
        id: String,
        /// The edition declaring it.
        edition: Edition,
        /// The first version declaring it.
        version: String,
    },
    /// No version of either edition declares a spelling, so it never answers.
    #[error("the retired spelling `{id}` is answered with `{spelling}`, which no version declares")]
    UndeclaredSpelling {
        /// The retired id, namespaced.
        id: String,
        /// The spelling, namespaced.
        spelling: String,
    },
    /// A row names no block.
    #[error("the retired spelling `{id}` names no block")]
    NoSpelling {
        /// The retired id, namespaced.
        id: String,
    },
    /// Two rows list one id.
    #[error("the retired spellings list `{id}` twice")]
    DuplicateId {
        /// The id, namespaced.
        id: String,
    },
}

#[cfg(test)]
mod tests;

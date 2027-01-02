//! The `pack.json` manifest of a registry pack.

use cairn_lang_core::Edition;
use serde::Deserialize;
use serde::de::IgnoredAny;

/// The body of `pack.json`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(from = "ManifestFile")]
pub struct PackManifest {
    /// The manifest's schema version.
    pub schema_version: u32,
    /// The edition the pack targets.
    pub edition: Edition,
    /// The pack's name, shown in error messages.
    pub name: String,
    /// A description the compiler does not read.
    pub description: String,
    /// The component files.
    pub files: PackFiles,
}

/// The keys `pack.json` holds.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ManifestFile {
    schema_version: u32,
    edition: Edition,
    name: String,
    description: String,
    files: PackFiles,
    /// The game files each table came from, as `.github/scripts/extract_registry.py` records them.
    #[serde(default, rename = "extracted")]
    _extracted: Option<IgnoredAny>,
}

impl From<ManifestFile> for PackManifest {
    fn from(file: ManifestFile) -> Self {
        Self {
            schema_version: file.schema_version,
            edition: file.edition,
            name: file.name,
            description: file.description,
            files: file.files,
        }
    }
}

/// The component files of a pack; all but `data_versions` are optional, so older packs still load.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct PackFiles {
    /// The `data_versions` file, relative to the pack.
    pub data_versions: String,
    /// The `materials` file.
    #[serde(default)]
    pub materials: Option<String>,
    /// The `blocks` file; without it, every id passes as known.
    #[serde(default)]
    pub blocks: Option<String>,
    /// The `aliases` file; without it, an `E_UNKNOWN_ID` offers only the typo search.
    #[serde(default)]
    pub aliases: Option<String>,
    /// The `absent` file; without it, no block is reported as `E_PARITY_UNSUPPORTED`.
    #[serde(default)]
    pub absent: Option<String>,
    /// The `meanings` file; without it, no meaning token names a block.
    #[serde(default)]
    pub meanings: Option<String>,
    /// The `states` file, named with `sensitivity` or not at all.
    #[serde(default)]
    pub states: Option<String>,
    /// The `sensitivity` file.
    #[serde(default)]
    pub sensitivity: Option<String>,
    /// The `connections` file; without it, lowering derives no connection state.
    #[serde(default)]
    pub connections: Option<String>,
    /// The `conductors` file; without it, coupling takes any floor block to pass power to the
    /// component over it, and the update-order check any block but air, a sensor, a piston and a
    /// door.
    #[serde(default)]
    pub conductors: Option<String>,
    /// The `paintings` file; without it, a painting's `variant=` is not checked and it hangs as
    /// one cell.
    #[serde(default)]
    pub paintings: Option<String>,
    /// The `defaults` file, which only a Java pack names; without it,
    /// [`PackView::default_state`](crate::registry::PackView::default_state) gives no block a
    /// default state.
    #[serde(default)]
    pub defaults: Option<String>,
    /// The `renames` file, which only a Java pack names; without it, an import reads every file's
    /// blocks by the ids and states it stores.
    #[serde(default)]
    pub renames: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_roundtrip() {
        let src = r#"{
            "schema_version": 1,
            "edition": "java",
            "name": "cairn-builtin-java",
            "description": "test",
            "files": { "data_versions": "data_versions.json" }
        }"#;
        let m: PackManifest = serde_json::from_str(src).expect("deserialise manifest");
        assert_eq!(m.schema_version, 1);
        assert_eq!(m.edition, Edition::Java);
        assert_eq!(m.name, "cairn-builtin-java");
        assert_eq!(m.files.data_versions, "data_versions.json");
        assert!(m.files.materials.is_none(), "materials defaults to None");
        assert!(m.files.blocks.is_none(), "blocks defaults to None");
        assert!(m.files.aliases.is_none(), "aliases defaults to None");
    }

    #[test]
    fn manifest_with_blocks_component_roundtrips() {
        let src = r#"{
            "schema_version": 1,
            "edition": "bedrock",
            "name": "cairn-builtin-bedrock",
            "description": "test",
            "files": {
                "data_versions": "data_versions.json",
                "blocks": "blocks.json"
            }
        }"#;
        let m: PackManifest = serde_json::from_str(src).expect("deserialise manifest");
        assert_eq!(m.files.blocks.as_deref(), Some("blocks.json"));
    }

    #[test]
    fn manifest_with_aliases_component_roundtrips() {
        let src = r#"{
            "schema_version": 1,
            "edition": "bedrock",
            "name": "cairn-builtin-bedrock",
            "description": "test",
            "files": {
                "data_versions": "data_versions.json",
                "blocks": "blocks.json",
                "aliases": "aliases.json"
            }
        }"#;
        let m: PackManifest = serde_json::from_str(src).expect("deserialise manifest");
        assert_eq!(m.files.aliases.as_deref(), Some("aliases.json"));
    }

    #[test]
    fn manifest_with_materials_component_roundtrips() {
        let src = r#"{
            "schema_version": 1,
            "edition": "java",
            "name": "cairn-builtin-java",
            "description": "test",
            "files": {
                "data_versions": "data_versions.json",
                "materials": "materials.json"
            }
        }"#;
        let m: PackManifest = serde_json::from_str(src).expect("deserialise manifest");
        assert_eq!(m.files.materials.as_deref(), Some("materials.json"));
    }

    #[test]
    fn manifest_rejects_unknown_edition() {
        let src = r#"{
            "schema_version": 1,
            "edition": "windows",
            "name": "x",
            "description": "x",
            "files": { "data_versions": "x" }
        }"#;
        let err = serde_json::from_str::<PackManifest>(src).expect_err("unknown edition");
        assert!(err.to_string().contains("windows"));
    }
}

//! The lockfile's YAML schema. Fields are written in declaration order, which matches the
//! sample in `spec/versioning-editions` "Provenance and lock".

mod value;

use serde::{Deserialize, Serialize};

use super::hash::HashHex;
use crate::edition::Edition;
use crate::ids::{IdError, PlaceId, PortId, SiteName, WalkwayEndpoint};
use crate::lex::{is_ident, is_word};
use crate::yaml_value::{from_untagged_str, mark_tags};
pub use value::unrecordable_label_char;
use value::{
    block_id, data_version, dims, flag, identifier, name, origin, release_version, schema_revision,
    text, unchecked_name, version_label,
};

/// The lockfile schema this build reads and writes; a document without the field is version 1.
pub const LOCK_SCHEMA_VERSION: u32 = 1;

/// The literal `1`, not [`LOCK_SCHEMA_VERSION`]: an unversioned document stays version 1 forever.
fn assume_unversioned_schema() -> u32 {
    1
}

/// The version alone, read before `deny_unknown_fields` can call a newer format malformed.
#[derive(Deserialize)]
#[serde(expecting = "a lockfile document")]
struct SchemaVersionProbe {
    #[serde(
        default = "assume_unversioned_schema",
        deserialize_with = "schema_revision"
    )]
    lock_schema_version: u32,
}

/// The schema revision `body` declares, whatever else it contains.
pub(super) fn declared_schema_version(body: &str) -> Result<u32, serde_norway::Error> {
    let probe: SchemaVersionProbe = serde_norway::from_str(&mark_tags(body))?;
    Ok(probe.lock_schema_version)
}

/// What a lockfile valid but for an identifier the current rule refuses says about its build.
#[derive(Debug, Clone, PartialEq)]
pub struct RefusedIdentifierLock {
    /// The first refused identifier in field order, which need not be document order.
    pub error: IdError,
    /// sha256 over the raw `.crn` bytes the lock was written for.
    pub source_hash: HashHex,
    /// The Cairn release that wrote the lock.
    pub cairn_version: String,
    /// The target the lock records.
    pub target: LockTarget,
    /// The lock's `verified` field.
    pub verified: bool,
    /// The members the lock flagged as version-sensitive.
    pub member_version_sensitivity: Vec<MemberSensitivity>,
}

/// [`Lockfile`] with its nine identifier fields read as plain strings and nothing else loosened.
/// The tests' `mirror` stops compiling until a field added to a strict struct is added here.
#[derive(Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, expecting = "a lockfile document")]
struct LockfileProbe {
    #[serde(
        default = "assume_unversioned_schema",
        deserialize_with = "schema_revision"
    )]
    lock_schema_version: u32,
    source_hash: HashHex,
    #[serde(deserialize_with = "release_version")]
    cairn_version: String,
    target: LockTarget,
    inputs: LockInputs,
    resolved_ir_hash: HashHex,
    #[serde(deserialize_with = "flag")]
    verified: bool,
    member_version_sensitivity: Vec<MemberSensitivity>,
    #[serde(default)]
    placements: Vec<PlacementProbe>,
    #[serde(default)]
    walkways: Vec<WalkwayProbe>,
}

/// [`LockPlacement`], with `site`, `id`, `def` and `theme` read as plain strings.
#[derive(Debug, PartialEq, Deserialize)]
#[serde(
    deny_unknown_fields,
    expecting = "a mapping with `site`, `id`, `def`, `theme`, `origin` and `dims`"
)]
struct PlacementProbe {
    #[serde(deserialize_with = "identifier")]
    site: String,
    #[serde(deserialize_with = "identifier")]
    id: String,
    #[serde(deserialize_with = "unchecked_name")]
    def: String,
    #[serde(deserialize_with = "unchecked_name")]
    theme: String,
    #[serde(deserialize_with = "origin")]
    origin: [i32; 3],
    #[serde(deserialize_with = "dims")]
    dims: [u32; 3],
}

/// [`LockWalkway`], with `site` and both endpoints read as plain strings.
#[derive(Debug, PartialEq, Deserialize)]
#[serde(
    deny_unknown_fields,
    expecting = "a mapping with `site`, `from`, `to`, `path_material`, `origin` and `dims`"
)]
struct WalkwayProbe {
    #[serde(deserialize_with = "identifier")]
    site: String,
    from: EndpointProbe,
    to: EndpointProbe,
    #[serde(deserialize_with = "block_id")]
    path_material: String,
    #[serde(deserialize_with = "origin")]
    origin: [i32; 3],
    #[serde(deserialize_with = "dims")]
    dims: [u32; 3],
}

/// [`WalkwayEndpoint`], with both halves read as plain strings.
#[derive(Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, expecting = "a mapping with `place` and `port`")]
struct EndpointProbe {
    #[serde(deserialize_with = "identifier")]
    place: String,
    #[serde(deserialize_with = "identifier")]
    port: String,
}

/// Checks a `def` or theme name, which a source spells as one identifier.
fn check_name(name: &str) -> Result<(), IdError> {
    if is_ident(name) {
        return Ok(());
    }
    if is_word(name) {
        return Err(IdError::Boolean {
            ident: name.to_owned(),
        });
    }
    let foreign = name
        .chars()
        .find(|c| !c.is_ascii_alphanumeric() && *c != '_');
    // Without a foreign character, a word is broken by the digit it opens with.
    match foreign.or_else(|| name.chars().next()) {
        Some(ch) => Err(IdError::ForbiddenChar {
            ident: name.to_owned(),
            ch,
        }),
        None => Err(IdError::Empty),
    }
}

/// The first identifier the rule refuses, in field order, with what the rest of `body` records;
/// the caller gates the schema version.
pub(super) fn refused_identifier(
    body: &str,
) -> Result<Option<RefusedIdentifierLock>, serde_norway::Error> {
    let probe: LockfileProbe = from_untagged_str(body)?;
    let placements = probe.placements.iter().flat_map(|p| {
        [
            SiteName::new(p.site.as_str()).err(),
            PlaceId::new(p.id.as_str()).err(),
            check_name(&p.def).err(),
            check_name(&p.theme).err(),
        ]
    });
    let walkways = probe.walkways.iter().flat_map(|w| {
        [
            SiteName::new(w.site.as_str()).err(),
            PlaceId::new(w.from.place.as_str()).err(),
            PortId::new(w.from.port.as_str()).err(),
            PlaceId::new(w.to.place.as_str()).err(),
            PortId::new(w.to.port.as_str()).err(),
        ]
    });
    let Some(error) = placements.chain(walkways).flatten().next() else {
        return Ok(None);
    };
    Ok(Some(RefusedIdentifierLock {
        error,
        source_hash: probe.source_hash,
        cairn_version: probe.cairn_version,
        target: probe.target,
        verified: probe.verified,
        member_version_sensitivity: probe.member_version_sensitivity,
    }))
}

/// The whole lockfile document.
///
/// It and every type it nests deny unknown fields, so a tampered document cannot read as verified.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, expecting = "a lockfile document")]
pub struct Lockfile {
    /// Schema revision, first so a reader can check it before the rest.
    #[serde(
        default = "assume_unversioned_schema",
        deserialize_with = "schema_revision"
    )]
    pub lock_schema_version: u32,
    /// sha256 over the raw `.crn` bytes.
    pub source_hash: HashHex,
    /// The Cairn release `CalVer` that produced the lockfile.
    #[serde(deserialize_with = "release_version")]
    pub cairn_version: String,
    /// Target edition, Minecraft version and data version.
    pub target: LockTarget,
    /// Registry and catalog input hashes, zero while those inputs are not hashed.
    pub inputs: LockInputs,
    /// sha256 over the lowered block-array IR.
    pub resolved_ir_hash: HashHex,
    /// `true` for a successful build.
    #[serde(deserialize_with = "flag")]
    pub verified: bool,
    /// Members whose meaning may drift across a Minecraft version bump.
    pub member_version_sensitivity: Vec<MemberSensitivity>,
    /// Resolved coordinates per `place` row; omitted when the source has no `site` block.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub placements: Vec<LockPlacement>,
    /// Resolved walkway per `connect` row; omitted when the source has none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub walkways: Vec<LockWalkway>,
}

/// One `place` row resolved into absolute world-space coordinates.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    deny_unknown_fields,
    expecting = "a mapping with `site`, `id`, `def`, `theme`, `origin` and `dims`"
)]
pub struct LockPlacement {
    /// The `site` name, without the `site::` key prefix.
    pub site: SiteName,
    /// `place id=` value.
    pub id: PlaceId,
    /// `place use=` target.
    #[serde(deserialize_with = "name")]
    pub def: String,
    /// The theme bound, which under an `--edition` pin can be a variant of the `theme=` name.
    #[serde(deserialize_with = "name")]
    pub theme: String,
    /// Absolute `(x, y, z)` origin in world voxels.
    #[serde(deserialize_with = "origin")]
    pub origin: [i32; 3],
    /// Voxel extents of the placement's block array, roof `overhang=` included.
    #[serde(deserialize_with = "dims")]
    pub dims: [u32; 3],
}

/// One `connect` row resolved into a walkway strip's world-space origin, dims and path material.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    deny_unknown_fields,
    expecting = "a mapping with `site`, `from`, `to`, `path_material`, `origin` and `dims`"
)]
pub struct LockWalkway {
    /// The `site` name, without the `site::` key prefix.
    pub site: SiteName,
    /// `from` endpoint.
    pub from: WalkwayEndpoint,
    /// `to` endpoint.
    pub to: WalkwayEndpoint,
    /// Canonical id of the path material, e.g. `minecraft:gravel`.
    #[serde(deserialize_with = "block_id")]
    pub path_material: String,
    /// Absolute `(x, y, z)` origin in world voxels.
    #[serde(deserialize_with = "origin")]
    pub origin: [i32; 3],
    /// Voxel extents of the walkway block array.
    #[serde(deserialize_with = "dims")]
    pub dims: [u32; 3],
}

/// `(edition, mc_version, data_version)` triple.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    deny_unknown_fields,
    expecting = "a mapping with `edition`, `mc_version` and `data_version`"
)]
pub struct LockTarget {
    /// Backend edition.
    pub edition: Edition,
    /// Human-facing Minecraft version, e.g. `"1.21.4"`.
    #[serde(deserialize_with = "version_label")]
    pub mc_version: String,
    /// Java `DataVersion`, or Bedrock block-palette `version`.
    #[serde(deserialize_with = "data_version")]
    pub data_version: i32,
}

/// External-input hashes the build depends on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    deny_unknown_fields,
    expecting = "a mapping with `registry_pack_hash` and `constraint_catalog_hash`"
)]
pub struct LockInputs {
    /// sha256 of the registry pack that resolved the ids.
    pub registry_pack_hash: HashHex,
    /// sha256 of the constraint catalog.
    pub constraint_catalog_hash: HashHex,
}

impl LockInputs {
    /// All-zero inputs.
    #[must_use]
    pub fn zero() -> Self {
        Self {
            registry_pack_hash: HashHex::zero(),
            constraint_catalog_hash: HashHex::zero(),
        }
    }
}

/// Member id flagged as sensitive to a Minecraft version boundary.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, expecting = "a mapping with `id` and `reason`")]
pub struct MemberSensitivity {
    /// The member's `id=`, or its keyword when it has none.
    #[serde(deserialize_with = "text")]
    pub id: String,
    /// The catalog's reason and the boundary version, as `<reason> at <version>`.
    #[serde(deserialize_with = "text")]
    pub reason: String,
}

#[cfg(test)]
mod tests;

//! Registry packs: the JSON files of `DataVersion`s, materials, block ids, aliases, absences,
//! meanings, state maps, connection tables, conductor tables and default states a compile depends
//! on, and the constraint catalog beside them, each hashed into the lockfile so a build is
//! reproducible; and the retired spellings, which only answer a refused id.

pub mod absent;
pub mod aliases;
pub mod blocks;
pub mod conductors;
pub mod connections;
pub mod constraints;
pub mod data_versions;
pub mod defaults;
pub mod hash;
mod held;
pub mod load;
pub mod manifest;
pub mod materials;
pub mod meanings;
pub mod paintings;
mod respelled;
pub mod retired;
pub mod states;

pub use absent::{AbsentCatalog, AbsentEntry, AbsentError, AbsentIndex, SUPPORTED_ABSENT_SCHEMA};
pub use aliases::{AliasCatalog, AliasError, AliasGroup, AliasIndex, SUPPORTED_ALIASES_SCHEMA};
pub use blocks::{
    BlockEntries, BlockStates, BlocksBase, BlocksCatalog, BlocksDiff, BlocksError, BlocksIndex,
    SUPPORTED_BLOCKS_SCHEMA, StateValue,
};
pub use conductors::{
    ConductorIndex, ConductorRow, ConductorsCatalog, ConductorsError, ConductsLookup,
    SUPPORTED_CONDUCTORS_SCHEMA,
};
pub use connections::{
    ByState, ConnectionIndex, ConnectionKind, ConnectionRow, ConnectionsCatalog, ConnectionsError,
    SUPPORTED_CONNECTIONS_SCHEMA, StateLookup,
};
pub use constraints::{
    AttachmentRow, Boundary, CenterRow, ConstraintIndex, ConstraintsCatalog, ConstraintsError,
    EntityAabbRow, EntityBox, GravityRow, HangsBy, SUPPORTED_CONSTRAINTS_SCHEMA, SensitivityRow,
    SupportRow,
};
pub use data_versions::{DataVersionEntry, DataVersionTable};
pub use defaults::{
    DefaultIndex, DefaultRow, DefaultsCatalog, DefaultsError, SUPPORTED_DEFAULTS_SCHEMA,
};
pub use hash::pack_hash;
pub use load::{
    BuiltinEditions, PackSource, PackView, RegistryError, RegistryPack, Respelling,
    SUPPORTED_DATA_VERSIONS_SCHEMA, SUPPORTED_MANIFEST_SCHEMA, builtin_constraints, builtin_pack,
    builtin_retired, builtin_version_tables, builtin_view, load_builtin_constraints,
    load_builtin_pack, load_builtin_retired, load_from_dir, parse_constraints, parse_retired,
};
pub use manifest::{PackFiles, PackManifest};
pub use paintings::{
    MAX_PAINTING_SIDE, Painting, PaintingIndex, PaintingRow, PaintingTable, PaintingsCatalog,
    PaintingsError, SUPPORTED_PAINTINGS_SCHEMA,
};
pub use retired::{
    RetiredCatalog, RetiredError, RetiredIndex, RetiredRow, SUPPORTED_RETIRED_SCHEMA,
};
pub use states::{
    BedrockForm, CanonicalSpelling, DroppedState, EntityStates, NoCanonicalSpelling,
    SUPPORTED_SENSITIVITY_SCHEMA, SUPPORTED_STATES_SCHEMA, SensitivityCatalog, SensitivityKind,
    StateMapIndex, StateRefusal, StatesCatalog, StatesError, VersionStates,
};

pub(crate) use respelled::{Respelled, respelled_at};

pub use materials::{
    MaterialEntry, MaterialsCatalog, MaterialsError, MaterialsIndex, SUPPORTED_MATERIALS_SCHEMA,
};
pub use meanings::{
    MeaningIndex, MeaningRow, MeaningsCatalog, MeaningsError, SUPPORTED_MEANINGS_SCHEMA,
};

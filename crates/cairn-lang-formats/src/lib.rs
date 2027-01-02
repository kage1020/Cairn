//! This crate's Rust API is in the
//! [Internal tier](https://cairn.kage1020.com/spec/compatibility/#internal) and carries no
//! promise: any release may change it.
//!
//! Java `.nbt`, `.litematic` and `.schem` and Bedrock `.mcstructure` writers for the block-array
//! IR, a reader of each, the import that writes what a reader read as raw members, the registry
//! packs and portability reports they rely on, the build a front end runs over a source, the
//! `cairn info` report and `cairn diff-blocks` run built on it, where each file of a site is
//! placed, and the Java world a structure file is installed into.

pub mod bedrock_state;
pub mod bedrock_structure;
mod block_id;
pub mod build;
pub mod data_version;
pub mod diff_blocks;
mod dims;
pub mod file_identity;
pub mod import;
pub mod info;
pub mod java_structure;
pub mod litematic;
pub mod lock_path;
mod nbt_text;
pub mod portability;
mod read_stream;
pub mod registry;
pub mod schem;
pub mod shell;
mod site_frame;
pub mod site_layout;
pub mod target;
mod unspelled;
mod villager;
pub mod volume;
pub mod world;
pub mod write_path;

pub use bedrock_state::{BedrockStateError, StateEntity, StateTranslation, translate_states};
pub use bedrock_structure::{
    BedrockBlock, BedrockStructureError, BedrockVolume, McStructure, McStructureReadError,
    ParityNote, StoredMcStructure, build_mcstructure_tag, prepare_mcstructure, read_mcstructure,
    write_mcstructure,
};
pub use data_version::{
    BedrockTarget, JavaTarget, ResolvedTarget, UnsupportedTarget, resolve_bedrock_target,
    resolve_java_target, resolve_target,
};
pub use import::{
    DecodeFileError, DecodedStructure, ImportError, ImportFormat, ImportStamp, LossKind, RawImport,
    RenamedBlock, SavedVersion, SemanticLoss, StampFit, UnshippedVersion, decode_structure,
    decode_structure_file, import_raw,
};
pub use java_structure::{
    Compound, JavaStructure, JavaStructureError, OutputExt, StoredStructure, StructureReadError,
    build_structure_tag, output_filename, prepare_structure, read_structure, write_compound_gzip,
    write_structure_gzip,
};
pub use litematic::{
    Litematic, LitematicError, LitematicFile, LitematicMetadata, LitematicReadError,
    LitematicReadRegion, LitematicRegion, LitematicSchematic, MAX_LITEMATIC_VOLUME,
    litematic_files, prepare_litematic, read_litematic,
};
pub use portability::{
    InvalidPalette, PortabilityCounts, PortabilityReport, portability_for_bedrock,
    portability_for_java,
};
pub use registry::{
    BuiltinEditions, ConstraintIndex, ConstraintsError, PackFiles, PackManifest, PackSource,
    RegistryError, RegistryPack, builtin_constraints, builtin_pack, builtin_version_tables,
    builtin_view, load_builtin_constraints, load_builtin_pack, load_from_dir, parse_constraints,
};
pub use schem::{
    Schem, SchemError, SchemFile, SchemReadError, SpongeSchematic, prepare_schem, read_schem,
    schem_files,
};
pub use site_layout::{SiteLayout, SitePart, relative_coordinates, site_layouts};
pub use volume::{BlockVolume, MAX_HELD_NBT, StoredBlockEntity, VolumeError};
pub use world::{
    CrossVersion, DATA_PACK, DEFAULT_NAMESPACE, IdPart, LEVEL_DAT, LevelDatError, MissingLists,
    Namespace, StructureFileError, StructureId, StructureIdError, StructureList, WorldVersion,
    data_pack_meta, function_file, place_template, read_level_dat, read_structure_data_version,
    read_structure_size, recompile_target, site_function, worlds_in,
};

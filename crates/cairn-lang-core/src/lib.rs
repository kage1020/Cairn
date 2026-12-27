//! This crate's Rust API is in the
//! [Internal tier](https://cairn.kage1020.com/spec/compatibility/#internal) and carries no
//! promise: any release may change it.
//!
//! Core of the Cairn language: lexer, parser, AST, Intent IR, `check`, the passes that resolve
//! intent down to the block-array IR, and the transliteration that writes a block grid back as
//! raw members.

pub(crate) mod address;
pub mod ast;
pub mod block_array;
pub mod calver;
pub mod check;
pub(crate) mod diagnostic;
pub mod edition;
pub mod error;
pub mod furniture;
pub mod ids;
pub mod intent;
pub mod lex;
pub mod lines;
pub mod lock;
pub mod logic_library;
pub mod parse;
pub(crate) mod prose;
pub mod resolve;
pub(crate) mod state_literal;
pub mod suggest;
pub mod transliterate;
pub(crate) mod version;
pub mod voxel_diff;
pub(crate) mod yaml_value;

pub use ast::{DottedRef, Module, Statement};
pub use block_array::{
    BlockArray, BlockArrayIr, BlockEntity, BlockEntityData, BlockState, Dims, Entity, Palette,
    PaletteIndex, lower_to_block_array,
};
pub use check::{Diagnostic, DiagnosticCode, Severity, check};
pub use edition::{Edition, UnknownEdition};
pub use error::{LexError, ParseError, Position, Span};
pub use ids::{
    EndpointSegmentRole, IdError, KeyConstructError, KeyParseError, KeySegmentRole,
    MAX_ARTIFACT_STEM_BYTES, PlaceId, PortId, SiteName, WalkwayEndpoint, WalkwayScopeKey,
    caseless_name_key, walkway_artifact_stem,
};
pub use intent::{
    CircuitRegion, CircuitRegionDefect, IntentModule, Member, MemberRole, RejectedCircuitRegion,
    ScopeKind, SemanticLevel, VoidDefect, circuit_lines, circuit_regions, lower,
};
pub use lex::{MAX_NBT_DEPTH, Token, TokenKind, lex};
pub use parse::{MAX_EXPR_DEPTH, MAX_NESTING_DEPTH, diagnose_parse_failure, parse};
pub use resolve::{Resolution, ThemeBinding, VersionAxes, compute_axes, resolve};

/// The Cairn release version (`YYYY.M[.PATCH]`), from the workspace package version.
pub const CAIRN_VERSION: &str = env!("CARGO_PKG_VERSION");

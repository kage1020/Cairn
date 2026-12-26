//! The Java `.nbt`, `.litematic` and `.schem` and Bedrock `.mcstructure` writers: their tag trees
//! and streamed bytes.

#[path = "../common/mod.rs"]
pub mod common;

mod bedrock_structure;
mod block_entities;
mod entities;
mod java_structure;
mod litematic;
mod overlong_strings;
mod schem;
mod streaming;

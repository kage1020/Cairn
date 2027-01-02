//! The `cairn` binary, run as a subprocess against sources on disk, and the pages it carries,
//! held to what the compiler builds.

mod common;

mod authoring;
mod check;
mod compile;
mod contract;
mod diff_blocks;
mod docs;
mod edit;
mod import;
mod info;
mod install;
mod limits;
mod lower;
mod parse;
mod synth;
mod walkthrough;

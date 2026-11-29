//! What every subcommand promises a caller: help, version, usage errors, JSON, a closed stdout, a
//! path that locates nothing.

mod closed_stdout;
mod help;
mod json;
mod unlocated;
mod usage;
mod version;

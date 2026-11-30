//! What every subcommand promises a caller: help, version, usage errors, JSON, a closed stdout,
//! and a stream that fails.

mod closed_stdout;
mod failing_streams;
mod help;
mod json;
mod usage;
mod version;

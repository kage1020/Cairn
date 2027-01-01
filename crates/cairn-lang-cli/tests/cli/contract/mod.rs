//! What every subcommand promises a caller: help, version, usage errors, JSON, a closed stdout, a
//! stream that fails, and a file that cannot be located.

mod closed_stdout;
mod failing_streams;
mod help;
mod json;
mod unlocated;
mod usage;
mod version;

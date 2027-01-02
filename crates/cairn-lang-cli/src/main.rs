//! Cairn command-line entry point.

// Both streams go through `outln!` and `errln!`: `println!` and `eprintln!` panic once the reader
// has gone or a write fails.
#![deny(clippy::print_stdout, clippy::print_stderr)]

/// `println!` for command output, through [`output::line`].
macro_rules! outln {
    ($($arg:tt)*) => {
        $crate::output::line($crate::output::Stream::Stdout, format_args!($($arg)*))
    };
}

/// `eprintln!` for diagnostics, through [`output::line`].
macro_rules! errln {
    ($($arg:tt)*) => {
        $crate::output::line($crate::output::Stream::Stderr, format_args!($($arg)*))
    };
}

mod artifacts;
mod cli;
mod commands;
mod folders;
mod lockfile;
mod name_case;
mod output;
mod pipeline;
mod report;
mod site_commands;
mod staging;
mod structure_file;

use std::process::ExitCode;

use clap::Parser;

use cli::{Cli, Command, ImportMode};
use commands::check::run_check;
use commands::compile::run_compile;
use commands::diff_blocks::run_diff_blocks;
use commands::docs::run_docs;
use commands::import::run_import;
use commands::info::run_info;
use commands::install::run_install;
use commands::lower::run_lower;
use commands::parse::run_parse;
use commands::synth::run_synth;

fn main() -> ExitCode {
    let code = match Cli::try_parse() {
        Ok(cli) => run(cli),
        Err(err) => output::parse_message(&err),
    };
    output::finish(code)
}

/// The exit code of the command `cli` names, before its output is flushed.
fn run(cli: Cli) -> ExitCode {
    match cli.command {
        Some(Command::Parse { file, format }) => run_parse(&file, format),
        Some(Command::Check {
            file,
            edition,
            target,
            format,
        }) => run_check(&file, edition, target.as_deref(), format),
        Some(Command::Info {
            file,
            editions,
            lock,
            format,
        }) => run_info(&file, &editions, lock.as_deref(), format),
        Some(Command::Lower {
            file,
            edition,
            target,
            format,
        }) => run_lower(&file, edition, target.as_deref(), format),
        Some(Command::Synth {
            file,
            experimental_logic_synth,
            stage,
            edition,
        }) => run_synth(&file, experimental_logic_synth, stage, edition),
        Some(Command::Compile {
            file,
            edition,
            target,
            structure_format,
            out,
            lock,
        }) => run_compile(
            &file,
            edition,
            &target,
            structure_format,
            out.as_deref(),
            lock.as_deref(),
        ),
        Some(Command::Import {
            file,
            mode: ImportMode::Raw,
            out,
        }) => run_import(&file, out.as_deref()),
        Some(Command::DiffBlocks {
            structure,
            file,
            format,
        }) => run_diff_blocks(&structure, &file, format),
        Some(Command::Install(args)) => run_install(&args),
        Some(Command::Docs { page, title, toc }) => {
            run_docs(page.as_deref(), title.as_deref(), toc)
        }
        None => {
            errln!("error: a subcommand is required (try `cairn --help`)");
            ExitCode::from(2)
        }
    }
}

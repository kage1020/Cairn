//! Cairn command-line entry point.

// Stdout goes through `outln!`, because `println!` panics once the reader has gone.
#![deny(clippy::print_stdout)]

/// `println!` for command output, except that a closed pipe drops the line instead of panicking.
macro_rules! outln {
    ($($arg:tt)*) => {
        $crate::write_stdout_line(format_args!($($arg)*))
    };
}

mod artifacts;
mod cli;
mod commands;
mod folders;
mod lockfile;
mod name_case;
mod pipeline;
mod report;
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

/// The body of [`outln!`].
fn write_stdout_line(line: std::fmt::Arguments<'_>) {
    write_line(&mut std::io::stdout().lock(), line);
}

/// Write `line` to `out`, dropping it if the reader has gone and panicking on any other error.
fn write_line(out: &mut impl std::io::Write, line: std::fmt::Arguments<'_>) {
    match writeln!(out, "{line}") {
        Ok(()) => {}
        Err(err) if err.kind() == std::io::ErrorKind::BrokenPipe => {}
        Err(err) => panic!("failed printing to stdout: {err}"),
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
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
            eprintln!("error: a subcommand is required (try `cairn --help`)");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A writer whose every write fails with `kind`.
    struct Failing(std::io::ErrorKind);

    impl std::io::Write for Failing {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(self.0.into())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn write_line_writes_the_line() {
        let mut out = Vec::new();
        write_line(&mut out, format_args!("[{:>3}] {}", 7, "x"));
        assert_eq!(out, b"[  7] x\n");
    }

    #[test]
    fn write_line_drops_a_line_whose_reader_has_gone() {
        write_line(
            &mut Failing(std::io::ErrorKind::BrokenPipe),
            format_args!("x"),
        );
    }

    #[test]
    #[should_panic(expected = "failed printing to stdout")]
    fn write_line_panics_on_any_other_write_error() {
        write_line(
            &mut Failing(std::io::ErrorKind::StorageFull),
            format_args!("x"),
        );
    }
}

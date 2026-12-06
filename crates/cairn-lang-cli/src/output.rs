//! The lines a command writes to stdout and stderr, written so a stream that fails cannot crash
//! the run or hide the exit code it decided.

use std::fmt;
use std::io::{self, Write as _};
use std::process::ExitCode;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

/// One of the two streams a command writes lines to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stream {
    /// Command output.
    Stdout,
    /// Diagnostics.
    Stderr,
}

impl Stream {
    /// Where the first write to this stream that failed, other than for a reader that had gone,
    /// is kept; nothing more is written to the stream after it.
    fn failure(self) -> &'static OnceLock<io::Error> {
        static STDOUT: OnceLock<io::Error> = OnceLock::new();
        static STDERR: OnceLock<io::Error> = OnceLock::new();
        match self {
            Self::Stdout => &STDOUT,
            Self::Stderr => &STDERR,
        }
    }
}

/// Whether the command put its files in place while stdout still took its lines, so a stdout
/// that fails after that keeps the exit code.
static STDOUT_EXEMPT: AtomicBool = AtomicBool::new(false);

/// The body of [`outln!`] and [`errln!`].
pub(crate) fn line(stream: Stream, line: fmt::Arguments<'_>) {
    let failure = stream.failure();
    if failure.get().is_some() {
        return;
    }
    let written = match stream {
        Stream::Stdout => write_line(&mut io::stdout().lock(), line),
        Stream::Stderr => write_line(&mut io::stderr().lock(), line),
    };
    if let Err(err) = written {
        let _ = failure.set(err);
    }
}

/// Write `line` to `out`, taking a reader that has gone for a line read.
///
/// # Errors
///
/// Any other error the write meets.
fn write_line(out: &mut impl io::Write, line: fmt::Arguments<'_>) -> io::Result<()> {
    past_gone_reader(writeln!(out, "{line}"))
}

/// `written`, with a write to a reader that had gone taken as done.
fn past_gone_reader(written: io::Result<()>) -> io::Result<()> {
    match written {
        Err(err) if err.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        written => written,
    }
}

/// Print clap's help, version or usage message `err` on the stream clap picks, returning the exit
/// code clap gives it.
pub(crate) fn parse_message(err: &clap::Error) -> ExitCode {
    let stream = if err.use_stderr() {
        Stream::Stderr
    } else {
        Stream::Stdout
    };
    if let Err(failed) = past_gone_reader(err.print()) {
        let _ = stream.failure().set(failed);
    }
    ExitCode::from(u8::try_from(err.exit_code()).unwrap_or(2))
}

/// Record that the command's files are in place, after which a stdout that fails keeps the exit
/// code, unless it had already failed.
pub(crate) fn committed() {
    if Stream::Stdout.failure().get().is_none() {
        STDOUT_EXEMPT.store(true, Ordering::Relaxed);
    }
}

/// The exit code `code` becomes once every line is out: 1 in place of 0 when stderr failed, or
/// stdout did before the command put its files in place, with the failure reported while stderr
/// takes it.
pub(crate) fn finish(code: ExitCode) -> ExitCode {
    if let Err(err) = past_gone_reader(io::stdout().lock().flush()) {
        let _ = Stream::Stdout.failure().set(err);
    }
    let exempt = STDOUT_EXEMPT.load(Ordering::Relaxed);
    let stdout = Stream::Stdout.failure().get();
    if let Some(err) = stdout {
        if exempt {
            errln!("warning: writing to stdout failed: {err}");
            errln!("  note: the files were written; only the lines naming them were lost");
        } else {
            errln!("error: writing to stdout failed: {err}");
            errln!("  fix: send stdout somewhere that takes writes, and run again");
        }
    }
    let failed = Stream::Stderr.failure().get().is_some() || (stdout.is_some() && !exempt);
    if failed && code == ExitCode::SUCCESS {
        ExitCode::from(1)
    } else {
        code
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A writer whose every write fails with `kind`.
    struct Failing(io::ErrorKind);

    impl io::Write for Failing {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(self.0.into())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn write_line_writes_the_line() {
        let mut out = Vec::new();
        write_line(&mut out, format_args!("[{:>3}] {}", 7, "x")).expect("a vector takes it");
        assert_eq!(out, b"[  7] x\n");
    }

    #[test]
    fn write_line_drops_a_line_whose_reader_has_gone() {
        write_line(&mut Failing(io::ErrorKind::BrokenPipe), format_args!("x"))
            .expect("a reader that has gone is not an error");
    }

    #[test]
    fn write_line_returns_any_other_write_error() {
        let err = write_line(&mut Failing(io::ErrorKind::StorageFull), format_args!("x"))
            .expect_err("a full disk is an error");
        assert_eq!(err.kind(), io::ErrorKind::StorageFull);
    }
}

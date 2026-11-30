//! A stderr whose reader has gone, or a stream the system refuses to write, ends no run in a
//! panic: the exit code stays the one the command decided, or is 1 when it could not say what it
//! found and put no files in place.

use std::process::{Command, Output, Stdio};

use crate::common::{Fixture, cargo_bin};

/// A source `check` refuses, and a run of it writes only to stderr.
const REFUSED: &str = "@cairn 2026.06\n\nstruct hut size=3x3\n  foo\n  bar\n";

/// `cairn argv` with stdout and stderr as given.
fn run(argv: &[&std::ffi::OsStr], stdout: Stdio, stderr: Stdio) -> Output {
    Command::new(cargo_bin())
        .args(argv)
        .stdout(stdout)
        .stderr(stderr)
        .output()
        .expect("run cairn")
}

/// A pipe whose reader has already gone, so the first write to it fails.
fn closed_pipe() -> Stdio {
    let (reader, writer) = std::io::pipe().expect("create pipe");
    drop(reader);
    writer.into()
}

#[test]
fn a_check_whose_stderr_reader_has_gone_keeps_its_exit_code() {
    let fixture = Fixture::new(REFUSED);
    let source = fixture.source();
    let open = run(
        &["check".as_ref(), source.as_os_str()],
        Stdio::piped(),
        Stdio::piped(),
    );
    assert_eq!(open.status.code(), Some(1), "the source must be refused");
    assert!(
        !open.stderr.is_empty(),
        "the refusal must be written to stderr"
    );

    let closed = run(
        &["check".as_ref(), source.as_os_str()],
        Stdio::piped(),
        closed_pipe(),
    );

    assert_eq!((closed.status.code(), closed.stdout), (Some(1), Vec::new()));
}

#[cfg(target_os = "linux")]
mod full_disk {
    use std::fs;

    use super::*;
    use crate::common::HUT;

    /// A source that builds with one warning.
    const WARNS: &str = "theme t:\n  slot floor -> @spruce_planks\n\n\
    struct s size=2x2\n  floor mat_slot=floor\n  level y=1\n    roof kind=flat\n";

    /// `/dev/full`, which refuses every write with `ENOSPC`.
    fn full() -> Stdio {
        fs::OpenOptions::new()
            .write(true)
            .open("/dev/full")
            .expect("open /dev/full")
            .into()
    }

    #[test]
    fn a_parse_whose_stdout_is_full_exits_1_and_says_so() {
        let fixture = Fixture::new(HUT);
        let source = fixture.source();

        let ran = run(
            &["parse".as_ref(), source.as_os_str()],
            full(),
            Stdio::piped(),
        );

        assert_eq!(
            (ran.status.code(), String::from_utf8_lossy(&ran.stderr)),
            (
                Some(1),
                "error: writing to stdout failed: No space left on device (os error 28)\n".into()
            )
        );
    }

    #[test]
    fn a_compile_whose_stdout_is_full_keeps_the_files_and_its_exit_code() {
        let fixture = Fixture::new(HUT);
        let (source, out) = (fixture.source(), fixture.out());
        let argv = [
            "compile".as_ref(),
            source.as_os_str(),
            "--edition".as_ref(),
            "java".as_ref(),
            "--out".as_ref(),
            out.as_os_str(),
        ];

        let ran = run(&argv, full(), Stdio::piped());

        assert_eq!(
            (ran.status.code(), String::from_utf8_lossy(&ran.stderr)),
            (
                Some(0),
                "warning: writing to stdout failed: No space left on device (os error 28)\n  \
                 note: the files were written; only the lines naming them were lost\n"
                    .into()
            )
        );
        assert_eq!(fixture.artifacts(), ["hut.nbt", "s.crn.lock"]);
    }

    #[test]
    fn a_check_whose_warning_cannot_be_written_exits_1() {
        let fixture = Fixture::new(WARNS);
        let source = fixture.source();
        let open = run(
            &["check".as_ref(), source.as_os_str()],
            Stdio::piped(),
            Stdio::piped(),
        );
        assert_eq!(open.status.code(), Some(0), "the source must build");
        assert!(!open.stderr.is_empty(), "the source must warn");

        let ran = run(
            &["check".as_ref(), source.as_os_str()],
            Stdio::piped(),
            full(),
        );

        assert_eq!((ran.status.code(), ran.stdout), (Some(1), Vec::new()));
    }
}

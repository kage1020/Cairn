//! A stderr whose reader has gone, or a stream the system refuses to write, ends no run in a
//! panic. The exit code stays the one the command decided, or becomes 1 in place of 0 when a write
//! failed, unless the only one was to stdout after the command put its files in place.

use std::path::Path;
use std::process::{Command, Output, Stdio};

use crate::common::{Fixture, cargo_bin};

/// A source `check` refuses, and a run of it writes only to stderr.
const REFUSED: &str = "@cairn 2026.06\n\nstruct hut size=3x3\n  foo\n  bar\n";

/// A source that builds with one warning.
const WARNS: &str = "theme t:\n  slot floor -> @spruce_planks\n\n\
                     struct s size=2x2\n  floor mat_slot=floor\n  level y=1\n    roof kind=flat\n";

/// `cairn argv` run in `dir`, with stdout and stderr as given.
fn run_in(dir: &Path, argv: &[&std::ffi::OsStr], stdout: Stdio, stderr: Stdio) -> Output {
    Command::new(cargo_bin())
        .current_dir(dir)
        .args(argv)
        .stdout(stdout)
        .stderr(stderr)
        .output()
        .expect("run cairn")
}

/// `cairn argv` with stdout and stderr as given.
fn run(argv: &[&std::ffi::OsStr], stdout: Stdio, stderr: Stdio) -> Output {
    run_in(Path::new("."), argv, stdout, stderr)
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

#[test]
fn a_warning_whose_reader_has_gone_is_dropped_and_the_run_exits_0() {
    let fixture = Fixture::new(WARNS);
    let source = fixture.source();
    let open = run(
        &["check".as_ref(), source.as_os_str()],
        Stdio::piped(),
        Stdio::piped(),
    );
    assert_eq!(open.status.code(), Some(0), "the source must build");
    assert!(!open.stderr.is_empty(), "the source must warn");

    let closed = run(
        &["check".as_ref(), source.as_os_str()],
        Stdio::piped(),
        closed_pipe(),
    );

    assert_eq!((closed.status.code(), closed.stdout), (Some(0), Vec::new()));
}

#[cfg(any(target_os = "linux", windows))]
mod refused_writes {
    use std::fs;
    use std::io;

    use super::*;
    use crate::common::{HUT, compile};
    use crate::install::{Saves, structure_at};

    /// A stream the system refuses every write to: `/dev/full` on Linux, and on Windows a file
    /// opened only to read.
    struct Refusing {
        /// The file behind the stream on Windows, removed when the test ends.
        file: Option<tempfile::NamedTempFile>,
        /// The error the system gives a write to it.
        err: String,
    }

    impl Refusing {
        fn new() -> Self {
            let (file, code) = if cfg!(windows) {
                (
                    Some(tempfile::NamedTempFile::new().expect("create a file")),
                    5,
                )
            } else {
                (None, 28)
            };
            Self {
                file,
                err: io::Error::from_raw_os_error(code).to_string(),
            }
        }

        /// A fresh handle on the stream.
        fn stream(&self) -> Stdio {
            match &self.file {
                Some(file) => fs::File::open(file.path()).expect("open it to read"),
                None => fs::OpenOptions::new()
                    .write(true)
                    .open("/dev/full")
                    .expect("open /dev/full"),
            }
            .into()
        }
    }

    /// What stderr says of a stdout that failed with `err` before any file was in place.
    fn stdout_refused(err: &str) -> String {
        format!(
            "error: writing to stdout failed: {err}\n  fix: send stdout somewhere that takes \
             writes, and run again\n"
        )
    }

    /// What stderr says of a stdout that failed with `err` once the files were in place.
    fn stdout_lost(err: &str) -> String {
        format!(
            "warning: writing to stdout failed: {err}\n  note: the files were written; only the \
             lines naming them were lost\n"
        )
    }

    #[test]
    fn a_parse_whose_stdout_is_refused_exits_1_and_says_so() {
        let fixture = Fixture::new(HUT);
        let source = fixture.source();
        let refusing = Refusing::new();

        let ran = run(
            &["parse".as_ref(), source.as_os_str()],
            refusing.stream(),
            Stdio::piped(),
        );

        assert_eq!(
            (ran.status.code(), String::from_utf8_lossy(&ran.stderr)),
            (Some(1), stdout_refused(&refusing.err).into())
        );
    }

    #[test]
    fn help_and_version_whose_stdout_is_refused_exit_1_and_say_so() {
        let refusing = Refusing::new();
        for flag in ["--help", "--version"] {
            let ran = run(&[flag.as_ref()], refusing.stream(), Stdio::piped());

            assert_eq!(
                (ran.status.code(), String::from_utf8_lossy(&ran.stderr)),
                (Some(1), stdout_refused(&refusing.err).into()),
                "{flag}"
            );
        }
    }

    #[test]
    fn a_compile_whose_stdout_is_refused_keeps_the_files_and_its_exit_code() {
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
        let refusing = Refusing::new();

        let ran = run(&argv, refusing.stream(), Stdio::piped());

        assert_eq!(
            (ran.status.code(), String::from_utf8_lossy(&ran.stderr)),
            (Some(0), stdout_lost(&refusing.err).into())
        );
        assert_eq!(fixture.artifacts(), ["hut.nbt", "s.crn.lock"]);
    }

    #[test]
    fn a_compile_whose_warning_cannot_be_written_exits_1_with_its_files_in_place() {
        let fixture = Fixture::new(WARNS);
        let (source, out) = (fixture.source(), fixture.out());
        let argv = [
            "compile".as_ref(),
            source.as_os_str(),
            "--edition".as_ref(),
            "java".as_ref(),
            "--out".as_ref(),
            out.as_os_str(),
        ];
        let ran = run(&argv, Stdio::piped(), Refusing::new().stream());

        assert_eq!(
            (ran.status.code(), String::from_utf8_lossy(&ran.stdout)),
            (
                Some(1),
                format!(
                    "wrote {}\nwrote {}\n",
                    out.join("s.nbt").display(),
                    fixture.lock().display()
                )
                .into()
            )
        );
        assert_eq!(fixture.artifacts(), ["s.crn.lock", "s.nbt"]);
    }

    #[test]
    fn a_check_whose_warning_cannot_be_written_exits_1() {
        let fixture = Fixture::new(WARNS);
        let source = fixture.source();
        let ran = run(
            &["check".as_ref(), source.as_os_str()],
            Stdio::piped(),
            Refusing::new().stream(),
        );

        assert_eq!((ran.status.code(), ran.stdout), (Some(1), Vec::new()));
    }

    #[test]
    fn a_run_that_exits_2_keeps_2_whatever_stream_fails() {
        let dir = tempfile::TempDir::new().expect("tempdir");
        let missing = dir.path().join("missing.crn");
        let ran = run(
            &["check".as_ref(), missing.as_os_str()],
            Stdio::piped(),
            Refusing::new().stream(),
        );

        assert_eq!((ran.status.code(), ran.stdout), (Some(2), Vec::new()));
    }

    #[test]
    fn an_import_whose_stdout_is_refused_keeps_its_source_and_its_exit_code() {
        let fixture = Fixture::new(HUT);
        let built = fixture.out();
        let compiled = compile(&fixture.source(), "java", "1.21.4", &built, None);
        assert_eq!(compiled.status.code(), Some(0), "the source must build");
        let structure = built.join("hut.nbt");
        let written = built.join("hut.raw.crn");
        let argv = ["import".as_ref(), structure.as_os_str()];
        let refusing = Refusing::new();

        let refused = run(&argv, refusing.stream(), Stdio::piped());
        let source = fs::read(&written).expect("the import's source is in place");
        fs::remove_file(&written).expect("remove it");
        let open = run(&argv, Stdio::piped(), Stdio::piped());

        assert_eq!(open.status.code(), Some(0), "the import must succeed");
        assert_eq!(
            (
                refused.status.code(),
                String::from_utf8_lossy(&refused.stderr)
            ),
            (
                Some(0),
                format!(
                    "{}{}",
                    String::from_utf8_lossy(&open.stderr),
                    stdout_lost(&refusing.err)
                )
                .into()
            )
        );
        assert_eq!(fs::read(&written).expect("written again"), source);
    }

    #[test]
    fn an_install_whose_stdout_is_refused_keeps_the_file_and_its_exit_code() {
        let saves = Saves::new();
        let structure = saves.compiled("java", "1.20.4");
        let world = saves.java_world("New World", 3700, "1.20.4");
        let refusing = Refusing::new();

        let ran = run_in(
            saves.path(),
            &[
                "install".as_ref(),
                structure.as_ref(),
                "--world".as_ref(),
                world.as_ref(),
            ],
            refusing.stream(),
            Stdio::piped(),
        );

        assert_eq!(
            (ran.status.code(), String::from_utf8_lossy(&ran.stderr)),
            (Some(0), stdout_lost(&refusing.err).into())
        );
        let installed = structure_at(&world, "structures", "minecraft", &["cottage.nbt"]);
        assert_eq!(
            saves.read(&installed),
            saves.read(Path::new(&structure)),
            "the structure is installed byte for byte"
        );
    }
}

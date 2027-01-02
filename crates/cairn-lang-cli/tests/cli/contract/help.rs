//! `cairn <subcommand> --help` states the subcommand's exit codes and its defaults.

use crate::common::{Fixture, Run, cairn};

#[test]
fn long_help_states_each_subcommands_exit_codes() {
    for (subcommand, exit_two) in [
        (
            "check",
            "2 when the file cannot be located or `--target` is given without `--edition`",
        ),
        (
            "info",
            "2 when the source file cannot be located, or when `--editions` is empty, has an empty \
             entry or names anything but `java` and `bedrock`",
        ),
        ("lower", "and 2 when the file cannot be located"),
        (
            "compile",
            "and 2 when the source file cannot be located, `--structure-format` is given with \
             `--edition bedrock`, or `--lock` ends in `.crn` or reaches the source, itself or \
             through its `.tmp` or `.bak` scratch path",
        ),
        ("import", "and 2 when the file cannot be located"),
        (
            "install",
            "and 2 when the world's `level.dat`, a structure file or the lockfile cannot be located",
        ),
        ("synth", "with exit 2, before the file is read"),
        (
            "docs",
            "and 2 when PAGE or TITLE names nothing this binary carries",
        ),
    ] {
        let run = Run::from(cairn(subcommand, &["--help"]));
        assert_eq!(run.code, Some(0), "stderr={}", run.stderr);
        assert!(
            run.stdout.contains("Exits 0") && run.stdout.contains(exit_two),
            "`cairn {subcommand} --help` should state its exit codes, got:\n{}",
            run.stdout,
        );
    }
}

#[test]
fn a_list_default_is_shown_as_it_is_typed_and_reads_as_typed() {
    let help = Run::from(cairn("info", &["--help"]));
    assert_eq!(help.code, Some(0), "stderr={}", help.stderr);
    assert!(
        help.stdout.contains(
            "a repeated name is reported once\n          \n          [default: java,bedrock]\n"
        ),
        "the `--editions` default should read as a comma list:\n{}",
        help.stdout,
    );
    let fixture = Fixture::new("struct hut size=3x3\n  floor mat_slot=floor\n");
    let source = fixture.source();
    let source = source.to_str().expect("utf-8 path");
    let default = Run::from(cairn("info", &[source]));
    let typed = Run::from(cairn("info", &[source, "--editions", "java,bedrock"]));
    assert_eq!(default.code, Some(0), "stderr={}", default.stderr);
    assert_eq!(
        (default.stdout, default.stderr),
        (typed.stdout, typed.stderr)
    );
}

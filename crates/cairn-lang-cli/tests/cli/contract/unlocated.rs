//! A path that runs through a file locates nothing, as one through a missing directory does: every
//! subcommand reading a source or a structure file exits 2 for it on every host.

use std::fs;
use std::process::Command;

use crate::common::{HUT, Run, cargo_bin, compile_in};

#[test]
fn a_path_through_a_file_cannot_be_located() {
    let dir = tempfile::TempDir::new().expect("tempdir");
    fs::write(dir.path().join("hut.crn"), HUT).expect("write source");
    let built = compile_in(dir.path(), "hut.crn", &[]);
    assert_eq!(built.code, Some(0), "stderr={}", built.stderr);
    let reason = |path: &str| {
        fs::read(dir.path().join(path))
            .expect_err("a path through a file reaches nothing")
            .to_string()
    };
    let cases: [(&[&str], &str); 9] = [
        (&["parse", "hut.crn/x.crn"], "hut.crn/x.crn"),
        (&["check", "hut.crn/x.crn"], "hut.crn/x.crn"),
        (&["info", "hut.crn/x.crn"], "hut.crn/x.crn"),
        (&["lower", "hut.crn/x.crn"], "hut.crn/x.crn"),
        (
            &["compile", "hut.crn/x.crn", "--edition", "java"],
            "hut.crn/x.crn",
        ),
        (
            &["synth", "--experimental-logic-synth", "hut.crn/x.crn"],
            "hut.crn/x.crn",
        ),
        (&["import", "hut.crn/x.nbt"], "hut.crn/x.nbt"),
        (
            &["diff-blocks", "hut.crn/x.nbt", "hut.crn"],
            "hut.crn/x.nbt",
        ),
        (
            &["diff-blocks", "hut.nbt", "hut.crn/x.crn"],
            "hut.crn/x.crn",
        ),
    ];
    for (argv, unread) in cases {
        let run = Run::from(
            Command::new(cargo_bin())
                .current_dir(dir.path())
                .args(argv)
                .output()
                .expect("run cairn"),
        );
        assert_eq!(
            (run.code, run.stdout.as_str(), run.stderr.as_str()),
            (
                Some(2),
                "",
                format!("error: cannot read `{unread}`: {}\n", reason(unread)).as_str()
            ),
            "{argv:?}",
        );
    }
}

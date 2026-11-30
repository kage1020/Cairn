//! A source or structure file that cannot be located, because its path runs through a missing
//! directory or a file, or names a file with a separator at its end: each subcommand reading one,
//! `install` aside, exits 2 for it on every host.

use std::fs;

use crate::common::{HUT, cairn_in, compile_in};

/// Each subcommand reading a source or a structure file, `{crn}` or `{nbt}` standing for the path
/// it reads.
const READERS: [&[&str]; 9] = [
    &["parse", "{crn}"],
    &["check", "{crn}"],
    &["info", "{crn}"],
    &["lower", "{crn}"],
    &["compile", "{crn}", "--edition", "java"],
    &["synth", "--experimental-logic-synth", "{crn}"],
    &["import", "{nbt}"],
    &["diff-blocks", "{nbt}", "hut.crn"],
    &["diff-blocks", "hut.nbt", "{crn}"],
];

#[test]
fn every_reader_exits_2_for_a_file_that_cannot_be_located() {
    let dir = tempfile::TempDir::new().expect("tempdir");
    fs::write(dir.path().join("hut.crn"), HUT).expect("write source");
    let built = compile_in(dir.path(), "hut.crn", &[]);
    assert_eq!(built.code, Some(0), "stderr={}", built.stderr);
    for (crn, nbt) in [
        ("nowhere/x.crn", "nowhere/x.nbt"),
        ("hut.crn/x.crn", "hut.crn/x.nbt"),
        ("hut.crn/", "hut.nbt/"),
    ] {
        let unlocated = |arg: &str| match arg {
            "{crn}" => Some(crn),
            "{nbt}" => Some(nbt),
            _ => None,
        };
        for reader in READERS {
            let unread = reader
                .iter()
                .find_map(|arg| unlocated(arg))
                .expect("a path to read");
            let argv: Vec<&str> = reader
                .iter()
                .map(|arg| unlocated(arg).unwrap_or(arg))
                .collect();
            let reason = fs::read(dir.path().join(unread)).expect_err("nothing is there");
            let run = cairn_in(dir.path(), &argv);
            assert_eq!(
                (run.code, run.stdout.as_str(), run.stderr.as_str()),
                (
                    Some(2),
                    "",
                    format!("error: cannot read `{unread}`: {reason}\n").as_str()
                ),
                "{argv:?}",
            );
        }
    }
}

//! A compile writes each file through the two scratch paths beside it, and an entry already at
//! either refuses the build before anything is written (`spec/versioning-editions` "Provenance and
//! lock").

use std::fs;
use std::path::{Path, PathBuf};

use crate::common::{Fixture, Run, compile, compile_as, compile_in, sources_in};

const HUT: &str =
    "theme t:\n  slot w -> @stone\n\nstruct hut size=3x3\n  walls mat_slot=w height=2\n";

/// `path` with `suffix` added to its file name.
fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut raw = path.as_os_str().to_owned();
    raw.push(suffix);
    PathBuf::from(raw)
}

/// The refusal of a file `kind` at `path` for an entry at `scratch`.
fn refusal(kind: &str, path: &Path, scratch: &Path) -> String {
    format!(
        "error: {kind} `{}` is written through `{}`, which already exists\n  note: a file is \
         written at its path with `.tmp` added and renamed into place, and one it replaces is \
         moved aside to its path with `.bak` added, so the entry may be one an earlier run left \
         behind\n  fix: move `{}` aside, then compile again\n",
        path.display(),
        scratch.display(),
        scratch.display(),
    )
}

#[test]
fn a_file_at_a_scratch_path_refuses_the_build_and_is_left_as_it_was() {
    for (kind, suffix) in [
        ("artifact", ".tmp"),
        ("artifact", ".bak"),
        ("lockfile", ".tmp"),
        ("lockfile", ".bak"),
    ] {
        let fixture = Fixture::new(HUT);
        let first = Run::from(compile_as(&fixture, "java", "latest"));
        assert_eq!(first.code, Some(0), "stderr={}", first.stderr);
        let artifact = fixture.out().join("hut.nbt");
        let path = if kind == "artifact" {
            artifact.clone()
        } else {
            fixture.lock()
        };
        let before = (fs::read(&artifact), fs::read(fixture.lock()));
        let planted = beside(&path, suffix);
        fs::write(&planted, "my backup").expect("plant the file");
        // A build that went through would now write other bytes.
        fs::write(fixture.source(), HUT.replace("height=2", "height=3")).expect("edit the source");

        let run = Run::from(compile_as(&fixture, "java", "latest"));
        assert_eq!(
            (run.code, run.stdout.as_str(), run.stderr),
            (Some(1), "", refusal(kind, &path, &planted)),
            "{kind}{suffix}"
        );
        assert_eq!(
            fs::read_to_string(&planted).expect("the planted file reads"),
            "my backup"
        );
        let after = (fs::read(&artifact), fs::read(fixture.lock()));
        assert_eq!(
            (after.0.ok(), after.1.ok()),
            (before.0.ok(), before.1.ok()),
            "{kind}{suffix}"
        );
    }
}

#[test]
fn every_scratch_path_holding_an_entry_is_named() {
    let fixture = Fixture::new(HUT);
    let artifact = fixture.out().join("hut.nbt");
    fs::create_dir_all(fixture.out()).expect("make --out");
    let planted = [beside(&artifact, ".bak"), beside(&fixture.lock(), ".tmp")];
    for path in &planted {
        fs::create_dir(path).expect("plant a folder");
    }
    let run = Run::from(compile_as(&fixture, "java", "latest"));
    assert_eq!(
        (run.code, run.stdout.as_str(), run.stderr),
        (
            Some(1),
            "",
            format!(
                "{}{}",
                refusal("artifact", &artifact, &planted[0]),
                refusal("lockfile", &fixture.lock(), &planted[1])
            )
        ),
    );
    assert!(!artifact.exists(), "no artifact is written");
    assert!(!fixture.lock().exists(), "no lockfile is written");
}

#[cfg(unix)]
#[test]
fn a_symbolic_link_at_a_scratch_path_is_not_written_through() {
    for dangling in [false, true] {
        let fixture = Fixture::new(HUT);
        let victim = fixture.source().with_file_name("victim.txt");
        if !dangling {
            fs::write(&victim, "precious").expect("write the victim");
        }
        fs::create_dir_all(fixture.out()).expect("make --out");
        let artifact = fixture.out().join("hut.nbt");
        let link = beside(&artifact, ".tmp");
        std::os::unix::fs::symlink(&victim, &link).expect("plant the link");

        let run = Run::from(compile_as(&fixture, "java", "latest"));
        assert_eq!(
            (run.code, run.stdout.as_str(), run.stderr),
            (Some(1), "", refusal("artifact", &artifact, &link)),
            "dangling={dangling}"
        );
        assert_eq!(
            fs::read_to_string(&victim).ok(),
            (!dangling).then(|| "precious".to_owned()),
            "dangling={dangling}"
        );
        assert!(
            fs::symlink_metadata(&link)
                .expect("the link is there")
                .file_type()
                .is_symlink()
        );
        assert!(
            fs::symlink_metadata(&artifact).is_err(),
            "no artifact is written"
        );
    }
}

#[test]
fn a_lock_in_or_under_a_file_is_refused_for_its_directory_rather_than_its_scratch_path() {
    let fixture = Fixture::new(HUT);
    let notes = fixture.source().with_file_name("notes.txt");
    fs::write(&notes, "mine").expect("write the file");
    for (dir, why) in [
        (notes.clone(), "which is not a directory".to_owned()),
        (
            notes.join("sub"),
            format!("and `{}` is not a directory", notes.display()),
        ),
    ] {
        let lock = dir.join("hut.crn.lock");
        let run = Run::from(compile(
            &fixture.source(),
            "java",
            "latest",
            &fixture.out(),
            Some(&lock),
        ));
        assert_eq!(
            (run.code, run.stdout.as_str(), run.stderr),
            (
                Some(1),
                "",
                format!(
                    "error: lockfile `{}` would be written in `{}`, {why}\n  note: give `--lock` \
                     a path in a directory, or leave it out to write `{}`\n",
                    lock.display(),
                    dir.display(),
                    fixture.lock().display(),
                )
            ),
        );
        assert_eq!(
            fixture.artifacts(),
            ["notes.txt"],
            "nothing is written: {}",
            dir.display()
        );
        assert!(
            !fixture.out().exists(),
            "the directory made for `--out` is removed: {}",
            dir.display()
        );
    }
}

#[cfg(unix)]
#[test]
fn a_lock_in_or_under_a_link_to_nothing_is_refused_for_the_link() {
    let fixture = Fixture::new(HUT);
    let gone = fixture.source().with_file_name("gone");
    std::os::unix::fs::symlink(fixture.source().with_file_name("nowhere"), &gone).expect("symlink");
    for (dir, why) in [
        (gone.clone(), "which is not a directory".to_owned()),
        (
            gone.join("sub"),
            format!("and `{}` is not a directory", gone.display()),
        ),
    ] {
        let lock = dir.join("hut.crn.lock");
        let run = Run::from(compile(
            &fixture.source(),
            "java",
            "latest",
            &fixture.out(),
            Some(&lock),
        ));
        assert_eq!(
            (run.code, run.stdout.as_str(), run.stderr),
            (
                Some(1),
                "",
                format!(
                    "error: lockfile `{}` would be written in `{}`, {why}\n  note: give `--lock` \
                     a path in a directory, or leave it out to write `{}`\n",
                    lock.display(),
                    dir.display(),
                    fixture.lock().display(),
                )
            ),
        );
        assert!(!fixture.out().exists(), "{}", dir.display());
    }
}

#[test]
fn a_compile_refused_by_its_scratch_check_removes_the_out_directory_it_made() {
    let dir = sources_in("src", &["hut.crn"]);
    fs::write(dir.path().join("src").join("hut.crn.lock.tmp"), "mine").expect("plant the file");

    let run = compile_in(dir.path(), "src/hut.crn", &["--out", "build"]);

    assert_eq!(
        (run.code, run.stdout.as_str(), run.stderr.as_str()),
        (
            Some(1),
            "",
            refusal(
                "lockfile",
                Path::new("src/hut.crn.lock"),
                Path::new("src/hut.crn.lock.tmp")
            )
            .as_str()
        ),
    );
    assert!(
        !dir.path().join("build").exists(),
        "a relative `--out` the compile made is removed"
    );
}

/// The longest name `check` passes leaves room for `.mcstructure` and `.tmp`, and for the `.bak`
/// a second compile moves the first one's file to.
#[test]
fn the_longest_struct_name_compiles_to_mcstructure_and_over_it_again() {
    let name = "a".repeat(239);
    let fixture = Fixture::new(&HUT.replace("struct hut", &format!("struct {name}")));
    for pass in ["first", "second"] {
        let run = Run::from(compile_as(&fixture, "bedrock", "latest"));
        assert_eq!((run.code, run.stderr.as_str()), (Some(0), ""), "{pass}");
    }
    assert_eq!(
        fixture.artifacts(),
        [format!("{name}.mcstructure"), "s.crn.lock".to_owned()]
    );
}

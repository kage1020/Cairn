use std::fs;

use super::*;
use crate::file_identity::Reach;
use crate::write_path::{Scratch, scratch_paths};

/// A directory holding an empty `hut.crn`, removed when the test ends, and that file's path.
fn hut() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().expect("temp dir");
    let file = dir.path().join("hut.crn");
    fs::write(&file, "").expect("write source");
    (dir, file)
}

/// The refusal of a lock that `path` makes the source, `by` name or through a link.
fn source(path: WritePath, by: Reach) -> LockPathRefusal {
    LockPathRefusal::Source(Reached { path, by })
}

#[test]
fn the_default_lock_keeps_the_source_extension() {
    assert_eq!(
        default_lock_path(Path::new("site/shop.crn")),
        Path::new("site/shop.crn.lock"),
    );
}

#[test]
fn a_lock_is_written_into_its_parent_or_the_current_directory() {
    let nested = Path::new("a").join("b").join("x.lock");
    assert_eq!(
        [lock_dir(&nested), lock_dir(Path::new("x.lock"))],
        [Path::new("a").join("b").as_path(), Path::new(".")],
    );
}

#[test]
fn a_lock_path_reaching_the_source_is_refused_however_it_is_spelled() {
    let (dir, file) = hut();
    fs::create_dir(dir.path().join("sub")).expect("make sub");
    let refused = |lock: &Path| lock_path_refusal(&file, lock).expect("identified");

    for lock in [
        file.clone(),
        dir.path().join(".").join("hut.crn"),
        dir.path().join("sub").join("..").join("hut.crn"),
    ] {
        assert_eq!(
            refused(&lock),
            Some(source(WritePath::Final, Reach::Name)),
            "{lock:?}"
        );
    }
    assert_eq!(refused(&dir.path().join("hut.crn.lock")), None);
    fs::write(dir.path().join("hut.crn.lock"), "").expect("write lock");
    assert_eq!(refused(&dir.path().join("hut.crn.lock")), None);
}

#[test]
fn a_lock_path_hard_linked_to_the_source_is_refused_through_the_link() {
    let (dir, file) = hut();
    fs::hard_link(&file, dir.path().join("hard.lock")).expect("hard link");
    fs::hard_link(&file, dir.path().join("linked.lock.bak")).expect("hard link");

    assert_eq!(
        lock_path_refusal(&file, &dir.path().join("hard.lock")).expect("identified"),
        Some(source(WritePath::Final, Reach::Link)),
    );
    assert_eq!(
        lock_path_refusal(&file, &dir.path().join("linked.lock")).expect("identified"),
        Some(source(WritePath::Scratch(Scratch::Backup), Reach::Link)),
    );
}

#[cfg(unix)]
#[test]
fn a_lock_path_symlinked_to_the_source_is_refused_through_the_link() {
    let (dir, file) = hut();
    std::os::unix::fs::symlink(dir.path(), dir.path().join("alias")).expect("symlink dir");
    std::os::unix::fs::symlink(&file, dir.path().join("soft.lock")).expect("symlink");

    for (lock, by) in [("alias/hut.crn", Reach::Name), ("soft.lock", Reach::Link)] {
        assert_eq!(
            lock_path_refusal(&file, &dir.path().join(lock)).expect("identified"),
            Some(source(WritePath::Final, by)),
            "{lock}",
        );
    }
}

#[test]
fn a_lock_path_whose_scratch_file_reaches_the_source_is_refused() {
    let dir = tempfile::tempdir().expect("temp dir");
    let lock = dir.path().join("notes");
    let refused = |name: &str| {
        let file = dir.path().join(name);
        fs::write(&file, "").expect("write source");
        lock_path_refusal(&file, &lock).expect("identified")
    };

    assert_eq!(
        refused("notes.tmp"),
        Some(source(WritePath::Scratch(Scratch::Staged), Reach::Name)),
    );
    assert_eq!(
        refused("notes.bak"),
        Some(source(WritePath::Scratch(Scratch::Backup), Reach::Name)),
    );
    assert_eq!(refused("notes.crn"), None);
}

#[test]
fn a_lock_path_ending_in_crn_is_refused_whatever_it_names() {
    let (dir, file) = hut();
    fs::write(dir.path().join("other.crn"), "").expect("write other source");

    for lock in [
        "other.crn",
        "missing.crn",
        "OTHER.CRN",
        ".crn",
        "no/such/dir/x.Crn",
        "other.crn.",
        "other.crn ",
        "other.CRN. .",
    ] {
        assert_eq!(
            lock_path_refusal(&file, &dir.path().join(lock)).expect("identified"),
            Some(LockPathRefusal::SourceName),
            "{lock:?}",
        );
    }
    for lock in [
        "other.crn.lock",
        "crn",
        "crn.",
        "other.crnx",
        "other.crn.d/hut.lock",
    ] {
        assert_eq!(
            lock_path_refusal(&file, &dir.path().join(lock)).expect("identified"),
            None,
            "{lock:?}"
        );
    }
}

#[test]
fn a_lock_refused_by_name_is_offered_with_lock_added_and_no_trailing_dot_or_space() {
    for (lock, suggested) in [
        ("src/other.crn", "src/other.crn.lock"),
        ("src/other.crn.", "src/other.crn.lock"),
        ("src/other.CRN .", "src/other.CRN.lock"),
    ] {
        assert_eq!(
            suggested_lock_path(Path::new(lock)),
            Path::new(suggested),
            "{lock:?}"
        );
    }
}

#[test]
fn the_lock_offered_for_one_refused_by_name_is_an_argument_the_shell_reads_back() {
    let quoted = if cfg!(windows) {
        r#"`"src/my other.crn.lock"`"#
    } else {
        "`'src/my other.crn.lock'`"
    };
    for (lock, offered) in [
        ("src/other.crn", "`src/other.crn.lock`"),
        ("src/my other.crn", quoted),
    ] {
        assert_eq!(
            lock_name_fix(Path::new(lock)),
            format!("give `--lock` a `.lock` path, such as {offered}"),
        );
    }
}

#[test]
fn the_default_lock_is_refused_only_where_a_link_makes_one_of_its_paths_the_source() {
    let (dir, file) = hut();
    assert_eq!(default_lock_refusal(&file).expect("identified"), None);

    for (name, path) in [
        ("hut.crn.lock.tmp", WritePath::Scratch(Scratch::Staged)),
        ("hut.crn.lock", WritePath::Final),
    ] {
        fs::hard_link(&file, dir.path().join(name)).expect("hard link");
        assert_eq!(
            default_lock_refusal(&file).expect("identified"),
            Some(path),
            "{name}"
        );
    }
}

#[test]
fn a_source_that_is_not_there_refuses_no_lock_path_but_by_name() {
    let dir = tempfile::tempdir().expect("temp dir");
    let file = dir.path().join("missing.crn");

    assert_eq!(
        lock_path_refusal(&file, &file).expect("no file is no error"),
        Some(LockPathRefusal::SourceName)
    );
    assert_eq!(
        lock_path_refusal(&file, &dir.path().join("missing.crn.lock"))
            .expect("no file is no error"),
        None
    );
    assert_eq!(
        default_lock_refusal(&file).expect("no file is no error"),
        None
    );
}

#[cfg(unix)]
#[test]
fn a_lock_path_the_file_system_cannot_answer_for_is_unidentified() {
    let (dir, file) = hut();
    let looped = dir.path().join("notes.tmp");
    std::os::unix::fs::symlink(&looped, &looped).expect("symlink to itself");
    let expected = fs::metadata(&looped).expect_err("a loop reaches no file");
    std::os::unix::fs::symlink("hut.crn.lock.bak", dir.path().join("hut.crn.lock.bak"))
        .expect("symlink to itself");

    let unidentified =
        lock_path_refusal(&file, &dir.path().join("notes")).expect_err("a loop is no answer");
    assert_eq!(
        (unidentified.path, unidentified.error.kind()),
        (looped, expected.kind())
    );
    let unidentified = default_lock_refusal(&file).expect_err("a loop is no answer");
    assert_eq!(unidentified.path, dir.path().join("hut.crn.lock.bak"));
}

/// The file name of the shorter lock path offered for `source` in `dir`.
fn shorter_name(dir: &Path, source: &str) -> Option<String> {
    let lock = shorter_lock_path(&dir.join(source))?;
    let name = lock.file_name().expect("a file name");
    Some(name.to_str().expect("UTF-8").to_owned())
}

#[test]
fn a_shorter_lock_path_is_the_start_of_the_stem_and_a_hash_no_other_source_shares() {
    let dir = tempfile::tempdir().expect("temp dir");
    let stem = "b".repeat(243);
    let start = &stem[..64];
    for (source, lock) in [
        (format!("{stem}.raw.crn"), format!("{start}-aaca0fb7.lock")),
        (format!("{stem}.crn"), format!("{start}-6f9fc694.lock")),
        (
            format!("{}.crn", "木".repeat(83)),
            format!("{}-e09bbf79.lock", "木".repeat(21)),
        ),
    ] {
        assert_eq!(shorter_name(dir.path(), &source), Some(lock), "{source}");
    }
}

#[test]
fn a_shorter_lock_path_is_offered_over_an_earlier_lock_and_not_beside_a_scratch_file() {
    let dir = tempfile::tempdir().expect("temp dir");
    let source = format!("{}.crn", "b".repeat(243));
    let offered = shorter_name(dir.path(), &source).expect("a path is offered");
    let lock = dir.path().join(&offered);

    fs::write(&lock, "").expect("write the lock");
    assert_eq!(shorter_name(dir.path(), &source), Some(offered));

    for scratch in scratch_paths(&lock) {
        fs::write(&scratch, "").expect("write the scratch file");
        assert_eq!(shorter_name(dir.path(), &source), None, "{scratch:?}");
        fs::remove_file(&scratch).expect("remove the scratch file");
    }
}

#[test]
fn a_source_whose_name_the_file_system_does_not_take_refuses_no_lock_path() {
    let dir = tempfile::tempdir().expect("temp dir");
    let source = dir.path().join(format!("{}.crn", "b".repeat(300)));
    assert_eq!(
        lock_path_refusal(&source, &dir.path().join("x.lock")).expect("identified"),
        None,
    );
}

#[test]
fn a_lock_is_obstructed_by_what_keeps_a_file_from_being_written_there() {
    let (dir, file) = hut();
    let lock = dir.path().join("x.lock");
    assert!(LockObstacle::at(&lock).is_none());

    assert!(matches!(
        LockObstacle::at(dir.path()),
        Some(LockObstacle::NotAFile(NotAFile::Directory)),
    ));
    assert!(matches!(
        LockObstacle::at(&dir.path().join("missing").join("x.lock")),
        Some(LockObstacle::MissingDir),
    ));
    for under in [file.join("x.lock"), file.join("sub").join("x.lock")] {
        assert!(
            matches!(
                LockObstacle::at(&under),
                Some(LockObstacle::NotADir(entry)) if entry == file
            ),
            "{}",
            under.display(),
        );
    }
    let staged = Scratch::Staged.of(&lock);
    fs::write(&staged, "").expect("write scratch");
    assert!(matches!(
        LockObstacle::at(&lock),
        Some(LockObstacle::Scratch(taken)) if taken.len() == 1 && taken[0].path == staged
    ));
}

#[test]
fn the_default_lock_is_writable_until_something_stands_at_one_of_its_paths() {
    let (_dir, file) = hut();
    assert!(default_lock_is_writable(&file));
    let scratch = Scratch::Backup.of(&default_lock_path(&file));
    fs::write(scratch, "").expect("write scratch");
    assert!(!default_lock_is_writable(&file));
}

#[test]
fn a_lock_path_for_a_directory_is_a_file_inside_it_or_the_file_before_the_separator() {
    let (dir, file) = hut();
    assert_eq!(
        lock_path_for_directory(&file, dir.path()),
        Some(dir.path().join("hut.crn.lock")),
    );
    assert_eq!(
        lock_path_for_directory(&file, &dir.path().join("x.lock/")),
        Some(dir.path().join("x.lock")),
    );
    for unknown in ["missing/", "missing/absent/.."] {
        assert_eq!(
            lock_path_for_directory(&file, &dir.path().join(unknown)),
            None,
            "{unknown}",
        );
    }
}

use std::io::Write as _;

use super::*;

/// What the file system answers a `create_new` of `path`, as staging makes its scratch file.
fn create_new_error(path: &Path) -> io::Error {
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .expect_err("the scratch file cannot be created")
}

#[test]
fn staging_over_an_entry_at_the_scratch_path_fails_and_leaves_it_as_it_was() {
    let dir = tempfile::TempDir::new().expect("tempdir");
    let path = dir.path().join("hut.nbt");
    let tmp_path = Scratch::Staged.of(&path);
    fs::write(&tmp_path, "mine").expect("plant the file");
    let mut staged = StagedSet::default();
    let failure = staged
        .stage(&path, Kind::Artifact, |file| file.write_all(b"new"))
        .expect_err("the scratch path is taken");
    assert_eq!(
        failure.to_string(),
        format!(
            "creating scratch file `{}` for artifact `{}`: {}",
            tmp_path.display(),
            path.display(),
            create_new_error(&tmp_path),
        )
    );
    assert_eq!(fs::read_to_string(&tmp_path).expect("reads"), "mine");
    assert!(fs::symlink_metadata(&path).is_err(), "nothing is placed");
}

#[test]
fn a_scratch_file_that_cannot_be_created_is_named_and_nothing_is_left() {
    let dir = tempfile::TempDir::new().expect("tempdir");
    let path = dir.path().join("missing").join("hut.crn.lock");
    let tmp_path = Scratch::Staged.of(&path);
    let mut staged = StagedSet::default();
    let failure = staged
        .stage(&path, Kind::Lockfile, |file| file.write_all(b"new"))
        .expect_err("no directory holds the scratch file");
    assert_eq!(
        failure.to_string(),
        format!(
            "creating scratch file `{}` for lockfile `{}`: {}",
            tmp_path.display(),
            path.display(),
            create_new_error(&tmp_path),
        )
    );
    assert!(fs::read_dir(dir.path()).expect("lists").next().is_none());
}

#[test]
fn a_write_that_fails_names_the_file_and_removes_its_scratch_file() {
    let dir = tempfile::TempDir::new().expect("tempdir");
    let path = dir.path().join("hut.nbt");
    let mut staged = StagedSet::default();
    let failure = staged
        .stage(&path, Kind::Artifact, |_| {
            Err(io::Error::other("the disk is full"))
        })
        .expect_err("the write fails");
    assert_eq!(
        failure.to_string(),
        format!("writing artifact `{}`: the disk is full", path.display())
    );
    assert!(fs::read_dir(dir.path()).expect("lists").next().is_none());
}

#[cfg(unix)]
#[test]
fn a_write_failure_escapes_what_would_break_the_line_in_its_path() {
    let failure = StageFailure {
        kind: Kind::Structure,
        step: StageStep::Create,
        final_path: PathBuf::from("a\nb/hut.nbt"),
        source: io::Error::other("the disk is full"),
    };
    assert_eq!(
        failure.to_string(),
        r"creating scratch file `a\nb/hut.nbt.tmp` for structure file `a\nb/hut.nbt`: the disk is full"
    );
}

#[test]
fn a_commit_that_finds_the_backup_path_taken_puts_the_directory_back() {
    let dir = tempfile::TempDir::new().expect("tempdir");
    let path = dir.path().join("hut.nbt");
    fs::write(&path, "old").expect("write the previous build");
    let mut staged = StagedSet::default();
    staged
        .stage(&path, Kind::Artifact, |file| file.write_all(b"new"))
        .expect("stages");
    let backup_path = Scratch::Backup.of(&path);
    fs::write(&backup_path, "mine").expect("plant the file");
    let failure = staged.commit().expect_err("the backup path is taken");
    assert_eq!(
        failure.to_string(),
        format!(
            "the existing artifact could not be moved aside to `{}`: entity already exists",
            backup_path.display()
        ),
    );
    assert_eq!(fs::read_to_string(&path).expect("reads"), "old");
    assert_eq!(fs::read_to_string(&backup_path).expect("reads"), "mine");
    assert!(
        fs::symlink_metadata(Scratch::Staged.of(&path)).is_err(),
        "the staged file is thrown away"
    );
}

#[test]
fn a_commit_that_finds_a_later_backup_path_taken_puts_every_earlier_file_back() {
    let dir = tempfile::TempDir::new().expect("tempdir");
    let (first, second) = (dir.path().join("a.nbt"), dir.path().join("b.nbt"));
    fs::write(&first, "old-a").expect("write the previous build");
    fs::write(&second, "old-b").expect("write the previous build");
    let mut staged = StagedSet::default();
    for path in [&first, &second] {
        staged
            .stage(path, Kind::Artifact, |file| file.write_all(b"new"))
            .expect("stages");
    }
    let backup_path = Scratch::Backup.of(&second);
    fs::write(&backup_path, "mine").expect("plant the file");
    let failure = staged
        .commit()
        .expect_err("the second backup path is taken");
    assert_eq!(
        failure.to_string(),
        format!(
            "the existing artifact could not be moved aside to `{}`: entity already exists",
            backup_path.display()
        ),
    );
    let mut left: Vec<(String, String)> = fs::read_dir(dir.path())
        .expect("lists")
        .map(|entry| {
            let entry = entry.expect("an entry");
            let body = fs::read_to_string(entry.path()).expect("reads");
            (entry.file_name().to_string_lossy().into_owned(), body)
        })
        .collect();
    left.sort();
    assert_eq!(
        left,
        [
            ("a.nbt", "old-a"),
            ("b.nbt", "old-b"),
            ("b.nbt.bak", "mine")
        ]
        .map(|(name, body)| (name.to_owned(), body.to_owned()))
    );
}

use cairn_lang_core::MAX_ARTIFACT_STEM_BYTES;

use super::*;
use crate::java_structure::{OutputExt, output_filename};

#[test]
fn a_file_is_written_through_its_path_with_tmp_and_with_bak_added() {
    assert_eq!(
        reserved_paths(Path::new("out/hut.nbt")),
        [
            PathBuf::from("out/hut.nbt"),
            PathBuf::from("out/hut.nbt.tmp"),
            PathBuf::from("out/hut.nbt.bak"),
        ],
    );
    assert_eq!(
        scratch_paths(Path::new("out/hut.nbt")),
        [
            PathBuf::from("out/hut.nbt.tmp"),
            PathBuf::from("out/hut.nbt.bak"),
        ],
    );
}

#[test]
fn the_path_reaching_a_file_is_the_first_that_names_it() {
    let dir = tempfile::tempdir().expect("temp dir");
    for name in ["hut.nbt", "notes.tmp", "notes.bak"] {
        std::fs::write(dir.path().join(name), "").expect("write file");
    }
    let reached = |file: &str, final_path: &str| {
        let file = NamedFile::at(&dir.path().join(file))
            .expect("identified")
            .expect("there");
        WritePath::reaching(&file, &dir.path().join(final_path)).expect("identified")
    };
    let by_name = |path| {
        Some(Reached {
            path,
            by: Reach::Name,
        })
    };

    assert_eq!(reached("hut.nbt", "hut.nbt"), by_name(WritePath::Final));
    assert_eq!(
        reached("notes.tmp", "notes"),
        by_name(WritePath::Scratch(Scratch::Staged))
    );
    assert_eq!(
        reached("notes.bak", "notes"),
        by_name(WritePath::Scratch(Scratch::Backup))
    );
    assert_eq!(reached("hut.nbt", "./hut.nbt"), by_name(WritePath::Final));
    assert_eq!(reached("hut.nbt", "hut"), None);
    assert_eq!(reached("notes.tmp", "notes.tmp"), by_name(WritePath::Final));
}

#[test]
fn a_scratch_path_linked_to_a_file_reaches_it_through_the_link() {
    let dir = tempfile::tempdir().expect("temp dir");
    let source = dir.path().join("hut.crn");
    std::fs::write(&source, "").expect("write file");
    std::fs::hard_link(&source, dir.path().join("hut.nbt.tmp")).expect("hard link");
    let source = NamedFile::at(&source).expect("identified").expect("there");

    assert_eq!(
        WritePath::reaching(&source, &dir.path().join("hut.nbt")).expect("identified"),
        Some(Reached {
            path: WritePath::Scratch(Scratch::Staged),
            by: Reach::Link,
        }),
    );
}

#[test]
fn a_path_that_is_or_asks_for_a_directory_is_no_files() {
    let dir = tempfile::tempdir().expect("temp dir");
    let at = |path: &str| {
        let why = NotAFile::at(&dir.path().join(path));
        why.map(|why| why.to_string())
    };
    std::fs::create_dir(dir.path().join("locks")).expect("make directory");
    std::fs::write(dir.path().join("x.lock"), "").expect("write file");

    for (path, why) in [
        ("locks", Some("is a directory")),
        ("locks/", Some("is a directory")),
        (".", Some("is a directory")),
        ("locks/..", Some("is a directory")),
        (
            "x.lock/",
            Some("ends in a separator as a directory's path does"),
        ),
        (
            "missing/",
            Some("ends in a separator as a directory's path does"),
        ),
        ("missing/.", Some("names no file")),
        ("missing/absent/..", Some("names no file")),
        ("x.lock", None),
        ("missing", None),
        ("missing/x.", None),
    ] {
        assert_eq!(at(path).as_deref(), why, "{path}");
    }
    assert_eq!(NotAFile::at(Path::new("")), Some(NotAFile::Unnamed));
}

#[test]
fn each_scratch_path_holding_an_entry_is_occupied() {
    let dir = tempfile::tempdir().expect("temp dir");
    let file = dir.path().join("hut.nbt");
    let occupied = || -> Vec<(PathBuf, bool)> {
        occupied_scratch(&file)
            .into_iter()
            .map(|scratch| (scratch.path, scratch.unlookable.is_some()))
            .collect()
    };
    assert_eq!(occupied(), []);

    let [staged, backup] = scratch_paths(&file);
    std::fs::create_dir(&backup).expect("make directory");
    assert_eq!(occupied(), [(backup.clone(), false)]);
    std::fs::write(&staged, "").expect("write file");
    assert_eq!(occupied(), [(staged, false), (backup, false)]);
}

/// Every [`OutputExt`]: a variant added to it fails this match until it is listed here too.
fn every_ext() -> [OutputExt; 4] {
    let every = [
        OutputExt::Nbt,
        OutputExt::Mcstructure,
        OutputExt::Litematic,
        OutputExt::Schem,
    ];
    for ext in every {
        match ext {
            OutputExt::Nbt | OutputExt::Mcstructure | OutputExt::Litematic | OutputExt::Schem => {}
        }
    }
    every
}

#[test]
fn the_longest_path_a_build_writes_for_the_longest_stem_fills_a_file_name() {
    let stem = "a".repeat(MAX_ARTIFACT_STEM_BYTES);

    let longest = every_ext()
        .into_iter()
        .flat_map(|ext| reserved_paths(Path::new(&output_filename(&stem, ext))))
        .map(|path| path.as_os_str().len())
        .max();

    assert_eq!(longest, Some(255));
}

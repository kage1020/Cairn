use super::*;

#[test]
fn the_folders_made_are_the_missing_ones_and_go_back_innermost_first() {
    let dir = tempfile::tempdir().expect("temp dir");
    fs::create_dir(dir.path().join("a")).expect("make the folder already there");
    let folder = dir.path().join("a").join("b").join("c");
    let mut made = Vec::new();

    make_folders(&folder, &mut made).expect("the folders can be made");

    assert_eq!(
        made,
        [dir.path().join("a").join("b"), folder.clone()],
        "only the missing folders are made, the outermost first"
    );
    assert!(folder.is_dir());
    remove_folders(&made);
    assert!(!dir.path().join("a").join("b").exists());
    assert!(
        dir.path().join("a").is_dir(),
        "a folder already there stays"
    );
}

#[test]
fn a_folder_holding_a_file_is_left_in_place() {
    let dir = tempfile::tempdir().expect("temp dir");
    let folder = dir.path().join("a").join("b");
    let mut made = Vec::new();
    make_folders(&folder, &mut made).expect("the folders can be made");
    fs::write(folder.join("kept.txt"), "mine").expect("write a file");

    remove_folders(&made);

    assert_eq!(
        fs::read_to_string(folder.join("kept.txt")).expect("the file stays"),
        "mine"
    );
}

#[test]
fn a_file_at_or_above_the_folder_is_named_and_nothing_is_made() {
    let dir = tempfile::tempdir().expect("temp dir");
    let notes = dir.path().join("notes.txt");
    fs::write(&notes, "mine").expect("write a file");
    for folder in [notes.clone(), notes.join("b").join("c")] {
        let mut made = Vec::new();

        let failure = make_folders(&folder, &mut made).expect_err("a file is in the way");

        assert_eq!(
            (failure.to_string(), made),
            (format!("`{}` is not a directory", notes.display()), vec![]),
            "{}",
            folder.display(),
        );
    }
    assert_eq!(fs::read_to_string(&notes).expect("the file stays"), "mine");
}

#[cfg(unix)]
#[test]
fn a_folder_that_exists_by_the_time_it_is_made_is_taken_as_it_is() {
    let dir = tempfile::tempdir().expect("temp dir");
    // `gone/..` looks missing until `gone` is made, and then is `dir` itself.
    let folder = dir.path().join("gone").join("..").join("b");
    let mut made = Vec::new();

    make_folders(&folder, &mut made).expect("the folders can be made");

    assert_eq!(made, [dir.path().join("gone"), folder]);
    assert!(dir.path().join("b").is_dir());
}

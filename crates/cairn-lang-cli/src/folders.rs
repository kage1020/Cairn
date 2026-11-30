//! The folders a run makes for the files it writes, and taking them back when it writes none.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Makes `folder` and the folders above it that are missing, adding each made to `made`, the
/// outermost first.
///
/// # Errors
///
/// The folder that could not be made, with why.
pub(crate) fn make_folders(
    folder: &Path,
    made: &mut Vec<PathBuf>,
) -> Result<(), (PathBuf, io::Error)> {
    // A relative path's last ancestor is empty, which names the current directory.
    let missing: Vec<&Path> = folder
        .ancestors()
        .take_while(|ancestor| {
            !ancestor.as_os_str().is_empty() && fs::symlink_metadata(ancestor).is_err()
        })
        .collect();
    for folder in missing.into_iter().rev() {
        fs::create_dir(folder).map_err(|err| (folder.to_path_buf(), err))?;
        made.push(folder.to_path_buf());
    }
    Ok(())
}

/// Removes the folders a failed run made, innermost first, leaving any that is not empty.
pub(crate) fn remove_folders(made: &[PathBuf]) {
    for folder in made.iter().rev() {
        let _ = fs::remove_dir(folder);
    }
}

#[cfg(test)]
mod tests {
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
}

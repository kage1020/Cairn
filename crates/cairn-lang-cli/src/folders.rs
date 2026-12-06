//! The folders a run makes for the files it writes, and taking them back when it is refused or
//! fails.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Why a folder could not be made.
#[derive(Debug)]
pub(crate) enum FolderFailure {
    /// The nearest entry at or above the folder that exists, which is not a directory.
    NotADirectory(PathBuf),
    /// A folder whose making failed, with why.
    Unmade(PathBuf, io::Error),
}

impl FolderFailure {
    /// The kind of error the system gave, `NotADirectory` for an entry in the way.
    pub(crate) fn error_kind(&self) -> io::ErrorKind {
        match self {
            Self::NotADirectory(_) => io::ErrorKind::NotADirectory,
            Self::Unmade(_, err) => err.kind(),
        }
    }
}

impl fmt::Display for FolderFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotADirectory(entry) => write!(f, "`{}` is not a directory", entry.display()),
            Self::Unmade(folder, err) => write!(f, "creating `{}`: {err}", folder.display()),
        }
    }
}

/// The nearest of `path` and the entries above it that exists, a symbolic link included, or
/// `None` when only the current directory does.
pub(crate) fn nearest_entry(path: &Path) -> Option<&Path> {
    // A relative path's last ancestor is empty, which names the current directory.
    path.ancestors()
        .take_while(|ancestor| !ancestor.as_os_str().is_empty())
        .find(|ancestor| fs::symlink_metadata(ancestor).is_ok())
}

/// The nearest entry at or above `folder` that exists, when it is no directory, so that `folder`
/// cannot be made; a symbolic link to nothing is one.
pub(crate) fn entry_in_the_way(folder: &Path) -> Option<&Path> {
    nearest_entry(folder).filter(|entry| !entry.is_dir())
}

/// `folder` and the folders above it that are missing, the outermost first.
pub(crate) fn missing_folders(folder: &Path) -> Vec<&Path> {
    let nearest = nearest_entry(folder);
    let mut missing: Vec<&Path> = folder
        .ancestors()
        .take_while(|ancestor| Some(*ancestor) != nearest && !ancestor.as_os_str().is_empty())
        .collect();
    missing.reverse();
    missing
}

/// Makes `folder` and the folders above it that are missing, adding each made to `made`, the
/// outermost first.
///
/// # Errors
///
/// The entry in the way that is not a directory, or the folder that could not be made, with why.
pub(crate) fn make_folders(folder: &Path, made: &mut Vec<PathBuf>) -> Result<(), FolderFailure> {
    if let Some(entry) = entry_in_the_way(folder) {
        return Err(FolderFailure::NotADirectory(entry.to_path_buf()));
    }
    for folder in missing_folders(folder) {
        match fs::create_dir(folder) {
            Ok(()) => made.push(folder.to_path_buf()),
            // Made by another run since it was looked at, or a spelling such as `x/..` of one
            // already there, so not this run's to remove.
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists && folder.is_dir() => {}
            Err(err) => return Err(FolderFailure::Unmade(folder.to_path_buf(), err)),
        }
    }
    Ok(())
}

/// Removes the folders a failed run made, innermost first, leaving any that is not empty and
/// warning of any other it cannot remove.
pub(crate) fn remove_folders(made: &[PathBuf]) {
    for folder in made.iter().rev() {
        match fs::remove_dir(folder) {
            Ok(()) => {}
            Err(err)
                if matches!(
                    err.kind(),
                    io::ErrorKind::DirectoryNotEmpty | io::ErrorKind::NotFound
                ) => {}
            Err(err) => errln!(
                "warning: `{}`, made for this run, was left behind: {err}",
                folder.display(),
            ),
        }
    }
}

#[cfg(test)]
mod tests;

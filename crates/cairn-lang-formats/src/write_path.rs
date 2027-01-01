//! The paths a file is written through, its own and the two scratch paths beside it
//! (`spec/versioning-editions` "Provenance and lock").

use std::path::{Path, PathBuf};
use std::{fmt, fs, io};

use crate::file_identity::{NamedFile, Reach, Unidentified, is_absent};

/// One of the paths a file is written through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WritePath {
    /// The file's own path.
    Final,
    /// One of the two scratch paths beside it.
    Scratch(Scratch),
}

/// One of the two scratch paths beside a file's own, through which the file is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scratch {
    /// The file's path with `.tmp` added, written and then renamed to the file's own.
    Staged,
    /// The file's path with `.bak` added, holding the file a write replaces until the new one is
    /// in place.
    Backup,
}

impl Scratch {
    const ALL: [Self; 2] = [Self::Staged, Self::Backup];

    /// This scratch path of the file at `final_path`.
    #[must_use]
    pub fn of(self, final_path: &Path) -> PathBuf {
        let suffix = match self {
            Self::Staged => ".tmp",
            Self::Backup => ".bak",
        };
        let mut raw = final_path.as_os_str().to_owned();
        raw.push(suffix);
        PathBuf::from(raw)
    }
}

/// One of the paths a file is written through that reaches another file, and how it does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reached {
    /// The path that reaches the file.
    pub path: WritePath,
    /// Whether it reaches the file by name or through a link.
    pub by: Reach,
}

impl WritePath {
    /// The first path the file at `final_path` is written through that reaches `file`, its own
    /// path first, and how.
    ///
    /// # Errors
    ///
    /// An [`Unidentified`] when the file system cannot say what one of those paths reaches.
    pub fn reaching(file: &NamedFile, final_path: &Path) -> Result<Option<Reached>, Unidentified> {
        let scratch = Scratch::ALL.map(|scratch| (Self::Scratch(scratch), scratch.of(final_path)));
        for (path, at) in [(Self::Final, final_path.to_path_buf())]
            .into_iter()
            .chain(scratch)
        {
            if let Some(by) = file.reached_by(&at)? {
                return Ok(Some(Reached { path, by }));
            }
        }
        Ok(None)
    }
}

/// The two scratch paths beside the file at `final_path`, `.tmp` first.
#[must_use]
pub fn scratch_paths(final_path: &Path) -> [PathBuf; 2] {
    Scratch::ALL.map(|scratch| scratch.of(final_path))
}

/// Every path the file at `final_path` is written through, its own first.
#[must_use]
pub fn reserved_paths(final_path: &Path) -> [PathBuf; 3] {
    let [staged, backup] = scratch_paths(final_path);
    [final_path.to_path_buf(), staged, backup]
}

/// A scratch path that already holds an entry, or that the file system cannot look at.
#[derive(Debug)]
pub struct OccupiedScratch {
    /// The scratch path.
    pub path: PathBuf,
    /// Why the path could not be looked at, or `None` for an entry there.
    pub unlookable: Option<io::Error>,
}

/// Each scratch path beside `final_path` that holds an entry, a symbolic link included, or that
/// the file system cannot look at.
#[must_use]
pub fn occupied_scratch(final_path: &Path) -> Vec<OccupiedScratch> {
    scratch_paths(final_path)
        .into_iter()
        .filter_map(|path| {
            let unlookable = match fs::symlink_metadata(&path) {
                // Under a file where a directory should be, another check or the write reports
                // the real fault.
                Err(err) if is_absent(&err) => return None,
                Ok(_) => None,
                Err(err) => Some(err),
            };
            Some(OccupiedScratch { path, unlookable })
        })
        .collect()
}

/// The nearest of `path` and the entries above it that exists, a symbolic link included, or
/// `None` when only the current directory does.
#[must_use]
pub fn nearest_entry(path: &Path) -> Option<&Path> {
    // A relative path's last ancestor is empty, which names the current directory.
    path.ancestors()
        .take_while(|ancestor| !ancestor.as_os_str().is_empty())
        .find(|ancestor| fs::symlink_metadata(ancestor).is_ok())
}

/// Why no file can be written at a path, whatever else is there, worded to follow the path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotAFile {
    /// A directory is there, or a link to one.
    Directory,
    /// The path ends in a separator.
    TrailingSeparator,
    /// The path is empty or its last component is `.` or `..`.
    Unnamed,
}

impl NotAFile {
    /// Why no file can be written at `path`, or `None` when its spelling and what is there allow
    /// one.
    #[must_use]
    pub fn at(path: &Path) -> Option<Self> {
        if path.is_dir() {
            Some(Self::Directory)
        } else if ends_in_separator(path) {
            Some(Self::TrailingSeparator)
        } else if path.file_name().is_none() || ends_in_dot_component(path) {
            Some(Self::Unnamed)
        } else {
            None
        }
    }
}

impl fmt::Display for NotAFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Directory => "is a directory",
            Self::TrailingSeparator => "ends in a separator as a directory's path does",
            Self::Unnamed => "names no file",
        })
    }
}

/// Whether `path` ends in a `.` component, which [`Path::file_name`] passes over.
fn ends_in_dot_component(path: &Path) -> bool {
    matches!(
        path.as_os_str().as_encoded_bytes(),
        [.., before, b'.'] if std::path::is_separator(char::from(*before))
    )
}

/// Whether `path` is spelled with a separator at its end, which asks for a directory.
#[must_use]
pub fn ends_in_separator(path: &Path) -> bool {
    path.as_os_str()
        .as_encoded_bytes()
        .last()
        .is_some_and(|&byte| std::path::is_separator(char::from(byte)))
}

#[cfg(test)]
mod tests;

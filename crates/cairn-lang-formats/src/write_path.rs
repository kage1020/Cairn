//! The paths a file is written through, its own and the two scratch paths beside it
//! (`spec/versioning-editions` "Provenance and lock").

use std::path::{Path, PathBuf};

use crate::file_identity::{NamedFile, Reach, Unidentified};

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

#[cfg(test)]
mod tests;

//! Where `cairn compile` writes a source's lock, and the paths it refuses to write it at
//! (`spec/versioning-editions` "Provenance and lock").

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use crate::file_identity::{NamedFile, Unidentified};
use crate::write_path::{Reached, WritePath};

/// `<source>.lock`, keeping `.crn` so no two sources share a lock.
#[must_use]
pub fn default_lock_path(source: &Path) -> PathBuf {
    let mut path = source.as_os_str().to_owned();
    path.push(".lock");
    PathBuf::from(path)
}

/// The directory a lock at `lock` is written into, `.` for a bare file name.
#[must_use]
pub fn lock_dir(lock: &Path) -> &Path {
    lock.parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}

/// Why `cairn compile` refuses a `--lock` path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockPathRefusal {
    /// The lock would be written through a path that reaches the source's file.
    Source(Reached),
    /// The path's file name ends in `.crn`, in any letter case, past any trailing dots or spaces.
    SourceName,
}

/// Why `cairn compile` refuses `--lock lock` for `source`, or `None` when neither the source nor a
/// `.crn` name stands in the way.
///
/// # Errors
///
/// An [`Unidentified`] when the file system cannot say whether a path the lock is written through
/// reaches the source.
pub fn lock_path_refusal(
    source: &Path,
    lock: &Path,
) -> Result<Option<LockPathRefusal>, Unidentified> {
    if let Some(reached) = reaching_source(source, lock)? {
        return Ok(Some(LockPathRefusal::Source(reached)));
    }
    Ok(lock
        .file_name()
        .is_some_and(names_a_source)
        .then_some(LockPathRefusal::SourceName))
}

/// The path through which `cairn compile` would write `<source>.lock` over the source, or `None`
/// when it writes there.
///
/// # Errors
///
/// An [`Unidentified`] when the file system cannot say whether one of those paths reaches the
/// source.
pub fn default_lock_refusal(source: &Path) -> Result<Option<WritePath>, Unidentified> {
    // Every path `<source>.lock` is written through is named apart from the source, so only a
    // link makes one of them the source.
    Ok(reaching_source(source, &default_lock_path(source))?.map(|reached| reached.path))
}

/// The `.lock` path to give in place of a `--lock` refused as [`LockPathRefusal::SourceName`].
#[must_use]
pub fn suggested_lock_path(lock: &Path) -> PathBuf {
    match lock.to_str() {
        Some(text) => default_lock_path(Path::new(text.trim_end_matches(['.', ' ']))),
        None => default_lock_path(lock),
    }
}

/// A lock path for `source` shorter than `<source>.lock`, for one whose name is too long for the
/// file system, or `None` when no such path is known to be one `cairn compile` writes.
#[must_use]
pub fn shorter_lock_path(source: &Path) -> Option<PathBuf> {
    /// The most bytes a lock's stem takes: the 255 a file name holds, less the longest scratch
    /// suffix.
    const MAX_STEM_BYTES: usize = 255 - ".lock.tmp".len();
    let stem = source.file_stem()?.to_str()?;
    let stem = stem.strip_suffix(".raw").unwrap_or(stem);
    let stem = &stem[..stem.floor_char_boundary(MAX_STEM_BYTES)];
    let lock = source.with_file_name(format!("{stem}.lock"));
    matches!(lock_path_refusal(source, &lock), Ok(None)).then_some(lock)
}

/// Whether a file `name` ends in `.crn`, in any case.
fn names_a_source(name: &OsStr) -> bool {
    // Windows drops a name's trailing dots and spaces, so `other.crn.` opens `other.crn`.
    name.to_string_lossy()
        .trim_end_matches(['.', ' '])
        .to_ascii_lowercase()
        .ends_with(".crn")
}

/// The first path a lock at `lock` is written through that reaches `source`'s file.
fn reaching_source(source: &Path, lock: &Path) -> Result<Option<Reached>, Unidentified> {
    match NamedFile::at(source)? {
        Some(source) => WritePath::reaching(&source, lock),
        None => Ok(None),
    }
}

#[cfg(test)]
mod tests;

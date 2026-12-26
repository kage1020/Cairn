//! Where `cairn compile` writes a source's lock, and the paths it refuses to write it at
//! (`spec/versioning-editions` "Provenance and lock").

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use cairn_lang_core::lock::HashHex;
use cairn_lang_core::suggest::code_span;

use crate::file_identity::{NamedFile, Unidentified};
use crate::shell::shell_argument;
use crate::write_path::{
    NotAFile, OccupiedScratch, Reached, WritePath, nearest_entry, occupied_scratch,
};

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

/// What stands in the way of writing a lock at a path [`lock_path_refusal`] allows.
#[derive(Debug)]
pub enum LockObstacle {
    /// The path cannot be a file's.
    NotAFile(NotAFile),
    /// The directory the lock is written into does not exist.
    MissingDir,
    /// This entry is where the directory the lock is written into, or one above it, should be.
    NotADir(PathBuf),
    /// These scratch paths, one or both, are taken or cannot be looked at.
    Scratch(Vec<OccupiedScratch>),
}

impl LockObstacle {
    /// What stands in the way of a lock at `lock`, or `None` when `cairn compile` can write one.
    #[must_use]
    pub fn at(lock: &Path) -> Option<Self> {
        if let Some(why) = NotAFile::at(lock) {
            return Some(Self::NotAFile(why));
        }
        let dir = lock_dir(lock);
        if !dir.is_dir() {
            return Some(match nearest_entry(dir) {
                Some(entry) if !entry.is_dir() => Self::NotADir(entry.to_path_buf()),
                _ => Self::MissingDir,
            });
        }
        let taken = occupied_scratch(lock);
        (!taken.is_empty()).then_some(Self::Scratch(taken))
    }
}

/// Whether `cairn compile` without `--lock` writes `<source>.lock`, so a note may offer leaving
/// the flag out.
#[must_use]
pub fn default_lock_is_writable(source: &Path) -> bool {
    matches!(default_lock_refusal(source), Ok(None))
        && LockObstacle::at(&default_lock_path(source)).is_none()
}

/// The fix for a `--lock` that [`NotAFile`] says is no file's, as a note says it.
#[must_use]
pub fn lock_directory_fix(source: &Path, lock: &Path) -> String {
    lock_path_fix(lock_path_for_directory(source, lock))
}

/// The `.lock` path to give for `source` in place of `lock`, which [`NotAFile`] says is no
/// file's: one inside a directory, or the file a separator follows. `None` when neither is known.
fn lock_path_for_directory(source: &Path, lock: &Path) -> Option<PathBuf> {
    if lock.is_dir() {
        return default_lock_path(source)
            .file_name()
            .map(|name| lock.join(name));
    }
    let file = lock.components().as_path();
    (NotAFile::at(file).is_none() && file.extension() == Some(OsStr::new("lock")))
        .then(|| file.to_path_buf())
}

/// The fix for a `--lock` refused as [`LockPathRefusal::SourceName`], as a note says it.
#[must_use]
pub fn lock_name_fix(lock: &Path) -> String {
    lock_path_fix(Some(suggested_lock_path(lock)))
}

/// The fix for a `--lock` to be replaced, naming the path `such` where a shell reads it back.
fn lock_path_fix(such: Option<PathBuf>) -> String {
    let fix = "give `--lock` a `.lock` path";
    such.and_then(|path| shell_argument(&path)).map_or_else(
        || fix.to_owned(),
        |argument| format!("{fix}, such as {}", code_span(&argument)),
    )
}

/// The `.lock` path to give in place of a `--lock` refused as [`LockPathRefusal::SourceName`].
fn suggested_lock_path(lock: &Path) -> PathBuf {
    match lock.to_str() {
        Some(text) => default_lock_path(Path::new(text.trim_end_matches(['.', ' ']))),
        None => default_lock_path(lock),
    }
}

/// A lock path beside `source` with a shorter name than `<source>.lock`, for one too long for the
/// file system, or `None` where `cairn compile` would not write it.
#[must_use]
pub fn shorter_lock_path(source: &Path) -> Option<PathBuf> {
    /// The most bytes of the source's stem the name keeps, short of any file system's limit.
    const STEM_BYTES: usize = 64;
    let name = source.file_name()?;
    let stem = source.file_stem()?.to_str()?;
    let stem = stem.strip_suffix(".raw").unwrap_or(stem);
    let stem = &stem[..stem.floor_char_boundary(STEM_BYTES)];
    // The cut stem alone would give two sources one lock.
    let hash = HashHex::from_bytes(name.as_encoded_bytes());
    let (_, digits) = hash.as_str().split_once(':')?;
    let lock = source.with_file_name(format!("{stem}-{}.lock", &digits[..8]));
    let written =
        matches!(lock_path_refusal(source, &lock), Ok(None)) && LockObstacle::at(&lock).is_none();
    written.then_some(lock)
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

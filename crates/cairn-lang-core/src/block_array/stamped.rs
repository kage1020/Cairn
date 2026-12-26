//! The structure file whose stamp pins a build, and the fix that moves the stamp
//! (`spec/ecosystem-interop` "The report").

use crate::edition::Edition;

/// A structure file whose stamp is the target a source is built at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StampedFile {
    /// Its name.
    pub name: String,
    /// The edition it is stamped with.
    pub edition: Edition,
    /// The version it is stamped with.
    pub mc_version: String,
    /// Each target of the edition the file may be saved at, oldest first, with those a file saved
    /// at it can be stamped with.
    pub stamps: Vec<(String, Vec<String>)>,
}

impl StampedFile {
    /// The file, offered to be saved only at targets whose files are stamped only with versions of
    /// `admitted`.
    #[must_use]
    pub fn saved_within(mut self, admitted: &[&str]) -> Self {
        let admits = |version: &String| admitted.contains(&version.as_str());
        self.stamps.retain(|(target, stamps)| {
            *target == self.mc_version || (admits(target) && stamps.iter().all(admits))
        });
        self
    }

    /// The target nearest the stamp, a later one ahead of an earlier, whose files are stamped only
    /// with versions of `clearing`.
    #[must_use]
    pub fn resave_at(&self, clearing: &[String]) -> Option<&str> {
        let stamped = self
            .stamps
            .iter()
            .position(|(target, _)| *target == self.mc_version)?;
        let (before, after) = self.stamps.split_at(stamped);
        after
            .iter()
            .chain(before.iter().rev())
            .find(|(target, stamps)| {
                clearing.contains(target) && stamps.iter().all(|stamp| clearing.contains(stamp))
            })
            .map(|(target, _)| target.as_str())
    }

    /// The fix that saves the file again at [`Self::resave_at`] of `clearing`.
    pub(crate) fn resave(&self, clearing: &[String]) -> Option<String> {
        let target = self.resave_at(clearing)?;
        Some(format!("save `{}` at {} {target}", self.name, self.edition))
    }
}

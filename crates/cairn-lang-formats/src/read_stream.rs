//! What the readers share over `cairn-lang-nbt`'s pull reader.

use std::io::Read;

use cairn_lang_nbt::tag::{Compound, Tag};
use cairn_lang_nbt::{Event, NbtReadError, NbtReader};

use crate::volume::MAX_HELD_NBT;

/// The type id of `TAG_Compound`.
const COMPOUND_ID: u8 = 10;

/// The type id an empty list reads with.
const END_ID: u8 = 0;

/// Whether a list whose items carry `element_type_id` holds compounds, or nothing.
pub(crate) fn lists_compounds(element_type_id: u8) -> bool {
    element_type_id == COMPOUND_ID || element_type_id == END_ID
}

/// The next event inside a compound or list that is open.
pub(crate) fn next_inside<R: Read>(nbt: &mut NbtReader<R>) -> Result<Event, NbtReadError> {
    Ok(nbt
        .next_event()?
        .expect("an open compound or list closes before the root does"))
}

/// Why a reader stopped while it read NBT whole.
#[derive(Debug)]
pub(crate) enum HeldError {
    /// The NBT does not read.
    Nbt(NbtReadError),
    /// Reading the field at this path would take what the reader holds of the file past
    /// [`MAX_HELD_NBT`].
    TooMuch(String),
}

impl From<NbtReadError> for HeldError {
    fn from(err: NbtReadError) -> Self {
        Self::Nbt(err)
    }
}

/// The memory the NBT a reader holds whole of one file takes, which [`MAX_HELD_NBT`] bounds.
#[derive(Debug)]
pub(crate) struct Held {
    taken: usize,
}

impl Held {
    /// None of [`MAX_HELD_NBT`] taken.
    pub(crate) const fn new() -> Self {
        Self { taken: 0 }
    }

    /// What is left of the open compound or list at `path`, read whole and kept; refused past
    /// [`MAX_HELD_NBT`], the reader failing from then on.
    pub(crate) fn rest<R: Read>(
        &mut self,
        nbt: &mut NbtReader<R>,
        path: impl FnOnce() -> String,
    ) -> Result<Tag, HeldError> {
        let (tag, taken) = self.read(nbt, path)?;
        self.taken = self.taken.saturating_add(taken);
        Ok(tag)
    }

    /// [`Self::rest`] of the open compound.
    pub(crate) fn rest_of_compound<R: Read>(
        &mut self,
        nbt: &mut NbtReader<R>,
        path: impl FnOnce() -> String,
    ) -> Result<Compound, HeldError> {
        let Tag::Compound(compound) = self.rest(nbt, path)? else {
            unreachable!("the rest of a compound reads as a compound");
        };
        Ok(compound)
    }

    /// [`Self::rest`] for a caller that drops the tag before it reads on, so none of it is kept.
    pub(crate) fn passing<R: Read>(
        &self,
        nbt: &mut NbtReader<R>,
        path: impl FnOnce() -> String,
    ) -> Result<Tag, HeldError> {
        Ok(self.read(nbt, path)?.0)
    }

    /// Keeps `bytes` the caller holds of the field at `path` without reading it whole; refused
    /// past [`MAX_HELD_NBT`].
    pub(crate) fn charge(
        &mut self,
        bytes: usize,
        path: impl FnOnce() -> String,
    ) -> Result<(), HeldError> {
        self.taken = self.taken.saturating_add(bytes);
        if self.taken > MAX_HELD_NBT {
            return Err(HeldError::TooMuch(path()));
        }
        Ok(())
    }

    fn read<R: Read>(
        &self,
        nbt: &mut NbtReader<R>,
        path: impl FnOnce() -> String,
    ) -> Result<(Tag, usize), HeldError> {
        nbt.read_rest_within(MAX_HELD_NBT.saturating_sub(self.taken))
            .map_err(|err| match err {
                NbtReadError::HeldTooMuch { .. } => HeldError::TooMuch(path()),
                err => HeldError::Nbt(err),
            })
    }
}

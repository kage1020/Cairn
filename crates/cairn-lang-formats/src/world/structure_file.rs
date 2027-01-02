//! The `DataVersion` a Java structure file is stamped with, read without building its blocks.

use std::fmt;
use std::io::Read;

use cairn_lang_nbt::tag::Tag;
use cairn_lang_nbt::{Event, NbtReadError, NbtReader};
use thiserror::Error;

use super::entries::{self, Body, for_each_entry, open_root};
use super::level_dat::GZIP_MAGIC;

/// Why bytes give no Java structure's `DataVersion`.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum StructureFileError {
    /// A Bedrock `.mcstructure`: uncompressed little-endian NBT with `format_version` and
    /// `structure`.
    #[error("is a Bedrock `.mcstructure`")]
    Bedrock,
    /// Not gzip, and not a `.mcstructure`.
    #[error("is not gzip-compressed")]
    NotGzip,
    /// Gzip whose NBT does not decode, or whose gzip stream does not.
    #[error("does not decode as NBT: {0}")]
    Nbt(#[source] NbtReadError),
    /// Another format's file, which the game does not load.
    #[error("is a {0} schematic")]
    Schematic(SchematicFormat),
    /// NBT whose root lacks a list a structure has.
    #[error("is not a structure file: its root has no {missing}")]
    NotAStructure {
        /// The lists missing.
        missing: MissingLists,
    },
    /// A structure with no integer `DataVersion` at its root.
    #[error("has no integer `DataVersion`")]
    NoDataVersion,
}

/// A format schematics are kept in outside the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchematicFormat {
    /// Litematica's `.litematic`.
    Litematic,
    /// Sponge's `.schem`.
    Schem,
}

impl fmt::Display for SchematicFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Litematic => "Litematica `.litematic`",
            Self::Schem => "Sponge `.schem`",
        })
    }
}

/// A list a structure file's root holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StructureList {
    /// `size`, the structure's extent.
    Size,
    /// `blocks`, the blocks placed.
    Blocks,
    /// `palette`, or `palettes` in a file that holds several.
    Palette,
}

impl fmt::Display for StructureList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Size => "`size`",
            Self::Blocks => "`blocks`",
            Self::Palette => "`palette` or `palettes`",
        })
    }
}

/// The lists a structure file's root lacks, at least one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingLists(Vec<StructureList>);

impl MissingLists {
    /// The lists missing, in the order [`StructureList`] declares them.
    #[must_use]
    pub fn lists(&self) -> &[StructureList] {
        &self.0
    }
}

impl fmt::Display for MissingLists {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (at, list) in self.0.iter().enumerate() {
            if at > 0 {
                f.write_str(", ")?;
            }
            write!(f, "{list}")?;
        }
        Ok(())
    }
}

/// The `DataVersion` at the root of the Java structure file `bytes`.
///
/// # Errors
///
/// [`StructureFileError`], naming which of its ways `bytes` fails to be a stamped structure.
pub fn read_structure_data_version(bytes: &[u8]) -> Result<i32, StructureFileError> {
    if !bytes.starts_with(&GZIP_MAGIC) {
        return Err(if is_mcstructure(bytes) {
            StructureFileError::Bedrock
        } else {
            StructureFileError::NotGzip
        });
    }
    let stamp = read_stamp(entries::java_gzip(bytes)).map_err(StructureFileError::Nbt)?;
    let [size, blocks, palette, palettes] = stamp.lists;
    let missing: Vec<StructureList> = [
        (size, StructureList::Size),
        (blocks, StructureList::Blocks),
        (palette || palettes, StructureList::Palette),
    ]
    .into_iter()
    .filter_map(|(held, list)| (!held).then_some(list))
    .collect();
    if let Some(format) = stamp.schematic
        && !missing.is_empty()
    {
        return Err(StructureFileError::Schematic(format));
    }
    if !missing.is_empty() {
        return Err(StructureFileError::NotAStructure {
            missing: MissingLists(missing),
        });
    }
    stamp.data_version.ok_or(StructureFileError::NoDataVersion)
}

/// The blocks the Java structure file `bytes` spans on each axis, the three integers its root's
/// `size` holds, or `None` where it holds no such list.
///
/// # Errors
///
/// [`NbtReadError`], for bytes that are not gzip NBT.
pub fn read_structure_size(bytes: &[u8]) -> Result<Option<[i32; 3]>, NbtReadError> {
    let mut nbt = entries::java_gzip(bytes);
    open_root(&mut nbt)?;
    let mut size = None;
    for_each_entry(&mut nbt, |nbt, entry| {
        if entry.name == "size" {
            size = match entry.body {
                Body::List => integers(nbt)?.try_into().ok(),
                Body::Compound | Body::Value(_) => None,
            };
        }
        Ok(())
    })?;
    Ok(size)
}

/// The first integers of the list `nbt` is in, one past the three a size holds at most.
fn integers<R: Read>(nbt: &mut NbtReader<R>) -> Result<Vec<i32>, NbtReadError> {
    let mut held = Vec::new();
    while held.len() <= 3
        && let Some(Event::Value {
            tag: Tag::Int(value),
            ..
        }) = nbt.next_event()?
    {
        held.push(value);
    }
    Ok(held)
}

/// The keys of the root lists a structure has: `size`, `blocks`, and `palette` or `palettes`.
const LIST_KEYS: [&str; 4] = ["size", "blocks", "palette", "palettes"];

/// What a structure file's root says of it, each entry the last under its key as the game keeps.
#[derive(Debug, Default)]
struct Stamp {
    /// An integer `DataVersion`.
    data_version: Option<i32>,
    /// Whether the entry under each of [`LIST_KEYS`] is a list.
    lists: [bool; 4],
    /// The schematic format whose root holds one of the entries.
    schematic: Option<SchematicFormat>,
}

/// The format of the schematic whose root holds a compound or value under `key`: a `.schem` keeps
/// everything in `Schematic` from version 3 on, and its blocks in `BlockData` before.
fn schematic_holding(key: &str) -> Option<SchematicFormat> {
    match key {
        "Regions" => Some(SchematicFormat::Litematic),
        "Schematic" | "BlockData" => Some(SchematicFormat::Schem),
        _ => None,
    }
}

fn read_stamp<R: Read>(mut nbt: NbtReader<R>) -> Result<Stamp, NbtReadError> {
    open_root(&mut nbt)?;
    let mut stamp = Stamp::default();
    for_each_entry(&mut nbt, |_, entry| {
        if entry.name == "DataVersion" {
            stamp.data_version = match entry.body {
                Body::Value(Tag::Int(version)) => Some(version),
                _ => None,
            };
        } else if let Some(at) = LIST_KEYS.iter().position(|key| *key == entry.name) {
            stamp.lists[at] = matches!(entry.body, Body::List);
        }
        stamp.schematic = stamp.schematic.or_else(|| schematic_holding(&entry.name));
        Ok(())
    })?;
    // The gzip trailer is read past the root, and its checksum is what finds a corrupted body.
    nbt.finish()?;
    Ok(stamp)
}

fn is_mcstructure(bytes: &[u8]) -> bool {
    let mut nbt = entries::bedrock(bytes);
    let (mut format_version, mut structure) = (false, false);
    let read = open_root(&mut nbt).and_then(|()| {
        for_each_entry(&mut nbt, |_, entry| {
            format_version |= entry.name == "format_version";
            structure |= entry.name == "structure";
            Ok(())
        })
    });
    read.is_ok() && format_version && structure
}

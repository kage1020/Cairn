//! Reads a `.mcstructure`, holding each `block_indices` layer as a list of indices, in whatever
//! order the file stores its fields.

use std::collections::HashSet;
use std::io::Read;

use cairn_lang_core::block_array::{
    BlockState, Dims, MAX_STRUCTURE_VOLUME, PALETTE_CAPACITY, PaletteIndex,
};
use cairn_lang_core::ids::shown_text;
use cairn_lang_nbt::tag::{Compound, Tag};
use cairn_lang_nbt::{Event, NbtReadError, NbtReader};
use indexmap::IndexMap;
use thiserror::Error;

use crate::dims::{read_extents, saturating_volume};
use crate::read_stream::{Held, HeldError, ReadOnce, next_inside};
use crate::volume::MAX_HELD_NBT;
use crate::volume::{StoredBlockEntity, VolumeError, take_block_entity_id};

/// The `format_version` read, the only one the game saves.
const FORMAT_VERSION: i32 = 1;

/// A `.mcstructure` as read.
#[derive(Debug, Clone, PartialEq)]
pub struct StoredMcStructure {
    /// `structure_world_origin`: where the structure was saved from in its world.
    pub world_origin: (i32, i32, i32),
    /// The voxels, with `block_position_data`'s block entities.
    pub volume: BedrockVolume,
    /// `structure.entities`, each as stored.
    pub entities: Vec<Compound>,
    /// Each key of a `block_position_data` entry other than `block_entity_data`, such as
    /// `tick_queue_data`, with how many voxels carry it.
    pub other_position_data: Vec<(String, usize)>,
}

/// The voxels of a `.mcstructure`, in the `(y, z, x)` order [`Dims::index`] lays out, each a slot
/// of the palette or a structure void, with each block entity on a voxel of the box.
#[derive(Debug, Clone, PartialEq)]
pub struct BedrockVolume {
    dims: Dims,
    palette: Vec<BedrockBlock>,
    blocks: Vec<Option<PaletteIndex>>,
    liquids: Vec<Option<PaletteIndex>>,
    block_entities: Vec<StoredBlockEntity>,
}

impl BedrockVolume {
    /// The volume of these parts.
    ///
    /// # Errors
    ///
    /// A [`VolumeError`] for a layer that does not fill the box, a voxel of either layer past the
    /// palette, or a block entity outside the box.
    pub fn new(
        dims: Dims,
        palette: Vec<BedrockBlock>,
        blocks: Vec<Option<PaletteIndex>>,
        liquids: Vec<Option<PaletteIndex>>,
        block_entities: Vec<StoredBlockEntity>,
    ) -> Result<Self, VolumeError> {
        let volume = dims.volume();
        for layer in [&blocks, &liquids] {
            if layer.len() != volume {
                return Err(VolumeError::VoxelCount {
                    volume,
                    voxels: layer.len(),
                });
            }
            let outside = layer.iter().enumerate().find_map(|(voxel, slot)| {
                slot.filter(|index| usize::from(index.0) >= palette.len())
                    .map(|index| (voxel, index))
            });
            if let Some((voxel, index)) = outside {
                return Err(VolumeError::IndexOutsidePalette {
                    voxel,
                    index: index.0,
                    len: palette.len(),
                });
            }
        }
        if let Some((index, entity)) = block_entities.iter().enumerate().find(|(_, entity)| {
            dims.index(entity.pos.0, entity.pos.1, entity.pos.2)
                .is_none()
        }) {
            return Err(VolumeError::BlockEntityOutside {
                index,
                pos: entity.pos,
                dims,
            });
        }
        Ok(Self {
            dims,
            palette,
            blocks,
            liquids,
            block_entities,
        })
    }

    /// The box's extents.
    #[must_use]
    pub fn dims(&self) -> Dims {
        self.dims
    }

    /// `palette.default.block_palette`, in the file's order.
    #[must_use]
    pub fn palette(&self) -> &[BedrockBlock] {
        &self.palette
    }

    /// The first `block_indices` layer, `None` where it holds `-1`: a structure void, which a
    /// placement leaves as the world has it.
    #[must_use]
    pub fn blocks(&self) -> &[Option<PaletteIndex>] {
        &self.blocks
    }

    /// The second layer, the water a waterlogged block stands in, `None` where it holds `-1`.
    #[must_use]
    pub fn liquids(&self) -> &[Option<PaletteIndex>] {
        &self.liquids
    }

    /// The block entities, each at the voxel its `block_position_data` key names.
    #[must_use]
    pub fn block_entities(&self) -> &[StoredBlockEntity] {
        &self.block_entities
    }
}

/// One `block_palette` entry.
#[derive(Debug, Clone, PartialEq)]
pub struct BedrockBlock {
    /// `name`, the Bedrock id.
    pub name: String,
    /// `states`, each typed as stored.
    pub states: Compound,
    /// `version`, the block-state version it was saved at, which some tools leave out.
    pub version: Option<i32>,
}

/// Why bytes could not be read as a `.mcstructure`.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum McStructureReadError {
    /// The bytes are not little-endian NBT.
    #[error("{0}")]
    Nbt(#[from] NbtReadError),
    /// A field is absent, or not the shape the game saves.
    #[error("`{}` is missing or is not {expected}", shown_text(path))]
    Malformed {
        /// The field, as `structure.palette.default.block_palette`.
        path: String,
        /// What the game saves there.
        expected: &'static str,
    },
    /// A `format_version` other than the one the game saves.
    #[error(
        "`.mcstructure` `format_version` {version} is {}",
        if *version > FORMAT_VERSION {
            "newer than this reader reads (1); a newer `cairn` may read it"
        } else {
            "not one this reader reads (1)"
        }
    )]
    UnsupportedFormatVersion {
        /// The version.
        version: i32,
    },
    /// Extents larger than a block array may be.
    #[error("the structure holds {volume} voxels, past the {limit} a block array may hold")]
    TooLarge {
        /// Its voxel count, saturated at `u64::MAX`.
        volume: u64,
        /// The most a block array holds.
        limit: usize,
    },
    /// A palette longer than a block array's.
    #[error("the palette has {len} entries, past the {limit} a block array holds")]
    PaletteTooLarge {
        /// The palette's length.
        len: usize,
        /// The most a block array holds.
        limit: usize,
    },
    /// A field whose NBT read whole, or whose entries counted as they are read, would take what the
    /// reader holds of the file past its limit.
    #[error(
        "reading `{}` takes the NBT this reader holds of one file past {limit} bytes; the \
         file's entities, block entity data, palettes and metadata must fit together",
        shown_text(path)
    )]
    HeldTooMuch {
        /// The field, as `structure.entities`.
        path: String,
        /// The most memory, in bytes, a reader holds whole of one file.
        limit: usize,
    },
    /// A layer holding other than one index per voxel.
    #[error("`block_indices[{layer}]` holds {found} indices; the structure's voxels need {needed}")]
    LayerLength {
        /// The layer, 0 or 1.
        layer: usize,
        /// The indices it holds.
        found: usize,
        /// The voxels.
        needed: usize,
    },
    /// An index that is neither a structure void nor a palette entry's.
    #[error(
        "`block_indices[{layer}]` has palette index {index} at voxel {voxel}, {}",
        off_palette(*index, *len)
    )]
    PaletteIndexOutOfRange {
        /// The layer, 0 or 1.
        layer: usize,
        /// The voxel, in the file's z-fastest order.
        voxel: usize,
        /// The index.
        index: i32,
        /// The palette's length.
        len: usize,
    },
    /// A field the reader reads of the root, `structure`, `structure.palette` or its `default`, or
    /// a `block_position_data` key, stored a second time.
    #[error(
        "`{}` is stored twice, where a compound holds each name once",
        shown_text(path)
    )]
    StoredTwice {
        /// The field, as `structure.palette.default.block_palette`, or the key, as
        /// `structure.palette.default.block_position_data.7`.
        path: String,
    },
}

/// Which side of a palette of `len` entries `index` falls off, and the indices a layer holds.
fn off_palette(index: i32, len: usize) -> String {
    let side = if index < -1 {
        "below -1"
    } else {
        "past the palette's end"
    };
    match len {
        0 => format!("{side}; the palette is empty, so an index is -1, a structure void"),
        1 => format!("{side}; an index is -1, a structure void, or 0, the palette's one entry"),
        len => format!(
            "{side}; an index is -1, a structure void, or 0 to {}, one of the palette's {len} \
             entries",
            len - 1
        ),
    }
}

fn stored_twice(path: String) -> McStructureReadError {
    McStructureReadError::StoredTwice { path }
}

fn malformed(path: impl Into<String>, expected: &'static str) -> McStructureReadError {
    McStructureReadError::Malformed {
        path: path.into(),
        expected,
    }
}

impl From<HeldError> for McStructureReadError {
    fn from(err: HeldError) -> Self {
        match err {
            HeldError::Nbt(err) => Self::Nbt(err),
            HeldError::TooMuch(path) => Self::HeldTooMuch {
                path,
                limit: MAX_HELD_NBT,
            },
        }
    }
}

/// The fields read so far, each layer in the file's z-fastest order.
#[derive(Default)]
struct Fields {
    format_version: Option<i32>,
    size: Option<Vec<i32>>,
    world_origin: Option<Vec<i32>>,
    layers: Option<Vec<Vec<i32>>>,
    default: Option<DefaultPalette>,
    entities: Vec<Compound>,
}

/// Reads an uncompressed little-endian `.mcstructure`.
///
/// # Errors
///
/// A [`McStructureReadError`] for bytes that are not a `.mcstructure` this reader reads.
pub fn read_mcstructure<R: Read>(reader: R) -> Result<StoredMcStructure, McStructureReadError> {
    let mut nbt = NbtReader::bedrock(reader).with_max_len(MAX_STRUCTURE_VOLUME);
    nbt.next_event()?;
    let mut fields = Fields::default();
    let mut held = Held::new();
    let mut stored = ReadOnce::new([
        "format_version",
        "size",
        "structure_world_origin",
        "structure",
    ]);
    while let Some(event) = nbt.next_event()? {
        if let Some(field) = stored.again(&event) {
            return Err(stored_twice(field.to_owned()));
        }
        match event {
            Event::Value {
                name: Some(name),
                tag: Tag::Int(value),
            } if name == "format_version" => fields.format_version = Some(value),
            Event::List {
                name: Some(name), ..
            } if name == "size" || name == "structure_world_origin" => {
                let ints = ints(&mut nbt, &held, &name)?;
                if name == "size" {
                    fields.size = ints;
                } else {
                    fields.world_origin = ints;
                }
            }
            Event::Compound { name: Some(name) } if name == "structure" => {
                read_structure(&mut nbt, &mut held, &mut fields)?;
            }
            Event::Compound { .. } | Event::List { .. } => nbt.skip_rest()?,
            Event::Value { .. } | Event::End => {}
        }
    }
    nbt.finish()?;
    decode(fields)
}

/// The ints of the open list `path`, or `None` when an item is not one.
fn ints<R: Read>(
    nbt: &mut NbtReader<R>,
    held: &Held,
    path: &str,
) -> Result<Option<Vec<i32>>, McStructureReadError> {
    let Tag::List(list) = held.passing(nbt, || path.to_owned())? else {
        unreachable!("the rest of a list reads as a list");
    };
    Ok(list
        .items
        .iter()
        .map(|item| match item {
            Tag::Int(value) => Some(*value),
            _ => None,
        })
        .collect())
}

/// The entries of the open `structure` compound.
fn read_structure<R: Read>(
    nbt: &mut NbtReader<R>,
    held: &mut Held,
    fields: &mut Fields,
) -> Result<(), McStructureReadError> {
    let mut stored = ReadOnce::new(["block_indices", "entities", "palette"]);
    loop {
        let event = next_inside(nbt)?;
        if let Some(field) = stored.again(&event) {
            return Err(stored_twice(format!("structure.{field}")));
        }
        match event {
            Event::List {
                name: Some(name), ..
            } => match name.as_str() {
                "block_indices" => fields.layers = Some(read_layers(nbt)?),
                "entities" => {
                    let path = "structure.entities";
                    let Tag::List(list) = held.rest(nbt, || path.to_owned())? else {
                        unreachable!("the rest of a list reads as a list");
                    };
                    fields.entities = list
                        .items
                        .into_iter()
                        .map(|item| match item {
                            Tag::Compound(compound) => Some(compound),
                            _ => None,
                        })
                        .collect::<Option<_>>()
                        .ok_or_else(|| malformed(path, "a list of compounds"))?;
                }
                _ => nbt.skip_rest()?,
            },
            Event::Compound { name: Some(name) } if name == "palette" => {
                fields.default = read_palettes(nbt, held)?;
            }
            Event::Compound { .. } | Event::List { .. } => nbt.skip_rest()?,
            Event::Value { .. } => {}
            Event::End => return Ok(()),
        }
    }
}

/// The open `structure.palette` compound's `default` palette, `None` when none is stored or it is
/// no compound.
fn read_palettes<R: Read>(
    nbt: &mut NbtReader<R>,
    held: &mut Held,
) -> Result<Option<DefaultPalette>, McStructureReadError> {
    let mut default = None;
    let mut stored = ReadOnce::new(["default"]);
    loop {
        let event = next_inside(nbt)?;
        if let Some(field) = stored.again(&event) {
            return Err(stored_twice(format!("structure.palette.{field}")));
        }
        match event {
            Event::Compound { name: Some(name) } if name == "default" => {
                default = Some(read_default(nbt, held)?);
            }
            Event::Compound { .. } | Event::List { .. } => nbt.skip_rest()?,
            Event::Value { .. } => {}
            Event::End => return Ok(default),
        }
    }
}

/// A `default` palette's fields.
#[derive(Default)]
struct DefaultPalette {
    /// `block_palette` as stored, or a stand-in for a value `decode` refuses.
    block_palette: Option<Tag>,
    /// `block_position_data` as stored, its entries in the file's order.
    block_position_data: Option<StoredPositionData>,
}

/// A `block_position_data` as stored.
enum StoredPositionData {
    /// A compound's entries in the file's order, a key stored twice kept twice.
    Entries(Vec<(String, Tag)>),
    /// A tag of another type, which `decode` refuses.
    Mistyped,
}

/// The open `default` palette, holding only its `block_palette`, whose length is weighed before
/// any entry of it is read, and its `block_position_data`.
fn read_default<R: Read>(
    nbt: &mut NbtReader<R>,
    held: &mut Held,
) -> Result<DefaultPalette, McStructureReadError> {
    let mut default = DefaultPalette::default();
    let mut stored = ReadOnce::new(["block_palette", "block_position_data"]);
    loop {
        let event = next_inside(nbt)?;
        if let Some(field) = stored.again(&event) {
            return Err(stored_twice(format!("structure.palette.default.{field}")));
        }
        match event {
            Event::List {
                name: Some(name),
                len,
                ..
            } if name == "block_palette" && len > PALETTE_CAPACITY => {
                return Err(McStructureReadError::PaletteTooLarge {
                    len,
                    limit: PALETTE_CAPACITY,
                });
            }
            Event::Compound { name: Some(name) }
            | Event::List {
                name: Some(name), ..
            } if name == "block_palette" => {
                let path = || "structure.palette.default.block_palette".to_owned();
                default.block_palette = Some(held.rest(nbt, path)?);
            }
            // Unheld, it stands for a value `decode` refuses.
            Event::Value {
                name: Some(name), ..
            } if name == "block_palette" => default.block_palette = Some(Tag::Byte(0)),
            Event::Compound { name: Some(name) } if name == "block_position_data" => {
                let entries = read_position_data(nbt, held)?;
                default.block_position_data = Some(StoredPositionData::Entries(entries));
            }
            Event::List {
                name: Some(name), ..
            } if name == "block_position_data" => {
                nbt.skip_rest()?;
                default.block_position_data = Some(StoredPositionData::Mistyped);
            }
            Event::Value {
                name: Some(name), ..
            } if name == "block_position_data" => {
                default.block_position_data = Some(StoredPositionData::Mistyped);
            }
            Event::Compound { .. } | Event::List { .. } => nbt.skip_rest()?,
            Event::Value { .. } => {}
            Event::End => return Ok(default),
        }
    }
}

/// An estimate of the memory a `block_position_data` entry's slot takes beside its key and tag.
const POSITION_ENTRY_BYTES: usize = size_of::<(String, Tag)>();

/// The entries of the open `block_position_data` compound, each compound held whole and each
/// other tag by a stand-in `decode` refuses, a key stored twice kept twice.
fn read_position_data<R: Read>(
    nbt: &mut NbtReader<R>,
    held: &mut Held,
) -> Result<Vec<(String, Tag)>, McStructureReadError> {
    let path = "structure.palette.default.block_position_data";
    let mut entries: Vec<(String, Tag)> = Vec::new();
    loop {
        let (key, entry) = match next_inside(nbt)? {
            Event::Compound { name: Some(key) } => {
                let entry = held.rest(nbt, || format!("{path}.{key}"))?;
                (key, entry)
            }
            Event::List {
                name: Some(key), ..
            } => {
                nbt.skip_rest()?;
                (key, Tag::Byte(0))
            }
            Event::Value {
                name: Some(key), ..
            } => (key, Tag::Byte(0)),
            Event::End => return Ok(entries),
            event => unreachable!("a compound's entries are named, got {event:?}"),
        };
        let more = if entries.len() == entries.capacity() {
            entries.len().max(4)
        } else {
            0
        };
        held.charge(
            more.saturating_mul(POSITION_ENTRY_BYTES)
                .saturating_add(key.len()),
            || path.to_owned(),
        )?;
        entries.reserve_exact(more);
        entries.push((key, entry));
    }
}

/// The open `block_indices` list, an index at a time.
fn read_layers<R: Read>(nbt: &mut NbtReader<R>) -> Result<Vec<Vec<i32>>, McStructureReadError> {
    let shape = || malformed("structure.block_indices", "a list of two lists of ints");
    let mut layers = Vec::with_capacity(2);
    loop {
        match nbt.next_event()? {
            Some(Event::List { len, .. }) => {
                let mut layer = Vec::with_capacity(len.min(1 << 16));
                loop {
                    match nbt.next_event()? {
                        Some(Event::Value {
                            tag: Tag::Int(index),
                            ..
                        }) => layer.push(index),
                        Some(Event::End) => break,
                        _ => return Err(shape()),
                    }
                }
                layers.push(layer);
            }
            Some(Event::End) | None => return Ok(layers),
            Some(Event::Compound { .. } | Event::Value { .. }) => return Err(shape()),
        }
    }
}

fn decode(fields: Fields) -> Result<StoredMcStructure, McStructureReadError> {
    let version = fields
        .format_version
        .ok_or_else(|| malformed("format_version", "an int"))?;
    if version != FORMAT_VERSION {
        return Err(McStructureReadError::UnsupportedFormatVersion { version });
    }
    let dims = read_extents(fields.size.as_deref())
        .ok_or_else(|| malformed("size", "a list of three ints, none negative"))?;
    let volume = dims
        .checked_volume()
        .filter(|&volume| volume <= MAX_STRUCTURE_VOLUME)
        .ok_or_else(|| McStructureReadError::TooLarge {
            volume: saturating_volume(dims),
            limit: MAX_STRUCTURE_VOLUME,
        })?;
    let world_origin = match fields.world_origin.as_deref() {
        None => (0, 0, 0),
        Some(&[x, y, z]) => (x, y, z),
        Some(_) => {
            return Err(malformed("structure_world_origin", "a list of three ints"));
        }
    };
    let palette_path = "structure.palette.default";
    let Some(default) = fields.default else {
        return Err(malformed(palette_path, "a compound"));
    };
    let palette = read_palette(default.block_palette.as_ref())?;
    let layers = fields
        .layers
        .ok_or_else(|| malformed("structure.block_indices", "a list of two lists of ints"))?;
    let [blocks, liquids] = <[Vec<i32>; 2]>::try_from(layers)
        .map_err(|_| malformed("structure.block_indices", "a list of two lists of ints"))?;
    let blocks = reorder(dims, volume, 0, &blocks, palette.len())?;
    let liquids = reorder(dims, volume, 1, &liquids, palette.len())?;
    let (block_entities, other_position_data) = match default.block_position_data {
        None => (Vec::new(), Vec::new()),
        Some(StoredPositionData::Entries(entries)) => {
            let block_at = |(x, y, z)| {
                let at = dims.index(x, y, z).expect("a key names a voxel of the box");
                blocks[at].map_or_else(
                    || BlockState::STRUCTURE_VOID_ID.to_owned(),
                    |slot| palette[usize::from(slot.0)].name.clone(),
                )
            };
            position_data(entries, dims, block_at)?
        }
        Some(StoredPositionData::Mistyped) => {
            return Err(malformed(
                format!("{palette_path}.block_position_data"),
                "a compound",
            ));
        }
    };
    Ok(StoredMcStructure {
        world_origin,
        volume: BedrockVolume::new(dims, palette, blocks, liquids, block_entities)
            .expect("each part of the structure is checked as it is decoded"),
        entities: fields.entities,
        other_position_data,
    })
}

fn read_palette(stored: Option<&Tag>) -> Result<Vec<BedrockBlock>, McStructureReadError> {
    let path = "structure.palette.default.block_palette";
    let expected = "a list of blocks, each a `name` and its `states`";
    let Some(Tag::List(list)) = stored else {
        return Err(malformed(path, expected));
    };
    if list.items.len() > PALETTE_CAPACITY {
        return Err(McStructureReadError::PaletteTooLarge {
            len: list.items.len(),
            limit: PALETTE_CAPACITY,
        });
    }
    list.items
        .iter()
        .map(|item| {
            let Tag::Compound(entry) = item else {
                return None;
            };
            let Some(Tag::String(name)) = entry.entries.get("name") else {
                return None;
            };
            let states = match entry.entries.get("states") {
                None => Compound::new(),
                Some(Tag::Compound(states)) => states.clone(),
                Some(_) => return None,
            };
            let version = match entry.entries.get("version") {
                None => None,
                Some(Tag::Int(version)) => Some(*version),
                Some(_) => return None,
            };
            Some(BedrockBlock {
                name: name.clone(),
                states,
                version,
            })
        })
        .collect::<Option<_>>()
        .ok_or_else(|| malformed(path, expected))
}

/// Layer `layer`'s indices, `stored` z fastest, in the `(y, z, x)` order, each `-1` as `None`.
fn reorder(
    dims: Dims,
    volume: usize,
    layer: usize,
    stored: &[i32],
    len: usize,
) -> Result<Vec<Option<PaletteIndex>>, McStructureReadError> {
    if stored.len() != volume {
        return Err(McStructureReadError::LayerLength {
            layer,
            found: stored.len(),
            needed: volume,
        });
    }
    let mut out = vec![None; volume];
    let mut voxel = 0;
    for x in 0..dims.x {
        for y in 0..dims.y {
            for z in 0..dims.z {
                let index = stored[voxel];
                if index != -1 {
                    let slot = usize::try_from(index)
                        .ok()
                        .filter(|&slot| slot < len)
                        .and_then(|slot| u16::try_from(slot).ok())
                        .ok_or(McStructureReadError::PaletteIndexOutOfRange {
                            layer,
                            voxel,
                            index,
                            len,
                        })?;
                    let at = dims.index(x, y, z).expect("a voxel of the structure");
                    out[at] = Some(PaletteIndex(slot));
                }
                voxel += 1;
            }
        }
    }
    Ok(out)
}

/// What `block_position_data` holds: block entities, and each other key with its voxel count.
type PositionData = (Vec<StoredBlockEntity>, Vec<(String, usize)>);

/// Each `block_entity_data` of `block_position_data`'s `entries`, at the voxel its key names and
/// named by `block_at` there when it stores no string `id`, and each other key its entries hold,
/// with how many hold it.
fn position_data(
    entries: Vec<(String, Tag)>,
    dims: Dims,
    block_at: impl Fn((u32, u32, u32)) -> String,
) -> Result<PositionData, McStructureReadError> {
    let path = "structure.palette.default.block_position_data";
    let mut out = Vec::new();
    let mut others: IndexMap<String, usize> = IndexMap::new();
    let mut keyed = HashSet::with_capacity(entries.len());
    for (key, entry) in entries {
        let position = key
            .parse::<u64>()
            .ok()
            .filter(|index| index.to_string() == *key)
            .and_then(|index| {
                let (y_count, z_count) = (u64::from(dims.y), u64::from(dims.z));
                let z = index % z_count.max(1);
                let y = index / z_count.max(1) % y_count.max(1);
                let x = index / z_count.max(1) / y_count.max(1);
                let cell = (
                    u32::try_from(x).ok()?,
                    u32::try_from(y).ok()?,
                    u32::try_from(z).ok()?,
                );
                dims.index(cell.0, cell.1, cell.2)?;
                Some(cell)
            })
            .ok_or_else(|| {
                malformed(
                    format!("{path}.{key}"),
                    "keyed by a voxel's index, in decimal as the game writes it",
                )
            })?;
        if !keyed.insert(position) {
            return Err(McStructureReadError::StoredTwice {
                path: format!("{path}.{key}"),
            });
        }
        let Tag::Compound(mut entry) = entry else {
            return Err(malformed(format!("{path}.{key}"), "a compound"));
        };
        for other in entry.entries.keys().filter(|k| *k != "block_entity_data") {
            *others.entry(other.clone()).or_default() += 1;
        }
        let mut block = match entry.entries.swap_remove("block_entity_data") {
            None => continue,
            Some(Tag::Compound(block)) => block,
            Some(_) => {
                return Err(malformed(
                    format!("{path}.{key}.block_entity_data"),
                    "a compound",
                ));
            }
        };
        let id = take_block_entity_id(&mut block).unwrap_or_else(|| block_at(position));
        for axis in ["x", "y", "z"] {
            block.entries.shift_remove(axis);
        }
        out.push(StoredBlockEntity {
            pos: position,
            id,
            data: block,
        });
    }
    Ok((out, others.into_iter().collect()))
}

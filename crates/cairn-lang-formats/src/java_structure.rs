//! A [`BlockArray`] as a Java structure file: `size`, `palette`, `blocks`, each with its block
//! entity's `nbt`, `entities`, each with its point, its cell and its `nbt`, and `DataVersion`.
//! [`read_structure`] reads such a file back, whichever tool saved it.

mod entities;
mod read;

use std::collections::HashMap;
use std::fmt::Write as _;

use cairn_lang_core::block_array::{
    AtCell, BlockArray, BlockEntityData, BlockState, Dims, PaletteIndex, SIGN_FACE_LINES, SignText,
};
pub use cairn_lang_nbt::Compound;
use cairn_lang_nbt::tag::{List, Tag};
use cairn_lang_nbt::{
    CompoundStream, NbtIoError, check_java_string, stream_java_uncompressed, write_java_gzip,
};
use thiserror::Error;

use crate::block_id::is_concrete_id;
use crate::data_version::JavaTarget;
use crate::dims::{
    VolumeError, cell_span, dim_to_i32, dims_to_i32, fits_list_limit, list_volume, outside_fix,
};
use crate::nbt_text::{compound_of, excerpt, first_unencodable};

pub use read::{StoredStructure, StructureReadError, read_structure};

/// Why a [`BlockArray`] cannot be written as a Java structure.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum JavaStructureError {
    /// An NBT writer failure, only I/O once [`prepare_structure`] has passed.
    #[error("nbt: {0}")]
    Nbt(#[from] NbtIoError),
    /// A palette id is not `namespace:identifier`, which the game would load as air.
    #[error("palette entry `{id}` is abstract; expected `namespace:identifier`")]
    AbstractPaletteEntry {
        /// The id.
        id: String,
    },
    /// A voxel names a slot the palette lacks, reachable only through the public fields.
    #[error("voxel palette index {index} is outside the {len}-entry palette")]
    PaletteIndexOutOfRange {
        /// The slot.
        index: u16,
        /// The palette's length.
        len: usize,
    },
    /// A block entity on no voxel of the grid, reachable only through the public fields.
    #[error(
        "block entity `{id}` at {pos:?} lies outside the {}x{}x{} grid, so no block holds it; {}. \
         Fix: {}",
        .dims.0,
        .dims.1,
        .dims.2,
        cell_span(*.dims, "grid"),
        outside_fix(*.dims, "grid")
    )]
    BlockEntityOutsideGrid {
        /// Its id.
        id: String,
        /// Where it sits.
        pos: (u32, u32, u32),
        /// The grid's extents.
        dims: (u32, u32, u32),
    },
    /// A dimension past the `i32` wire width.
    #[error("dimension {axis} = {value} exceeds Java NBT i32 wire limit")]
    DimensionOverflow {
        /// The axis, `"x"`, `"y"` or `"z"`.
        axis: &'static str,
        /// The dimension.
        value: u32,
    },
    /// The voxel count `x * y * z` overflows `usize`.
    #[error("dimensions {x}x{y}x{z} hold more voxels than this platform can count")]
    VolumeOverflow {
        /// The x extent.
        x: u32,
        /// The y extent.
        y: u32,
        /// The z extent.
        z: u32,
    },
    /// A list longer than an NBT list's `i32` length prefix allows.
    #[error("the `{list}` list would hold {len} entries, past the NBT list limit of 2147483647")]
    ListTooLong {
        /// `"blocks"`, `"palette"` or `"entities"`.
        list: &'static str,
        /// Its length.
        len: usize,
    },
    /// The grid's length is not its dims' voxel count, reachable only through the public fields.
    #[error("dimensions hold {volume} voxels but the grid has {voxels}")]
    VoxelCountMismatch {
        /// `x * y * z`.
        volume: usize,
        /// `voxels.len()`.
        voxels: usize,
    },
    /// A palette string the NBT encoder cannot write.
    #[error(
        "palette entry `{}`: {field} cannot be written as NBT: {source}. Fix: shorten the `mat=` \
         of the `raw_block` or `raw_fill` that names it",
        excerpt(id)
    )]
    UnencodablePaletteString {
        /// The entry's id.
        id: String,
        /// Which string: the id, a property name or a property value.
        field: String,
        /// The encoder's refusal.
        source: NbtIoError,
    },
    /// A line of sign text the NBT encoder cannot write.
    #[error(
        "the sign at {at} has the line `{}`{}, which cannot be written as NBT: {source}. Fix: \
         shorten the sign's text",
        excerpt(text),
        if *saved_as_json { ", saved as a JSON string with its quotes and escapes" } else { "" }
    )]
    UnencodableSignText {
        /// The sign's cell.
        at: AtCell,
        /// The line.
        text: String,
        /// Whether the target saves the line as a JSON string, which the encoder measured.
        saved_as_json: bool,
        /// The encoder's refusal.
        source: NbtIoError,
    },
    /// A string of an entity, its text or one its `nbt=` writes, the NBT encoder cannot write.
    #[error(
        "the `{id}` at {at} holds the string `{}`, which cannot be written as NBT: {source}. \
         Fix: shorten that string",
        excerpt(text)
    )]
    UnencodableEntity {
        /// The entity's id.
        id: String,
        /// The entity's cell.
        at: AtCell,
        /// The string.
        text: String,
        /// The encoder's refusal.
        source: NbtIoError,
    },
    /// An `nbt={...}` compound the lexer would refuse, reachable only through the public fields.
    #[error("the `nbt=` compound at {at}, `{text}`, is not one an `nbt=` value holds")]
    MalformedNbt {
        /// The cell of the entity or block entity it fills.
        at: AtCell,
        /// The compound's text.
        text: String,
    },
}

impl From<crate::dims::DimensionOverflow> for JavaStructureError {
    fn from(
        crate::dims::DimensionOverflow { axis, value }: crate::dims::DimensionOverflow,
    ) -> Self {
        Self::DimensionOverflow { axis, value }
    }
}

impl From<VolumeError> for JavaStructureError {
    fn from(err: VolumeError) -> Self {
        match err {
            VolumeError::Overflow { x, y, z } => Self::VolumeOverflow { x, y, z },
            VolumeError::PastListLimit { volume } => Self::ListTooLong {
                list: "blocks",
                len: volume,
            },
            VolumeError::Mismatch { volume, voxels } => Self::VoxelCountMismatch { volume, voxels },
        }
    }
}

/// A [`BlockArray`] checked to write as a Java structure for its target, so writing it can fail
/// only on I/O.
#[derive(Clone)]
pub struct JavaStructure<'a> {
    block_array: &'a BlockArray,
    size: [i32; 3],
    /// The `blocks` list's length: the voxels it lists, checked to fit `i32`.
    volume: usize,
    /// The cells `blocks` lists and the palette entries written.
    listing: Listing,
    data_version: i32,
    /// Each block entity's `nbt`, by its voxel.
    block_entities: HashMap<(u32, u32, u32), Compound>,
    /// The `entities` list's entries.
    entities: Vec<Compound>,
}

/// Leaves out the grid, which can hold millions of voxels.
impl std::fmt::Debug for JavaStructure<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JavaStructure")
            .field("source_scope", &self.block_array.source_scope)
            .field("size", &self.size)
            .field("volume", &self.volume)
            .field("palette_len", &self.block_array.palette.entries.len())
            .field("data_version", &self.data_version)
            .field("entities", &self.entities.len())
            .finish_non_exhaustive()
    }
}

/// Checks that `block_array` writes as a Java structure for `target`, without building anything.
///
/// # Errors
///
/// The first fault found, as any [`JavaStructureError`] but [`JavaStructureError::Nbt`].
pub fn prepare_structure<'a>(
    block_array: &'a BlockArray,
    target: &JavaTarget,
) -> Result<JavaStructure<'a>, JavaStructureError> {
    let entries = &block_array.palette.entries;
    for entry in entries {
        if !is_concrete_id(&entry.id) {
            return Err(JavaStructureError::AbstractPaletteEntry {
                id: entry.id.clone(),
            });
        }
        check_palette_strings(entry)?;
    }
    if !fits_list_limit(entries.len()) {
        return Err(JavaStructureError::ListTooLong {
            list: "palette",
            len: entries.len(),
        });
    }
    let size = dims_to_i32(&block_array.dims)?;
    list_volume(block_array)?;
    if let Some((index, len)) = block_array.first_index_outside_palette() {
        return Err(JavaStructureError::PaletteIndexOutOfRange { index, len });
    }
    if let Some(entity) = block_array.first_block_entity_outside() {
        let Dims { x, y, z } = block_array.dims;
        return Err(JavaStructureError::BlockEntityOutsideGrid {
            id: java_entity_id(&entity.data).to_owned(),
            pos: entity.pos,
            dims: (x, y, z),
        });
    }
    for entity in &block_array.block_entities {
        let BlockEntityData::Sign { front, back } = &entity.data else {
            continue;
        };
        for line in front.lines().iter().chain(back.lines()) {
            check_java_string(&text_component(line, target.data_version)).map_err(|source| {
                JavaStructureError::UnencodableSignText {
                    at: block_array.at_cell(entity.pos),
                    text: line.clone(),
                    saved_as_json: target.data_version < TEXT_COMPONENTS_FROM,
                    source,
                }
            })?;
        }
    }
    let block_entities = block_entities_at(block_array, target.data_version)?;
    let listing = Listing::of(block_array, &block_entities);
    let volume = listing.volume(block_array, &block_entities);
    let entities = entities::entities_list(block_array, target.data_version)?;
    if !fits_list_limit(entities.len()) {
        return Err(JavaStructureError::ListTooLong {
            list: "entities",
            len: entities.len(),
        });
    }
    Ok(JavaStructure {
        block_array,
        size,
        volume,
        listing,
        data_version: target.data_version,
        block_entities,
        entities,
    })
}

/// Refuses the first string of `entry` the NBT encoder could not write.
fn check_palette_strings(entry: &BlockState) -> Result<(), JavaStructureError> {
    let refuse = |field: String, source: NbtIoError| JavaStructureError::UnencodablePaletteString {
        id: entry.id.clone(),
        field,
        source,
    };
    check_java_string(&entry.id).map_err(|source| refuse("its id".to_owned(), source))?;
    for (key, value) in &entry.properties {
        check_java_string(key)
            .map_err(|source| refuse(format!("property name `{key}`"), source))?;
        check_java_string(value)
            .map_err(|source| refuse(format!("the value of property `{key}`"), source))?;
    }
    Ok(())
}

impl JavaStructure<'_> {
    /// Gzip-writes the structure, encoding each `blocks` entry from the grid as it goes.
    ///
    /// # Errors
    ///
    /// [`NbtIoError::Io`] only, since [`prepare_structure`] ruled out every encoding error.
    pub fn write_gzip<W: std::io::Write>(&self, writer: &mut W) -> Result<(), NbtIoError> {
        // As `write_java_gzip` does; the streaming API names no `flate2` type.
        let gz = flate2::write::GzEncoder::new(writer, flate2::Compression::default());
        // The stream writes a few bytes at a time, and each write into the encoder compresses.
        let mut gz = std::io::BufWriter::new(gz);
        stream_java_uncompressed(&mut gz, "", |root| self.write_root(root))?;
        gz.into_inner()
            .map_err(std::io::IntoInnerError::into_error)?
            .finish()?;
        Ok(())
    }

    /// The root's entries, in [`build_structure_tag`]'s order.
    fn write_root<W: std::io::Write>(
        &self,
        root: &mut CompoundStream<'_, W>,
    ) -> Result<(), NbtIoError> {
        let block_array = self.block_array;
        root.tag("size", &Tag::List(List::of_ints(self.size)))?;
        root.tag(
            "palette",
            &Tag::List(palette_list(
                &block_array.palette.entries,
                &self.listing,
                self.data_version,
            )),
        )?;
        let listing = &self.listing;
        let entities = &self.block_entities;
        root.list("blocks", 10, self.volume, |blocks| {
            // `blocks_list`'s (y, z, x) order.
            for y in 0..block_array.dims.y {
                let yi = i32::try_from(y).expect("dims checked to fit i32");
                for z in 0..block_array.dims.z {
                    let zi = i32::try_from(z).expect("dims checked to fit i32");
                    for x in 0..block_array.dims.x {
                        let xi = i32::try_from(x).expect("dims checked to fit i32");
                        let i = block_array
                            .dims
                            .index(x, y, z)
                            .expect("voxel coordinate in dims by construction");
                        let nbt = entities.get(&(x, y, z));
                        let Some(state) = listing.state(block_array.voxels[i], nbt.is_some())
                        else {
                            continue;
                        };
                        blocks.compound(|entry| {
                            entry.tag("state", &Tag::Int(state))?;
                            entry.list("pos", 3, 3, |pos| {
                                pos.item(&Tag::Int(xi))?;
                                pos.item(&Tag::Int(yi))?;
                                pos.item(&Tag::Int(zi))
                            })?;
                            match nbt {
                                Some(nbt) => entry.compound_tag("nbt", nbt),
                                None => Ok(()),
                            }
                        })?;
                    }
                }
            }
            Ok(())
        })?;
        root.list("entities", 10, self.entities.len(), |list| {
            for entity in &self.entities {
                list.item(&Tag::Compound(entity.clone()))?;
            }
            Ok(())
        })?;
        root.tag("DataVersion", &Tag::Int(self.data_version))
    }
}

/// The root [`Compound`] of a Java structure, a compound per voxel it lists; to write a large one,
/// use [`JavaStructure::write_gzip`].
///
/// # Errors
///
/// Every refusal of [`prepare_structure`].
pub fn build_structure_tag(
    block_array: &BlockArray,
    target: &JavaTarget,
) -> Result<Compound, JavaStructureError> {
    let prepared = prepare_structure(block_array, target)?;

    let mut root = Compound::new();
    root.insert("size", Tag::List(List::of_ints(prepared.size)));
    root.insert(
        "palette",
        Tag::List(palette_list(
            &block_array.palette.entries,
            &prepared.listing,
            prepared.data_version,
        )),
    );
    root.insert(
        "blocks",
        Tag::List(blocks_list(
            block_array,
            &prepared.listing,
            &prepared.block_entities,
        )?),
    );
    root.insert("entities", Tag::List(List::of_compounds(prepared.entities)));
    root.insert("DataVersion", Tag::Int(prepared.data_version));
    Ok(root)
}

/// Checks and gzip-writes `block_array`, leaving `writer` untouched when a check fails.
///
/// # Errors
///
/// Every refusal of [`prepare_structure`], or [`JavaStructureError::Nbt`] for an I/O failure.
pub fn write_structure_gzip<W: std::io::Write>(
    writer: &mut W,
    block_array: &BlockArray,
    target: &JavaTarget,
) -> Result<(), JavaStructureError> {
    prepare_structure(block_array, target)?.write_gzip(writer)?;
    Ok(())
}

/// Gzip-writes a structure [`Compound`] under the empty root name.
///
/// # Errors
///
/// An I/O failure, or a tag the encoder rejects.
pub fn write_compound_gzip<W: std::io::Write>(
    writer: &mut W,
    root: &Compound,
) -> Result<(), NbtIoError> {
    write_java_gzip(writer, "", root)
}

/// The file extension of a compiled structure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum OutputExt {
    /// Java vanilla structure (`.nbt`).
    Nbt,
    /// Bedrock structure (`.mcstructure`).
    Mcstructure,
    /// Litematica schematic (`.litematic`).
    Litematic,
    /// Sponge Schematic (`.schem`).
    Schem,
}

impl OutputExt {
    /// The extension without its dot.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            OutputExt::Nbt => "nbt",
            OutputExt::Mcstructure => "mcstructure",
            OutputExt::Litematic => "litematic",
            OutputExt::Schem => "schem",
        }
    }
}

/// The file name of one structure from the stem
/// [`BlockArrayIr::artifact_stem`](cairn_lang_core::block_array::BlockArrayIr::artifact_stem)
/// gives, such as `"cottage.nbt"` for `"cottage"`.
#[must_use]
pub fn output_filename(stem: &str, ext: OutputExt) -> String {
    format!("{stem}.{}", ext.as_str())
}

/// The first `DataVersion` whose block states the game reads as `id` and `properties`; an older
/// file's `Name` and `Properties` reach it only through the `DataFixer`, which a file stamped with
/// the newer version skips. `cargo xtask lint state-keys` holds `minecraft_load.py` to it.
const LOWERCASE_STATE_KEYS_FROM: i32 = 5006;

/// The keys a palette entry names its block and its properties by, for `data_version`.
fn palette_entry_keys(data_version: i32) -> (&'static str, &'static str) {
    if data_version >= LOWERCASE_STATE_KEYS_FROM {
        ("id", "properties")
    } else {
        ("Name", "Properties")
    }
}

/// The `palette` list of `entries`, each `listing` writes.
fn palette_list(entries: &[BlockState], listing: &Listing, data_version: i32) -> List {
    let keys = palette_entry_keys(data_version);
    let compounds: Vec<Compound> = entries
        .iter()
        .zip(&listing.slots)
        .filter(|(_, slot)| slot.is_some())
        .map(|(entry, _)| palette_entry(entry, keys))
        .collect();
    List::of_compounds(compounds)
}

/// The cells a `.nbt`'s `blocks` lists: each but a structure void's, as the game's structure blocks
/// save them, unless the void's cell carries a block entity, whose compound is written as given.
#[derive(Clone)]
struct Listing {
    /// Each palette entry's index in the written palette, `None` for one no listed cell holds.
    slots: Vec<Option<i32>>,
    /// Per palette entry, whether it is a structure void.
    voids: Vec<bool>,
}

impl Listing {
    /// The listing of `block_array`, whose block entities written are `entities`.
    fn of(block_array: &BlockArray, entities: &HashMap<(u32, u32, u32), Compound>) -> Self {
        let entries = &block_array.palette.entries;
        let voids: Vec<bool> = entries.iter().map(BlockState::is_structure_void).collect();
        let mut kept: Vec<bool> = voids.iter().map(|void| !void).collect();
        for &(x, y, z) in entities.keys() {
            if let Some(i) = block_array.dims.index(x, y, z) {
                kept[usize::from(block_array.voxels[i].0)] = true;
            }
        }
        let mut written = 0_i32..;
        let slots = kept
            .into_iter()
            .map(|kept| if kept { written.next() } else { None })
            .collect();
        Self { slots, voids }
    }

    /// The written palette index of a cell holding `slot`, `None` for a cell `blocks` leaves out.
    fn state(&self, slot: PaletteIndex, carries_entity: bool) -> Option<i32> {
        let slot = usize::from(slot.0);
        if self.voids[slot] && !carries_entity {
            return None;
        }
        self.slots[slot]
    }

    /// How many cells of `block_array` `blocks` lists.
    fn volume(
        &self,
        block_array: &BlockArray,
        entities: &HashMap<(u32, u32, u32), Compound>,
    ) -> usize {
        block_array
            .voxels
            .iter()
            .enumerate()
            .filter(|&(i, &slot)| {
                let carries = block_array
                    .dims
                    .position(i)
                    .is_some_and(|cell| entities.contains_key(&cell));
                self.state(slot, carries).is_some()
            })
            .count()
    }
}

pub(crate) fn palette_entry(
    state: &BlockState,
    (id_key, properties_key): (&str, &str),
) -> Compound {
    let mut compound = Compound::new();
    compound.insert(id_key, Tag::String(state.id.clone()));
    if !state.properties.is_empty() {
        let mut props = Compound::new();
        for (k, v) in &state.properties {
            props.insert(k.clone(), Tag::String(v.clone()));
        }
        compound.insert(properties_key, Tag::Compound(props));
    }
    compound
}

/// The `nbt` of the last block entity at each voxel of `block_array`, by that voxel, as
/// `data_version` saves it, for each one Java keeps beside its block.
fn block_entities_at(
    block_array: &BlockArray,
    data_version: i32,
) -> Result<HashMap<(u32, u32, u32), Compound>, JavaStructureError> {
    // Java keeps the last block entity at a voxel.
    let last: HashMap<(u32, u32, u32), usize> = block_array
        .block_entities
        .iter()
        .enumerate()
        .map(|(at, entity)| (entity.pos, at))
        .collect();
    let mut found = HashMap::new();
    for (at, entity) in block_array.block_entities.iter().enumerate() {
        if last[&entity.pos] != at {
            continue;
        }
        if let Some(nbt) = entity_nbt(&entity.data, block_array.at_cell(entity.pos), data_version)?
        {
            found.insert(entity.pos, nbt);
        }
    }
    Ok(found)
}

/// The block entities a structure file holds, each as the compound `data_version` saves: the last
/// at each voxel that Java keeps beside its block, in the grid's `(y, z, x)` order.
pub(crate) fn placed_block_entities(
    block_array: &BlockArray,
    data_version: i32,
) -> Vec<((u32, u32, u32), Compound)> {
    let dims = block_array.dims;
    let at = block_entities_at(block_array, data_version)
        .expect("prepare_structure refuses a block entity that does not encode");
    let mut placed: Vec<(usize, (u32, u32, u32), Compound)> = at
        .into_iter()
        .map(|((x, y, z), nbt)| {
            let index = dims
                .index(x, y, z)
                .expect("prepare_structure refuses one off the grid");
            (index, (x, y, z), nbt)
        })
        .collect();
    placed.sort_unstable_by_key(|&(index, ..)| index);
    placed.into_iter().map(|(_, pos, nbt)| (pos, nbt)).collect()
}

/// The id Java saves a block entity holding `data` under, `raw_block` for an `nbt=` compound,
/// which is saved as written.
pub(crate) fn java_entity_id(data: &BlockEntityData) -> &str {
    match data {
        BlockEntityData::Fields { id, .. } => id,
        BlockEntityData::Sign { .. } => "minecraft:sign",
        BlockEntityData::Bed { .. } => "minecraft:bed",
        BlockEntityData::Nbt { .. } => "raw_block",
    }
}

/// The first `DataVersion` that saves text, a sign's messages among it, as text components,
/// 1.21.5's.
const TEXT_COMPONENTS_FROM: i32 = 4325;

/// A block entity at `at` as the game saves one in a structure's `blocks`, without the position its
/// block entry already gives; `None` for one whose block holds all of it, as a bed's id names its
/// colour.
fn entity_nbt(
    data: &BlockEntityData,
    at: AtCell,
    data_version: i32,
) -> Result<Option<Compound>, JavaStructureError> {
    let mut nbt = Compound::new();
    match data {
        BlockEntityData::Fields { id, fields } => {
            nbt.insert("id", Tag::String(id.clone()));
            for (field, value) in fields {
                nbt.insert(field.clone(), Tag::Int(*value));
            }
        }
        BlockEntityData::Sign { front, back } => {
            nbt.insert("id", Tag::String(java_entity_id(data).to_owned()));
            nbt.insert("front_text", Tag::Compound(sign_text(front, data_version)));
            nbt.insert("back_text", Tag::Compound(sign_text(back, data_version)));
            nbt.insert("is_waxed", Tag::Byte(0));
        }
        BlockEntityData::Bed { .. } => return Ok(None),
        BlockEntityData::Nbt { compound } => {
            nbt = compound_of(compound).ok_or_else(|| JavaStructureError::MalformedNbt {
                at,
                text: compound.clone(),
            })?;
            if let Some((text, source)) = first_unencodable(&nbt, check_java_string) {
                return Err(JavaStructureError::UnencodableEntity {
                    id: "raw_block".to_owned(),
                    at,
                    text,
                    source,
                });
            }
        }
    }
    Ok(Some(nbt))
}

/// One face of a sign: its four messages, black and glowing or not.
fn sign_text(text: &SignText, data_version: i32) -> Compound {
    let messages: Vec<Tag> = (0..SIGN_FACE_LINES)
        .map(|line| {
            let line = text.lines().get(line).map_or("", String::as_str);
            Tag::String(text_component(line, data_version))
        })
        .collect();
    let mut face = Compound::new();
    face.insert("messages", Tag::List(List::of_tags(8, messages)));
    face.insert("color", Tag::String("black".to_owned()));
    face.insert("has_glowing_text", Tag::Byte(i8::from(text.glowing)));
    face
}

/// `text` as `data_version` saves a text component: a plain string, a JSON one before 1.21.5.
fn text_component(text: &str, data_version: i32) -> String {
    if data_version >= TEXT_COMPONENTS_FROM {
        text.to_owned()
    } else {
        json_string(text)
    }
}

/// `text` as a JSON string.
fn json_string(text: &str) -> String {
    let mut json = String::with_capacity(text.len() + 2);
    json.push('"');
    for c in text.chars() {
        match c {
            '"' => json.push_str("\\\""),
            '\\' => json.push_str("\\\\"),
            c if u32::from(c) < 0x20 => {
                write!(json, "\\u{:04x}", u32::from(c)).expect("a `String` takes any write");
            }
            c => json.push(c),
        }
    }
    json.push('"');
    json
}

fn blocks_list(
    block_array: &BlockArray,
    listing: &Listing,
    entities: &HashMap<(u32, u32, u32), Compound>,
) -> Result<List, JavaStructureError> {
    // Air is written and a structure void left out, as the game's structure blocks save them.
    let mut entries: Vec<Compound> = Vec::with_capacity(block_array.dims.volume());
    for y in 0..block_array.dims.y {
        let yi = dim_to_i32(y, "y")?;
        for z in 0..block_array.dims.z {
            let zi = dim_to_i32(z, "z")?;
            for x in 0..block_array.dims.x {
                let xi = dim_to_i32(x, "x")?;
                let i = block_array
                    .dims
                    .index(x, y, z)
                    .expect("voxel coordinate in dims by construction");
                let nbt = entities.get(&(x, y, z));
                let Some(state) = listing.state(block_array.voxels[i], nbt.is_some()) else {
                    continue;
                };
                let mut entry = Compound::new();
                entry.insert("state", Tag::Int(state));
                entry.insert("pos", Tag::List(List::of_ints([xi, yi, zi])));
                if let Some(nbt) = nbt {
                    entry.insert("nbt", Tag::Compound(nbt.clone()));
                }
                entries.push(entry);
            }
        }
    }
    Ok(List::of_compounds(entries))
}

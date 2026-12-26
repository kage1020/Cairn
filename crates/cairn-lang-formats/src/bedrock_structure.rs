//! A [`BlockArray`] as a Bedrock `.mcstructure`. Each `block_indices` layer runs z fastest,
//! `(x * size_y + y) * size_z + z`, unlike Java's `blocks`; the second layer holds water where a
//! waterlogged entry stands and `-1` everywhere else. A block entity is written under
//! `block_position_data`, keyed by its voxel's place in that order: each of the IR's, one for
//! each block whose Java states Bedrock keeps in its block entity, as a chest's pairing, and one
//! for each item frame, which Bedrock builds as a block. Every other entity is in `entities`.
//! [`read_mcstructure`] reads such a file back, whichever tool saved it.

mod entities;
mod read;

use std::collections::HashMap;

use cairn_lang_core::Edition;
use cairn_lang_core::block_array::{
    AtCell, BlockArray, BlockArrayIr, BlockEntityData, BlockState, DyeColor, PaletteIndex,
    SignText, TargetRegistry,
};
use cairn_lang_core::ids::excerpt;
use cairn_lang_core::resolve::DroppedIntent;
pub use cairn_lang_nbt::Compound;
use cairn_lang_nbt::tag::{List, Tag};
use cairn_lang_nbt::{
    CompoundStream, NbtIoError, check_bedrock_string, stream_bedrock_uncompressed,
    write_bedrock_uncompressed,
};
use thiserror::Error;

use crate::bedrock_state::{BedrockStateError, StateEntity, translate_states};
use crate::block_id::is_concrete_id;
use crate::data_version::BedrockTarget;
use crate::dims::{VolumeError, cell_span, dims_to_i32, fits_list_limit, list_volume, outside_fix};
use crate::java_structure::java_entity_id;
use crate::nbt_text::{compound_of, first_unencodable, put_over};
use crate::registry::{BedrockForm, NoCanonicalSpelling, VersionStates, builtin_pack};
use crate::unspelled::{
    derived_connections, grouped, same_for_others, same_reason, spelled_line, unspelled_form_loss,
};

pub use read::{
    BedrockBlock, BedrockVolume, McStructureReadError, StoredMcStructure, read_mcstructure,
};

/// One intent a palette entry dropped to fit Bedrock, reported as `W_INTENT_DEGRADED`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ParityNote {
    /// The entry's block id.
    pub id: String,
    /// The entry's `key=value` pairs, comma-joined, the spelling of
    /// [`DegradedEntry::states`](cairn_lang_core::resolve::DegradedEntry::states).
    pub states: String,
    /// The intent dropped, worded by its `reason`.
    pub dropped: DroppedIntent,
}

/// Why a [`BlockArray`] cannot be written as a `.mcstructure`.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum BedrockStructureError {
    /// An NBT writer failure, only I/O once [`prepare_mcstructure`] has passed.
    #[error("nbt: {0}")]
    Nbt(#[from] NbtIoError),
    /// A palette id is not `namespace:identifier`.
    #[error("palette entry `{id}` is abstract; expected `namespace:identifier`")]
    AbstractPaletteEntry {
        /// The id.
        id: String,
    },
    /// A palette entry's properties have no Bedrock `states` mapping.
    #[error(transparent)]
    State(#[from] BedrockStateError),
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
    #[error("dimension {axis} = {value} exceeds NBT i32 wire limit")]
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
        /// `"block_indices"`, `"block_palette"` or `"entities"`.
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
    /// A block entity Bedrock has no counterpart for in this writer.
    #[error(
        "block entity `{id}` at {at} has no Bedrock form this writer knows; it writes `{known}` \
         only. Fix: compile with `--edition java`"
    )]
    UnmappedBlockEntity {
        /// The block entity's id.
        id: String,
        /// Its cell.
        at: AtCell,
        /// The ids it maps, comma-joined.
        known: String,
    },
    /// A sign's text the NBT encoder cannot write.
    #[error(
        "the sign at {at} has the text `{}`, which cannot be written as NBT: {source}. Fix: \
         shorten the sign's text",
        excerpt(text)
    )]
    UnencodableSignText {
        /// The sign's cell.
        at: AtCell,
        /// The face's text, its lines joined by newlines.
        text: String,
        /// The encoder's refusal.
        source: NbtIoError,
    },
    /// A palette string the NBT encoder cannot write, checked first since the file writes it last.
    #[error(
        "palette entry `{}`: {field} cannot be written as NBT: {source}. Fix: shorten the `mat=` \
         of the `raw_block` or `raw_fill` that names it",
        excerpt(id)
    )]
    UnencodablePaletteString {
        /// The entry's id.
        id: String,
        /// Which string: the id, a state name or a state value.
        field: String,
        /// The encoder's refusal.
        source: NbtIoError,
    },
    /// An entity the Bedrock pack lists as lacking, as a display, reachable only through the
    /// public fields, since lowering refuses one for a Bedrock target.
    #[error(
        "the `{id}` at {at} is an entity Bedrock does not have. Fix: compile with \
         `--edition java`, or build it of what Bedrock has"
    )]
    UnmappedEntity {
        /// The entity's id.
        id: String,
        /// Its cell.
        at: AtCell,
    },
    /// A painting no table spells for Bedrock, whose `Motive` names its painting in a spelling of
    /// its own, reachable only through the public fields, since every Bedrock pack ships a table.
    #[error(
        "the painting at {at} names `{variant}`, which no painting table spells as Bedrock \
         saves it. Fix: build with a registry pack whose `paintings` table has it"
    )]
    UnspelledPainting {
        /// Its cell.
        at: AtCell,
        /// The variant its line names.
        variant: String,
    },
    /// An item frame whose cell holds a block or another frame, where Bedrock builds the frame as
    /// a block.
    #[error(
        "the `{id}` at {at} hangs in a cell that holds `{block}`, and Bedrock builds an item \
         frame as a block of its cell. Fix: move the frame, or the block, to a cell of its own"
    )]
    FrameCellTaken {
        /// The frame's entity id.
        id: String,
        /// Its cell.
        at: AtCell,
        /// The block the cell holds, or the entity id of the frame that hangs there first.
        block: String,
    },
    /// An item frame whose cell is outside the grid, reachable only through the public fields.
    #[error(
        "the `{id}` at {pos:?} hangs outside the {}x{}x{} grid; {}. Fix: {}",
        .dims.0,
        .dims.1,
        .dims.2,
        cell_span(*.dims, "grid"),
        outside_fix(*.dims, "grid")
    )]
    FrameOutsideGrid {
        /// The frame's entity id.
        id: String,
        /// Its cell.
        pos: (u32, u32, u32),
        /// The grid's extents.
        dims: (u32, u32, u32),
    },
    /// An enchantment Bedrock saves by a number this writer does not know.
    #[error(
        "the `{holder}` at {at} holds or trades an item enchanted with `{id}`, which has no \
         Bedrock number this writer knows; it writes {known}. Fix: compile with `--edition java`, \
         or write another enchantment"
    )]
    UnmappedEnchantment {
        /// The id of the entity that holds or trades the item.
        holder: String,
        /// The entity's cell.
        at: AtCell,
        /// The enchantment's id.
        id: String,
        /// The enchantments it maps, comma-joined.
        known: String,
    },
    /// A string of an entity, or one its `nbt=` writes, the NBT encoder cannot write.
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

impl From<crate::dims::DimensionOverflow> for BedrockStructureError {
    fn from(
        crate::dims::DimensionOverflow { axis, value }: crate::dims::DimensionOverflow,
    ) -> Self {
        Self::DimensionOverflow { axis, value }
    }
}

impl From<VolumeError> for BedrockStructureError {
    fn from(err: VolumeError) -> Self {
        match err {
            VolumeError::Overflow { x, y, z } => Self::VolumeOverflow { x, y, z },
            VolumeError::PastListLimit { volume } => Self::ListTooLong {
                list: "block_indices",
                len: volume,
            },
            VolumeError::Mismatch { volume, voxels } => Self::VoxelCountMismatch { volume, voxels },
        }
    }
}

/// A [`BlockArray`] checked to write as a `.mcstructure` for its target, its palette built, so
/// writing it can fail only on I/O.
#[derive(Clone)]
pub struct McStructure<'a> {
    block_array: &'a BlockArray,
    size: [i32; 3],
    /// Each `block_indices` layer's length, checked to fit `i32` and to equal `voxels.len()`.
    volume: usize,
    /// The `palette` compound, one `block_palette` entry per distinct translated block.
    palette: Compound,
    block_palette_len: usize,
    /// Each palette entry's `block_palette` slot, `-1` for a structure void; entries translation
    /// merges share one.
    slots: Vec<i32>,
    /// Each palette entry's water layer slot, `-1` for one that is not waterlogged.
    water: Vec<i32>,
    /// The `block_palette` slot of each voxel an item frame takes, by its index in the grid.
    frames: HashMap<usize, i32>,
    /// The `entities` list's entries.
    entities: Vec<Compound>,
}

/// Leaves out the grid, which can hold millions of voxels.
impl std::fmt::Debug for McStructure<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("McStructure")
            .field("source_scope", &self.block_array.source_scope)
            .field("size", &self.size)
            .field("volume", &self.volume)
            .field("palette_len", &self.block_array.palette.entries.len())
            .field("block_palette_len", &self.block_palette_len)
            .field("entities", &self.entities.len())
            .finish_non_exhaustive()
    }
}

/// `block_ir` with each item frame's cell holding the block Bedrock builds the frame as, by its
/// id alone, as an import reads that block back (`spec/ecosystem-interop` "Diffing a lift"),
/// and each array whose grid is not one voxel per cell of its dims left as it is.
#[must_use]
pub fn frames_as_blocks(block_ir: &BlockArrayIr) -> BlockArrayIr {
    let mut saved = block_ir.clone();
    for array in saved.structures.values_mut() {
        // Every writer refuses such an array, and its dims do not lay out its grid.
        if array.dims.checked_volume() != Some(array.voxels.len()) {
            continue;
        }
        let frames: Vec<_> = array
            .entities
            .iter()
            .filter_map(|entity| {
                let (x, y, z) = entity.block_pos;
                Some((
                    array.dims.index(x, y, z)?,
                    entities::frame_block_id(entity)?,
                ))
            })
            .collect();
        for (index, id) in frames {
            // The writer refuses a frame in a taken cell, or past a full palette.
            if array.voxels[index] != PaletteIndex::AIR {
                continue;
            }
            if let Ok(slot) = array.palette.try_intern(BlockState::bare(id)) {
                array.voxels[index] = slot;
            }
        }
    }
    saved
}

/// What an import reads back of the `.mcstructure` a build saves as.
#[derive(Debug, Clone)]
pub struct ReadBack {
    /// The build, each block as the import spells it.
    pub block_ir: BlockArrayIr,
    /// The blocks of the build whose Bedrock form the import writes by its id alone, those of one
    /// id and form's id with one reason together, in the order of the palette entries first holding
    /// them.
    pub by_id_alone: Vec<ReadByIdAlone>,
}

/// Blocks of one id a build holds whose Bedrock forms, of one id too, no canonical state at the
/// target writes, for one reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadByIdAlone {
    /// Each block as the build holds it, spelled as a state literal writes it; at least one.
    pub blocks: Vec<String>,
    /// The warning an import gives a file's block of the first one's form, ending with how many
    /// more it speaks for.
    pub why: String,
}

/// `block_ir` as an import reads back the `.mcstructure` it saves as for `target`: item frames as
/// [`frames_as_blocks`] lays them, and each block `target` does not declare, in palettes and
/// `resolved_state` alike, as the import spells it (`spec/ecosystem-interop` "Diffing a lift").
///
/// # Panics
///
/// When the built-in Bedrock pack has no state map for `target`'s version.
#[must_use]
pub fn read_back(block_ir: &BlockArrayIr, target: &BedrockTarget) -> ReadBack {
    let pack = builtin_pack(Edition::Bedrock);
    let states = pack
        .states_at(&target.mc_version)
        .expect("the built-in Bedrock pack maps every targetable version");
    let view = pack.view(Some(&target.mc_version));
    let ids = view.block_ids();
    let declares = |id: &str| ids.as_ref().is_none_or(|ids| ids.contains(id));
    let mut read: Vec<(BlockState, Option<ReadAs>)> = Vec::new();
    let mut read_as = |state: &BlockState| {
        if let Some((_, known)) = read.iter().find(|(seen, _)| seen == state) {
            return known.clone();
        }
        let found = spelled_as_read(state, &states, &declares);
        read.push((state.clone(), found.clone()));
        found
    };
    let mut saved = frames_as_blocks(block_ir);
    let mut by_id_alone: Vec<(BlockState, BedrockForm, NoCanonicalSpelling, usize)> = Vec::new();
    for array in saved.structures.values_mut() {
        for (slot, entry) in array.palette.entries.iter_mut().enumerate() {
            match read_as(entry) {
                Some(ReadAs::Spelled(spelled)) => *entry = spelled,
                Some(ReadAs::ByIdAlone(form, why)) => {
                    let cells = array
                        .voxels
                        .iter()
                        .filter(|voxel| usize::from(voxel.0) == slot)
                        .count();
                    let read = read_by_id_alone(entry, &form.id, &view);
                    let block = std::mem::replace(entry, read);
                    match by_id_alone.iter_mut().find(|(seen, ..)| *seen == block) {
                        Some((.., counted)) => *counted += cells,
                        None => by_id_alone.push((block, form, why, cells)),
                    }
                }
                None => {}
            }
        }
    }
    for member in saved.members.values_mut().flatten() {
        for resolved in &mut member.resolved_state {
            match read_as(&resolved.state) {
                Some(ReadAs::Spelled(spelled)) => resolved.state = spelled,
                Some(ReadAs::ByIdAlone(form, _)) => {
                    resolved.state = read_by_id_alone(&resolved.state, &form.id, &view);
                }
                None => {}
            }
        }
    }
    let alike = grouped(&by_id_alone, |(block, form, why, _), (b, f, w, _)| {
        block.id == b.id && form.id == f.id && same_reason(why, w)
    });
    ReadBack {
        block_ir: saved,
        by_id_alone: alike
            .into_iter()
            .map(|alike| {
                let (block, form, why, cells) = alike[0];
                let loss = unspelled_form_loss(
                    form,
                    why,
                    *cells,
                    !derived_connections(&view, &form.id).is_empty(),
                    &target.mc_version,
                );
                let others = alike[1..].iter().map(|(.., cells)| *cells);
                ReadByIdAlone {
                    blocks: alike
                        .iter()
                        .map(|(block, ..)| spelled_line(block))
                        .collect(),
                    why: loss + &same_for_others(&block.id, others),
                }
            })
            .collect(),
    }
}

/// How an import spells the block a state is written as.
#[derive(Debug, Clone)]
enum ReadAs {
    /// By a canonical state.
    Spelled(BlockState),
    /// By the form's id alone, since no canonical state writes it, for this reason.
    ByIdAlone(BedrockForm, NoCanonicalSpelling),
}

/// `state` as an import reads back the block written by `id` alone: under `id`, with only the
/// connection states of `state` the rules at `target` derive for `id`.
fn read_by_id_alone(state: &BlockState, id: &str, target: &dyn TargetRegistry) -> BlockState {
    let connections = derived_connections(target, id);
    BlockState {
        id: id.to_owned(),
        properties: state
            .properties
            .iter()
            .filter(|(key, _)| connections.contains(&key.as_str()))
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect(),
    }
}

/// How an import spells the block `state` is written as: under the spelling's id with the
/// properties of `state` and each the spelling needs, or by the written id alone where no
/// canonical state writes it; `None` when `declares` takes `state.id` or the map does not write
/// `state`.
fn spelled_as_read(
    state: &BlockState,
    states: &VersionStates<'_>,
    declares: &dyn Fn(&str) -> bool,
) -> Option<ReadAs> {
    if declares(&state.id) {
        return None;
    }
    let form = states.resolve(state).ok()?;
    let spelling =
        match states.canonical_spelling(&form.id, &form.states, form.waterlogged, declares) {
            Ok(spelling) => spelling,
            Err(why) => return Some(ReadAs::ByIdAlone(form, why)),
        };
    let mut properties = state.properties.clone();
    for key in spelling.needed {
        if let Some(value) = spelling.state.properties.get(&key) {
            properties.entry(key).or_insert_with(|| value.clone());
        }
    }
    Some(ReadAs::Spelled(BlockState {
        id: spelling.state.id,
        properties,
    }))
}

/// Checks that `block_array` writes as a `.mcstructure` for `target`, with the [`ParityNote`]s
/// translating its palette through `states` raised, then one for each single chest half's entry.
///
/// # Errors
///
/// The first fault found, as any [`BedrockStructureError`] but [`BedrockStructureError::Nbt`].
///
/// # Panics
///
/// When `states` is another version's map than `target`'s.
pub fn prepare_mcstructure<'a>(
    block_array: &'a BlockArray,
    target: &BedrockTarget,
    states: &VersionStates<'_>,
) -> Result<(McStructure<'a>, Vec<ParityNote>), BedrockStructureError> {
    assert_eq!(
        states.mc_version(),
        target.mc_version,
        "the state map must be the target version's"
    );
    let entries = &block_array.palette.entries;
    let mut palette = BlockPalette::with_capacity(entries.len());
    let mut slots: Vec<i32> = Vec::with_capacity(entries.len());
    let mut waterlogged: Vec<bool> = Vec::with_capacity(entries.len());
    let mut held: Vec<Option<(String, StateEntity)>> = Vec::with_capacity(entries.len());
    let mut notes: Vec<ParityNote> = Vec::new();
    for (slot, entry) in entries.iter().enumerate() {
        if !is_concrete_id(&entry.id) {
            return Err(BedrockStructureError::AbstractPaletteEntry {
                id: entry.id.clone(),
            });
        }
        if entry.is_structure_void() {
            slots.push(-1);
            waterlogged.push(false);
            held.push(None);
            continue;
        }
        let derived = block_array.derived.get(slot).map_or(&[][..], Vec::as_slice);
        let translated = translate_states(states, entry, derived)?;
        check_palette_strings(&translated.id, &translated.states)?;
        // Named by the canonical entry: several can share one Bedrock state once the intent drops.
        if !translated.degraded.is_empty() {
            let states = entry.properties_text();
            notes.extend(translated.degraded.into_iter().map(|dropped| ParityNote {
                id: entry.id.clone(),
                states: states.clone(),
                dropped,
            }));
        }
        held.push(
            translated
                .entity
                .map(|entity| (translated.id.clone(), entity)),
        );
        let compound = palette_entry(&translated.id, translated.states, target.block_version);
        slots.push(palette.slot(compound)?);
        waterlogged.push(translated.waterlogged);
    }
    let (hung, entities) = entities::bedrock_entities(block_array)?;
    if !fits_list_limit(entities.len()) {
        return Err(BedrockStructureError::ListTooLong {
            list: "entities",
            len: entities.len(),
        });
    }
    // Ahead of the frames: only dims that lay out the grid locate a frame's cell in it.
    let size = dims_to_i32(&block_array.dims)?;
    let volume = list_volume(block_array)?;
    let (framed, frame_entities) = hang_frames(block_array, hung, &mut palette, target)?;
    let water = if waterlogged.contains(&true) {
        let water = translate_states(states, &BlockState::bare(WATER_ID), &[])?;
        let slot = palette.slot(palette_entry(&water.id, water.states, target.block_version))?;
        waterlogged
            .iter()
            .map(|&wet| if wet { slot } else { -1 })
            .collect()
    } else {
        vec![-1; waterlogged.len()]
    };
    let BlockPalette {
        entries: block_palette,
        ..
    } = palette;
    let block_palette_len = block_palette.len();
    if let Some((index, len)) = block_array.first_index_outside_palette() {
        return Err(BedrockStructureError::PaletteIndexOutOfRange { index, len });
    }
    if let Some(entity) = block_array.first_block_entity_outside() {
        let dims = block_array.dims;
        return Err(BedrockStructureError::BlockEntityOutsideGrid {
            id: java_entity_id(&entity.data).to_owned(),
            pos: entity.pos,
            dims: (dims.x, dims.y, dims.z),
        });
    }
    let (position_data, single) = position_data(
        block_array,
        &held,
        frame_entities,
        target.mc_version.as_str(),
    )?;
    notes.extend(single);

    let prepared = McStructure {
        block_array,
        size,
        volume,
        palette: palette_compound(block_palette, position_data),
        block_palette_len,
        slots,
        water,
        frames: framed,
        entities,
    };
    Ok((prepared, notes))
}

/// Each of `frames` as a block of `palette` in its cell, by the cell's index in the grid, with its
/// block entity; a frame whose cell holds a block or another frame is refused.
fn hang_frames(
    block_array: &BlockArray,
    frames: Vec<entities::Frame>,
    palette: &mut BlockPalette,
    target: &BedrockTarget,
) -> Result<FramedCells, BedrockStructureError> {
    let entries = &block_array.palette.entries;
    let mut taken: HashMap<usize, i32> = HashMap::new();
    let mut hung: HashMap<usize, String> = HashMap::new();
    let mut frame_entities = Vec::with_capacity(frames.len());
    for frame in frames {
        let (x, y, z) = frame.pos;
        let dims = block_array.dims;
        let index = dims
            .index(x, y, z)
            .ok_or_else(|| BedrockStructureError::FrameOutsideGrid {
                id: frame.entity.clone(),
                pos: frame.pos,
                dims: (dims.x, dims.y, dims.z),
            })?;
        let voxel = block_array
            .voxels
            .get(index)
            .copied()
            .unwrap_or(PaletteIndex::AIR);
        let holder = match hung.get(&index) {
            Some(other) => Some(other.clone()),
            None if voxel == PaletteIndex::AIR => None,
            None => Some(
                entries
                    .get(usize::from(voxel.0))
                    .map_or_else(String::new, |entry| entry.id.clone()),
            ),
        };
        if let Some(block) = holder {
            return Err(BedrockStructureError::FrameCellTaken {
                id: frame.entity,
                at: block_array.at_cell(frame.pos),
                block,
            });
        }
        let slot = palette.slot(palette_entry(frame.id, frame.states, target.block_version))?;
        taken.insert(index, slot);
        hung.insert(index, frame.entity);
        frame_entities.push((frame.pos, frame.block_entity));
    }
    Ok((taken, frame_entities))
}

/// The slot of each cell an item frame takes, by its index in the grid, and each frame's cell with
/// its block entity.
type FramedCells = (HashMap<usize, i32>, Vec<((u32, u32, u32), Compound)>);

/// The block a waterlogged cell's second layer holds.
const WATER_ID: &str = "minecraft:water";

/// Each block entity id the writer maps, with the id Bedrock saves it under.
const BLOCK_ENTITY_IDS: [(&str, &str); 1] = [("minecraft:comparator", "Comparator")];

/// The opaque black ARGB a sign's text is written in.
const SIGN_TEXT_BLACK: i32 = 0xFF00_0000_u32.cast_signed();

/// `block_position_data`: each block entity's `block_entity_data`, keyed by its voxel's index in
/// `block_indices`, its position the voxel's own; `held` is what each palette entry's block entity
/// holds of its states, with its Bedrock id, and `frames` each item frame's. With it, a
/// [`ParityNote`] for each palette entry a chest half stands single in, at `mc_version`.
fn position_data(
    block_array: &BlockArray,
    held: &[Option<(String, StateEntity)>],
    frames: Vec<((u32, u32, u32), Compound)>,
    mc_version: &str,
) -> Result<(Compound, Vec<ParityNote>), BedrockStructureError> {
    let dims = block_array.dims;
    let index = |(x, y, z): (u32, u32, u32)| {
        (u64::from(x) * u64::from(dims.y) + u64::from(y)) * u64::from(dims.z) + u64::from(z)
    };
    let mut data = Compound::new();
    for entity in &block_array.block_entities {
        let nbt = member_entity(&entity.data, block_array.at_cell(entity.pos))?;
        data.insert(index(entity.pos).to_string(), placed(nbt, entity.pos)?);
    }
    for (pos, nbt) in frames {
        data.insert(index(pos).to_string(), placed(nbt, pos)?);
    }
    if held.iter().all(Option::is_none) {
        return Ok((data, Vec::new()));
    }
    let held_at = |x: i64, y: u32, z: i64| {
        let (x, z) = (u32::try_from(x).ok()?, u32::try_from(z).ok()?);
        let slot = usize::from(block_array.voxels[dims.index(x, y, z)?].0);
        Some((slot, held.get(slot)?.as_ref()?))
    };
    let mut single = vec![false; held.len()];
    for x in 0..dims.x {
        for y in 0..dims.y {
            for z in 0..dims.z {
                let Some((slot, (id, entity))) = held_at(i64::from(x), y, i64::from(z)) else {
                    continue;
                };
                let mut nbt = match *entity {
                    StateEntity::ChestHalf { toward, lead } => {
                        let (px, pz) = (
                            i64::from(x) + i64::from(toward.0),
                            i64::from(z) + i64::from(toward.1),
                        );
                        let paired = held_at(px, y, pz).is_some_and(|(_, (other, half))| {
                            other == id
                                && *half
                                    == StateEntity::ChestHalf {
                                        toward: (-toward.0, -toward.1),
                                        lead: !lead,
                                    }
                        });
                        if !paired {
                            single[slot] = true;
                            continue;
                        }
                        let mut nbt = Compound::new();
                        nbt.insert("id", Tag::String("Chest".to_owned()));
                        nbt.insert("pairlead", Tag::Byte(i8::from(lead)));
                        for (axis, value) in [("pairx", px), ("pairz", pz)] {
                            let value = i32::try_from(value)
                                .expect("a voxel of the grid, whose dimensions fit `i32`");
                            nbt.insert(axis, Tag::Int(value));
                        }
                        nbt
                    }
                    StateEntity::Note(note) => {
                        let mut nbt = Compound::new();
                        nbt.insert("id", Tag::String("Music".to_owned()));
                        nbt.insert("note", Tag::Byte(note));
                        nbt
                    }
                };
                let key = index((x, y, z)).to_string();
                if let Some(written) = take_written(&mut data, &key) {
                    put_over(&mut nbt, written);
                }
                data.insert(key, placed(nbt, (x, y, z))?);
            }
        }
    }
    let entries = &block_array.palette.entries;
    let notes = single
        .iter()
        .zip(entries)
        .filter(|(single, _)| **single)
        .map(|(_, entry)| ParityNote {
            id: entry.id.clone(),
            states: entry.properties_text(),
            dropped: DroppedIntent {
                key: "type".to_owned(),
                value: entry.properties.get("type").cloned().unwrap_or_default(),
                mc_versions: vec![mc_version.to_owned()],
                reason: "Bedrock pairs a chest half only with its other half beside it, the same \
                         block facing the same way, and none stands there, so this half stands \
                         single"
                    .to_owned(),
            },
        })
        .collect();
    Ok((data, notes))
}

/// The `block_entity_data` of the entry `data` stores at `key`, as a member wrote it, taken out of
/// the entry, which keeps its place.
fn take_written(data: &mut Compound, key: &str) -> Option<Compound> {
    let Some(Tag::Compound(block)) = data.entries.get_mut(key) else {
        return None;
    };
    match block.entries.get_mut("block_entity_data") {
        Some(Tag::Compound(written)) => Some(std::mem::take(written)),
        _ => None,
    }
}

/// One of the IR's block entities, at `at`, as Bedrock saves it, without its position.
fn member_entity(data: &BlockEntityData, at: AtCell) -> Result<Compound, BedrockStructureError> {
    let mut nbt = Compound::new();
    match data {
        BlockEntityData::Fields { id: java, fields } => {
            let Some(&(_, id)) = BLOCK_ENTITY_IDS.iter().find(|(known, _)| known == java) else {
                return Err(BedrockStructureError::UnmappedBlockEntity {
                    id: java.clone(),
                    at,
                    known: BLOCK_ENTITY_IDS.map(|(known, _)| known).join(", "),
                });
            };
            nbt.insert("id", Tag::String(id.to_owned()));
            for (field, value) in fields {
                nbt.insert(field.clone(), Tag::Int(*value));
            }
        }
        BlockEntityData::Sign { front, back } => {
            nbt.insert("id", Tag::String("Sign".to_owned()));
            nbt.insert("FrontText", Tag::Compound(sign_face(front, at)?));
            nbt.insert("BackText", Tag::Compound(sign_face(back, at)?));
            nbt.insert("IsWaxed", Tag::Byte(0));
        }
        BlockEntityData::Bed { color } => {
            // A bed of no colour is saved as the game saves one, white.
            let color = color.unwrap_or(DyeColor::White);
            let number = DyeColor::ALL
                .iter()
                .position(|&dye| dye == color)
                .expect("every dye is one of the sixteen");
            nbt.insert("id", Tag::String("Bed".to_owned()));
            nbt.insert(
                "color",
                Tag::Byte(i8::try_from(number).expect("sixteen dyes fit a byte")),
            );
        }
        BlockEntityData::Nbt { compound } => {
            nbt = compound_of(compound).ok_or_else(|| BedrockStructureError::MalformedNbt {
                at,
                text: compound.clone(),
            })?;
            if let Some((text, source)) = first_unencodable(&nbt, check_bedrock_string) {
                return Err(BedrockStructureError::UnencodableEntity {
                    id: "raw_block".to_owned(),
                    at,
                    text,
                    source,
                });
            }
        }
    }
    Ok(nbt)
}

/// One face of the sign at `at` as Bedrock saves it: its lines as one text, black and glowing or
/// not.
fn sign_face(text: &SignText, at: AtCell) -> Result<Compound, BedrockStructureError> {
    let joined = text.lines().join("\n");
    check_bedrock_string(&joined).map_err(|source| BedrockStructureError::UnencodableSignText {
        at,
        text: joined.clone(),
        source,
    })?;
    let mut face = Compound::new();
    face.insert("Text", Tag::String(joined));
    face.insert("TextOwner", Tag::String(String::new()));
    face.insert("SignTextColor", Tag::Int(SIGN_TEXT_BLACK));
    face.insert("IgnoreLighting", Tag::Byte(i8::from(text.glowing)));
    face.insert("HideGlowOutline", Tag::Byte(0));
    face.insert("PersistFormatting", Tag::Byte(1));
    Ok(face)
}

/// `nbt` with the position `pos`, as `block_position_data` holds it.
fn placed(mut nbt: Compound, (x, y, z): (u32, u32, u32)) -> Result<Tag, BedrockStructureError> {
    for (axis, value) in [("x", x), ("y", y), ("z", z)] {
        let value = i32::try_from(value)
            .map_err(|_| BedrockStructureError::DimensionOverflow { axis, value })?;
        nbt.insert(axis, Tag::Int(value));
    }
    let mut block = Compound::new();
    block.insert("block_entity_data", Tag::Compound(nbt));
    Ok(Tag::Compound(block))
}

/// The `block_palette` being built, a set (`spec/compilation` "Within-phase conflicts and the
/// palette"): an entry whose translation folds into an earlier one takes that slot, so air stays
/// at 0.
struct BlockPalette {
    entries: Vec<Compound>,
    slots: HashMap<String, Vec<i32>>,
}

impl BlockPalette {
    fn with_capacity(capacity: usize) -> Self {
        Self {
            entries: Vec::with_capacity(capacity),
            slots: HashMap::new(),
        }
    }

    /// The slot of `compound`, added unless an earlier entry is the same block.
    fn slot(&mut self, compound: Compound) -> Result<i32, BedrockStructureError> {
        // Keyed by the `name` each compound carries: entries of two ids never merge.
        let name = match compound.entries.get("name") {
            Some(Tag::String(name)) => name.clone(),
            _ => String::new(),
        };
        let named = self.slots.entry(name).or_default();
        let entries = &self.entries;
        if let Some(slot) = named
            .iter()
            .copied()
            .find(|&slot| usize::try_from(slot).is_ok_and(|slot| entries[slot] == compound))
        {
            return Ok(slot);
        }
        self.entries.push(compound);
        let len = self.entries.len();
        let slot = i32::try_from(len).map_err(|_| BedrockStructureError::ListTooLong {
            list: "block_palette",
            len,
        })? - 1;
        named.push(slot);
        Ok(slot)
    }
}

/// Refuses the first string of a palette entry the NBT encoder could not write.
fn check_palette_strings(id: &str, states: &Compound) -> Result<(), BedrockStructureError> {
    let refuse =
        |field: String, source: NbtIoError| BedrockStructureError::UnencodablePaletteString {
            id: id.to_owned(),
            field,
            source,
        };
    check_bedrock_string(id).map_err(|source| refuse("its id".to_owned(), source))?;
    for (key, value) in &states.entries {
        check_bedrock_string(key)
            .map_err(|source| refuse(format!("state name `{key}`"), source))?;
        if let Tag::String(value) = value {
            check_bedrock_string(value)
                .map_err(|source| refuse(format!("the value of state `{key}`"), source))?;
        }
    }
    Ok(())
}

impl McStructure<'_> {
    /// The `block_palette` slot the voxel at grid index `i` is written as, an item frame's where
    /// one hangs.
    fn slot(&self, (i, voxel): (usize, PaletteIndex)) -> i32 {
        self.frames
            .get(&i)
            .copied()
            .unwrap_or_else(|| self.slots[usize::from(voxel.0)])
    }

    /// The water layer's slot for a voxel, `-1` for a dry one.
    fn water_slot(&self, (_, voxel): (usize, PaletteIndex)) -> i32 {
        self.water[usize::from(voxel.0)]
    }

    /// Each voxel with its grid index, in the `block_indices` order: z fastest, then y, then x.
    fn voxel_order(&self) -> impl Iterator<Item = (usize, PaletteIndex)> + '_ {
        let dims = self.block_array.dims;
        (0..dims.x).flat_map(move |x| {
            (0..dims.y).flat_map(move |y| {
                (0..dims.z).map(move |z| {
                    let i = dims
                        .index(x, y, z)
                        .expect("voxel coordinate in dims by construction");
                    (i, self.block_array.voxels[i])
                })
            })
        })
    }

    /// Writes the structure as uncompressed little-endian NBT, encoding the voxels as it goes.
    ///
    /// # Errors
    ///
    /// [`NbtIoError::Io`] only, since [`prepare_mcstructure`] ruled out every encoding error.
    pub fn write<W: std::io::Write>(&self, writer: &mut W) -> Result<(), NbtIoError> {
        stream_bedrock_uncompressed(writer, "", |root| {
            root.tag("format_version", &Tag::Int(1))?;
            root.tag("size", &Tag::List(List::of_ints(self.size)))?;
            root.compound("structure", |structure| {
                self.write_block_indices(structure)?;
                structure.list("entities", 10, self.entities.len(), |list| {
                    for entity in &self.entities {
                        list.item(&Tag::Compound(entity.clone()))?;
                    }
                    Ok(())
                })?;
                structure.compound_tag("palette", &self.palette)
            })?;
            root.tag(
                "structure_world_origin",
                &Tag::List(List::of_ints([0, 0, 0])),
            )
        })
    }

    /// The two `block_indices` layers, in [`Self::block_indices`]'s order and shape.
    fn write_block_indices<W: std::io::Write>(
        &self,
        structure: &mut CompoundStream<'_, W>,
    ) -> Result<(), NbtIoError> {
        let volume = self.volume;
        structure.list("block_indices", 9, 2, |layers| {
            layers.list(3, volume, |layer0| {
                for voxel in self.voxel_order() {
                    layer0.item(&Tag::Int(self.slot(voxel)))?;
                }
                Ok(())
            })?;
            layers.list(3, volume, |layer1| {
                for voxel in self.voxel_order() {
                    layer1.item(&Tag::Int(self.water_slot(voxel)))?;
                }
                Ok(())
            })
        })
    }

    /// The two `block_indices` layers: each voxel's `block_palette` slot, then its water's.
    fn block_indices(&self) -> List {
        let layer0: Vec<Tag> = self.voxel_order().map(|v| Tag::Int(self.slot(v))).collect();
        let layer1: Vec<Tag> = self
            .voxel_order()
            .map(|v| Tag::Int(self.water_slot(v)))
            .collect();
        // An empty layer must declare `TAG_End`, as `List::of_tags` makes it.
        List {
            element_type_id: 9,
            items: vec![
                Tag::List(List::of_tags(3, layer0)),
                Tag::List(List::of_tags(3, layer1)),
            ],
        }
    }
}

/// The root [`Compound`] of a `.mcstructure`, with its [`ParityNote`]s; to write a large one, use
/// [`McStructure::write`].
///
/// # Errors
///
/// Every refusal of [`prepare_mcstructure`].
///
/// # Panics
///
/// When `states` is another version's map than `target`'s.
pub fn build_mcstructure_tag(
    block_array: &BlockArray,
    target: &BedrockTarget,
    states: &VersionStates<'_>,
) -> Result<(Compound, Vec<ParityNote>), BedrockStructureError> {
    let (prepared, notes) = prepare_mcstructure(block_array, target, states)?;

    let mut structure = Compound::new();
    structure.insert("block_indices", Tag::List(prepared.block_indices()));
    structure.insert("entities", Tag::List(List::of_compounds(prepared.entities)));
    structure.insert("palette", Tag::Compound(prepared.palette));

    let mut root = Compound::new();
    root.insert("format_version", Tag::Int(1));
    root.insert("size", Tag::List(List::of_ints(prepared.size)));
    root.insert("structure", Tag::Compound(structure));
    root.insert(
        "structure_world_origin",
        Tag::List(List::of_ints([0, 0, 0])),
    );
    Ok((root, notes))
}

/// Writes a `.mcstructure` root as uncompressed little-endian NBT under the empty root name.
///
/// # Errors
///
/// An I/O failure, or a tag the encoder rejects.
pub fn write_mcstructure<W: std::io::Write>(
    writer: &mut W,
    root: &Compound,
) -> Result<(), NbtIoError> {
    write_bedrock_uncompressed(writer, "", root)
}

/// One `block_palette` entry; a bare block still carries the empty `states` the game expects.
fn palette_entry(id: &str, states: Compound, block_version: i32) -> Compound {
    let mut compound = Compound::new();
    compound.insert("name", Tag::String(id.to_owned()));
    compound.insert("states", Tag::Compound(states));
    compound.insert("version", Tag::Int(block_version));
    compound
}

fn palette_compound(block_palette: Vec<Compound>, position_data: Compound) -> Compound {
    let mut default = Compound::new();
    default.insert(
        "block_palette",
        Tag::List(List::of_compounds(block_palette)),
    );
    default.insert("block_position_data", Tag::Compound(position_data));

    let mut palette = Compound::new();
    palette.insert("default", Tag::Compound(default));
    palette
}

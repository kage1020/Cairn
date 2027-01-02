//! A read volume as the block grid transliteration writes, with what it leaves behind.

use std::collections::HashMap;
use std::fmt::Display;

use cairn_lang_core::block_array::{BlockState, PALETTE_CAPACITY, PaletteIndex, TargetRegistry};
use cairn_lang_core::transliterate::{BlockGrid, GridEntry};
use cairn_lang_nbt::tag::{Compound, Tag};
use indexmap::IndexMap;

use super::{ImportStamp, RenamedBlock};
use crate::bedrock_structure::BedrockVolume;
use crate::registry::{NoCanonicalSpelling, PackView, StateValue, VersionStates};
use crate::unspelled::{derived_connections, same_reason};
use crate::volume::{BlockVolume, StoredBlockEntity};

/// The Bedrock ids the second layer holds where a block stands in water.
const WATER_IDS: [&str; 2] = ["minecraft:water", "minecraft:flowing_water"];

/// A Java volume as a grid: every state as the file stores it, respelled as `stamp`'s target has
/// it, which `renamed` records, with that target's default for each connection state alone, so an
/// import leaves no other out for being at its default.
pub(super) fn java_grid(
    volume: &BlockVolume,
    stamp: &ImportStamp,
    renamed: &mut Vec<RenamedBlock>,
) -> BlockGrid {
    let view = stamp.registry();
    let mut cells = vec![0; volume.palette().len()];
    for slot in volume.voxels() {
        cells[usize::from(slot.0)] += 1;
    }
    let palette = volume
        .palette()
        .iter()
        .zip(cells)
        .map(|(state, cells)| {
            let state = respelled(state, cells, stamp, renamed);
            GridEntry {
                defaults: connection_defaults(&state.id, &view),
                ..GridEntry::exact(state)
            }
        })
        .collect();
    BlockGrid::new(volume.dims(), palette, volume.voxels().to_vec())
        .expect("a block volume's voxels fill its extents and index its palette")
}

/// `state`, which `cells` cells of the file hold, as `stamp`'s target spells it, with each
/// respelling that took it there recorded in `renamed`.
fn respelled(
    state: &BlockState,
    cells: usize,
    stamp: &ImportStamp,
    renamed: &mut Vec<RenamedBlock>,
) -> BlockState {
    let mut spelled = state.clone();
    for step in stamp.renames(state) {
        let same = |known: &&mut RenamedBlock| {
            known.id == spelled.id
                && known.becomes == step.state.id
                && known.mc_version == step.mc_version
        };
        if let Some(known) = renamed.iter_mut().find(same) {
            known.cells += cells;
        } else if cells > 0 {
            renamed.push(RenamedBlock {
                id: spelled.id,
                becomes: step.state.id.clone(),
                mc_version: step.mc_version.to_owned(),
                cells,
            });
        }
        spelled = step.state;
    }
    spelled
}

/// The value `view`'s target builds for each connection state an entry of the block `id` leaves out.
fn connection_defaults(id: &str, view: &PackView<'_>) -> IndexMap<String, String> {
    let Some(defaults) = view.default_state(id) else {
        return IndexMap::new();
    };
    derived_connections(view, id)
        .iter()
        .filter_map(|key| {
            defaults
                .get(*key)
                .map(|value| ((*key).to_owned(), value.clone()))
        })
        .collect()
}

/// What a Bedrock volume reads as at one version's state map.
pub(super) struct BedrockGrid {
    pub(super) grid: BlockGrid,
    pub(super) lost: BedrockLosses,
}

/// What a grid read from a Bedrock volume does not hold of it.
pub(super) struct BedrockLosses {
    /// Each `block_palette` entry no canonical state writes.
    pub(super) unspelled: Vec<Unspelled>,
    /// Cells whose second layer holds water the written block does not stand in.
    pub(super) dried: usize,
    /// Per cell, whether its first layer holds a structure void and its second water; empty when
    /// none does.
    pub(super) void_water: Vec<bool>,
    /// Cells whose written block stands in water the file's second layer does not hold.
    pub(super) flooded: usize,
    /// Each block the second layer holds that is not water, with its cells.
    pub(super) layered: Vec<(String, usize)>,
    /// Per cell, whether its first layer holds a structure void; empty when none does.
    pub(super) voids: Vec<bool>,
}

/// A `block_palette` entry no canonical state writes, which is written by its id alone.
#[derive(Debug)]
pub(super) struct Unspelled {
    /// The entry's `name`.
    pub(super) id: String,
    /// The entry, as `name[states]`.
    pub(super) block: String,
    /// Why no canonical state writes it.
    pub(super) why: Unwritten,
    /// The cells that hold it, in water or not.
    pub(super) cells: usize,
    /// Whether the connection rules derive states for its id alone, which no line need match.
    pub(super) derives_connections: bool,
}

impl Unspelled {
    /// Whether `self` and `other` are states of one id with one reason no canonical state writes
    /// them.
    pub(super) fn is_lost_as(&self, other: &Self) -> bool {
        let same = match (&self.why, &other.why) {
            (Unwritten::Untyped { keys: a }, Unwritten::Untyped { keys: b }) => a == b,
            (Unwritten::NoSpelling(a), Unwritten::NoSpelling(b)) => same_reason(a, b),
            _ => false,
        };
        same && self.id == other.id
    }
}

/// Why no canonical state is written for a `block_palette` entry.
#[derive(Debug)]
pub(super) enum Unwritten {
    /// The entry holds each of `keys` as a tag other than a byte, an int or a string.
    Untyped {
        /// The states, in the entry's order.
        keys: Vec<String>,
    },
    /// [`VersionStates::canonical_spelling`] finds no canonical state, for this reason.
    NoSpelling(NoCanonicalSpelling),
}

/// How a first-layer entry, with water standing with it or not, is written.
#[derive(Debug, Clone, Copy)]
enum Standing {
    /// By its canonical state, standing in water or not.
    Spelled {
        /// Whether the written block stands in water.
        waterlogged: bool,
    },
    /// By its id alone, as the entry at this place in `unspelled`.
    Unspelled(usize),
}

/// A grid's palette past what a block array holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct GridPaletteTooLarge;

/// A Bedrock volume as a grid at `states`' version, spelled with ids `target` declares; an entry no
/// canonical state writes is written by its id alone, its derived connection states not compared.
///
/// # Errors
///
/// [`GridPaletteTooLarge`] when air and the blocks written, each in water and out of it, take more
/// entries than a block array's palette holds.
pub(super) fn bedrock_grid(
    volume: &BedrockVolume,
    states: &VersionStates<'_>,
    target: &dyn TargetRegistry,
) -> Result<BedrockGrid, GridPaletteTooLarge> {
    let ids = target.block_ids();
    let declares = |id: &str| ids.as_ref().is_none_or(|ids| ids.contains(id));
    let mut palette = vec![GridEntry::exact(BlockState::air())];
    let mut written: HashMap<EntryKey, PaletteIndex> = HashMap::new();
    written.insert(EntryKey::of(&palette[0]), PaletteIndex::AIR);
    // Per first-layer entry and whether water stands with it: its slot and how it is written.
    // An entry's wet and dry misses share the place in `unspelled` the first one takes.
    let mut slots: HashMap<(usize, bool), (PaletteIndex, Standing)> = HashMap::new();
    let mut unspelled: IndexMap<String, Unspelled> = IndexMap::new();
    let mut layered: IndexMap<String, usize> = IndexMap::new();
    let (mut dried, mut flooded) = (0, 0);
    let (mut voids, mut void_water): (Vec<bool>, Vec<bool>) = (Vec::new(), Vec::new());
    let cells = volume.blocks().len();
    let mut voxels = Vec::with_capacity(cells);
    for (cell, (block, liquid)) in volume.blocks().iter().zip(volume.liquids()).enumerate() {
        let liquid = liquid.map(|slot| &volume.palette()[usize::from(slot.0)]);
        let water = liquid.is_some_and(|liquid| WATER_IDS.contains(&liquid.name.as_str()));
        if let Some(liquid) = liquid.filter(|_| !water) {
            *layered.entry(liquid.name.clone()).or_default() += 1;
        }
        let Some(block) = block else {
            mark(&mut voids, cells, cell);
            if water {
                mark(&mut void_water, cells, cell);
            }
            voxels.push(PaletteIndex::AIR);
            continue;
        };
        let at = usize::from(block.0);
        let entry = &volume.palette()[at];
        let (slot, wet) = if let Some(known) = slots.get(&(at, water)) {
            *known
        } else {
            let spelling = typed_states(&entry.states).and_then(|typed| {
                states
                    .canonical_spelling(&entry.name, &typed, water, declares)
                    .map_err(Unwritten::NoSpelling)
            });
            let (grid_entry, wet) = match spelling {
                Ok(spelling) => (
                    GridEntry {
                        state: spelling.state,
                        defaults: spelling.defaults,
                        unread: spelling.unread,
                        needed: spelling.needed,
                    },
                    Standing::Spelled {
                        waterlogged: spelling.waterlogged,
                    },
                ),
                Err(why) => {
                    unspelled_entry(&entry.name, &entry.states, why, target, &mut unspelled)
                }
            };
            let key = EntryKey::of(&grid_entry);
            let slot = if let Some(slot) = written.get(&key) {
                *slot
            } else {
                let slot = u16::try_from(palette.len())
                    .ok()
                    .filter(|_| palette.len() < PALETTE_CAPACITY)
                    .map(PaletteIndex)
                    .ok_or(GridPaletteTooLarge)?;
                palette.push(grid_entry);
                written.insert(key, slot);
                slot
            };
            slots.insert((at, water), (slot, wet));
            (slot, wet)
        };
        match wet {
            Standing::Unspelled(place) => unspelled[place].cells += 1,
            Standing::Spelled { waterlogged: false } if water => dried += 1,
            Standing::Spelled { waterlogged: true } if !water => flooded += 1,
            Standing::Spelled { .. } => {}
        }
        voxels.push(slot);
    }
    Ok(BedrockGrid {
        grid: BlockGrid::new(volume.dims(), palette, voxels)
            .expect("one voxel per cell, each a slot the palette was given"),
        lost: BedrockLosses {
            unspelled: unspelled.into_values().collect(),
            dried,
            void_water,
            flooded,
            layered: layered.into_iter().collect(),
            voids,
        },
    })
}

/// Set `cell` in `marked`, a mask of `cells` cells left empty until a cell is set.
fn mark(marked: &mut Vec<bool>, cells: usize, cell: usize) {
    if marked.is_empty() {
        marked.resize(cells, false);
    }
    marked[cell] = true;
}

/// A grid entry as one palette slot is told from another: its id and each of its lists sorted.
#[derive(Debug, PartialEq, Eq, Hash)]
struct EntryKey {
    id: String,
    properties: Vec<(String, String)>,
    defaults: Vec<(String, String)>,
    unread: Vec<String>,
    needed: Vec<String>,
}

impl EntryKey {
    fn of(entry: &GridEntry) -> Self {
        let GridEntry {
            state,
            defaults,
            unread,
            needed,
        } = entry;
        let sorted = |pairs: &IndexMap<String, String>| {
            let mut out: Vec<(String, String)> =
                pairs.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
            out.sort_unstable();
            out
        };
        let names = |names: &[String]| {
            let mut out = names.to_vec();
            out.sort_unstable();
            out
        };
        Self {
            id: state.id.clone(),
            properties: sorted(&state.properties),
            defaults: sorted(defaults),
            unread: names(unread),
            needed: names(needed),
        }
    }
}

/// How the `block_palette` entry `name` with `states`, which no canonical state writes for `why`,
/// is written: by its id alone, its connection states left to the rules. `unspelled` records it
/// the first time, and the [`Standing`] holds its place there.
fn unspelled_entry(
    name: &str,
    states: &Compound,
    why: Unwritten,
    target: &dyn TargetRegistry,
    unspelled: &mut IndexMap<String, Unspelled>,
) -> (GridEntry, Standing) {
    let connections = derived_connections(target, name);
    let block = spelled(name, states);
    let named = unspelled.entry(block.clone());
    let place = named.index();
    named.or_insert(Unspelled {
        id: name.to_owned(),
        block,
        why,
        cells: 0,
        derives_connections: !connections.is_empty(),
    });
    let entry = GridEntry {
        unread: connections.iter().map(|key| (*key).to_owned()).collect(),
        ..GridEntry::exact(BlockState::bare(name))
    };
    (entry, Standing::Unspelled(place))
}

/// `states` as the state map types them: a byte of 0 or 1 a bool, an int, a string.
///
/// # Errors
///
/// [`Unwritten::Untyped`] with every state of any other tag.
fn typed_states(states: &Compound) -> Result<Vec<(String, StateValue)>, Unwritten> {
    let mut typed = Vec::with_capacity(states.entries.len());
    let mut keys = Vec::new();
    for (name, tag) in &states.entries {
        let value = match tag {
            Tag::Byte(0) => StateValue::Bool(false),
            Tag::Byte(1) => StateValue::Bool(true),
            Tag::Byte(n) => StateValue::Int(i64::from(*n)),
            Tag::Int(n) => StateValue::Int(i64::from(*n)),
            Tag::String(s) => StateValue::Str(s.clone()),
            _ => {
                keys.push(name.clone());
                continue;
            }
        };
        typed.push((name.clone(), value));
    }
    if keys.is_empty() {
        Ok(typed)
    } else {
        Err(Unwritten::Untyped { keys })
    }
}

/// A Bedrock block as `name[state=value,...]`, a value of a type no state map reads as [`snbt`]
/// spells it.
fn spelled(name: &str, states: &Compound) -> String {
    if states.entries.is_empty() {
        return name.to_owned();
    }
    let pairs: Vec<String> = states
        .entries
        .iter()
        .map(|(key, tag)| match tag {
            Tag::String(value) => format!("{key}={value}"),
            Tag::Byte(value) => format!("{key}={value}"),
            Tag::Int(value) => format!("{key}={value}"),
            other => format!("{key}={}", snbt(other)),
        })
        .collect();
    format!("{name}[{}]", pairs.join(","))
}

/// `tag` in SNBT, a float or double spelled by [`decimal`] before its suffix.
fn snbt(tag: &Tag) -> String {
    fn joined<T>(items: impl IntoIterator<Item = T>, spell: impl Fn(T) -> String) -> String {
        items.into_iter().map(spell).collect::<Vec<_>>().join(",")
    }
    match tag {
        Tag::Byte(value) => format!("{value}b"),
        Tag::Short(value) => format!("{value}s"),
        Tag::Int(value) => value.to_string(),
        Tag::Long(value) => format!("{value}L"),
        Tag::Float(value) => format!("{}f", decimal(value)),
        Tag::Double(value) => format!("{}d", decimal(value)),
        Tag::String(value) => quoted(value),
        Tag::List(list) => format!("[{}]", joined(&list.items, snbt)),
        Tag::Compound(compound) => {
            let entries = joined(&compound.entries, |(key, value)| {
                let bare = !key.is_empty()
                    && key
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '+'));
                let key = if bare { key.clone() } else { quoted(key) };
                format!("{key}:{}", snbt(value))
            });
            format!("{{{entries}}}")
        }
        Tag::ByteArray(values) => format!("[B;{}]", joined(values, |value| format!("{value}b"))),
        Tag::IntArray(values) => format!("[I;{}]", joined(values, i32::to_string)),
        Tag::LongArray(values) => format!("[L;{}]", joined(values, |value| format!("{value}L"))),
    }
}

/// `value` in decimal with no exponent, or `NaN`, `Infinity` or `-Infinity`, which SNBT has no
/// literal for.
fn decimal(value: impl Display) -> String {
    match value.to_string().as_str() {
        "inf" => "Infinity".to_owned(),
        "-inf" => "-Infinity".to_owned(),
        text => text.to_owned(),
    }
}

/// `text` as an SNBT quoted string.
fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

/// The ids of `entities`, each named by its `id`, `Id` or `identifier`, or `nbt.id`, counted.
pub(super) fn entity_ids(entities: &[Compound]) -> Vec<(String, usize)> {
    let mut counted: IndexMap<String, usize> = IndexMap::new();
    for entity in entities {
        let named = |compound: &Compound| {
            ["id", "Id", "identifier"]
                .iter()
                .find_map(|key| match compound.entries.get(*key) {
                    Some(Tag::String(id)) => Some(id.clone()),
                    _ => None,
                })
        };
        let id = named(entity)
            .or_else(|| match entity.entries.get("nbt") {
                Some(Tag::Compound(nbt)) => named(nbt),
                _ => None,
            })
            .unwrap_or_else(|| "an entity with no id".to_owned());
        *counted.entry(id).or_default() += 1;
    }
    counted.into_iter().collect()
}

/// The ids of `block_entities`, counted.
pub(super) fn block_entity_ids(block_entities: &[StoredBlockEntity]) -> Vec<(String, usize)> {
    let mut counted: IndexMap<String, usize> = IndexMap::new();
    for entity in block_entities {
        *counted.entry(entity.id.clone()).or_default() += 1;
    }
    counted.into_iter().collect()
}

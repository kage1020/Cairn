//! Block-array IR: a voxel grid and its palette, neutral to file format, edition and version
//! (`spec/architecture` "The block-array IR is the universal pivot").
//!
//! A roof's `overhang=N` widens the box by `N` on each side; every other member shifts `+N`
//! inward along x and z.

mod args;
mod attach;
mod constraint;
mod entity;
mod geometry;
mod joins;
mod lower;
mod material;
mod openings;
mod ports;
mod roof;
mod stamped;
mod walkway;
mod wall_column;
mod wire;

use std::collections::HashSet;

use indexmap::IndexMap;
use serde::Serialize;

pub use attach::{AttachError, LaidBlock, LaidEntity};
pub use constraint::{Constraint, Contents, EntityBox, Support, Vertical};
pub use entity::{
    Billboard, Enchantment, Entity, EntityData, HANGING_ENTITIES, Item, Profession, StackCount,
    Trade, VillagerLevel, hanging_point,
};
pub use geometry::{AtCell, Bbox, MemberGeometry};
pub use joins::{Compass, Covers, Face, Faces, JoinKind, Joins};
pub use lower::{
    BUILTIN_BLOCK_IDS, findings_under_guards, findings_without_target, lower_to_block_array,
};
pub use material::{
    AbsentConcept, AbsentEntity, BlockIdSet, DeclaredElsewhere, DomainFault, EditionTables,
    IdOrigin, IdStanding, InadmissibleId, Kept, MaterialDeferred, NativePair, NativeState,
    OutOfDomain, OverlongString, PaintingLookup, PaintingVariant, SharedSpelling, StateDomain,
    TargetRegistry, UnknownId, UnmappedState, bound_canonical_tokens, resolve_block_state,
};
pub use roof::is_stair;
pub use stamped::StampedFile;
pub use wire::{Wire, spread_wires, wire_toward};
// `port_world_position` stays private: it needs the wall column the body was lowered against.

use crate::diagnostic::Diagnostic;
use crate::error::Span;
use crate::ids::{
    PlaceId, SiteName, WalkwayEndpoint, WalkwayScopeKey, artifact_stem, walkway_artifact_stem,
};
use crate::intent::{MemberAddress, MemberRole, Size, role_of};
use crate::resolve::Resolution;

/// Lowered block-array IR for a whole [`crate::intent::IntentModule`].
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BlockArrayIr {
    /// One entry per concretised structure, keyed by `kind::name` (`struct::cottage`).
    pub structures: IndexMap<String, BlockArray>,
    /// Site coordinates per `place`, keyed like [`Self::structures`].
    #[serde(skip_serializing_if = "IndexMap::is_empty")]
    pub placements: IndexMap<String, Placement>,
    /// Walkway metadata per `connect`; each walkway's array sits in [`Self::structures`].
    #[serde(skip_serializing_if = "IndexMap::is_empty")]
    pub walkways: IndexMap<WalkwayScopeKey, Walkway>,
    /// Each struct and place body's members that own a cell once it is painted, in the order of
    /// the first cell each owns, keyed like [`Self::structures`]; a walkway has no entry.
    #[serde(skip_serializing_if = "IndexMap::is_empty")]
    pub members: IndexMap<String, Vec<ResolvedMember>>,
    /// Lowering's findings, apart from the resolver's.
    #[serde(skip)]
    pub diagnostics: Vec<Diagnostic>,
}

/// One resolved `connect` row laid as a walkway between two ports.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Walkway {
    /// Bare site name (no `site::` IR-key prefix).
    pub site: SiteName,
    /// `(place, port)` of the walkway's first end.
    pub from: WalkwayEndpoint,
    /// `(place, port)` of the walkway's second end.
    pub to: WalkwayEndpoint,
    /// World position of the walkway array's `(0, 0, 0)` cell.
    pub origin: (i32, i32, i32),
    /// Horizontal extents of the walkway's one-block-thick array.
    pub footprint: Footprint,
    /// Canonical id of the path material, e.g. `minecraft:gravel`.
    pub path_material: String,
    /// Byte range of the `connect` row that laid it.
    #[serde(skip)]
    pub span: Span,
}

impl BlockArrayIr {
    /// The file name, without extension, the [`Self::structures`] entry `scope` is written to.
    #[must_use]
    pub fn artifact_stem(&self, scope: &str) -> String {
        self.walkways
            .get(scope)
            .map_or_else(|| artifact_stem(scope), Walkway::artifact_stem)
    }

    /// The scopes `resolution` asks for that hold no block once lowered, arrays of air and
    /// structure voids alone included: its struct and place scopes, then one
    /// `site::SITE::FROM ↔ TO` per `connect` pair that laid none.
    #[must_use]
    pub fn dropped_scopes(&self, resolution: &Resolution) -> Vec<String> {
        let built = |key: &str| {
            self.structures
                .get(key)
                .is_some_and(BlockArray::holds_block)
        };
        let mut dropped: Vec<String> = resolution
            .scopes
            .keys()
            .filter(|key| !key.starts_with("def::"))
            .filter(|key| !built(key))
            .cloned()
            .collect();
        let pair = |site: &str, from: String, to: String| {
            let (a, b) = if from <= to { (from, to) } else { (to, from) };
            (site.to_owned(), a, b)
        };
        let mut accounted: HashSet<(String, String, String)> = self
            .walkways
            .iter()
            .filter(|(key, _)| built(key.as_str()))
            .map(|(_, w)| pair(w.site.as_str(), w.from.to_string(), w.to.to_string()))
            .collect();
        for connect in &resolution.connects {
            let (from, to) = (connect.from.to_string(), connect.to.to_string());
            let key = format!("site::{}::{from} ↔ {to}", connect.site);
            if accounted.insert(pair(connect.site.as_str(), from, to)) {
                dropped.push(key);
            }
        }
        dropped
    }
}

impl Walkway {
    /// The file name, without extension, this walkway is written to.
    #[must_use]
    pub fn artifact_stem(&self) -> String {
        walkway_artifact_stem(&self.site, &self.from, &self.to)
    }
}

/// One resolved `place` line from a `site` block.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Placement {
    /// Bare site name this placement belongs to.
    pub site: SiteName,
    /// `place id=` value.
    pub place_id: PlaceId,
    /// `place use=`: the `def` whose body this place lowers.
    pub source_def: String,
    /// The theme that governed the build: the `place theme=` variant an `--edition` pin bound,
    /// else the one written.
    pub theme: String,
    /// World position of the place's array's `(0, 0, 0)` cell.
    pub origin: (i32, i32, i32),
    /// Extents of the place's [`BlockArray`].
    pub dims: Dims,
}

/// One concretised structure as a voxel volume.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BlockArray {
    /// Voxel extents.
    pub dims: Dims,
    /// Block states the voxels index into; slot `0` is always air.
    pub palette: Palette,
    /// Palette indices in `(y, z, x)` order, as [`Dims::index`] lays them out.
    pub voxels: Vec<PaletteIndex>,
    /// Block entities on the grid, each beside the block that keeps it, in the order of their
    /// cells, as [`Dims::index`] lays them out.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub block_entities: Vec<BlockEntity>,
    /// The entities the body's members place, in the order of their cells, as [`Dims::index`]
    /// lays them out, and in line order within one cell.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub entities: Vec<Entity>,
    /// The [`crate::resolve::Resolution`] key this volume was lowered from (`struct::cottage`).
    pub source_scope: String,
    /// The cell `at=0,0,0` names: in by the largest roof `overhang=` along x and z, and up by the
    /// `void=` layers a `circuit` line reserves.
    #[serde(skip)]
    pub at_origin: (u32, u32, u32),
    /// Per palette slot, the state keys the lowering derived at every cell that holds it, which
    /// no member wrote there (`spec/blockstate` "Connections"); a slot past the end derived none.
    #[serde(skip)]
    pub derived: Vec<Vec<String>>,
}

/// One member's `resolved_state`, each block state its cells hold as the lowering's target
/// resolved them (`spec/blockstate` "`intent_state` and `resolved_state`"), and its geometry.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ResolvedMember {
    /// The keyword the member was written with.
    pub role: String,
    /// The member's `id=`, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The member's address in the body it was written in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<MemberAddress>,
    /// Each block state the member resolved to, in the order its first cell is laid out.
    pub resolved_state: Vec<ResolvedBlock>,
    /// Where the member sits and what it occupies (`spec/entities` "Anchor conventions").
    pub geometry: MemberGeometry,
    /// Byte range of the member's own line.
    #[serde(skip)]
    pub span: Span,
}

impl ResolvedMember {
    /// Whether the member is a `raw_block` or `raw_fill`, whose block id is written as given
    /// (`spec/materials-themes` "Raw blocks").
    #[must_use]
    pub fn is_raw(&self) -> bool {
        matches!(
            role_of(&self.role),
            MemberRole::RawBlock | MemberRole::RawFill
        )
    }
}

/// One block state a member resolved to, and the cells that hold it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ResolvedBlock {
    /// The state, as the palette holds it.
    pub state: BlockState,
    /// The cells, as runs along `x`, in [`Dims::index`] order.
    pub runs: Vec<CellRun>,
}

impl ResolvedBlock {
    /// Each cell, `(x, y, z)`, in [`Dims::index`] order.
    pub fn cells(&self) -> impl Iterator<Item = (u32, u32, u32)> + '_ {
        self.runs.iter().flat_map(|run| {
            let (x, y, z) = run.from;
            (x..x + run.len).map(move |x| (x, y, z))
        })
    }

    /// Add `cell`, which follows every cell held so far in [`Dims::index`] order.
    fn push(&mut self, cell: (u32, u32, u32)) {
        let (x, y, z) = cell;
        match self.runs.last_mut() {
            Some(run) if run.from.1 == y && run.from.2 == z && run.from.0 + run.len == x => {
                run.len += 1;
            }
            _ => self.runs.push(CellRun { from: cell, len: 1 }),
        }
    }
}

/// `len` cells along `x` from `from`, `(x, y, z)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct CellRun {
    /// The run's first cell.
    pub from: (u32, u32, u32),
    /// How many cells the run holds, one or more.
    pub len: u32,
}

/// Voxel extents of a [`BlockArray`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Dims {
    /// East/west extent (the source `size=WxH` `W`).
    pub x: u32,
    /// Up/down extent (derived from member contributions).
    pub y: u32,
    /// North/south extent (the source `size=WxH` `H`).
    pub z: u32,
}

/// Horizontal extents of a one-block-thick volume, such as a [`Walkway`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Footprint {
    /// East/west extent.
    pub x: u32,
    /// North/south extent.
    pub z: u32,
}

impl Footprint {
    /// The footprint a `size=WxH` covers, `W` east to west and `H` north to south.
    pub(crate) const fn of_size(size: &Size) -> Self {
        Self {
            x: size.w.get(),
            z: size.h.get(),
        }
    }

    /// The [`Dims`] of this footprint, one block high.
    #[must_use]
    pub fn to_dims_y1(self) -> Dims {
        Dims {
            x: self.x,
            y: 1,
            z: self.z,
        }
    }
}

/// Largest voxel volume the lowering pass builds for one scope: a 256-cube.
pub const MAX_STRUCTURE_VOLUME: usize = 256 * 256 * 256;

/// The `origin=` value that marks a raw member `cairn import` wrote (`spec/materials-themes` "Raw
/// blocks").
pub const IMPORTED_ORIGIN: &str = "imported";

const _: () = assert!(
    crate::block_array::walkway::ROUTE_AREA_CAP <= MAX_STRUCTURE_VOLUME as u64,
    "a walkway inside the router's area cap must also be inside the structure volume bound",
);

impl Dims {
    /// Total voxel count, or `None` when the product overflows `usize`.
    #[must_use]
    pub fn checked_volume(self) -> Option<usize> {
        (self.x as usize)
            .checked_mul(self.y as usize)?
            .checked_mul(self.z as usize)
    }

    /// Whether this extent is within [`MAX_STRUCTURE_VOLUME`]; ask before allocating.
    #[must_use]
    pub fn fits_volume_budget(self) -> bool {
        self.checked_volume()
            .is_some_and(|volume| volume <= MAX_STRUCTURE_VOLUME)
    }

    /// Total voxel count, saturating at `usize::MAX`.
    #[must_use]
    pub fn volume(self) -> usize {
        (self.x as usize)
            .saturating_mul(self.y as usize)
            .saturating_mul(self.z as usize)
    }

    /// Linear offset of `(x, y, z)` into a `(y, z, x)`-ordered flat array, or `None` outside it
    /// or past what a `usize` holds.
    #[must_use]
    pub fn index(self, x: u32, y: u32, z: u32) -> Option<usize> {
        if x >= self.x || y >= self.y || z >= self.z {
            return None;
        }
        (y as usize)
            .checked_mul(self.z as usize)?
            .checked_add(z as usize)?
            .checked_mul(self.x as usize)?
            .checked_add(x as usize)
    }

    /// The `(x, y, z)` cell at `index`, the inverse of [`Self::index`]; `None` past the volume.
    #[must_use]
    pub fn position(self, index: usize) -> Option<(u32, u32, u32)> {
        if index >= self.volume() {
            return None;
        }
        let index = u64::try_from(index).ok()?;
        let (width, depth) = (u64::from(self.x), u64::from(self.z));
        Some((
            u32::try_from(index % width).ok()?,
            u32::try_from(index / width / depth).ok()?,
            u32::try_from(index / width % depth).ok()?,
        ))
    }
}

/// Index into a [`Palette`]; [`Self::AIR`] (`0`) is reserved for air.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct PaletteIndex(pub u16);

impl PaletteIndex {
    /// Index reserved for air.
    pub const AIR: Self = Self(0);
}

impl BlockArray {
    /// `cell` as an `at=` on a line directly in this array's body writes it.
    #[must_use]
    pub fn at_cell(&self, (x, y, z): (u32, u32, u32)) -> AtCell {
        AtCell::from_origin((i64::from(x), i64::from(y), i64::from(z)), self.at_origin)
    }

    /// Put the palette in canonical order and renumber the grid and [`Self::derived`] onto it.
    ///
    /// A voxel outside the palette keeps its index, for [`Self::first_index_outside_palette`].
    pub fn canonicalize_palette(&mut self) {
        let remap = self.palette.canonicalize();
        for index in &mut self.voxels {
            if let Some(moved) = remap.get(usize::from(index.0)) {
                *index = *moved;
            }
        }
        if self.derived.is_empty() {
            return;
        }
        let mut derived = vec![Vec::new(); self.palette.entries.len()];
        for (old, keys) in std::mem::take(&mut self.derived).into_iter().enumerate() {
            if let Some(moved) = remap.get(old) {
                derived[usize::from(moved.0)] = keys;
            }
        }
        while derived.last().is_some_and(Vec::is_empty) {
            derived.pop();
        }
        self.derived = derived;
    }

    /// Whether a voxel holds a block other than `minecraft:air` or a structure void, wherever the
    /// palette puts them.
    #[must_use]
    pub fn holds_block(&self) -> bool {
        self.voxels.iter().any(|index| {
            self.palette
                .entries
                .get(usize::from(index.0))
                .is_some_and(BlockState::builds)
        })
    }

    /// The first voxel index that is not a slot of [`Self::palette`], as `(index, palette len)`.
    #[must_use]
    pub fn first_index_outside_palette(&self) -> Option<(u16, usize)> {
        let len = self.palette.entries.len();
        self.voxels
            .iter()
            .map(|index| index.0)
            .find(|index| usize::from(*index) >= len)
            .map(|index| (index, len))
    }

    /// The first block entity on no voxel of [`Self::dims`].
    #[must_use]
    pub fn first_block_entity_outside(&self) -> Option<&BlockEntity> {
        self.block_entities.iter().find(|entity| {
            self.dims
                .index(entity.pos.0, entity.pos.1, entity.pos.2)
                .is_none()
        })
    }
}

/// The most entries one [`Palette`] holds, air included.
pub const PALETTE_CAPACITY: usize = u16::MAX as usize + 1;

/// A block state no slot an index can name holds was refused, the palette already holding
/// [`Self::capacity`] entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error(
    "the palette already holds {capacity} entries, its capacity, and refuses a block state no \
     slot an index can name holds"
)]
#[non_exhaustive]
pub struct PaletteFull {
    /// The most entries the palette could hold, air included.
    pub capacity: usize,
}

/// Deduplicating block-state palette; slot `0` is always [`BlockState::air()`].
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Palette {
    /// The block states, air first.
    pub entries: Vec<BlockState>,
}

impl Palette {
    /// A palette holding only [`BlockState::air()`], at index `0`.
    #[must_use]
    pub fn new_with_air() -> Self {
        Self {
            entries: vec![BlockState::air()],
        }
    }

    /// Look up or append a block state and return its index.
    ///
    /// Only for states bounded by construction, like a walkway's; a body uses [`Self::try_intern`].
    ///
    /// # Panics
    ///
    /// When no slot an index can name holds `state` and the palette already holds
    /// [`PALETTE_CAPACITY`] entries.
    pub fn intern(&mut self, state: BlockState) -> PaletteIndex {
        self.try_intern(state)
            .expect("palette grew past PALETTE_CAPACITY entries; widen PaletteIndex first")
    }

    /// [`Self::intern`], answering [`PaletteFull`] instead of panicking.
    ///
    /// # Errors
    ///
    /// [`PaletteFull`] when no slot an index can name holds `state` and the palette is full.
    pub fn try_intern(&mut self, state: BlockState) -> Result<PaletteIndex, PaletteFull> {
        self.try_intern_within(state, PALETTE_CAPACITY)
    }

    /// [`Self::try_intern`] against `capacity` entries, clamped to [`PALETTE_CAPACITY`].
    pub(crate) fn try_intern_within(
        &mut self,
        state: BlockState,
        capacity: usize,
    ) -> Result<PaletteIndex, PaletteFull> {
        let capacity = capacity.min(PALETTE_CAPACITY);
        // Entries are public, so a hand-built palette can hold `state` past the last slot.
        if let Some(i) = self.entries.iter().take(capacity).position(|s| s == &state) {
            return Ok(PaletteIndex(
                u16::try_from(i).expect("a slot below PALETTE_CAPACITY fits in u16"),
            ));
        }
        if self.entries.len() >= capacity {
            return Err(PaletteFull { capacity });
        }
        let idx = u16::try_from(self.entries.len())
            .expect("a palette below PALETTE_CAPACITY has an index left");
        self.entries.push(state);
        Ok(PaletteIndex(idx))
    }

    /// Reorder the entries canonically and return the old-slot → new-slot map.
    ///
    /// Air keeps slot `0`; the rest sort by [`BlockState::canonical_key`] (`spec/compilation`
    /// "Within-phase conflicts and the palette").
    ///
    /// # Panics
    ///
    /// On a palette longer than [`PALETTE_CAPACITY`] entries.
    #[must_use]
    pub fn canonicalize(&mut self) -> Vec<PaletteIndex> {
        // A hand-assembled palette may be empty, and `drain(1..)` panics on it.
        if self.entries.is_empty() {
            return Vec::new();
        }
        let mut tagged: Vec<(usize, BlockState)> = self
            .entries
            .drain(1..)
            .enumerate()
            .map(|(i, state)| (i + 1, state))
            .collect();
        tagged.sort_by(|a, b| a.1.canonical_key().cmp(&b.1.canonical_key()));

        let mut remap = vec![PaletteIndex::AIR; tagged.len() + 1];
        for (new_slot, (old_slot, _)) in tagged.iter().enumerate() {
            remap[*old_slot] = PaletteIndex(
                u16::try_from(new_slot + 1).expect("a reordering is no longer than the original"),
            );
        }
        self.entries
            .extend(tagged.into_iter().map(|(_, state)| state));
        remap
    }
}

impl Default for Palette {
    fn default() -> Self {
        Self::new_with_air()
    }
}

/// A resolved Minecraft block state: canonical id plus stringly-typed properties.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BlockState {
    /// Canonical id, e.g. `minecraft:cobblestone`.
    pub id: String,
    /// State properties; a state literal's arrive sorted by name.
    #[serde(skip_serializing_if = "IndexMap::is_empty")]
    pub properties: IndexMap<String, String>,
}

impl BlockState {
    /// Canonical Minecraft id for the air block.
    pub const AIR_ID: &'static str = "minecraft:air";

    /// The ids a cell holds no block at: [`Self::AIR_ID`], cave air and void air.
    pub const AIR_IDS: [&'static str; 3] =
        ["minecraft:air", "minecraft:cave_air", "minecraft:void_air"];

    /// Canonical Minecraft id for water, which a water `fill` pours.
    pub const WATER_ID: &'static str = "minecraft:water";

    /// The id of a cell a structure file leaves as the world has it when the file is placed.
    pub const STRUCTURE_VOID_ID: &'static str = "minecraft:structure_void";

    /// The [`Self::AIR_ID`] state, with no properties.
    #[must_use]
    pub fn air() -> Self {
        Self::bare(Self::AIR_ID)
    }

    /// Whether `id` is one of [`Self::AIR_IDS`], which hold no block.
    #[must_use]
    pub fn is_air_id(id: &str) -> bool {
        Self::AIR_IDS.contains(&id)
    }

    /// Whether the state is air, cave air or void air, which hold no block.
    #[must_use]
    pub fn is_air(&self) -> bool {
        Self::is_air_id(&self.id)
    }

    /// Whether this is [`Self::STRUCTURE_VOID_ID`], whatever its properties.
    #[must_use]
    pub fn is_structure_void(&self) -> bool {
        self.id == Self::STRUCTURE_VOID_ID
    }

    /// Whether a scope that holds this state builds: it is neither [`Self::AIR_ID`] nor a structure
    /// void (`spec/lint` "Lowering").
    #[must_use]
    pub fn builds(&self) -> bool {
        self.id != Self::AIR_ID && !self.is_structure_void()
    }

    /// A state with no properties, such as a bare `@cobblestone`'s.
    #[must_use]
    pub fn bare(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            properties: IndexMap::new(),
        }
    }

    /// The key [`Palette::canonicalize`] orders non-air slots by: the id, then the properties
    /// sorted by name.
    #[must_use]
    pub fn canonical_key(&self) -> (&str, Vec<(&str, &str)>) {
        let mut properties: Vec<(&str, &str)> = self
            .properties
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();
        properties.sort_unstable();
        (self.id.as_str(), properties)
    }

    /// The properties as a state literal writes them between the brackets, such as
    /// `facing=east,half=top`.
    #[must_use]
    pub fn properties_text(&self) -> String {
        self.properties
            .iter()
            .map(|(key, value)| format!("{key}={value}"))
            .collect::<Vec<_>>()
            .join(",")
    }

    /// The state as a state literal writes it, such as `minecraft:lantern[hanging=true]`.
    #[must_use]
    pub fn literal(&self) -> String {
        if self.properties.is_empty() {
            self.id.clone()
        } else {
            format!("{}[{}]", self.id, self.properties_text())
        }
    }
}

/// A block entity on the grid: what its block keeps beside its state, which each writer saves in
/// its own edition's shape.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BlockEntity {
    /// Voxel coordinate the block entity sits at.
    pub pos: (u32, u32, u32),
    /// What the block entity holds.
    #[serde(flatten)]
    pub data: BlockEntityData,
}

/// What a [`BlockEntity`] holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BlockEntityData {
    /// Integer fields under a Java block entity id, as a circuit comparator keeps its
    /// `OutputSignal` under `minecraft:comparator`.
    Fields {
        /// Block entity id, e.g. `minecraft:comparator`.
        id: String,
        /// Integer fields of its payload.
        #[serde(skip_serializing_if = "IndexMap::is_empty")]
        fields: IndexMap<String, i32>,
    },
    /// A sign's two faces (`spec/entities` "Block entities").
    Sign {
        /// The face toward the way the sign faces, which its `text=` writes.
        front: SignText,
        /// The face its `back=` writes.
        back: SignText,
    },
    /// One half of a bed, with the dye of the dyed bed its block is or its token stands for.
    Bed {
        /// The dye; `None` for a bed whose block names none and no dyed token names.
        #[serde(skip_serializing_if = "Option::is_none")]
        color: Option<DyeColor>,
    },
    /// The `nbt={...}` compound a `raw_block` writes, as written, which a writer saves as given.
    Nbt {
        /// The compound's text.
        compound: String,
    },
}

/// One of the sixteen dye colours, serialized as its name, such as `light_blue`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DyeColor {
    /// White, the game's dye 0.
    White,
    /// Orange, the game's dye 1.
    Orange,
    /// Magenta, the game's dye 2.
    Magenta,
    /// Light blue, the game's dye 3.
    LightBlue,
    /// Yellow, the game's dye 4.
    Yellow,
    /// Lime, the game's dye 5.
    Lime,
    /// Pink, the game's dye 6.
    Pink,
    /// Gray, the game's dye 7.
    Gray,
    /// Light gray, the game's dye 8.
    LightGray,
    /// Cyan, the game's dye 9.
    Cyan,
    /// Purple, the game's dye 10.
    Purple,
    /// Blue, the game's dye 11.
    Blue,
    /// Brown, the game's dye 12.
    Brown,
    /// Green, the game's dye 13.
    Green,
    /// Red, the game's dye 14.
    Red,
    /// Black, the game's dye 15.
    Black,
}

impl DyeColor {
    /// Every dye colour, in the order the game numbers them.
    pub const ALL: [Self; 16] = [
        Self::White,
        Self::Orange,
        Self::Magenta,
        Self::LightBlue,
        Self::Yellow,
        Self::Lime,
        Self::Pink,
        Self::Gray,
        Self::LightGray,
        Self::Cyan,
        Self::Purple,
        Self::Blue,
        Self::Brown,
        Self::Green,
        Self::Red,
        Self::Black,
    ];

    /// Its name, such as `light_blue`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::White => "white",
            Self::Orange => "orange",
            Self::Magenta => "magenta",
            Self::LightBlue => "light_blue",
            Self::Yellow => "yellow",
            Self::Lime => "lime",
            Self::Pink => "pink",
            Self::Gray => "gray",
            Self::LightGray => "light_gray",
            Self::Cyan => "cyan",
            Self::Purple => "purple",
            Self::Blue => "blue",
            Self::Brown => "brown",
            Self::Green => "green",
            Self::Red => "red",
            Self::Black => "black",
        }
    }

    /// The dye named `name`, such as `light_blue`.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|dye| dye.name() == name)
    }
}

/// The most lines a face of a sign holds.
pub const SIGN_FACE_LINES: usize = 4;

/// One face of a sign.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SignText {
    /// Its lines, top first.
    lines: Vec<String>,
    /// Whether the text glows.
    pub glowing: bool,
}

impl SignText {
    /// A face of `lines`, top first; `None` for more than [`SIGN_FACE_LINES`].
    #[must_use]
    pub fn new(lines: Vec<String>, glowing: bool) -> Option<Self> {
        (lines.len() <= SIGN_FACE_LINES).then_some(Self { lines, glowing })
    }

    /// Its lines, top first, at most [`SIGN_FACE_LINES`].
    #[must_use]
    pub fn lines(&self) -> &[String] {
        &self.lines
    }
}

#[cfg(test)]
mod tests;

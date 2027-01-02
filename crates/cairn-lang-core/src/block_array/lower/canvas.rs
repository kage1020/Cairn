//! The grid and the palette one body is painted into.

use std::collections::{HashMap, HashSet};

use indexmap::IndexMap;

use crate::block_array::geometry::{Bbox, Declared};
use crate::block_array::material::is_stand_in;
use crate::block_array::{
    BlockEntity, BlockEntityData, BlockState, Dims, Entity, EntityData, PALETTE_CAPACITY, Palette,
    PaletteFull, PaletteIndex, Trade,
};

use super::phase::Phase;

/// Per cell a def placed in a body holds there, the start of the def's line that painted it last.
pub(super) type PlacedLines = HashMap<(u32, u32, u32), usize>;

/// What [`prune_unreferenced`] leaves of a body's grid.
pub(super) struct Pruned {
    /// The voxels, renumbered onto the slots kept.
    pub(super) voxels: Vec<PaletteIndex>,
    /// Per slot before the prune, the slot it was renumbered to, or `None` for one dropped.
    pub(super) kept: Vec<Option<PaletteIndex>>,
    /// The slots no write ever named, which only a generator bug leaves, for the caller to check.
    pub(super) never_painted: Vec<usize>,
}

/// Drop the palette slots a later phase covered, and remap the voxels onto the survivors.
pub(super) fn prune_unreferenced(palette: &mut Palette, canvas: &Canvas) -> Pruned {
    let mut referenced = vec![false; palette.entries.len()];
    for v in &canvas.voxels {
        referenced[usize::from(v.0)] = true;
    }
    let mut remap: Vec<Option<PaletteIndex>> = vec![None; palette.entries.len()];
    let mut kept = Vec::with_capacity(palette.entries.len());
    let mut never_painted = Vec::new();
    for (slot, state) in palette.entries.drain(..).enumerate() {
        let painted = canvas.painted.get(slot).copied().unwrap_or(false);
        if slot != 0 && !referenced[slot] {
            if painted {
                continue;
            }
            never_painted.push(slot);
        }
        remap[slot] = Some(PaletteIndex(
            u16::try_from(kept.len()).expect("the kept palette is no longer than the original"),
        ));
        kept.push(state);
    }
    palette.entries = kept;
    let voxels = canvas
        .voxels
        .iter()
        .map(|v| remap[usize::from(v.0)].expect("a referenced slot is kept"))
        .collect();
    Pruned {
        voxels,
        kept: remap,
        never_painted,
    }
}

/// The palette one body is painted against, answering air past its capacity and recording the
/// refusal for [`Self::into_palette`].
pub(super) struct ScopePalette {
    palette: Palette,
    capacity: usize,
    /// The refusal that overflowed the palette, once one has.
    overflow: Option<Overflow>,
    /// The one slot every stand-in shares, once one is interned.
    stand_in: Option<PaletteIndex>,
}

/// Why a [`ScopePalette`] refused a state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Overflow {
    /// The states that are no stand-in passed the capacity, so every target refuses the body.
    Full(PaletteFull),
    /// The stand-in's slot took the last index, and only the pack can say whether it was needed.
    StandIn,
}

impl ScopePalette {
    /// Air at index `0`, and room for `capacity` entries in all, air's among them.
    pub(super) fn with_capacity(capacity: usize) -> Self {
        Self {
            palette: Palette::new_with_air(),
            capacity,
            overflow: None,
            stand_in: None,
        }
    }

    pub(super) fn intern(&mut self, state: BlockState) -> PaletteIndex {
        // After an overflow the palette is never read, so skip the scan.
        if self.overflow.is_some() {
            return PaletteIndex::AIR;
        }
        let entries = &mut self.palette.entries;
        if is_stand_in(&state) {
            // How many blocks the stand-ins come to, and which the body already paints, is the
            // pack's to say, so they share one slot; past the last index they share the newest.
            return *self.stand_in.get_or_insert_with(|| {
                let next = u16::try_from(entries.len()).unwrap_or(u16::MAX);
                if usize::from(next) == entries.len() {
                    entries.push(state);
                }
                PaletteIndex(next)
            });
        }
        if let Some(i) = entries.iter().position(|s| s == &state) {
            return PaletteIndex(
                u16::try_from(i).expect("palette index fits in u16 by construction"),
            );
        }
        let uncounted = self
            .stand_in
            .is_some_and(|slot| entries.get(usize::from(slot.0)).is_some_and(is_stand_in));
        let capacity = self.capacity.min(PALETTE_CAPACITY);
        if entries.len() - usize::from(uncounted) >= capacity {
            self.overflow = Some(Overflow::Full(PaletteFull { capacity }));
            return PaletteIndex::AIR;
        }
        let Ok(next) = u16::try_from(entries.len()) else {
            self.overflow = Some(Overflow::StandIn);
            return PaletteIndex::AIR;
        };
        entries.push(state);
        PaletteIndex(next)
    }

    /// How many states the palette holds, air included.
    pub(super) fn len(&self) -> usize {
        self.palette.entries.len()
    }

    /// The state at `slot`, which must be below [`Self::len`].
    pub(super) fn state(&self, slot: usize) -> &BlockState {
        &self.palette.entries[slot]
    }

    /// The slot every stand-in shares, once one is interned.
    pub(super) fn stand_in(&self) -> Option<PaletteIndex> {
        self.stand_in
    }

    /// The palette, or the refusal that overflowed it.
    pub(super) fn into_palette(self) -> Result<Palette, Overflow> {
        match self.overflow {
            None => Ok(self.palette),
            Some(overflow) => Err(overflow),
        }
    }
}

/// A block state a member paints, interned on its first cell so a state it paints nowhere claims
/// no palette slot.
pub(super) struct LazySlot {
    state: BlockState,
    slot: Option<PaletteIndex>,
}

impl LazySlot {
    pub(super) fn new(state: BlockState) -> Self {
        Self { state, slot: None }
    }

    /// The state's slot in `palette`, interning it on the first call.
    pub(super) fn intern(&mut self, palette: &mut ScopePalette) -> PaletteIndex {
        *self
            .slot
            .get_or_insert_with(|| palette.intern(self.state.clone()))
    }
}

/// The voxel grid under construction, with who wrote each cell and which palette slots a write
/// named, so within-phase contests and covered materials can be told apart.
pub(super) struct Canvas {
    dims: Dims,
    voxels: Vec<PaletteIndex>,
    /// Per voxel: `0` while unwritten, `n + 1` once member `n` of the flattened paint list did.
    owners: Vec<u32>,
    /// Phase of each member of the flattened paint list, `None` for one no phase evaluates.
    phases: Vec<Option<Phase>>,
    /// Indexed by palette slot: `true` once a write has named that slot.
    painted: Vec<bool>,
    /// Indexed like [`Self::phases`]: `true` once that member has written a cell.
    pub(super) wrote: Vec<bool>,
    /// Indexed like [`Self::phases`]: what that member's line declares, once its painter read it.
    declared: Vec<Option<Declared>>,
    /// `(overridden, overriding)` member pairs, in the order they are judged, to how many voxels
    /// the second took from each `(before, after)` pair of palette slots.
    pub(super) conflicts: IndexMap<(u32, u32), IndexMap<(PaletteIndex, PaletteIndex), u32>>,
    /// The highest row each pair of [`Self::conflicts`] met on as it painted.
    pub(super) met_up_to: HashMap<(u32, u32), u32>,
    /// [`Self::conflicts`] for the frames members lay, which meet only one another.
    pub(super) frame_conflicts: IndexMap<(u32, u32), IndexMap<(PaletteIndex, PaletteIndex), u32>>,
    /// Indexed like [`Self::phases`]: `true` while that member's contests wait on
    /// [`Self::settle_contests`].
    held: Vec<bool>,
    /// The contests a held member took part in, in the order they happened.
    deferred: Vec<Contest>,
    /// Each block entity a member set beside a block it painted, with that member.
    block_entities: Vec<(u32, BlockEntity)>,
    /// Each entity a member placed, with that member and the start of its line.
    entities: Vec<(u32, usize, Entity)>,
    /// Each trade a member offers, with that member and the start of the line of the villager it
    /// names.
    trades: Vec<(u32, usize, Trade)>,
    /// Each cell a `place` member painted for a line of the file's def it builds, with that member
    /// and the start of that line, in the order painted.
    built_by: Vec<(u32, usize, (u32, u32, u32))>,
}

/// One cell a member wrote over another member's in the same phase.
#[derive(Debug, Clone, Copy)]
struct Contest {
    overridden: u32,
    overriding: u32,
    before: PaletteIndex,
    after: PaletteIndex,
}

impl Canvas {
    pub(super) fn new(dims: Dims, phases: Vec<Option<Phase>>) -> Self {
        Self {
            dims,
            voxels: vec![PaletteIndex::AIR; dims.volume()],
            owners: vec![0; dims.volume()],
            wrote: vec![false; phases.len()],
            declared: vec![None; phases.len()],
            held: vec![false; phases.len()],
            phases,
            painted: vec![false; 1],
            conflicts: IndexMap::new(),
            met_up_to: HashMap::new(),
            frame_conflicts: IndexMap::new(),
            deferred: Vec::new(),
            block_entities: Vec::new(),
            entities: Vec::new(),
            trades: Vec::new(),
            built_by: Vec::new(),
        }
    }

    /// The [`PlacedLines`] of the body painted so far.
    pub(super) fn placed_lines(&self) -> PlacedLines {
        self.built_by
            .iter()
            .filter(|&&(member, _, cell)| self.owner_at(cell) == Some(member))
            .map(|&(_, line, cell)| (cell, line))
            .collect()
    }

    /// Each entity placed, with the index of its member in the flattened paint list and a
    /// villager's trades attached, in the order of their cells as [`Dims::index`] lays them out
    /// and in line order within one cell.
    pub(super) fn entities(&self) -> Vec<(u32, Entity)> {
        let mut placed: Vec<(usize, u32, Entity)> = self
            .entities
            .iter()
            .map(|(member, line, entity)| {
                let mut entity = entity.clone();
                if let EntityData::Villager { trades, .. } = &mut entity.data {
                    trades.extend(
                        self.trades
                            .iter()
                            .filter(|(_, villager, _)| villager == line)
                            .map(|(_, _, trade)| trade.clone()),
                    );
                }
                let (x, y, z) = entity.block_pos;
                (
                    self.dims.index(x, y, z).unwrap_or(usize::MAX),
                    *member,
                    entity,
                )
            })
            .collect();
        placed.sort_by_key(|(cell, _, _)| *cell);
        placed
            .into_iter()
            .map(|(_, member, entity)| (member, entity))
            .collect()
    }

    /// Each trade a placed villager offers, after its member's index in the flattened paint list
    /// and the villager's cell, in line order.
    pub(super) fn trades(&self) -> impl Iterator<Item = (u32, (u32, u32, u32), &Trade)> {
        self.trades.iter().filter_map(|(member, villager, trade)| {
            let (_, _, entity) = self.entities.iter().find(|(_, line, _)| line == villager)?;
            Some((*member, entity.block_pos, trade))
        })
    }

    /// Each block entity whose member still holds its cell, after that member's index, in the
    /// order of their cells, as [`Dims::index`] lays them out, and in the order they were set
    /// within one cell.
    pub(super) fn block_entities(&self) -> Vec<(u32, BlockEntity)> {
        let mut kept: Vec<(usize, u32, BlockEntity)> = self
            .block_entities
            .iter()
            .filter_map(|(member, entity)| {
                let (x, y, z) = entity.pos;
                let cell = self.dims.index(x, y, z)?;
                (self.owner_of(cell) == Some(*member)).then(|| (cell, *member, entity.clone()))
            })
            .collect();
        kept.sort_by_key(|(cell, _, _)| *cell);
        kept.into_iter()
            .map(|(_, member, entity)| (member, entity))
            .collect()
    }

    /// Record that a write named `slot`, for a state a member settled on in a cell it no longer
    /// holds.
    pub(super) fn name(&mut self, slot: PaletteIndex) {
        let slot = usize::from(slot.0);
        if self.painted.len() <= slot {
            self.painted.resize(slot + 1, false);
        }
        self.painted[slot] = true;
    }

    /// Judge every held contest with each held member's slots mapped by `settled`, the
    /// `(member, painted)` → slot it settled on, and stop holding them.
    pub(super) fn settle_contests(&mut self, settled: impl Fn(u32, PaletteIndex) -> PaletteIndex) {
        for contest in std::mem::take(&mut self.deferred) {
            let before = settled(contest.overridden, contest.before);
            let after = settled(contest.overriding, contest.after);
            if before != after {
                self.count(contest.overridden, contest.overriding, before, after);
            }
        }
        self.held.fill(false);
    }

    /// Count one voxel `overriding` took from `overridden`, from slot `before` to `after`.
    fn count(
        &mut self,
        overridden: u32,
        overriding: u32,
        before: PaletteIndex,
        after: PaletteIndex,
    ) {
        *self
            .conflicts
            .entry((overridden, overriding))
            .or_default()
            .entry((before, after))
            .or_default() += 1;
    }

    /// Whether the member's contests wait on [`Self::settle_contests`].
    fn holds(&self, member: u32) -> bool {
        self.held.get(member as usize).copied().unwrap_or(false)
    }

    /// Per voxel: `0` while unwritten, `n + 1` once member `n` of the flattened paint list did.
    pub(super) fn owners(&self) -> &[u32] {
        &self.owners
    }

    /// The extent of the grid.
    pub(super) fn dims(&self) -> Dims {
        self.dims
    }

    /// Per palette slot up to the highest any cell holds, how many cells hold it, an unwritten cell
    /// holding air.
    pub(super) fn cells_per_slot(&self) -> Vec<usize> {
        let mut held = Vec::new();
        for slot in &self.voxels {
            let slot = usize::from(slot.0);
            if held.len() <= slot {
                held.resize(slot + 1, 0);
            }
            held[slot] += 1;
        }
        held
    }

    /// The palette slot `pos` holds, or `None` outside the grid.
    pub(super) fn slot_at(&self, pos: (u32, u32, u32)) -> Option<PaletteIndex> {
        Some(self.voxels[self.dims.index(pos.0, pos.1, pos.2)?])
    }

    /// Every cell one of `members` of the flattened paint list wrote last.
    pub(super) fn cells_owned_by(&self, members: &[u32]) -> HashSet<(u32, u32, u32)> {
        self.owners
            .iter()
            .enumerate()
            .filter(|(_, owner)| {
                owner
                    .checked_sub(1)
                    .is_some_and(|member| members.contains(&member))
            })
            .filter_map(|(i, _)| self.dims.position(i))
            .collect()
    }

    /// What member `index` of the flattened paint list declared, or `None` if it declared nothing.
    pub(super) fn declared(&self, index: u32) -> Option<Declared> {
        self.declared.get(index as usize).copied().flatten()
    }

    /// The member of the flattened paint list that wrote `pos` last, or `None` for a cell no member
    /// wrote or one outside the grid.
    pub(super) fn owner_at(&self, pos: (u32, u32, u32)) -> Option<u32> {
        self.owner_of(self.dims.index(pos.0, pos.1, pos.2)?)
    }

    /// The box each entity placed is declared to stand in.
    pub(super) fn entity_boxes(&self) -> Vec<Bbox> {
        self.entities
            .iter()
            .filter_map(|&(member, _, _)| Some(self.declared(member)?.bbox))
            .collect()
    }

    /// Leave as the world has it each cell of the base row in the ring `overhang` cells wide round
    /// the footprint that no member builds in (`spec/compilation` "Level grouping and volume
    /// derivation").
    pub(super) fn leave_ground(&mut self, overhang: u32, palette: &mut ScopePalette) {
        let in_ring = |at: u32, side: u32| at < overhang || at >= side - overhang;
        let entities = self.entity_boxes();
        let left: Vec<usize> = (0..self.dims.z)
            .flat_map(|z| (0..self.dims.x).map(move |x| (x, 0, z)))
            .filter(|&(x, _, z)| in_ring(x, self.dims.x) || in_ring(z, self.dims.z))
            .filter(|&cell| {
                self.owner_at(cell).is_none() && !entities.iter().any(|held| held.contains(cell))
            })
            .filter_map(|(x, y, z)| self.dims.index(x, y, z))
            .collect();
        if left.is_empty() {
            return;
        }
        let ground = palette.intern(BlockState::bare(BlockState::STRUCTURE_VOID_ID));
        self.name(ground);
        for index in left {
            self.voxels[index] = ground;
        }
    }

    /// [`Self::owner_at`] for the cell at `index`, as [`Dims::index`] numbers it.
    fn owner_of(&self, index: usize) -> Option<u32> {
        self.owners[index].checked_sub(1)
    }

    /// Whether the member at `index` of the flattened paint list, the last to paint, put a block or
    /// an entity anywhere.
    pub(super) fn built(&self, index: u32) -> bool {
        self.wrote.get(index as usize).copied().unwrap_or(false)
            || self
                .entities
                .last()
                .is_some_and(|&(member, _, _)| member == index)
    }

    /// Borrow the canvas as the member at `index` of the flattened paint list sees it.
    pub(super) fn for_member(&mut self, index: u32) -> MemberCanvas<'_> {
        debug_assert!(
            (index as usize) < self.phases.len(),
            "member {index} is not in the flattened paint list this canvas was built for",
        );
        MemberCanvas {
            canvas: self,
            member: index,
            frame: false,
        }
    }

    /// [`Self::for_member`] for laying the member's frame, whose contests are counted apart.
    pub(super) fn for_frame(&mut self, index: u32) -> MemberCanvas<'_> {
        MemberCanvas {
            frame: true,
            ..self.for_member(index)
        }
    }

    /// The phase that paints member `index` of the flattened paint list, if any.
    pub(super) fn phase_of(&self, index: u32) -> Option<Phase> {
        self.phases.get(index as usize).copied().flatten()
    }

    /// Whether two members of the flattened paint list run in one phase; never for `None`.
    fn same_phase(&self, a: u32, b: u32) -> bool {
        matches!(
            (
                self.phase_of(a),
                self.phase_of(b),
            ),
            (Some(x), Some(y)) if x == y
        )
    }
}

/// The canvas as one member sees it, every write attributed to that member.
pub(super) struct MemberCanvas<'a> {
    canvas: &'a mut Canvas,
    member: u32,
    /// Whether the writes lay the member's frame.
    frame: bool,
}

impl MemberCanvas<'_> {
    /// The index in the flattened paint list of the member this canvas files writes under.
    pub(super) fn member(&self) -> u32 {
        self.member
    }

    /// The member of the flattened paint list whose opening holds `pos`, its cut or the frame
    /// around it, or `None`.
    pub(super) fn opening_at(&self, pos: (u32, u32, u32)) -> Option<u32> {
        let owner = self.canvas.owner_at(pos)?;
        (self.canvas.phase_of(owner) == Some(Phase::Openings)).then_some(owner)
    }

    /// Record what this member's line declares.
    pub(super) fn declare(&mut self, declared: Declared) {
        let member = self.member;
        let Some(slot) = self.canvas.declared.get_mut(member as usize) else {
            debug_assert!(false, "member {member} is not in the flattened paint list");
            return;
        };
        debug_assert!(slot.is_none(), "member {member} declares twice");
        *slot = Some(declared);
    }

    /// Hold every contest this member's writes take part in until
    /// [`Canvas::settle_contests`], for a member whose states are settled after it paints.
    pub(super) fn hold_contests(&mut self) {
        if let Some(held) = self.canvas.held.get_mut(self.member as usize) {
            *held = true;
        }
    }

    /// Paint one voxel, claiming its palette slot only once the cell is known to exist.
    pub(super) fn paint(&mut self, pos: (u32, u32, u32), claim: impl FnOnce() -> PaletteIndex) {
        if !self.try_paint(pos, claim) {
            debug_assert!(
                false,
                "voxel {pos:?} lies outside {:?}; the dim math and the generator disagree",
                self.canvas.dims,
            );
        }
    }

    /// [`Self::paint`] for a block that keeps `data` beside it, as its block entity, while this
    /// member holds the cell.
    pub(super) fn paint_with_entity(
        &mut self,
        pos: (u32, u32, u32),
        claim: impl FnOnce() -> PaletteIndex,
        data: BlockEntityData,
    ) {
        if !self.write(pos, claim, Some(data)) {
            debug_assert!(
                false,
                "voxel {pos:?} lies outside {:?}; the dim math and the generator disagree",
                self.canvas.dims,
            );
        }
    }

    /// [`Self::paint_with_entity`] without the assertion, for a cell the author placed; whether it
    /// existed.
    pub(super) fn try_paint_with_entity(
        &mut self,
        pos: (u32, u32, u32),
        claim: impl FnOnce() -> PaletteIndex,
        data: BlockEntityData,
    ) -> bool {
        self.write(pos, claim, Some(data))
    }

    /// [`Self::paint`] for a block a def's line builds, recording the line's start in the file,
    /// `line`, as the cell's where it has one.
    pub(super) fn paint_from_line(
        &mut self,
        pos: (u32, u32, u32),
        line: Option<usize>,
        claim: impl FnOnce() -> PaletteIndex,
    ) {
        self.paint(pos, claim);
        if let Some(line) = line {
            self.canvas.built_by.push((self.member, line, pos));
        }
    }

    /// Place `entity` for this member, whose line starts at byte `line`.
    pub(super) fn place_entity(&mut self, line: usize, entity: Entity) {
        self.canvas.entities.push((self.member, line, entity));
    }

    /// Offer `trade` from the villager whose line starts at byte `villager`.
    pub(super) fn offer_trade(&mut self, villager: usize, trade: Trade) {
        self.canvas.trades.push((self.member, villager, trade));
    }

    /// [`Self::paint`] without the assertion, for a cell the author placed; whether it existed.
    pub(super) fn try_paint(
        &mut self,
        pos: (u32, u32, u32),
        claim: impl FnOnce() -> PaletteIndex,
    ) -> bool {
        self.write(pos, claim, None)
    }

    /// Paint one voxel with the block entity its block keeps, if any; whether the cell existed.
    fn write(
        &mut self,
        pos: (u32, u32, u32),
        claim: impl FnOnce() -> PaletteIndex,
        entity: Option<BlockEntityData>,
    ) -> bool {
        let member = self.member;
        let canvas = &mut *self.canvas;
        let Some(i) = canvas.dims.index(pos.0, pos.1, pos.2) else {
            return false;
        };
        let after = claim();
        canvas.name(after);
        if let Some(wrote) = canvas.wrote.get_mut(member as usize) {
            *wrote = true;
        }
        let before = canvas.voxels[i];
        canvas.voxels[i] = after;
        let previous = std::mem::replace(&mut canvas.owners[i], member + 1);
        let overridden = previous.checked_sub(1);
        let entity_changes = overridden.is_some_and(|overridden| {
            canvas
                .block_entities
                .iter()
                .rev()
                .find(|(owner, kept)| *owner == overridden && kept.pos == pos)
                .map(|(_, kept)| &kept.data)
                != entity.as_ref()
        });
        if let Some(data) = entity {
            canvas
                .block_entities
                .push((member, BlockEntity { pos, data }));
        }
        // A first write is not a contest, and a same-member overwrite is a generator fault no
        // author can move, so never a finding.
        let Some(overridden) = overridden else {
            return true;
        };
        if overridden == member || !canvas.same_phase(overridden, member) {
            return true;
        }
        if self.frame {
            if before != after {
                *canvas
                    .frame_conflicts
                    .entry((overridden, member))
                    .or_default()
                    .entry((before, after))
                    .or_default() += 1;
            }
            return true;
        }
        // A held slot may settle on another state, so even an unchanged one is judged later; a
        // held member is a door, which keeps no block entity.
        if canvas.holds(overridden) || canvas.holds(member) {
            canvas.deferred.push(Contest {
                overridden,
                overriding: member,
                before,
                after,
            });
        } else if before != after || entity_changes {
            canvas.count(overridden, member, before, after);
            let highest = canvas.met_up_to.entry((overridden, member)).or_default();
            *highest = pos.1.max(*highest);
        }
        true
    }
}

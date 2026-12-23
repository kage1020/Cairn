//! Setting the connection states of one body's panes, fences, walls, fence gates, chests and
//! redstone dust from the blocks beside them once every member is painted (`spec/blockstate`
//! "Connections").

use std::collections::HashMap;

use crate::block_array::joins::{Face, JoinKind, Joins};
use crate::block_array::material::TargetRegistry;
use crate::block_array::{BlockState, Dims, PaletteIndex};

use super::canvas::{Canvas, LazySlot, ScopePalette};
use super::cell_box::Cell;
use super::phase::Phase;
use super::waterlogged::{dried, keep_dry};

/// How high a wall's side stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Height {
    None,
    Low,
    Tall,
}

impl Height {
    fn from_value(value: &str) -> Option<Self> {
        Some(match value {
            "none" => Self::None,
            "low" => Self::Low,
            "tall" => Self::Tall,
            _ => return None,
        })
    }

    const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Low => "low",
            Self::Tall => "tall",
        }
    }
}

/// How a redstone dust's side joins the block toward it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Wire {
    None,
    Side,
    Up,
}

impl Wire {
    fn from_value(value: &str) -> Option<Self> {
        Some(match value {
            "none" => Self::None,
            "side" => Self::Side,
            "up" => Self::Up,
            _ => return None,
        })
    }

    const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Side => "side",
            Self::Up => "up",
        }
    }
}

/// A chest's `type`: single, or the half of a pair it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum ChestType {
    Single,
    Left,
    Right,
}

impl ChestType {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Single => "single",
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}

/// What the rules settle of one connecting block: the connection states it derives, and what the
/// block below it reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Settled {
    /// Per [`Face::SIDES`], whether a pane or fence joins the block on that side.
    Sides([bool; 4]),
    /// A wall's side heights per [`Face::SIDES`], and whether it raises its post.
    Wall([Height; 4], bool),
    /// Whether a fence gate meets a wall on either side across the way it faces.
    InWall(bool),
    /// A chest's `type`, or `None` for one whose state or member keeps its own.
    Pair(Option<ChestType>),
    /// A dust's sides per [`Face::SIDES`].
    Wires([Wire; 4]),
}

impl Settled {
    /// Whether a pane, fence or wall joins the block toward `Face::SIDES[side]`.
    fn joins(self, side: usize) -> bool {
        match self {
            Self::Sides(joined) => joined[side],
            Self::Wall(heights, _) => heights[side] != Height::None,
            Self::InWall(_) | Self::Pair(_) | Self::Wires(_) => false,
        }
    }
}

/// What the connection rules painted one palette slot onto.
#[derive(Debug)]
struct Derived {
    /// How many cells they painted with it.
    cells: usize,
    /// The keys they set at every one of those cells.
    keys: Vec<String>,
}

/// Set the connection states each pane, fence, wall, fence gate, chest and dust on `canvas` leaves
/// out, then [`keep_dry`] every block, and answer per palette slot the keys the rules set at every
/// cell that holds it, a member `keeps_state` marks keeping its blocks' states
/// (`spec/materials-themes` "Raw blocks").
pub(super) fn derive_connections(
    canvas: &mut Canvas,
    palette: &mut ScopePalette,
    registry: &dyn TargetRegistry,
    keeps_state: &[bool],
) -> Vec<Vec<String>> {
    let painted = repaint_connections(canvas, palette, registry, keeps_state);
    keep_dry(registry, palette, canvas);
    keys_by_slot(canvas, painted)
}

/// Set the connection states each pane, fence, wall, fence gate, chest and dust on `canvas` leaves
/// out, repainting it under its member and [`dried`] unless that member is raw, and answer what
/// each slot was painted onto.
fn repaint_connections(
    canvas: &mut Canvas,
    palette: &mut ScopePalette,
    registry: &dyn TargetRegistry,
    keeps_state: &[bool],
) -> HashMap<PaletteIndex, Derived> {
    let joins: Vec<Joins> = (0..palette.len())
        .map(|slot| registry.joins(palette.state(slot)).unwrap_or_default())
        .collect();
    if joins.iter().all(|joins| joins.kind.is_none()) {
        return HashMap::new();
    }
    let dims = canvas.dims();
    let layer = dims.x as usize * dims.z as usize;
    let mut above: Vec<Option<Settled>> = vec![None; layer];
    let mut here: Vec<Option<Settled>> = vec![None; layer];
    let mut repaint = Repaint {
        registry,
        joins: &joins,
        keeps_state,
        derivations: HashMap::new(),
        painted: HashMap::new(),
    };
    // A wall reads what was settled of the block above it, so layers settle from the top down.
    // Every rule reads the blocks as the members painted them, so a layer is repainted only once
    // the layer below it has been settled.
    for y in (0..dims.y).rev() {
        let grid = Grid {
            canvas,
            palette,
            joins: &joins,
            keeps_state,
        };
        grid.settle_layer(y, &above, &mut here);
        if y + 1 < dims.y {
            repaint.layer(canvas, palette, y + 1, &above);
        }
        std::mem::swap(&mut above, &mut here);
    }
    if dims.y > 0 {
        repaint.layer(canvas, palette, 0, &above);
    }
    repaint.painted
}

/// Per palette slot, the keys `painted` says the rules set at every cell of `canvas` that holds
/// it, without the run of slots past the last that has one.
fn keys_by_slot(canvas: &Canvas, painted: HashMap<PaletteIndex, Derived>) -> Vec<Vec<String>> {
    if painted.is_empty() {
        return Vec::new();
    }
    let held = canvas.cells_per_slot();
    let mut by_slot = vec![Vec::new(); held.len()];
    for (slot, derived) in painted {
        let slot = usize::from(slot.0);
        debug_assert!(
            held.get(slot).is_some_and(|&cells| cells >= derived.cells),
            "slot {slot} holds fewer cells than the rules painted with it",
        );
        if held.get(slot) == Some(&derived.cells) {
            by_slot[slot] = derived.keys;
        }
    }
    while by_slot.last().is_some_and(Vec::is_empty) {
        by_slot.pop();
    }
    by_slot
}

/// What the rules read of a body: its cells' slots as the members painted them, and each palette
/// slot's [`Joins`].
struct Grid<'a> {
    canvas: &'a Canvas,
    palette: &'a ScopePalette,
    joins: &'a [Joins],
    /// Per member of the flattened paint list, whether the blocks it placed keep their state.
    keeps_state: &'a [bool],
}

/// The cell `face` steps `cell` into, or `None` past the grid's low edge.
fn stepped(cell: Cell, face: Face) -> Option<Cell> {
    let (dx, dy, dz) = face.step();
    Some((
        cell.0.checked_add_signed(dx)?,
        cell.1.checked_add_signed(dy)?,
        cell.2.checked_add_signed(dz)?,
    ))
}

/// The cell at `index` of layer `y`, the cells of one layer numbered as [`Dims::index`] does.
fn layer_cell(dims: Dims, y: u32, index: usize) -> Option<Cell> {
    let width = usize::try_from(dims.x).ok().filter(|&width| width > 0)?;
    Some((
        u32::try_from(index % width).ok()?,
        y,
        u32::try_from(index / width).ok()?,
    ))
}

/// Where `cell` lies in its layer, the inverse of [`layer_cell`].
fn layer_index(dims: Dims, cell: Cell) -> usize {
    cell.2 as usize * dims.x as usize + cell.0 as usize
}

impl Grid<'_> {
    /// The block at `cell` stepped once toward `face`, as its slot; `None` outside the body.
    fn beside(&self, cell: Cell, face: Face) -> Option<PaletteIndex> {
        self.canvas.slot_at(stepped(cell, face)?)
    }

    /// What the block at `cell` stepped toward `face` is to the rules; nothing outside the body.
    fn joins_beside(&self, cell: Cell, face: Face) -> Joins {
        self.beside(cell, face)
            .map_or_else(Joins::default, |slot| self.joins[usize::from(slot.0)])
    }

    /// Whether `cell` holds no block: air of any kind, or a cell outside the body.
    fn holds_nothing(&self, cell: Option<Cell>) -> bool {
        cell.and_then(|cell| self.canvas.slot_at(cell))
            .is_none_or(|slot| self.palette.state(usize::from(slot.0)).is_air())
    }

    /// Whether `cell` holds redstone dust.
    fn holds_dust(&self, cell: Option<Cell>) -> bool {
        cell.and_then(|cell| self.canvas.slot_at(cell))
            .is_some_and(|slot| self.joins[usize::from(slot.0)].kind == Some(JoinKind::Dust))
    }

    /// Whether the member that placed the block at `cell` keeps its state.
    fn keeps_state(&self, cell: Cell) -> bool {
        self.canvas
            .owner_at(cell)
            .and_then(|owner| self.keeps_state.get(owner as usize).copied())
            .unwrap_or(false)
    }

    /// The connecting block at `cell` as its state and kind; `None` for any other block.
    fn joiner(&self, cell: Cell) -> Option<(&BlockState, JoinKind)> {
        let slot = usize::from(self.canvas.slot_at(cell)?.0);
        Some((self.palette.state(slot), self.joins[slot].kind?))
    }

    /// Settle every connecting block of layer `y` into `here`, with `above` what was settled of
    /// layer `y + 1`.
    fn settle_layer(&self, y: u32, above: &[Option<Settled>], here: &mut [Option<Settled>]) {
        let dims = self.canvas.dims();
        for (index, settled) in here.iter_mut().enumerate() {
            *settled = layer_cell(dims, y, index).and_then(|cell| self.settle(cell, above[index]));
        }
        self.pair_chests(y, here);
    }

    /// What the rules settle of the block at `cell`, with `above` what they settled of the block
    /// over it; a chest is left unpaired for [`Self::pair_chests`].
    fn settle(&self, cell: Cell, above: Option<Settled>) -> Option<Settled> {
        let (state, kind) = self.joiner(cell)?;
        let keeps_state = self.keeps_state(cell);
        // A side the state of a block that keeps it leaves out stands as the block's default,
        // which joins nothing.
        let joined = Face::SIDES.map(|side| match written_side(state, kind, side) {
            Some(written) => written,
            None => !keeps_state && self.joins_toward(cell, kind, side),
        });
        Some(match kind {
            JoinKind::Pane | JoinKind::Fence { .. } => Settled::Sides(joined),
            JoinKind::Wall => {
                let heights = self.heights(cell, state, joined, above);
                let up = self.raises_post(cell, state, keeps_state, heights, above);
                Settled::Wall(heights, up)
            }
            JoinKind::FenceGate { facing, .. } => Settled::InWall(self.in_wall(cell, facing)),
            JoinKind::Chest { .. } => Settled::Pair(None),
            JoinKind::Dust => Settled::Wires(self.wires(cell, state)),
        })
    }

    /// Whether a `kind` block at `cell` joins the block beside it toward `side`.
    fn joins_toward(&self, cell: Cell, kind: JoinKind, side: Face) -> bool {
        let other = self.joins_beside(cell, side);
        let by_face = other.sturdy.contains(side.opposite()) && !other.never_joined_by_face;
        let gate = matches!(
            other.kind,
            Some(JoinKind::FenceGate { facing, .. }) if across(facing, side)
        );
        match kind {
            JoinKind::Pane => {
                by_face || matches!(other.kind, Some(JoinKind::Pane | JoinKind::Wall))
            }
            JoinKind::Fence { wooden } => {
                by_face || gate || other.kind == Some(JoinKind::Fence { wooden })
            }
            JoinKind::Wall => {
                by_face || gate || matches!(other.kind, Some(JoinKind::Pane | JoinKind::Wall))
            }
            JoinKind::FenceGate { .. } | JoinKind::Chest { .. } | JoinKind::Dust => false,
        }
    }

    /// Whether a gate facing `facing` at `cell` sits lower, its posts meeting a wall on a side
    /// across the way it faces.
    fn in_wall(&self, cell: Cell, facing: Face) -> bool {
        Face::SIDES
            .into_iter()
            .filter(|&side| across(facing, side))
            .any(|side| self.joins_beside(cell, side).kind == Some(JoinKind::Wall))
    }

    /// A dust's sides: each its line does not write joins what the game joins dust to, and a dust
    /// joined on neither side of one axis then joins both sides of the other.
    fn wires(&self, cell: Cell, state: &BlockState) -> [Wire; 4] {
        let open_above = self.holds_nothing(stepped(cell, Face::Up));
        let mut wires = Face::SIDES.map(|side| {
            state
                .properties
                .get(side.as_str())
                .and_then(|value| Wire::from_value(value))
                .unwrap_or_else(|| self.wire_toward(cell, side, open_above))
        });
        let [north, east, south, west] = wires.map(|wire| wire != Wire::None);
        let (across, along) = (!north && !south, !east && !west);
        for (i, wire) in wires.iter_mut().enumerate() {
            let east_west = i % 2 == 1;
            if *wire == Wire::None && (if east_west { across } else { along }) {
                *wire = Wire::Side;
            }
        }
        wires
    }

    /// How dust at `cell` joins the block toward `side`, read as `RedStoneWireBlock` does, with a
    /// block in the way of a diagonal taken to cut it.
    fn wire_toward(&self, cell: Cell, side: Face, open_above: bool) -> Wire {
        let Some(next) = stepped(cell, side) else {
            return Wire::None;
        };
        let beside = self.joins_beside(cell, side);
        if open_above
            && beside.sturdy.contains(Face::Up)
            && self.holds_dust(stepped(next, Face::Up))
        {
            return if beside.sturdy.contains(side.opposite()) {
                Wire::Up
            } else {
                Wire::Side
            };
        }
        let joins_it = beside.kind == Some(JoinKind::Dust) || beside.dust.contains(side.opposite());
        if joins_it
            || (self.holds_nothing(Some(next)) && self.holds_dust(stepped(next, Face::Down)))
        {
            Wire::Side
        } else {
            Wire::None
        }
    }

    /// Whether the block above `cell`, settled as `above`, covers the part of the wall there that
    /// `under` names.
    fn covered(&self, cell: Cell, under: Under, above: Option<Settled>) -> bool {
        let joins = self.joins_beside(cell, Face::Up);
        let Some(kind) = joins.kind else {
            return match under {
                Under::Post => joins.covers.post,
                Under::Side(side) => joins.covers.sides.contains(Face::SIDES[side]),
            };
        };
        match (kind, under) {
            (
                JoinKind::FenceGate { open: true, .. } | JoinKind::Chest { .. } | JoinKind::Dust,
                _,
            ) => false,
            (JoinKind::FenceGate { .. } | JoinKind::Pane | JoinKind::Fence { .. }, Under::Post) => {
                true
            }
            (JoinKind::Wall, Under::Post) => matches!(
                above,
                Some(Settled::Wall(heights, up)) if up || heights.iter().any(|&h| h != Height::None)
            ),
            (JoinKind::FenceGate { facing, .. }, Under::Side(side)) => {
                across(facing, Face::SIDES[side])
            }
            (JoinKind::Pane | JoinKind::Fence { .. } | JoinKind::Wall, Under::Side(side)) => {
                above.is_some_and(|above| above.joins(side))
            }
        }
    }

    /// A wall's side heights: none where it joins nothing, tall where the block above covers it.
    fn heights(
        &self,
        cell: Cell,
        state: &BlockState,
        joined: [bool; 4],
        above: Option<Settled>,
    ) -> [Height; 4] {
        std::array::from_fn(|side| {
            if let Some(written) = state
                .properties
                .get(Face::SIDES[side].as_str())
                .and_then(|value| Height::from_value(value))
            {
                return written;
            }
            if !joined[side] {
                Height::None
            } else if self.covered(cell, Under::Side(side), above) {
                Height::Tall
            } else {
                Height::Low
            }
        })
    }

    /// A wall's `up`: whether it raises its post, read as the game's `WallBlock.shouldRaisePost`.
    fn raises_post(
        &self,
        cell: Cell,
        state: &BlockState,
        keeps_state: bool,
        heights: [Height; 4],
        above: Option<Settled>,
    ) -> bool {
        if let Some(written) = state.properties.get("up").and_then(|v| v.parse().ok()) {
            return written;
        }
        // A wall that keeps its state and leaves `up` out stands with the block's default, a raised
        // post.
        if keeps_state {
            return true;
        }
        let joins = self.joins_beside(cell, Face::Up);
        if joins.kind == Some(JoinKind::Wall) && matches!(above, Some(Settled::Wall(_, true))) {
            return true;
        }
        let [north, east, south, west] = heights.map(|height| height == Height::None);
        if (north && east && south && west) || north != south || east != west {
            return true;
        }
        let [n, e, s, w] = heights;
        if (n == Height::Tall && s == Height::Tall) || (e == Height::Tall && w == Height::Tall) {
            return false;
        }
        joins.raises_post || self.covered(cell, Under::Post, above)
    }

    /// The chest at `cell` as its state and kind, where its `type` is the rules' to settle: its
    /// state writes none and its member does not keep its state.
    fn pairing_chest(&self, cell: Cell) -> Option<(&BlockState, JoinKind)> {
        let (state, kind) = self.joiner(cell)?;
        (matches!(kind, JoinKind::Chest { .. })
            && !self.keeps_state(cell)
            && !state.properties.contains_key("type"))
        .then_some((state, kind))
    }

    /// The chest beside the one at `cell` toward its `turn`ed facing that pairs with it, if any.
    fn partner(&self, cell: Cell, turn: fn(Face) -> Option<Face>) -> Option<Cell> {
        let (state, kind) = self.pairing_chest(cell)?;
        let JoinKind::Chest { facing } = kind else {
            return None;
        };
        let next = stepped(cell, turn(facing)?)?;
        let (other, other_kind) = self.pairing_chest(next)?;
        (other_kind == kind && other.id == state.id).then_some(next)
    }

    /// Settle into `here` the `type` of every chest of layer `y` that is the rules' to settle: a
    /// row of chests of one block and `facing`, side by side, pairs two by two from its end on the
    /// chests' own left.
    fn pair_chests(&self, y: u32, here: &mut [Option<Settled>]) {
        let dims = self.canvas.dims();
        for index in 0..here.len() {
            let Some(start) = layer_cell(dims, y, index) else {
                continue;
            };
            if self.pairing_chest(start).is_none()
                || self.partner(start, Face::counter_clockwise).is_some()
            {
                continue;
            }
            let (mut cell, mut left) = (start, true);
            loop {
                let next = self.partner(cell, Face::clockwise);
                let pair = match (left, next) {
                    (true, Some(_)) => ChestType::Left,
                    (true, None) => ChestType::Single,
                    (false, _) => ChestType::Right,
                };
                here[layer_index(dims, cell)] = Some(Settled::Pair(Some(pair)));
                let Some(next) = next else {
                    break;
                };
                (cell, left) = (next, !left);
            }
        }
    }
}

/// Whether the state writes that it joins the block toward `side`, or `None` when it does not say.
fn written_side(state: &BlockState, kind: JoinKind, side: Face) -> Option<bool> {
    let value = state.properties.get(side.as_str())?;
    match kind {
        JoinKind::Pane | JoinKind::Fence { .. } => value.parse().ok(),
        JoinKind::Wall => Height::from_value(value).map(|height| height != Height::None),
        JoinKind::Dust => Wire::from_value(value).map(|wire| wire != Wire::None),
        JoinKind::FenceGate { .. } | JoinKind::Chest { .. } => None,
    }
}

/// Whether two sideways faces lie on different axes, as a gate facing one spans the other.
fn across(a: Face, b: Face) -> bool {
    matches!(a, Face::North | Face::South) != matches!(b, Face::North | Face::South)
}

/// What the bottom of a block above a wall covers: the wall's post, or one of its sides.
#[derive(Clone, Copy)]
enum Under {
    Post,
    Side(usize),
}

/// One state a block derives, interned only once a cell is painted with it.
struct Derivation {
    /// The connection keys it sets that the block's state leaves out.
    keys: Vec<String>,
    /// The state as derived, which a cell keeps where it is not dried.
    kept: LazySlot,
    /// The state as [`dried`] dries it for any other member, or `None` where it stays as it is.
    dry: Option<LazySlot>,
}

/// The repainting of settled layers, each state derived once per slot and [`Settled`].
struct Repaint<'a> {
    registry: &'a dyn TargetRegistry,
    joins: &'a [Joins],
    keeps_state: &'a [bool],
    /// Per slot a block was painted with and what was settled of it, the state it derives, or
    /// `None` where the slot's state writes every connection state.
    derivations: HashMap<(PaletteIndex, Settled), Option<Derivation>>,
    painted: HashMap<PaletteIndex, Derived>,
}

impl Repaint<'_> {
    /// Repaint each block of layer `y` that `settled` derives a state for, under the member that
    /// painted it.
    fn layer(
        &mut self,
        canvas: &mut Canvas,
        palette: &mut ScopePalette,
        y: u32,
        settled: &[Option<Settled>],
    ) {
        let dims = canvas.dims();
        for (index, settled) in settled.iter().enumerate() {
            let (Some(settled), Some(cell)) = (*settled, layer_cell(dims, y, index)) else {
                continue;
            };
            let (Some(slot), Some(owner)) = (canvas.slot_at(cell), canvas.owner_at(cell)) else {
                continue;
            };
            if self
                .keeps_state
                .get(owner as usize)
                .copied()
                .unwrap_or(false)
            {
                continue;
            }
            let (registry, joins) = (self.registry, self.joins);
            let derivation = self
                .derivations
                .entry((slot, settled))
                .or_insert_with(|| derivation(registry, joins, palette, slot, settled));
            let Some(derivation) = derivation else {
                continue;
            };
            // A raw member's block is never dried: it keeps the game's `waterlogged` default.
            let lazy = match (canvas.phase_of(owner), &mut derivation.dry) {
                (Some(Phase::Raw), _) | (_, None) => &mut derivation.kept,
                (_, Some(dry)) => dry,
            };
            let repainted = lazy.intern(palette);
            canvas.for_member(owner).paint(cell, || repainted);
            let keys = &derivation.keys;
            self.painted
                .entry(repainted)
                .and_modify(|derived| {
                    derived.cells += 1;
                    derived.keys.retain(|key| keys.contains(key));
                })
                .or_insert_with(|| Derived {
                    cells: 1,
                    keys: keys.clone(),
                });
        }
    }
}

/// The state the block painted with `slot` derives from what was settled of it, or `None` where
/// its state writes every connection state `settled` sets.
fn derivation(
    registry: &dyn TargetRegistry,
    joins: &[Joins],
    palette: &ScopePalette,
    slot: PaletteIndex,
    settled: Settled,
) -> Option<Derivation> {
    let state = palette.state(usize::from(slot.0));
    let derived = derived_state(state, settled);
    let keys: Vec<String> = derived
        .properties
        .keys()
        .filter(|key| !state.properties.contains_key(*key))
        .cloned()
        .collect();
    debug_assert!(
        joins[usize::from(slot.0)].kind.is_some_and(|kind| keys
            .iter()
            .all(|key| kind.connection_keys().contains(&key.as_str()))),
        "{keys:?} reach past `JoinKind::connection_keys`",
    );
    if keys.is_empty() {
        return None;
    }
    Some(Derivation {
        keys,
        dry: dried(registry, &derived).map(LazySlot::new),
        kept: LazySlot::new(derived),
    })
}

/// `state` with each connection state `settled` sets that it does not write.
fn derived_state(state: &BlockState, settled: Settled) -> BlockState {
    let mut derived = state.clone();
    let mut set = |key: &str, value: &str| {
        if !derived.properties.contains_key(key) {
            derived.properties.insert(key.to_owned(), value.to_owned());
        }
    };
    let flag = |on: bool| if on { "true" } else { "false" };
    match settled {
        Settled::Sides(joined) => {
            for (side, joined) in Face::SIDES.iter().zip(joined) {
                set(side.as_str(), flag(joined));
            }
        }
        Settled::Wall(heights, up) => {
            for (side, height) in Face::SIDES.iter().zip(heights) {
                set(side.as_str(), height.as_str());
            }
            set("up", flag(up));
        }
        Settled::InWall(in_wall) => set("in_wall", flag(in_wall)),
        Settled::Pair(pair) => {
            if let Some(pair) = pair {
                set("type", pair.as_str());
            }
        }
        Settled::Wires(wires) => {
            for (side, wire) in Face::SIDES.iter().zip(wires) {
                set(side.as_str(), wire.as_str());
            }
        }
    }
    derived.properties.sort_keys();
    derived
}

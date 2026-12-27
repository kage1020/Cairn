//! A redstone tick simulator over a circuit's voxels: a torch and a comparator change a tick after
//! their input does, a repeater its delay after, and dust at once, which legalization runs to find
//! the state the circuit rests in (`spec/redstone` "Place-and-route").

use std::collections::{BTreeMap, HashMap};
use std::num::NonZeroU32;
use std::sync::Arc;

use cairn_lang_core::block_array::Face;

use crate::geometry::{SIDES, Voxel};
use crate::part::Part;

/// The six faces of a voxel.
const FACES: [Face; 6] = [
    Face::East,
    Face::South,
    Face::West,
    Face::North,
    Face::Up,
    Face::Down,
];

// A torch or diode reads the cells around the block behind it, and dust those around the blocks
// touching it. A change is offered only to the parts within this, so a part that reads further
// raises it.
/// The most steps, face to face, from a component to a cell its tick reads, or from dust to a cell
/// its power comes from.
const REACH: i32 = 2;

/// The order the components due on one tick take their turn in, by voxel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Order {
    /// Lowest voxel first.
    Forward,
    /// Highest voxel first.
    Reverse,
}

/// How dust joins the cell on one side: not at all, along its layer, or up the block there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Connection {
    /// Not joined.
    None,
    /// Joined at its own height, or down to dust below the cell.
    Side,
    /// Joined up the block to dust on top of it.
    Up,
}

/// The part at each voxel of the box a world's parts span.
#[derive(Debug)]
struct Places {
    /// The box's lowest corner.
    corner: Voxel,
    /// The box's voxels along `x`, `y` and `z`.
    extent: [usize; 3],
    /// Each voxel's part, by its index plus one, `x` running fastest, then `y`, then `z`.
    parts: Vec<Option<NonZeroU32>>,
}

impl Places {
    /// The places of the parts at `voxels`, which holds no voxel twice.
    ///
    /// # Panics
    ///
    /// When `voxels` holds more than `u32::MAX` parts.
    fn new(voxels: &[Voxel]) -> Self {
        let lowest = |axis: fn(&Voxel) -> i32| voxels.iter().map(axis).min().unwrap_or(0);
        let highest = |axis: fn(&Voxel) -> i32| voxels.iter().map(axis).max().unwrap_or(-1);
        let corner = Voxel::new(lowest(|v| v.x), lowest(|v| v.y), lowest(|v| v.z));
        let extent = [
            span(corner.x, highest(|v| v.x)),
            span(corner.y, highest(|v| v.y)),
            span(corner.z, highest(|v| v.z)),
        ];
        let mut places = Self {
            corner,
            extent,
            parts: vec![None; extent.iter().product()],
        };
        for (i, voxel) in voxels.iter().enumerate() {
            let cell = places.cell(*voxel).expect("the box spans every part");
            let index = u32::try_from(i + 1).expect("a world holds fewer than 2^32 parts");
            places.parts[cell] = NonZeroU32::new(index);
        }
        places
    }

    /// The part at `voxel`, by its index.
    fn get(&self, voxel: Voxel) -> Option<usize> {
        let index = self.parts[self.cell(voxel)?]?.get() - 1;
        usize::try_from(index).ok()
    }

    /// Where `voxel` is in `parts`; `None` outside the box.
    fn cell(&self, voxel: Voxel) -> Option<usize> {
        let along = |at: i32, from: i32, extent: usize| {
            let offset = usize::try_from(at.checked_sub(from)?).ok()?;
            (offset < extent).then_some(offset)
        };
        let [width, height, depth] = self.extent;
        let x = along(voxel.x, self.corner.x, width)?;
        let y = along(voxel.y, self.corner.y, height)?;
        let z = along(voxel.z, self.corner.z, depth)?;
        Some((z * height + y) * width + x)
    }
}

/// How many voxels run from `low` to `high` along one axis, both among them.
fn span(low: i32, high: i32) -> usize {
    usize::try_from(i64::from(high) - i64::from(low) + 1).unwrap_or(0)
}

/// A world's parts and how they join, which no tick changes.
#[derive(Debug)]
struct Board {
    at: Places,
    voxels: Vec<Voxel>,
    parts: Vec<Part>,
    /// Each dust's links to the dust it reads.
    links: Vec<Vec<usize>>,
    /// Each dust's connection toward [`SIDES`].
    sides: Vec<[Connection; 4]>,
    /// Torches, repeaters and comparators, in [`Order::Forward`].
    components: Vec<usize>,
    /// Each dust's wire, by its index in `wires`; `None` for any other part.
    wire: Vec<Option<usize>>,
    /// The dust of each wire: dust joined by links either way, which no other wire's power reaches.
    wires: Vec<Vec<usize>>,
    /// The components within [`REACH`] of each component and each dust, the only ones whose tick
    /// can read it; none for a block.
    readers: Vec<Vec<usize>>,
    /// The wires within [`REACH`] of each component, the only ones its state can power.
    fed: Vec<Vec<usize>>,
}

/// A world of parts, the power each holds and the ticks each has pending.
#[derive(Debug, Clone)]
pub(crate) struct Sim {
    board: Arc<Board>,
    /// A torch lit or a repeater powered.
    on: Vec<bool>,
    /// A comparator's output strength.
    output: Vec<u8>,
    /// Dust's power level.
    power: Vec<u8>,
    /// The components kept as they are until released.
    held: Vec<bool>,
    /// The tick each component has pending.
    pending: Vec<Option<u32>>,
    /// The components `pending` has due on each tick, unsorted.
    agenda: BTreeMap<u32, Vec<usize>>,
    /// A source strongly powering the cell under it, by its own voxel.
    inputs: HashMap<Voxel, u8>,
    now: u32,
    order: Order,
}

/// Whether `part` takes ticks: a torch, a repeater or a comparator.
const fn is_component(part: Part) -> bool {
    matches!(
        part,
        Part::Torch { .. } | Part::Repeater { .. } | Part::Comparator { .. }
    )
}

/// The voxels at most [`REACH`] steps from `voxel`, face to face, `voxel` among them.
fn within_reach(voxel: Voxel) -> impl Iterator<Item = Voxel> {
    (-REACH..=REACH).flat_map(move |dx| {
        (-REACH..=REACH).flat_map(move |dy| {
            (-REACH..=REACH)
                .filter(move |dz| dx.abs() + dy.abs() + dz.abs() <= REACH)
                .map(move |dz| Voxel::new(voxel.x + dx, voxel.y + dy, voxel.z + dz))
        })
    })
}

impl Board {
    /// The board of `parts`, the first at each voxel kept.
    fn new(parts: impl IntoIterator<Item = (Voxel, Part)>) -> Self {
        let mut placed: Vec<(Voxel, Part)> = parts.into_iter().collect();
        placed.sort_by_key(|(voxel, _)| *voxel);
        placed.dedup_by_key(|(voxel, _)| *voxel);
        let (voxels, parts): (Vec<Voxel>, Vec<Part>) = placed.into_iter().unzip();
        let count = parts.len();
        let mut board = Self {
            at: Places::new(&voxels),
            components: (0..count).filter(|&i| is_component(parts[i])).collect(),
            voxels,
            parts,
            links: Vec::new(),
            sides: Vec::new(),
            wire: Vec::new(),
            wires: Vec::new(),
            readers: Vec::new(),
            fed: Vec::new(),
        };
        board.links = (0..count).map(|i| board.dust_links(i)).collect();
        board.sides = (0..count).map(|i| board.dust_sides(i)).collect();
        board.join_wires();
        board.find_readers();
        board
    }

    /// Gathers the dust into wires, following links either way.
    fn join_wires(&mut self) {
        let mut joined = self.links.clone();
        for (i, links) in self.links.iter().enumerate() {
            for &next in links {
                joined[next].push(i);
            }
        }
        let mut wire = vec![None; self.parts.len()];
        let mut wires: Vec<Vec<usize>> = Vec::new();
        for start in 0..self.parts.len() {
            if self.parts[start] != Part::Dust || wire[start].is_some() {
                continue;
            }
            let id = wires.len();
            wire[start] = Some(id);
            let mut dust = vec![start];
            let mut next = 0;
            while let Some(&i) = dust.get(next) {
                next += 1;
                for &joined in &joined[i] {
                    if wire[joined].is_none() {
                        wire[joined] = Some(id);
                        dust.push(joined);
                    }
                }
            }
            wires.push(dust);
        }
        self.wire = wire;
        self.wires = wires;
    }

    /// Finds each part's readers and each component's wires.
    fn find_readers(&mut self) {
        let mut readers = vec![Vec::new(); self.parts.len()];
        let mut fed = vec![Vec::new(); self.parts.len()];
        for &component in &self.components {
            for i in within_reach(self.voxels[component]).filter_map(|cell| self.index(cell)) {
                if is_component(self.parts[i]) || self.parts[i] == Part::Dust {
                    readers[i].push(component);
                }
            }
            fed[component] = self.reached_from(self.voxels[component]).0;
        }
        self.readers = readers;
        self.fed = fed;
    }

    /// The wires and the components within [`REACH`] of `voxel`.
    fn reached_from(&self, voxel: Voxel) -> (Vec<usize>, Vec<usize>) {
        let mut wires = Vec::new();
        let mut components = Vec::new();
        for i in within_reach(voxel).filter_map(|cell| self.index(cell)) {
            wires.extend(self.wire[i]);
            if is_component(self.parts[i]) {
                components.push(i);
            }
        }
        wires.sort_unstable();
        wires.dedup();
        (wires, components)
    }

    fn index(&self, voxel: Voxel) -> Option<usize> {
        self.at.get(voxel)
    }

    fn part(&self, voxel: Voxel) -> Option<Part> {
        self.index(voxel).map(|i| self.parts[i])
    }

    fn conducts(&self, voxel: Voxel) -> bool {
        self.part(voxel).is_some_and(Part::conducts)
    }

    fn is_dust(&self, voxel: Voxel) -> bool {
        self.part(voxel) == Some(Part::Dust)
    }

    /// The dust a dust reads: beside it, up a block beside it under no block over it, and down
    /// past a cell beside it that is not a block.
    fn dust_links(&self, i: usize) -> Vec<usize> {
        if self.parts[i] != Part::Dust {
            return Vec::new();
        }
        let dust = self.voxels[i];
        let open_above = !self.conducts(dust.up());
        let mut links = Vec::new();
        for face in SIDES {
            let beside = dust.step(face);
            if self.is_dust(beside) {
                links.extend(self.index(beside));
            } else if self.conducts(beside) {
                if open_above && self.is_dust(beside.up()) {
                    links.extend(self.index(beside.up()));
                }
            } else if self.is_dust(beside.down()) {
                links.extend(self.index(beside.down()));
            }
        }
        links
    }

    /// The way dust joins each side, a lone join running on through the side opposite it and
    /// no join running all four ways.
    fn dust_sides(&self, i: usize) -> [Connection; 4] {
        let mut sides = [Connection::None; 4];
        if self.parts[i] != Part::Dust {
            return sides;
        }
        let dust = self.voxels[i];
        let open_above = !self.conducts(dust.up());
        for (side, face) in sides.iter_mut().zip(SIDES) {
            let beside = dust.step(face);
            *side = if open_above && self.conducts(beside) && self.is_dust(beside.up()) {
                Connection::Up
            } else if self.joins(beside, face)
                || (!self.conducts(beside) && self.is_dust(beside.down()))
            {
                Connection::Side
            } else {
                Connection::None
            };
        }
        // `SIDES` is east, south, west, north.
        let along_z = sides[1] != Connection::None || sides[3] != Connection::None;
        let along_x = sides[0] != Connection::None || sides[2] != Connection::None;
        for (k, side) in sides.iter_mut().enumerate() {
            let runs_on = if k % 2 == 0 { !along_z } else { !along_x };
            if runs_on && *side == Connection::None {
                *side = Connection::Side;
            }
        }
        sides
    }

    /// Whether dust joins the part at `voxel` on its side toward `face`.
    fn joins(&self, voxel: Voxel, face: Face) -> bool {
        match self.part(voxel) {
            Some(Part::Dust | Part::Torch { .. } | Part::Comparator { .. }) => true,
            Some(Part::Repeater { facing, .. }) => facing == face || facing == face.opposite(),
            Some(Part::Block) | None => false,
        }
    }

    /// Whether the dust `i` powers the cell toward `face`.
    fn points(&self, i: usize, face: Face) -> bool {
        SIDES
            .iter()
            .position(|side| *side == face)
            .is_some_and(|k| self.sides[i][k] != Connection::None)
    }
}

impl Sim {
    /// A world of `parts`, every torch lit and every diode off, then each part reading what powers
    /// it.
    pub(crate) fn new(parts: impl IntoIterator<Item = (Voxel, Part)>, order: Order) -> Self {
        let board = Arc::new(Board::new(parts));
        let count = board.parts.len();
        let mut sim = Self {
            on: board
                .parts
                .iter()
                .map(|part| matches!(part, Part::Torch { .. }))
                .collect(),
            output: vec![0; count],
            power: vec![0; count],
            held: vec![false; count],
            pending: vec![None; count],
            agenda: BTreeMap::new(),
            inputs: HashMap::new(),
            now: 0,
            order,
            board: Arc::clone(&board),
        };
        let wires: Vec<usize> = (0..board.wires.len()).collect();
        sim.propagate(&wires, &board.components);
        sim
    }

    /// The part at `voxel`.
    pub(crate) fn part(&self, voxel: Voxel) -> Option<Part> {
        self.board.part(voxel)
    }

    /// Dust's power at `voxel`, 0 for anything else.
    pub(crate) fn power(&self, voxel: Voxel) -> u8 {
        self.board.index(voxel).map_or(0, |i| self.power[i])
    }

    /// Whether the torch at `voxel` is lit or the repeater there powered.
    pub(crate) fn is_on(&self, voxel: Voxel) -> bool {
        self.board.index(voxel).is_some_and(|i| self.on[i])
    }

    /// The comparator's output at `voxel`.
    pub(crate) fn output(&self, voxel: Voxel) -> u8 {
        self.board.index(voxel).map_or(0, |i| self.output[i])
    }

    /// Whether the repeater at `voxel` is locked.
    pub(crate) fn is_locked(&self, voxel: Voxel) -> bool {
        match self.part(voxel) {
            Some(Part::Repeater { facing, .. }) => self.locked(voxel, facing),
            _ => false,
        }
    }

    /// The dust at `voxel`'s connection toward each of [`SIDES`].
    pub(crate) fn sides(&self, voxel: Voxel) -> [Connection; 4] {
        self.board
            .index(voxel)
            .map_or([Connection::None; 4], |i| self.board.sides[i])
    }

    /// The most ticks the circuit takes to come to rest: twice its parts' ticks summed, plus one.
    pub(crate) fn rest_ticks(&self) -> u32 {
        // The logic is a DAG (`spec/redstone` "The logic layer is a dependency DAG"), so no change
        // outlasts a pass through every part, even with each repeater holding a pulse for its delay.
        self.board
            .components
            .iter()
            .map(|&i| match self.board.parts[i] {
                Part::Repeater { delay, .. } => u32::from(delay.ticks()),
                _ => 1,
            })
            .fold(0, u32::saturating_add)
            .saturating_mul(2)
            .saturating_add(1)
    }

    /// Whether no part has a tick pending.
    pub(crate) fn is_settled(&self) -> bool {
        self.agenda.is_empty()
    }

    /// Sets the source at `voxel`, which strongly powers the cell under it, to `level`.
    pub(crate) fn set_input(&mut self, voxel: Voxel, level: u8) {
        if level == 0 {
            self.inputs.remove(&voxel);
        } else {
            self.inputs.insert(voxel, level.min(15));
        }
        let (wires, readers) = self.board.reached_from(voxel);
        self.propagate(&wires, &readers);
    }

    /// Keeps the torch or repeater at `voxel` on or off, whatever powers it, until
    /// [`Self::release`].
    pub(crate) fn hold(&mut self, voxel: Voxel, on: bool) {
        let Some(i) = self.board.index(voxel) else {
            return;
        };
        self.on[i] = on;
        self.held[i] = true;
        let board = Arc::clone(&self.board);
        self.propagate(&board.fed[i], &board.readers[i]);
    }

    /// Lets the torch or repeater at `voxel` read what powers it again.
    pub(crate) fn release(&mut self, voxel: Voxel) {
        if let Some(i) = self.board.index(voxel) {
            self.held[i] = false;
            self.schedule(i);
        }
    }

    /// Runs one tick: each part due takes its turn, in [`Order`], seeing every change before it.
    pub(crate) fn step(&mut self) {
        self.now += 1;
        let Some(mut due) = self.agenda.remove(&self.now) else {
            return;
        };
        due.sort_unstable();
        if self.order == Order::Reverse {
            due.reverse();
        }
        let board = Arc::clone(&self.board);
        for i in due {
            // A part due later this tick keeps `pending` until its turn, so no earlier part's
            // change pends it again for a later tick while it still runs now.
            self.pending[i] = None;
            if self.tick(i) {
                self.propagate(&board.fed[i], &board.readers[i]);
            }
        }
    }

    /// Runs ticks until none is pending or `limit` have run; whether the world came to rest.
    pub(crate) fn settle(&mut self, limit: u32) -> bool {
        for _ in 0..limit {
            if self.is_settled() {
                return true;
            }
            self.step();
        }
        self.is_settled()
    }

    /// Repowers `wires`, then offers a tick to each of `readers` and each reader of a dust whose
    /// power that changes.
    fn propagate(&mut self, wires: &[usize], readers: &[usize]) {
        let mut repowered = Vec::new();
        for &wire in wires {
            self.repower(wire, &mut repowered);
        }
        let board = Arc::clone(&self.board);
        let mut offered = readers.to_vec();
        for dust in repowered {
            offered.extend_from_slice(&board.readers[dust]);
        }
        offered.sort_unstable();
        offered.dedup();
        for component in offered {
            self.schedule(component);
        }
    }

    /// The power a block holds: from a lit torch under it, a diode driving into it and a source
    /// over it, and with `dust`, from dust on it or pointing into it.
    fn block_power(&self, block: Voxel, dust: bool) -> u8 {
        let mut best = self.inputs.get(&block.up()).copied().unwrap_or(0);
        for face in FACES {
            let from = block.step(face);
            let Some(i) = self.board.index(from) else {
                continue;
            };
            let part = self.board.parts[i];
            let signal = match part {
                Part::Torch { .. } if face == Face::Down && self.on[i] => 15,
                Part::Repeater { .. } if part.drives_into(from, block) && self.on[i] => 15,
                Part::Comparator { .. } if part.drives_into(from, block) => self.output[i],
                Part::Dust
                    if dust && (face == Face::Up || self.board.points(i, face.opposite())) =>
                {
                    self.power[i]
                }
                _ => 0,
            };
            best = best.max(signal);
        }
        best
    }

    /// The power dust takes from what is not dust: a lit torch beside it, a diode driving into
    /// it, a block holding power from anything but dust, and a source over it.
    fn dust_source(&self, dust: Voxel) -> u8 {
        let mut best = self.inputs.get(&dust.up()).copied().unwrap_or(0);
        for face in FACES {
            let from = dust.step(face);
            let Some(i) = self.board.index(from) else {
                continue;
            };
            let part = self.board.parts[i];
            let signal = match part {
                Part::Torch { .. } if self.on[i] => 15,
                Part::Repeater { .. } if part.drives_into(from, dust) && self.on[i] => 15,
                Part::Comparator { .. } if part.drives_into(from, dust) => self.output[i],
                Part::Block => self.block_power(from, false),
                _ => 0,
            };
            best = best.max(signal);
        }
        best
    }

    /// Sets each dust of `wire` to the most any source gives it, less one for each link from
    /// there, and pushes each whose power that changes onto `changed`.
    fn repower(&mut self, wire: usize, changed: &mut Vec<usize>) {
        let board = Arc::clone(&self.board);
        let dust = &board.wires[wire];
        let before: Vec<u8> = dust.iter().map(|&i| self.power[i]).collect();
        let mut buckets: [Vec<usize>; 16] = Default::default();
        for &i in dust {
            let level = self.dust_source(board.voxels[i]);
            self.power[i] = level;
            if level > 0 {
                buckets[usize::from(level)].push(i);
            }
        }
        for level in (2..=15u8).rev() {
            while let Some(i) = buckets[usize::from(level)].pop() {
                if self.power[i] != level {
                    continue;
                }
                for &next in &board.links[i] {
                    if self.power[next] < level - 1 {
                        self.power[next] = level - 1;
                        buckets[usize::from(level - 1)].push(next);
                    }
                }
            }
        }
        changed.extend(
            dust.iter()
                .zip(before)
                .filter(|&(&i, was)| self.power[i] != was)
                .map(|(&i, _)| i),
        );
    }

    /// What a diode at `at` driving toward `facing` reads from the cell behind it.
    fn rear_signal(&self, at: Voxel, facing: Face) -> u8 {
        let rear = at.step(facing.opposite());
        let Some(i) = self.board.index(rear) else {
            return 0;
        };
        let part = self.board.parts[i];
        match part {
            Part::Dust => self.power[i],
            Part::Block => self.block_power(rear, true),
            Part::Torch { .. } if self.on[i] => 15,
            Part::Repeater { .. } if part.drives_into(rear, at) && self.on[i] => 15,
            Part::Comparator { .. } if part.drives_into(rear, at) => self.output[i],
            _ => 0,
        }
    }

    /// The cells on either side of a diode at `at` driving toward `facing`.
    fn diode_sides(at: Voxel, facing: Face) -> [Voxel; 2] {
        let side = facing.clockwise().unwrap_or(Face::North);
        [at.step(side), at.step(side.opposite())]
    }

    /// What a diode at `at` reads from its sides: dust's power, and a diode driving into it;
    /// with `diodes_only`, the diodes alone.
    fn side_signal(&self, at: Voxel, facing: Face, diodes_only: bool) -> u8 {
        Self::diode_sides(at, facing)
            .into_iter()
            .filter_map(|side| self.board.index(side).map(|i| (side, i)))
            .map(|(side, i)| {
                let part = self.board.parts[i];
                match part {
                    Part::Dust if !diodes_only => self.power[i],
                    Part::Repeater { .. } if part.drives_into(side, at) && self.on[i] => 15,
                    Part::Comparator { .. } if part.drives_into(side, at) => self.output[i],
                    _ => 0,
                }
            })
            .max()
            .unwrap_or(0)
    }

    fn locked(&self, at: Voxel, facing: Face) -> bool {
        self.side_signal(at, facing, true) > 0
    }

    fn torch_powered(&self, at: Voxel, facing: Face) -> bool {
        let block = at.step(facing.opposite());
        self.board.conducts(block) && self.block_power(block, true) > 0
    }

    fn comparator_output(&self, at: Voxel, facing: Face, subtract: bool) -> u8 {
        let rear = self.rear_signal(at, facing);
        let side = self.side_signal(at, facing, false);
        if rear == 0 || side > rear {
            0
        } else if subtract {
            rear - side
        } else {
            rear
        }
    }

    /// Whether the part `i` would change if it took a tick now.
    fn wants_change(&self, i: usize) -> bool {
        if self.held[i] {
            return false;
        }
        let at = self.board.voxels[i];
        match self.board.parts[i] {
            Part::Torch { facing } => self.on[i] == self.torch_powered(at, facing),
            Part::Repeater { facing, .. } => {
                !self.locked(at, facing) && self.on[i] != (self.rear_signal(at, facing) > 0)
            }
            Part::Comparator { facing, subtract } => {
                self.comparator_output(at, facing, subtract) != self.output[i]
            }
            Part::Block | Part::Dust => false,
        }
    }

    /// Schedules a tick for the component `i` if it wants a change and has none pending.
    fn schedule(&mut self, i: usize) {
        if self.pending[i].is_some() || !self.wants_change(i) {
            return;
        }
        let delay = match self.board.parts[i] {
            Part::Repeater { delay, .. } => u32::from(delay.ticks()),
            _ => 1,
        };
        self.pend(i, delay);
    }

    /// Sets the tick of the component `i`, which has none pending, `ticks` from now.
    fn pend(&mut self, i: usize, ticks: u32) {
        debug_assert!(
            self.pending[i].is_none(),
            "a component pends one tick at a time"
        );
        let due = self.now + ticks;
        self.pending[i] = Some(due);
        self.agenda.entry(due).or_default().push(i);
    }

    /// Runs the part `i`'s tick; whether it changed.
    fn tick(&mut self, i: usize) -> bool {
        if self.held[i] {
            return false;
        }
        let at = self.board.voxels[i];
        match self.board.parts[i] {
            Part::Torch { facing } => {
                let lit = !self.torch_powered(at, facing);
                let changed = lit != self.on[i];
                self.on[i] = lit;
                changed
            }
            Part::Repeater { facing, delay } => {
                if self.locked(at, facing) {
                    return false;
                }
                let input = self.rear_signal(at, facing) > 0;
                if self.on[i] {
                    if input {
                        return false;
                    }
                    self.on[i] = false;
                } else {
                    self.on[i] = true;
                    // Turned on, a repeater stays on for its delay at least.
                    if !input {
                        self.pend(i, u32::from(delay.ticks()));
                    }
                }
                true
            }
            Part::Comparator { facing, subtract } => {
                let output = self.comparator_output(at, facing, subtract);
                let changed = output != self.output[i];
                self.output[i] = output;
                changed
            }
            Part::Block | Part::Dust => false,
        }
    }
}

#[cfg(test)]
mod tests;

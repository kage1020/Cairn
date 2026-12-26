//! Stage 3 of `spec/redstone` "Place-and-route": measures the strength each net's dust carries to
//! every input it feeds, from each part that drives it alone, and puts a repeater in the dust
//! wherever an input would read less than it needs, save on a net whose driver passes on a reading
//! of 0.

use std::collections::{BinaryHeap, HashMap, HashSet};

use cairn_lang_core::block_array::Face;

use crate::diagnostic::{Diagnostic, DiagnosticCode, error_with_footer, overlapping};
use crate::geometry::{SIDES, Voxel};
use crate::grid::{Collision, Grid, Label, Slot};
use crate::part::{Part, RepeaterDelay};
use crate::placement_ir::{
    Buffer, CircuitLayout, LayoutStage, MAX_CIRCUIT_LAYERS, NetSink, ScopedCircuitLayout, TileKind,
};
use crate::tile::{Strength, TilePort};

/// Tick delay of one buffer repeater: a repeater at its shortest delay.
pub const BUFFER_REPEATER_TICKS: u32 = 1;

/// The most blocks of dust a full-strength signal runs before it reads nothing.
pub const DUST_ATTENUATION_LIMIT: u32 = 15;

/// Output of a [`compile_delay`] run: the delayed circuits and the findings.
#[derive(Debug, Clone, PartialEq, Default)]
#[non_exhaustive]
pub struct DelayOutput {
    /// Every circuit delay insertion kept.
    pub scoped: ScopedCircuitLayout,
    /// Findings raised by the pass, in scope order.
    pub diagnostics: Vec<Diagnostic>,
}

/// Puts the buffer repeaters every circuit of `routed` needs, leaving out one where some input on
/// a net its driver powers cannot be reached at the strength it needs.
///
/// # Panics
///
/// On a circuit routing has not produced.
#[must_use]
pub fn compile_delay(routed: &ScopedCircuitLayout) -> DelayOutput {
    let mut out = DelayOutput::default();
    for entry in &routed.scopes {
        let scope = format!("{}={}:", entry.kind.label(), entry.name);
        assert_eq!(
            entry.ir.stage,
            LayoutStage::Routed,
            "{scope} buffers go into the circuit routing produces",
        );
        match buffer_layout(&scope, &entry.ir) {
            Ok(layout) => out.scoped.push(entry.kind, entry.name.clone(), layout),
            Err(diagnostic) => {
                if !out.diagnostics.contains(&diagnostic) {
                    out.diagnostics.push(diagnostic);
                }
            }
        }
    }
    out
}

fn buffer_layout(scope: &str, routed: &CircuitLayout) -> Result<CircuitLayout, Diagnostic> {
    let grid = Grid::of(routed).map_err(|Collision { at }| {
        overlapping(scope, routed.region.span.clone(), routed.region.at_cell(at))
    })?;
    lifted(routed, &grid).map_err(|short| unreachable_input(scope, routed, short))
}

/// A strength at some inputs, each by its tile and its index among the tile's inputs.
type Levels = HashMap<(usize, usize), u8>;

/// `routed` with the buffers every net needs, those in the net a comparator reads at its rear
/// lifting the net it drives, or the input that no buffer lifts far enough in either.
fn lifted(routed: &CircuitLayout, grid: &Grid) -> Result<CircuitLayout, ShortInput> {
    let mut needs = Levels::new();
    // By net, the input it has to carry more than its own inputs need for.
    let mut wanting: HashMap<usize, ShortInput> = HashMap::new();
    loop {
        let short = match buffered(routed, grid, &needs) {
            Ok(layout) => return Ok(layout),
            Err(short) => short,
        };
        let net = short.net;
        let cause = wanting.get(&net).copied().unwrap_or(short);
        let rear = rear_input(routed, net).ok_or(cause)?;
        // A stronger signal takes its buffers at other spots, so a net can lay at one strength and
        // not at the next.
        let need = (short.driven + 1..=15)
            .find(|level| {
                buffer_net(&mut routed.clone(), &mut grid.clone(), net, *level, &needs).is_ok()
            })
            .ok_or(cause)?;
        needs.insert(rear, need);
        if let Some(feeding) = net_into(routed, rear) {
            wanting.insert(feeding, cause);
        }
    }
}

/// `routed` with the buffers that bring each input to what its port needs, or to what `needs` says
/// it does where that is more, or the first input none does.
fn buffered(
    routed: &CircuitLayout,
    grid: &Grid,
    needs: &Levels,
) -> Result<CircuitLayout, ShortInput> {
    let mut layout = routed.clone();
    let mut grid = grid.clone();
    let mut read = Levels::new();
    for net in 0..layout.nets.len() {
        let level = level_left(&layout, net, &read);
        read.extend(buffer_net(&mut layout, &mut grid, net, level, needs)?);
    }
    for net in &mut layout.nets {
        net.wire.buffers.sort_by_key(|b| b.at);
    }
    layout.stage = LayoutStage::Delayed;
    Ok(layout)
}

/// Puts the buffers `net` needs, as [`buffered`] does, with the tile driving it leaving `level`,
/// and answers what each of its inputs then reads.
fn buffer_net(
    layout: &mut CircuitLayout,
    grid: &mut Grid,
    net: usize,
    level: u8,
    needs: &Levels,
) -> Result<Levels, ShortInput> {
    let sources = sources(layout, net, level);
    loop {
        let graph = NetGraph::of(grid, layout, net);
        let reaches: Vec<Reach> = sources.iter().map(|group| graph.reach(group)).collect();
        let mut read = Levels::new();
        let mut failing = None;
        for sink in &layout.nets[net].sinks {
            let tile = &layout.tiles[sink.tile];
            let Some(port) = tile.kind.template().port(sink.port).copied() else {
                continue;
            };
            let input = (sink.tile, sink_index_of(layout, sink.tile, sink.port));
            let need = needs
                .get(&input)
                .map_or(port.need, |raised| port.need.max(*raised));
            let at = tile.at(port.at);
            let mut weakest = None;
            for (group, reach) in reaches.iter().enumerate() {
                let level = reach.power.get(&at).copied().unwrap_or(0);
                weakest = Some(weakest.map_or(level, |weakest: u8| weakest.min(level)));
                if level < need && failing.is_none() {
                    failing = Some((*sink, at, group, need));
                }
            }
            read.insert(input, weakest.unwrap_or(0));
        }
        let Some((sink, at, group, need)) = failing else {
            return Ok(read);
        };
        let way = way_back(&graph, &reaches[group], at);
        let Some(buffer) = site(grid, &graph, &reaches[group], &way) else {
            return Err(ShortInput {
                net,
                driven: level,
                sink,
                need,
                shortfall: Shortfall::along(&graph, &reaches[group], &way),
            });
        };
        grid.lay_buffer(buffer);
        layout.nets[net].wire.buffers.push(buffer);
    }
}

/// The strength the tile driving `net` leaves on its dust where its inputs read `read`, 0 where
/// nothing feeds the input whose strength it passes on.
fn level_left(layout: &CircuitLayout, net: usize, read: &Levels) -> u8 {
    let driver = &layout.tiles[layout.nets[net].driver];
    match driver.kind.template().strength {
        Some(Strength::Rear(_)) => rear_input(layout, net)
            .and_then(|rear| read.get(&rear).copied())
            .unwrap_or(0),
        _ => 15,
    }
}

/// The input whose strength the tile driving `net` passes on, or `None` where the tile restores
/// the signal or nothing feeds that input.
fn rear_input(layout: &CircuitLayout, net: usize) -> Option<(usize, usize)> {
    let tile = layout.nets[net].driver;
    let driver = &layout.tiles[tile];
    let template = driver.kind.template();
    let Some(Strength::Rear(index)) = template.strength else {
        return None;
    };
    let port = template.ports.get(index)?.port;
    let input = driver.inputs.iter().position(|input| input.port == port)?;
    Some((tile, input))
}

/// The net the input `(tile, index)` reads.
fn net_into(layout: &CircuitLayout, (tile, index): (usize, usize)) -> Option<usize> {
    let port = layout.tiles[tile].inputs.get(index)?.port;
    let sink = NetSink { tile, port };
    layout.nets.iter().position(|net| net.sinks.contains(&sink))
}

/// The index among a tile's inputs of the one taking `port`.
fn sink_index_of(layout: &CircuitLayout, tile: usize, port: crate::tile::TilePort) -> usize {
    layout.tiles[tile]
        .inputs
        .iter()
        .position(|input| input.port == port)
        .unwrap_or(0)
}

/// The dust each part of the tile driving `net` powers on its own at strength `level`, or nothing
/// at 0.
fn sources(layout: &CircuitLayout, net: usize, level: u8) -> Vec<Vec<(Voxel, u8)>> {
    if level == 0 {
        return Vec::new();
    }
    let driver = &layout.tiles[layout.nets[net].driver];
    driver
        .kind
        .template()
        .groups
        .iter()
        .map(|group| group.iter().map(|rel| (driver.at(*rel), level)).collect())
        .collect()
}

/// The voxels from `at` back to where a repeater last restored the signal `reach` carries, or to
/// the part driving the net, nearest first.
fn way_back(graph: &NetGraph, reach: &Reach, at: Voxel) -> Vec<Voxel> {
    let mut way = vec![at];
    let mut cursor = at;
    while let Some(&from) = reach.came.get(&cursor) {
        way.push(from);
        cursor = from;
        if graph.restores(reach, from) {
            break;
        }
    }
    way
}

/// The voxel along `way` nearest the input it starts at where a repeater still reads power: the
/// most one repeater can lift that input by.
fn site(grid: &Grid, graph: &NetGraph, reach: &Reach, way: &[Voxel]) -> Option<Buffer> {
    way.windows(3).find_map(|window| {
        let (next, here, prev) = (window[0], window[1], window[2]);
        let face = Grid::toward(prev, here)?;
        let straight = here.step(face) == next && prev.y == here.y && next.y == here.y;
        let fits = straight
            && graph.wire.contains(&here)
            && graph.joins_only(here, [next, prev])
            && reach.power.get(&prev).copied().unwrap_or(0) >= 1
            && !grid.side_driven(here, face);
        fits.then_some(Buffer {
            at: here,
            facing: face,
        })
    })
}

/// One net's dust as power runs along it.
pub(crate) struct NetGraph {
    /// Each dust voxel of the net and the dust it links to.
    links: HashMap<Voxel, Vec<Voxel>>,
    /// The net's repeaters, by the dust each reads: its voxel and the dust it drives.
    buffers: HashMap<Voxel, Vec<(Voxel, Voxel)>>,
    /// The voxels a repeater drives, each with the dust every repeater driving it reads.
    restorers: HashMap<Voxel, Vec<Voxel>>,
    /// The wire's own dust, where a repeater may go.
    wire: HashSet<Voxel>,
}

/// How strong one source group leaves each voxel of a net, and the voxel each was reached from.
pub(crate) struct Reach {
    pub(crate) power: HashMap<Voxel, u8>,
    pub(crate) came: HashMap<Voxel, Voxel>,
}

impl NetGraph {
    /// The dust of `net` on `grid`.
    pub(crate) fn of(grid: &Grid, layout: &CircuitLayout, net: usize) -> Self {
        let mine = |at: Voxel| grid.get(at) == Some(Slot::Dust(Label::Net(net)));
        let mut dust: Vec<Voxel> = layout.nets[net].wire.dust.clone();
        for tile in &layout.tiles {
            let template = tile.kind.template();
            for (rel, part) in &template.parts {
                let at = tile.at(*rel);
                if *part == Part::Dust && mine(at) {
                    dust.push(at);
                }
            }
        }
        dust.sort_unstable();
        dust.dedup();
        let mut links: HashMap<Voxel, Vec<Voxel>> = HashMap::new();
        for &at in &dust {
            if !mine(at) {
                continue;
            }
            let mut joined = Vec::new();
            for face in SIDES {
                let beside = at.step(face);
                if mine(beside) {
                    joined.push(beside);
                }
                if mine(beside.up()) && grid.conducts(beside) && !grid.conducts(at.up()) {
                    joined.push(beside.up());
                }
                if mine(beside.down()) && !grid.conducts(beside) {
                    joined.push(beside.down());
                }
            }
            links.insert(at, joined);
        }
        let mut buffers: HashMap<Voxel, Vec<(Voxel, Voxel)>> = HashMap::new();
        let mut restorers: HashMap<Voxel, Vec<Voxel>> = HashMap::new();
        for buffer in &layout.nets[net].wire.buffers {
            let rear = buffer.at.step(buffer.facing.opposite());
            let front = buffer.at.step(buffer.facing);
            buffers.entry(rear).or_default().push((buffer.at, front));
            restorers.entry(front).or_default().push(rear);
        }
        let wire = layout.nets[net]
            .wire
            .dust
            .iter()
            .copied()
            .filter(|at| mine(*at))
            .collect();
        Self {
            links,
            buffers,
            restorers,
            wire,
        }
    }

    /// Whether the dust at `at` links to the two voxels of `pair` and to nothing else.
    fn joins_only(&self, at: Voxel, pair: [Voxel; 2]) -> bool {
        self.links
            .get(&at)
            .is_some_and(|links| links.len() == 2 && pair.iter().all(|end| links.contains(end)))
    }

    /// Whether `reach` powers the dust some repeater driving `at` reads.
    fn restores(&self, reach: &Reach, at: Voxel) -> bool {
        self.restorers.get(&at).is_some_and(|rears| {
            rears
                .iter()
                .any(|rear| reach.power.get(rear).is_some_and(|level| *level >= 1))
        })
    }

    /// Each repeater reading the dust at `at`, with the dust it drives.
    fn ahead(&self, at: Voxel) -> impl Iterator<Item = (Voxel, Voxel)> + '_ {
        self.buffers.get(&at).into_iter().flatten().copied()
    }

    /// How strong `sources` leave each voxel, every repeater whose dust reads on driving its own,
    /// and the way each voxel is reached in the fewest links, however weak.
    pub(crate) fn reach(&self, sources: &[(Voxel, u8)]) -> Reach {
        let mut power: HashMap<Voxel, u8> = HashMap::new();
        let came = self.paths(sources);
        let mut queue: BinaryHeap<(u8, Voxel)> = BinaryHeap::new();
        for &(at, level) in sources {
            let level = level.min(15);
            if self.links.contains_key(&at) && power.get(&at).is_none_or(|p| *p < level) {
                power.insert(at, level);
                queue.push((level, at));
            }
        }
        while let Some((level, at)) = queue.pop() {
            if power.get(&at).copied() != Some(level) {
                continue;
            }
            let mut reached: Vec<(Voxel, u8)> = self
                .links
                .get(&at)
                .into_iter()
                .flatten()
                .map(|next| (*next, level - 1))
                .collect();
            reached.extend(self.ahead(at).map(|(_, front)| (front, 15)));
            for (next, strength) in reached {
                if strength > 0 && power.get(&next).is_none_or(|p| *p < strength) {
                    power.insert(next, strength);
                    queue.push((strength, next));
                }
            }
        }
        Reach { power, came }
    }

    /// The voxel each voxel is first reached from, link by link out of `sources`, a repeater
    /// passed through from the dust it reads to the dust it drives.
    fn paths(&self, sources: &[(Voxel, u8)]) -> HashMap<Voxel, Voxel> {
        let mut came: HashMap<Voxel, Voxel> = HashMap::new();
        let mut seen: HashSet<Voxel> = sources.iter().map(|(at, _)| *at).collect();
        let mut queue: std::collections::VecDeque<Voxel> =
            sources.iter().map(|(at, _)| *at).collect();
        while let Some(at) = queue.pop_front() {
            let mut next: Vec<(Voxel, Option<Voxel>)> = self
                .links
                .get(&at)
                .into_iter()
                .flatten()
                .map(|n| (*n, None))
                .collect();
            next.extend(self.ahead(at).map(|(buffer, front)| (front, Some(buffer))));
            for (to, through) in next {
                if !seen.insert(to) {
                    continue;
                }
                match through {
                    Some(buffer) => {
                        came.insert(buffer, at);
                        came.insert(to, buffer);
                    }
                    None => {
                        came.insert(to, at);
                    }
                }
                queue.push_back(to);
            }
        }
        came
    }
}

impl Grid {
    /// Lays a buffer repeater over the dust at its voxel.
    pub(crate) fn lay_buffer(&mut self, buffer: Buffer) {
        self.replace(
            buffer.at,
            Slot::Part(Part::Repeater {
                facing: buffer.facing,
                delay: RepeaterDelay::ONE,
            }),
        );
    }

    /// Whether a diode drives into `at` from a side of a repeater driving `facing` there.
    fn side_driven(&self, at: Voxel, facing: Face) -> bool {
        SIDES
            .into_iter()
            .filter(|face| *face != facing && *face != facing.opposite())
            .any(|face| {
                let from = at.step(face);
                matches!(self.get(from), Some(Slot::Part(part)) if part.drives_into(from, at))
            })
    }
}

/// An input no buffer in its own net lifts far enough.
#[derive(Debug, Clone, Copy)]
struct ShortInput {
    /// The net it reads.
    net: usize,
    /// The strength the tile driving the net leaves on its dust.
    driven: u8,
    sink: NetSink,
    /// The strength it needs.
    need: u8,
    shortfall: Shortfall,
}

/// What an input no buffer lifts far enough reads, and the dust its signal runs over to it.
#[derive(Debug, Clone, Copy)]
struct Shortfall {
    /// The strength the input reads.
    reads: u8,
    /// The strength the signal leaves what last restored it, or the part driving the net, at.
    leaves: u8,
    /// The blocks of dust the signal runs over from there, the input's own included.
    blocks: u32,
    /// Whether a buffer repeater last restored the signal.
    buffered: bool,
}

impl Shortfall {
    /// What `reach` leaves along `way`, from the input back.
    fn along(graph: &NetGraph, reach: &Reach, way: &[Voxel]) -> Self {
        let strength = |at: &Voxel| reach.power.get(at).copied().unwrap_or(0);
        Self {
            reads: way.first().map_or(0, strength),
            leaves: way.last().map_or(0, strength),
            blocks: u32::try_from(
                way.iter()
                    .filter(|at| graph.links.contains_key(*at))
                    .count(),
            )
            .unwrap_or(u32::MAX),
            buffered: way.last().is_some_and(|at| graph.restores(reach, *at)),
        }
    }
}

/// `E_ATTENUATION_LIMIT` at the tile `short` is an input of, naming the input, the signal and the
/// dust it runs over.
fn unreachable_input(scope: &str, layout: &CircuitLayout, short: ShortInput) -> Diagnostic {
    let ShortInput {
        net,
        sink,
        need,
        shortfall,
        ..
    } = short;
    let circuit = &layout.nets[net];
    let tile = &layout.tiles[sink.tile];
    let input = match (tile.kind, sink.port) {
        (TileKind::Cell { cell }, TilePort::Cell(port)) => {
            format!(
                "the `{}` input of this `{}` cell",
                port.as_str(),
                cell.name()
            )
        }
        (TileKind::Cell { cell }, _) => {
            format!("the feedback input of this `{}` cell", cell.name())
        }
        _ => "the riser under this actuator".to_owned(),
    };
    let signal = layout
        .riser_signals
        .get(&sink.tile)
        .or_else(|| {
            layout
                .signal_defs
                .iter()
                .find(|(_, defines)| **defines == circuit.source)
                .map(|(name, _)| name)
        })
        .map(|name| format!("`{name}`"));
    let cell = match layout.tiles[circuit.driver].kind {
        TileKind::Cell { cell } => Some(format!("the `{}` cell", cell.name())),
        _ => None,
    };
    let driver = cell.as_deref().unwrap_or("its sensor's pad");
    let read = signal
        .clone()
        .unwrap_or_else(|| format!("the output of {driver}"));
    let Shortfall {
        reads,
        leaves,
        blocks,
        buffered,
    } = shortfall;
    let origin = if buffered {
        "a buffer repeater"
    } else {
        driver
    };
    let past = if blocks > DUST_ATTENUATION_LIMIT {
        format!(", more than the {DUST_ATTENUATION_LIMIT} a signal runs")
    } else {
        String::new()
    };
    let wider = if layout.region.void() < MAX_CIRCUIT_LAYERS {
        "widen the struct's `size=WxH` or increase `void`"
    } else {
        "widen the struct's `size=WxH`"
    };
    // The compiler places cells, so only a sensor's line can bring the driver nearer.
    let fix = match (&cell, &signal) {
        (None, Some(signal)) => format!(
            "Fix: move the sensor that drives {signal} nearer this input or line it up with it, \
             or {wider}, so the wire has room for a buffer repeater"
        ),
        _ => format!("Fix: {wider}, so the wire from {driver} has room for a buffer repeater"),
    };
    error_with_footer(
        DiagnosticCode::AttenuationLimit,
        tile.span.clone(),
        format!(
            "{scope} {input} reads {read} at {reads} and needs {need}: the signal leaves {origin} \
             at {leaves} and runs over {blocks} blocks of dust{past}, and no block of that dust is \
             a spot where a buffer repeater fits"
        ),
        fix,
    )
}

#[cfg(test)]
mod tests;

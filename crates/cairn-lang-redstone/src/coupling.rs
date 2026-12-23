//! `spec/redstone` "Place-and-route": where each sensor's signal enters the circuit under the base
//! plane, where each actuator's leaves it, which columns the top layer may wire under, and which
//! the layer under the top one may.

mod powered;

use std::collections::HashMap;

use cairn_lang_core::Edition;
use cairn_lang_core::block_array::{
    BlockArray, BlockState, Face, ResolvedBlock, ResolvedMember, TargetRegistry,
};
use cairn_lang_core::error::Span;
use cairn_lang_core::ids::shown_text;
use cairn_lang_core::intent::{Actuator, Member, MemberRole, SENSOR_HOSTS};

use crate::diagnostic::{Diagnostic, DiagnosticCode};
use crate::edition_netlist_ir::EditionNetlistIr;
use crate::geometry::Voxel;
use crate::netlist_ir::NetRef;
use crate::spread::{self, Cell, Giver, Spread, beside, state_at, step, toward};
use crate::synth::{actuator_host, patch_candidates, signal_named_by};
use crate::tile::PadKind;

/// What paints a cell, and the line of the member that does.
#[derive(Debug, Clone, Copy)]
struct Paint<'a> {
    painter: Painter,
    /// Whether the member's keyword paints the cell, whatever block it lays there.
    by_keyword: bool,
    span: &'a Span,
}

/// What paints a cell of the base plane or the row over it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Painter {
    /// A component a circuit reads, or a block that gives power.
    Sensor,
    /// A component power moves, or a block it moves.
    Actuator,
    /// A block that gives power and that power moves, or a Tier 0 part or a raw member, which
    /// coupling takes for one whatever its block.
    Both,
}

impl Painter {
    /// What paints the cells of a member written with `keyword`, or `None` when its blocks do.
    fn of(keyword: &str) -> Option<Self> {
        if SENSOR_HOSTS.contains(&keyword) {
            Some(Self::Sensor)
        } else if Actuator::ALL
            .iter()
            .any(|actuator| actuator.keyword() == keyword)
        {
            Some(Self::Actuator)
        } else if matches!(
            keyword,
            "repeater"
                | "comparator"
                | "redstone_torch"
                | "redstone_dust"
                | "raw_block"
                | "raw_fill"
        ) {
            Some(Self::Both)
        } else {
            None
        }
    }

    /// What paints a cell holding `state` at `edition`, or `None` when power does not move it and
    /// it gives none.
    fn of_block(edition: Edition, state: &BlockState) -> Option<Self> {
        let gives = spread::of_block(edition, state).is_some();
        match (powered::moves(edition, &state.id), gives) {
            (true, true) => Some(Self::Both),
            (true, false) => Some(Self::Actuator),
            (false, true) => Some(Self::Sensor),
            (false, false) => None,
        }
    }

    /// Whether a block beside it may be powered, or power what is under it, through it.
    const fn signals(self) -> bool {
        matches!(self, Self::Sensor | Self::Both)
    }

    /// Whether power moves it.
    const fn moves(self) -> bool {
        matches!(self, Self::Actuator | Self::Both)
    }
}

/// What a base-plane cell holds, as the top layer's block under it sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Overhead {
    #[default]
    Air,
    /// A block that does not power the block under it whole.
    Block,
    /// A block that powers the block under it whole.
    Powering,
}

/// One column of the base plane, as the top layer under it sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Column {
    /// What the base-plane cell holds.
    overhead: Overhead,
    /// The cell is air, or a block nothing paints.
    pub(crate) plain: bool,
    /// The cell is plain and nothing beside or over it signals into it, so dust may run under it.
    pub(crate) quiet: bool,
    /// The column of the one cell beside or over it that signals into it, if one does and no
    /// other.
    pub(crate) heard: Option<(i32, i32)>,
}

impl Column {
    /// Whether the base-plane cell holds a block.
    pub(crate) fn filled(self) -> bool {
        self.overhead != Overhead::Air
    }

    /// Whether dust may run under the cell for a pad whose sensor stands in column `own`, which
    /// may signal into the cell since its signal is the pad's.
    pub(crate) fn quiet_but_for(self, own: (i32, i32)) -> bool {
        self.quiet || (self.plain && self.heard == Some(own))
    }
}

/// A base-plane block that powers the block under it whole, as a refusal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PoweringBlock {
    /// The block, as a message writes it.
    pub(crate) named: String,
    /// The line of the member that lays it.
    pub(crate) span: Span,
}

/// The base plane over a reservation, column by column.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Surface {
    pub(crate) width: u32,
    pub(crate) depth: u32,
    columns: Vec<Column>,
    /// The block of each column whose base-plane cell powers the block under it whole.
    powering: HashMap<(i32, i32), PoweringBlock>,
}

impl Surface {
    /// The column at `(x, z)`, or `None` outside the reservation.
    pub(crate) fn column(&self, x: i32, z: i32) -> Option<Column> {
        let x = u32::try_from(x).ok().filter(|x| *x < self.width)?;
        let z = u32::try_from(z).ok().filter(|z| *z < self.depth)?;
        let index = usize::try_from(z * self.width + x).ok()?;
        self.columns.get(index).copied()
    }

    /// Whether the base-plane cell at `(x, z)` powers dust under it in the layer under the top one,
    /// through the top layer's block between them, unless `(x, z)` is `own`, the column of the
    /// sensor of the pad the dust belongs to.
    pub(crate) fn powers_dust_under(&self, x: i32, z: i32, own: Option<(i32, i32)>) -> bool {
        own != Some((x, z))
            && self
                .column(x, z)
                .is_some_and(|column| column.overhead == Overhead::Powering)
    }

    /// The block at `(x, z)` of the base plane, if it powers the block under it whole.
    pub(crate) fn powering(&self, x: i32, z: i32) -> Option<&PoweringBlock> {
        self.powering.get(&(x, z))
    }
}

/// Where a sensor's signal enters the circuit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Pad {
    /// The input of the netlist the sensor drives.
    pub(crate) input: usize,
    pub(crate) kind: PadKind,
    /// The pad's origin, in the top layer.
    pub(crate) origin: Voxel,
    /// The sensor's line.
    pub(crate) span: Span,
    /// The sensor as a finding names it.
    pub(crate) named: String,
}

/// Where an actuator's signal leaves the circuit: the torch under the block that drives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Riser {
    /// The output of the netlist that drives the actuator.
    pub(crate) output: usize,
    /// The riser's top torch, in the top layer.
    pub(crate) top: Voxel,
    /// The actuator's line.
    pub(crate) span: Span,
    /// The actuator as a finding names it.
    pub(crate) named: String,
}

/// A scope's terminals and the surface over its reservation.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Coupled {
    pub(crate) surface: Surface,
    pub(crate) pads: Vec<Pad>,
    pub(crate) risers: Vec<Riser>,
}

/// One component as built.
struct Component<'a> {
    keyword: &'a str,
    /// Its lowest cell.
    cell: Cell,
    /// The `y=` of the `level` it stands under, 0 at the scope's top level.
    lift: u32,
    cells: Vec<Cell>,
    facing: Option<Face>,
    span: Span,
    named: String,
}

/// What the floor row holds under a cell of the row over it.
#[derive(Debug, Clone, Copy)]
enum Floor<'a> {
    Air,
    /// A block that passes power, or one the target cannot say of.
    Passes,
    /// A block that passes no power.
    Insulates(&'a BlockState),
}

/// A cell a sensor member holds, as what gives power reads it.
#[derive(Debug, Clone, Copy)]
struct SensorCell<'a> {
    keyword: &'a str,
    span: &'a Span,
    /// The netlist input its signal is, or `None` for a sensor no input reads.
    signal: Option<NetRef>,
}

/// What gives power in a built struct: each sensor member's cells by its keyword, any other cell
/// by its block, `registry` saying what the blocks around a dust are to the rules joining it.
struct Givers<'a> {
    array: &'a BlockArray,
    edition: Edition,
    registry: Option<&'a dyn TargetRegistry>,
    sensors: HashMap<Cell, SensorCell<'a>>,
}

impl<'a> Givers<'a> {
    fn of(
        array: &'a BlockArray,
        netlist: &EditionNetlistIr,
        resolved: &'a [ResolvedMember],
        candidates: &[&Member],
        registry: Option<&'a dyn TargetRegistry>,
    ) -> Self {
        let signal = |span: &Span| {
            let member = candidates.iter().find(|member| member.span == *span)?;
            let binding = member.binding.as_ref()?;
            let input = (netlist.inputs.iter()).position(|sensor| sensor.span == binding.span)?;
            Some(NetRef::Input(crate::saturating_index(input)))
        };
        let sensors = resolved
            .iter()
            .filter(|member| SENSOR_HOSTS.contains(&member.role.as_str()))
            .flat_map(|member| {
                let sensor = SensorCell {
                    keyword: member.role.as_str(),
                    span: &member.span,
                    signal: signal(&member.span),
                };
                (member.resolved_state.iter().flat_map(ResolvedBlock::cells))
                    .map(move |cell| (cell, sensor))
            })
            .collect();
        Self {
            array,
            edition: netlist.edition,
            registry,
            sensors,
        }
    }

    /// Where the block at `cell` sends power, or `None` when it gives none.
    fn spread(&self, cell: Cell) -> Option<Spread> {
        let state = state_at(self.array, cell)?;
        if let Some(sensor) = self.sensors.get(&cell) {
            return spread::of_sensor(sensor.keyword, state);
        }
        Some(match spread::of_block(self.edition, state)? {
            Giver::Settled(spread) => spread,
            Giver::Dust { dot } => {
                spread::of_dust(self.array, cell, self.edition, dot, self.registry)
            }
        })
    }
}

/// The terminals of `netlist` in `array`, the struct `members` lowered to, over a circuit `layers`
/// deep, with `registry` saying which blocks pass power and what the blocks around a dust are to
/// the rules joining it; a component that cannot reach the circuit is a finding.
pub(crate) fn couple(
    netlist: &EditionNetlistIr,
    members: &[Member],
    array: &BlockArray,
    resolved: &[ResolvedMember],
    layers: u32,
    scope: &str,
    registry: Option<&dyn TargetRegistry>,
) -> (Coupled, Vec<Diagnostic>) {
    let candidates = patch_candidates(members);
    let givers = Givers::of(array, netlist, resolved, &candidates, registry);
    let painted = painted(resolved, netlist.edition);
    let surface = surface(array, resolved, &givers, &painted);
    let top = i32::try_from(layers).unwrap_or(i32::MAX) - 1;
    let built: HashMap<(usize, usize), &ResolvedMember> = resolved
        .iter()
        .map(|member| ((member.span.start, member.span.end), member))
        .collect();
    let lifts = lifts(members);
    let floor = |cell: Cell| match state_at(array, cell) {
        None => Floor::Air,
        Some(state) if registry.and_then(|r| r.conducts(state)) == Some(false) => {
            Floor::Insulates(state)
        }
        Some(_) => Floor::Passes,
    };
    let passes = |cell: Cell| {
        state_at(array, cell).is_some_and(|state| {
            registry.and_then(|registry| registry.conducts(state)) == Some(true)
        })
    };
    let mut coupled = Coupled {
        surface,
        ..Coupled::default()
    };
    let mut diagnostics = Vec::new();

    for (input, sensor) in netlist.inputs.iter().enumerate() {
        if !has_sinks(netlist, NetRef::Input(crate::saturating_index(input))) {
            continue;
        }
        let Some(member) = candidates.iter().find(|member| {
            member
                .binding
                .as_ref()
                .is_some_and(|binding| binding.span == sensor.span)
        }) else {
            continue;
        };
        let Some(component) = component(member, &built, &lifts) else {
            continue;
        };
        match pad_for(&component, floor) {
            Ok((kind, (x, z))) => coupled.pads.push(Pad {
                input,
                kind,
                origin: Voxel::new(coord(x), top, coord(z)),
                span: component.span.clone(),
                named: component.named.clone(),
            }),
            Err(reason) => diagnostics.push(unreachable(&component, scope, &reason, resolved, &[])),
        }
    }

    for (output, actuator) in netlist.outputs.iter().enumerate() {
        let Some(host) = candidates.iter().find_map(|member| {
            member
                .written_fields()
                .any(|(_, value)| {
                    value.span == actuator.span && signal_named_by(&value.value).is_some()
                })
                .then(|| actuator_host(member, &candidates).ok())
                .flatten()
        }) else {
            continue;
        };
        let Some(component) = component(host, &built, &lifts) else {
            continue;
        };
        let shared = riser_for(&component, floor)
            .map_err(|reason| (reason, Vec::new()))
            .and_then(|column| unshared(&component, column, array, &painted))
            .and_then(|column| {
                let driver = netlist.outputs[output].driver;
                let outside = powered_outside(&component, driver, &givers, resolved, passes);
                if outside.is_empty() {
                    Ok(column)
                } else {
                    Err((
                        Unreachable::new(POWERED_OUTSIDE, FIX_POWERED_OUTSIDE),
                        outside,
                    ))
                }
            });
        match shared {
            Ok((x, z)) => coupled.risers.push(Riser {
                output,
                top: Voxel::new(coord(x), top, coord(z)),
                span: component.span.clone(),
                named: component.named.clone(),
            }),
            Err((reason, sharing)) => {
                diagnostics.push(unreachable(&component, scope, &reason, resolved, &sharing));
            }
        }
    }
    (coupled, diagnostics)
}

/// The riser column `(x, z)` of `component`, or why not and the members it would drive too, when
/// the block the riser powers, the actuator itself or the floor block of `array` under it, is or
/// touches another actuator, a block that power moves, a Tier 0 part or a raw member.
fn unshared<'a, 'b>(
    component: &Component<'_>,
    (x, z): (u32, u32),
    array: &'b BlockArray,
    painted: &HashMap<Cell, Paint<'a>>,
) -> Result<(u32, u32), (Unreachable<'b>, Vec<Sharing<'a>>)> {
    let under = (x, 0, z);
    let driven_under = painted
        .get(&under)
        .filter(|paint| paint.painter.moves() && !component.cells.contains(&under))
        .zip(state_at(array, under));
    let beside = [
        x.checked_sub(1).map(|x| (x, 0, z)),
        Some((x + 1, 0, z)),
        z.checked_sub(1).map(|z| (x, 0, z)),
        Some((x, 0, z + 1)),
        Some((x, 1, z)),
    ];
    let mut touched: Vec<&Span> = beside
        .into_iter()
        .flatten()
        .filter(|cell| !component.cells.contains(cell))
        .filter_map(|cell| painted.get(&cell))
        .filter(|paint| paint.painter.moves())
        .map(|paint| paint.span)
        .collect();
    touched.sort_by_key(|span| (span.start, span.end));
    touched.dedup();
    let beside_note = "the block that drives it touches this member, which it would power too";
    let Some((paint, block)) = driven_under else {
        if touched.is_empty() {
            return Ok((x, z));
        }
        let sharing = touched
            .into_iter()
            .map(|span| Sharing {
                span,
                note: beside_note.to_owned(),
            })
            .collect();
        return Err((
            Unreachable::new(
                "the block that drives it from under the floor would power what stands beside that block too",
                "move it, or what stands beside the block under it, so that no other actuator or block that power moves, and no Tier 0 part or raw member, touches that block",
            ),
            sharing,
        ));
    };
    let by_part = paint.by_keyword && paint.painter == Painter::Both;
    let beside = !touched.is_empty();
    let named = &component.named;
    let note = if touched.contains(&paint.span) {
        format!(
            "the floor block under {named} and a block beside it are laid here, and the riser would \
             drive them too"
        )
    } else {
        format!("the floor block under {named} is laid here, and the riser would drive it too")
    };
    let mut sharing = vec![Sharing {
        span: paint.span,
        note,
    }];
    sharing.extend(
        touched
            .into_iter()
            .filter(|span| *span != paint.span)
            .map(|span| Sharing {
                span,
                note: beside_note.to_owned(),
            }),
    );
    in_line_order(&mut sharing);
    let door = component.keyword == "door";
    let (fix, raised) = match (beside, by_part, door) {
        (true, _, _) => (FIX_DRIVEN_UNDER_AND_BESIDE, FIX_DRIVEN_UNDER_AND_BESIDE),
        (false, true, true) => (FIX_DOOR_OVER_PART, FIX_DOOR_OVER_PART),
        (false, true, false) => (FIX_OVER_PART, FIX_OVER_PART_RAISED),
        (false, false, true) => (FIX_DOOR_OVER_MOVED, FIX_DOOR_OVER_MOVED),
        (false, false, false) => (FIX_OVER_MOVED, FIX_OVER_MOVED_RAISED),
    };
    let why = Unreachable::driven_under(block, by_part, beside, fix, raised);
    Err((why, sharing))
}

const POWERED_OUTSIDE: &str =
    "a block outside the circuit gives it power as well, so it would not follow its signal alone";
const FIX_POWERED_OUTSIDE: &str = "move it, or what gives it power, so that no block that gives \
                                   power stands beside it or powers a block beside it, other \
                                   than a sensor whose signal drives it unchanged";

/// The members that lay a block giving `component` power from outside the circuit, beside it or
/// through a block beside it that `passes` power, each with its note; a sensor whose signal is
/// `driver`, the net that drives `component`, only gives it, earlier, the power the circuit gives.
fn powered_outside<'a>(
    component: &Component<'_>,
    driver: NetRef,
    givers: &Givers<'a>,
    resolved: &'a [ResolvedMember],
    passes: impl Fn(Cell) -> bool,
) -> Vec<Sharing<'a>> {
    let dims = givers.array.dims;
    let own = &component.cells;
    // A piston takes no power through its front.
    let front = (component.keyword == "piston")
        .then(|| step(component.cell, component.facing?, dims))
        .flatten();
    let enters = |from: Cell, to: Cell| own.contains(&to) && Some(from) != front;
    let mut near: Vec<Cell> = Vec::new();
    for &cell in own {
        for next in beside(cell, dims) {
            for source in beside(next, dims).into_iter().chain([next]) {
                if !own.contains(&source) && !near.contains(&source) {
                    near.push(source);
                }
            }
        }
    }
    let mut found: Vec<(&'a Span, bool)> = Vec::new();
    for source in near {
        let Some(spread) = givers.spread(source) else {
            continue;
        };
        let direct = toward(source, spread.gives, dims).any(|cell| enters(source, cell));
        let via_block = toward(source, spread.through, dims)
            .filter(|&block| passes(block))
            .any(|block| {
                beside(block, dims)
                    .into_iter()
                    .any(|cell| enters(block, cell))
            });
        if !direct && !via_block {
            continue;
        }
        let span = match givers.sensors.get(&source) {
            Some(sensor) if sensor.signal == Some(driver) => continue,
            Some(sensor) => sensor.span,
            None => {
                let laid = state_at(givers.array, source);
                let Some(span) = laid.and_then(|state| laid_by(resolved, state, source)) else {
                    continue;
                };
                span
            }
        };
        match found.iter_mut().find(|(seen, _)| *seen == span) {
            Some((_, seen_direct)) => *seen_direct |= direct,
            None => found.push((span, direct)),
        }
    }
    let named = &component.named;
    let mut sharing: Vec<Sharing<'a>> = found
        .into_iter()
        .map(|(span, direct)| Sharing {
            span,
            note: if direct {
                format!("a block laid here gives {named} power from outside the circuit")
            } else {
                format!(
                    "a block laid here powers a block beside {named}, which gives it power from \
                     outside the circuit"
                )
            },
        })
        .collect();
    in_line_order(&mut sharing);
    sharing
}

/// A member a refusal names besides its component, and the note at its line.
struct Sharing<'a> {
    span: &'a Span,
    note: String,
}

/// `sharing` sorted by where each member stands in the source.
fn in_line_order(sharing: &mut [Sharing<'_>]) {
    sharing.sort_by_key(|sharing| (sharing.span.start, sharing.span.end));
}

/// Whether anything reads `net`.
fn has_sinks(netlist: &EditionNetlistIr, net: NetRef) -> bool {
    netlist
        .cells
        .iter()
        .any(|cell| cell.drivers.iter().any(|driver| driver.net == net))
        || netlist.outputs.iter().any(|output| output.driver == net)
}

/// What paints each cell that a sensor, an actuator, a Tier 0 part or a raw member holds, and
/// each other cell of the base plane and the row over it that holds a block that power moves or
/// that gives power.
fn painted(resolved: &[ResolvedMember], edition: Edition) -> HashMap<Cell, Paint<'_>> {
    let mut by_cell = HashMap::new();
    let mut laid = HashMap::new();
    for member in resolved {
        let painter = Painter::of(&member.role);
        for block in &member.resolved_state {
            for cell in block.cells() {
                let span = &member.span;
                match painter {
                    Some(painter) => {
                        let paint = Paint {
                            painter,
                            by_keyword: true,
                            span,
                        };
                        by_cell.insert(cell, paint);
                    }
                    None if cell.1 < 2 => {
                        laid.insert(cell, (&block.state, span));
                    }
                    None => {}
                }
            }
        }
    }
    for (cell, (state, span)) in laid {
        if let Some(painter) = Painter::of_block(edition, state) {
            by_cell.entry(cell).or_insert(Paint {
                painter,
                by_keyword: false,
                span,
            });
        }
    }
    by_cell
}

fn surface(
    array: &BlockArray,
    resolved: &[ResolvedMember],
    givers: &Givers<'_>,
    painted: &HashMap<Cell, Paint<'_>>,
) -> Surface {
    let (width, depth) = (array.dims.x, array.dims.z);
    let mut columns = Vec::new();
    let mut powering = HashMap::new();
    for z in 0..depth {
        for x in 0..width {
            let cell = (x, 0, z);
            let overhead = match state_at(array, cell) {
                None => Overhead::Air,
                Some(state) if givers.spread(cell).is_some_and(Spread::powers_under) => {
                    let laid = match givers.sensors.get(&cell) {
                        Some(sensor) => Some((format!("`{}`", sensor.keyword), sensor.span)),
                        None => laid_by(resolved, state, cell)
                            .map(|span| (format!("`{}`", block_named(state)), span)),
                    };
                    if let Some((named, span)) = laid {
                        let block = PoweringBlock {
                            named,
                            span: span.clone(),
                        };
                        powering.insert((coord(x), coord(z)), block);
                    }
                    Overhead::Powering
                }
                Some(_) => Overhead::Block,
            };
            let plain = !painted.contains_key(&(x, 0, z));
            let beside = [
                x.checked_sub(1).map(|x| (x, 0, z)),
                Some((x + 1, 0, z)),
                z.checked_sub(1).map(|z| (x, 0, z)),
                Some((x, 0, z + 1)),
                Some((x, 1, z)),
            ];
            let mut signalling: Vec<(i32, i32)> = beside
                .into_iter()
                .flatten()
                .filter(|cell| {
                    painted
                        .get(cell)
                        .is_some_and(|paint| paint.painter.signals())
                })
                .map(|(x, _, z)| (coord(x), coord(z)))
                .collect();
            signalling.sort_unstable();
            signalling.dedup();
            columns.push(Column {
                overhead,
                plain,
                quiet: plain && signalling.is_empty(),
                heard: match signalling.as_slice() {
                    [one] => Some(*one),
                    _ => None,
                },
            });
        }
    }
    Surface {
        width,
        depth,
        columns,
        powering,
    }
}

/// The `y=` of the `level` each member under one of `members` stands under, by the member's line.
fn lifts(members: &[Member]) -> HashMap<(usize, usize), u32> {
    members
        .iter()
        .filter(|level| matches!(level.role, MemberRole::Level))
        .filter_map(|level| Some((level.nonneg_u32("y")?, &level.children.members)))
        .flat_map(|(lift, under)| {
            under
                .iter()
                .map(move |member| ((member.span.start, member.span.end), lift))
        })
        .collect()
}

fn component<'a>(
    member: &'a Member,
    built: &HashMap<(usize, usize), &'a ResolvedMember>,
    lifts: &HashMap<(usize, usize), u32>,
) -> Option<Component<'a>> {
    let line = (member.span.start, member.span.end);
    let resolved = built.get(&line)?;
    let cells: Vec<Cell> = resolved
        .resolved_state
        .iter()
        .flat_map(ResolvedBlock::cells)
        .collect();
    let cell = cells.iter().copied().min_by_key(|&(x, y, z)| (y, z, x))?;
    let facing = resolved
        .resolved_state
        .first()
        .and_then(|block| block.state.properties.get("facing"))
        .and_then(|name| Face::from_name(name));
    let keyword = member.role.keyword();
    let named = match &member.id {
        Some(id) => format!("the {keyword} `{}`", shown_text(id)),
        None => format!("the {keyword}"),
    };
    Some(Component {
        keyword,
        cell,
        lift: lifts.get(&line).copied().unwrap_or(0),
        cells,
        facing,
        span: member.span.clone(),
        named,
    })
}

/// Why a component cannot reach the circuit, and how to move it so it does.
struct Unreachable<'a> {
    reason: Reason<'a>,
    fix: &'static str,
    /// The fix for a component a `level` lifts, whose own `y=` cannot bring it down far enough.
    lifted: &'static str,
    /// The fix for a component `level y=1` stands in the row over the floor, which it can reach
    /// the circuit from.
    raised: &'static str,
}

/// Why a component cannot reach the circuit.
enum Reason<'a> {
    /// A reason worded the same for every component it holds of.
    Fixed(&'static str),
    /// The floor block `block` at `cell` under it passes no power.
    Insulated { block: &'a BlockState, cell: Cell },
    /// The floor block `block` under it is one that power moves, or with `by_part` one a Tier 0
    /// part or raw member lays, so the riser would drive it too, and with `beside` what stands
    /// beside it as well.
    DrivenUnder {
        block: &'a BlockState,
        by_part: bool,
        beside: bool,
    },
}

impl<'a> Unreachable<'a> {
    /// A refusal whose fix stays the same under a `level` unless `under_level` gives one.
    fn new(reason: &'static str, fix: &'static str) -> Self {
        Self {
            reason: Reason::Fixed(reason),
            fix,
            lifted: fix,
            raised: fix,
        }
    }

    /// This refusal with `lifted` as the fix for a component a `level` lifts.
    const fn under_level(self, lifted: &'static str) -> Self {
        Self {
            lifted,
            raised: lifted,
            ..self
        }
    }

    /// This refusal with `raised` as the fix for a component `level y=1` stands over the floor.
    const fn raised(self, raised: &'static str) -> Self {
        Self { raised, ..self }
    }

    /// The refusal of a component over `block`, the floor block at `cell`, which passes no power.
    const fn insulated(
        block: &'a BlockState,
        cell: Cell,
        fix: &'static str,
        raised: &'static str,
    ) -> Self {
        // Only a component at `y = 1` stands over the floor, so none a `level` lifts higher.
        Self {
            reason: Reason::Insulated { block, cell },
            fix,
            lifted: raised,
            raised,
        }
    }

    /// The refusal of an actuator over `block`, a floor block the riser would drive too.
    const fn driven_under(
        block: &'a BlockState,
        by_part: bool,
        beside: bool,
        fix: &'static str,
        raised: &'static str,
    ) -> Self {
        Self {
            reason: Reason::DrivenUnder {
                block,
                by_part,
                beside,
            },
            fix,
            lifted: raised,
            raised,
        }
    }
}

/// `block` as a finding names it: its id, then its states in brackets if it has any.
fn block_named(block: &BlockState) -> String {
    if block.properties.is_empty() {
        block.id.clone()
    } else {
        format!("{}[{}]", block.id, block.properties_text())
    }
}

/// The pad a sensor's signal enters by, and the column it stands in.
fn pad_for<'a>(
    sensor: &Component<'_>,
    floor: impl Fn(Cell) -> Floor<'a>,
) -> Result<(PadKind, (u32, u32)), Unreachable<'a>> {
    let (x, y, z) = sensor.cell;
    let under = (y == 1).then(|| floor((x, 0, z)));
    let on_floor = matches!(under, Some(Floor::Passes | Floor::Insulates(_)));
    let kind = match sensor.keyword {
        "pressure_plate" if y == 0 => PadKind::Block,
        "pressure_plate" if on_floor => PadKind::Dust,
        "pressure_plate" => {
            return Err(Unreachable::new(
                "a pressure plate reaches the layer under the floor from the floor row `y = 0`, or from `y = 1` standing on a block that passes power, which it powers whole",
                "set `y=0` on the plate, or `y=1` over a floor block that passes power",
            )
            .under_level(
                "move the plate out of the `level` to the scope's top level, and set `y=0` on it, or `y=1` over a floor block that passes power",
            )
            .raised(
                "stand the plate on a floor block that passes power, or move it out of the `level` to the scope's top level, and set `y=0` on it",
            ));
        }
        "lever" | "button" if y == 0 => PadKind::Dust,
        "lever" | "button" => {
            return Err(Unreachable::new(
                "a lever or button reaches the layer under the floor only from the floor row `y = 0`, the row over it",
                "set `y=0` on it",
            )
            .under_level(FIX_FLOOR_ROW_LIFTED));
        }
        "daylight" if y == 0 => PadKind::Repeater,
        "daylight" => {
            return Err(Unreachable::new(
                "a daylight detector reaches the layer under the floor only from the floor row `y = 0`, the row over it",
                "set `y=0` on it",
            )
            .under_level(FIX_FLOOR_ROW_LIFTED));
        }
        "observer" if sensor.facing == Some(Face::Up) && (y == 0 || on_floor) => PadKind::Observer,
        _ => {
            // spec/redstone "Place-and-route": each fix names only what the line gets wrong.
            let looks_up = sensor.facing == Some(Face::Up);
            let raised = match under {
                Some(Floor::Passes) => "write `facing=up` on the observer",
                Some(Floor::Insulates(_)) => {
                    "write `facing=up` on the observer, and build the floor under it of a block that passes power, such as `@stone`, or move it out of the `level` to the scope's top level, and set `y=0` on it"
                }
                _ if looks_up => {
                    "stand the observer on a floor block that passes power, or move it out of the `level` to the scope's top level, and set `y=0` on it"
                }
                _ => {
                    "write `facing=up` on the observer, and stand it on a floor block that passes power, or move it out of the `level` to the scope's top level, and set `y=0` on it"
                }
            };
            let fix = match under {
                Some(Floor::Passes) => "write `facing=up` on the observer",
                _ if y == 0 => "write `facing=up` on the observer",
                Some(Floor::Insulates(_)) => {
                    "write `facing=up` on the observer, and set `y=0` on it, or build the floor under it of a block that passes power, such as `@stone`"
                }
                Some(Floor::Air) if looks_up => {
                    "set `y=0` on it, or stand it on a floor block that passes power"
                }
                Some(Floor::Air) => {
                    "write `facing=up` on the observer, and set `y=0` on it, or stand it on a floor block that passes power"
                }
                None if looks_up => {
                    "set `y=0` on it, or `y=1` over a floor block that passes power"
                }
                None => {
                    "write `facing=up` on the observer, and set `y=0`, or `y=1` over a floor block that passes power"
                }
            };
            let lifted = if looks_up {
                "move it out of the `level` to the scope's top level, and set `y=0` on it, or `y=1` over a floor block that passes power"
            } else {
                "write `facing=up` on the observer, move it out of the `level` to the scope's top level, and set `y=0` on it, or `y=1` over a floor block that passes power"
            };
            return Err(Unreachable::new(
                "an observer reaches the layer under the floor only looking up, so that its back powers the cell under it, from the floor row `y = 0` or from `y = 1` over a block that passes power",
                fix,
            )
            .under_level(lifted)
            .raised(raised));
        }
    };
    if let Some(Floor::Insulates(block)) = under {
        return Err(Unreachable::insulated(
            block,
            (x, 0, z),
            FIX_OVER_INSULATOR,
            FIX_OVER_INSULATOR_RAISED,
        ));
    }
    Ok((kind, (x, z)))
}

/// The fix of a lever, button or daylight detector a `level` lifts off the floor row.
const FIX_FLOOR_ROW_LIFTED: &str =
    "move it out of the `level` to the scope's top level, and set `y=0` on it";

/// The fix of a component met over a floor block that passes no power, but for a door.
const FIX_OVER_INSULATOR: &str =
    "set `y=0` on it, or build the floor under it of a block that passes power, such as `@stone`";

/// [`FIX_OVER_INSULATOR`] for a component `level y=1` stands over the floor.
const FIX_OVER_INSULATOR_RAISED: &str = "build the floor under it of a block that passes power, such as `@stone`, or move it out of the `level` to the scope's top level, and set `y=0` on it";

/// The fix of any actuator but a door over a floor block that power moves.
const FIX_OVER_MOVED: &str = "set `y=0` on it, or build the floor under it of a block that passes power and that power does not move, such as `@stone`";

/// [`FIX_OVER_MOVED`] for an actuator `level y=1` stands over the floor.
const FIX_OVER_MOVED_RAISED: &str = "build the floor under it of a block that passes power and that power does not move, such as `@stone`, or move it out of the `level` to the scope's top level, and set `y=0` on it";

/// [`FIX_OVER_MOVED`] for a door, which has no `y=` to set.
const FIX_DOOR_OVER_MOVED: &str = "build the floor under the door of a block that passes power and that power does not move, such as `@stone`";

/// The fix of any actuator but a door over a floor block a Tier 0 part or raw member lays.
const FIX_OVER_PART: &str = "set `y=0` on it, or lay the floor under it with a member that is no Tier 0 part or raw member, such as a `fill` of `@stone`";

/// [`FIX_OVER_PART`] for an actuator `level y=1` stands over the floor.
const FIX_OVER_PART_RAISED: &str = "lay the floor under it with a member that is no Tier 0 part or raw member, such as a `fill` of `@stone`, or move it out of the `level` to the scope's top level, and set `y=0` on it";

/// [`FIX_OVER_PART`] for a door, which has no `y=` to set.
const FIX_DOOR_OVER_PART: &str = "lay the floor under the door with a member that is no Tier 0 part or raw member, such as a `fill` of `@stone`";

/// The fix of an actuator over a floor block the riser would drive too, beside which stands more
/// it would drive.
const FIX_DRIVEN_UNDER_AND_BESIDE: &str = "move it, or rebuild the floor block under it and what stands beside that block, so that no other actuator or block that power moves, and no Tier 0 part or raw member, is that block or touches it";

/// The column of the block, or the actuator itself, that the riser's top torch powers.
fn riser_for<'a>(
    actuator: &Component<'_>,
    floor: impl Fn(Cell) -> Floor<'a>,
) -> Result<(u32, u32), Unreachable<'a>> {
    let (x, y, z) = actuator.cell;
    if actuator.keyword == "piston" && actuator.facing == Some(Face::Down) {
        return Err(Unreachable::new(
            "a piston looking down would push into the torch that drives it from under the floor",
            "turn the piston with another `facing=`",
        ));
    }
    let under = (y == 1).then(|| floor((x, 0, z)));
    let on_floor = matches!(under, Some(Floor::Passes | Floor::Insulates(_)));
    let door = actuator.keyword == "door";
    if door && !on_floor {
        return Err(Unreachable::new(
            "a door is driven through the block under its lower half, so it must stand at `y = 1` over a floor block that passes power",
            "stand the door on a floor block that passes power",
        )
        .under_level(
            "move the door out of the `level` to the scope's top level, and stand it on a floor block that passes power",
        ));
    }
    if !door && y != 0 && !on_floor {
        return Err(Unreachable::new(
            "an actuator is driven from the layer under the floor, so it must stand in the floor row `y = 0`, or at `y = 1` over a floor block that passes power",
            "set `y=0` on it, or `y=1` over a floor block that passes power",
        )
        .under_level(
            "move it out of the `level` to the scope's top level, and set `y=0` on it, or `y=1` over a floor block that passes power",
        )
        .raised(
            "stand it on a floor block that passes power, or move it out of the `level` to the scope's top level, and set `y=0` on it",
        ));
    }
    if let Some(Floor::Insulates(block)) = under {
        // A door a `level` lifts never stands over the floor, so its fix needs no raised form.
        let (fix, raised) = if door {
            let fix =
                "build the floor under the door of a block that passes power, such as `@stone`";
            (fix, fix)
        } else {
            (FIX_OVER_INSULATOR, FIX_OVER_INSULATOR_RAISED)
        };
        return Err(Unreachable::insulated(block, (x, 0, z), fix, raised));
    }
    Ok((x, z))
}

/// `component`'s refusal, with a note at the member of `resolved` that lays a floor block under it
/// that passes no power, and each note of `sharing` at its member.
fn unreachable(
    component: &Component<'_>,
    scope: &str,
    why: &Unreachable<'_>,
    resolved: &[ResolvedMember],
    sharing: &[Sharing<'_>],
) -> Diagnostic {
    let reason = match why.reason {
        Reason::Fixed(reason) => reason.to_owned(),
        Reason::Insulated { block, .. } => format!(
            "the floor block under it, `{}`, passes no power between it and the layer under the \
             floor",
            block_named(block),
        ),
        Reason::DrivenUnder {
            block,
            by_part,
            beside,
        } => format!(
            "the floor block under it, `{}`, is one {}, so the riser that drives it would drive \
             that block{} too",
            block_named(block),
            if by_part {
                "a Tier 0 part or raw member lays"
            } else {
                "that power moves"
            },
            if beside {
                " and what stands beside that block"
            } else {
                ""
            },
        ),
    };
    let (at, fix) = match (component.cell.1, component.lift) {
        (y, 0) => (format!("at y={y}"), why.fix),
        (1, lift) => (format!("at y=1, under `level y={lift}`,"), why.raised),
        (y, lift) => (format!("at y={y}, under `level y={lift}`,"), why.lifted),
    };
    let mut diagnostic = Diagnostic::new(
        DiagnosticCode::RouteUnreachableComponent,
        component.span.clone(),
        format!(
            "{scope} {named} {at} cannot reach the circuit under the floor: {reason}",
            named = component.named,
        ),
    );
    if let Reason::Insulated { block, cell } = why.reason
        && let Some(layer) = laid_by(resolved, block, cell)
    {
        diagnostic = diagnostic.with_note(
            layer.clone(),
            format!(
                "the `{}` under {} is laid here",
                block_named(block),
                component.named
            ),
        );
    }
    sharing
        .iter()
        .fold(diagnostic, |diagnostic, sharing| {
            diagnostic.with_note(sharing.span.clone(), sharing.note.clone())
        })
        .with_footer(format!("Fix: {fix}"))
}

/// The line of the last member of `resolved` that lays `block` at `cell`.
fn laid_by<'a>(resolved: &'a [ResolvedMember], block: &BlockState, cell: Cell) -> Option<&'a Span> {
    resolved
        .iter()
        .rev()
        .find(|member| {
            member
                .resolved_state
                .iter()
                .any(|laid| laid.state == *block && laid.cells().any(|at| at == cell))
        })
        .map(|member| &member.span)
}

fn coord(value: u32) -> i32 {
    i32::try_from(value).unwrap_or(i32::MAX)
}

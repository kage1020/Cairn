//! `spec/redstone` "Edition differences": the components of a built struct that read one another
//! through a block update, a dependence on update order that no cell of the library absorbs.

use std::collections::{HashMap, HashSet};

use cairn_lang_core::Edition;
use cairn_lang_core::block_array::{
    BlockArray, BlockArrayIr, Dims, Face, ResolvedBlock, ResolvedMember, TargetRegistry,
};
use cairn_lang_core::error::Span;
use cairn_lang_core::ids::shown_text;
use cairn_lang_core::intent::{Actuator, IntentModule, Member, SENSOR_HOSTS};

use crate::diagnostic::{Diagnostic, DiagnosticCode};
use crate::edition_netlist_ir::ScopedEditionNetlistIr;
use crate::givers::Givers;
use crate::logic_ir::ScopeKind;
use crate::spread::{Cell, state_at, step};
use crate::synth::{actuator_host, patch_candidates, prose_list, signal_named_by};

/// An `E_NO_PORTABLE_IMPL` for each component of `built` whose behaviour on the edition of
/// `netlist` depends on block-update order: an observer reading back an actuator the circuit
/// drives, and on Java a driven piston or dispenser that a block outside the circuit powers
/// through the cell above it, `registry` saying which blocks pass that power on.
#[must_use]
pub fn verify_portable(
    netlist: &ScopedEditionNetlistIr,
    module: &IntentModule,
    built: &BlockArrayIr,
    registry: Option<&dyn TargetRegistry>,
) -> Vec<Diagnostic> {
    // Nothing is driven where no scope has a netlist.
    let Some(edition) = netlist.scopes.first().map(|scope| scope.ir.edition) else {
        return Vec::new();
    };
    let lines = DeclaredLines::of(module, netlist);
    let mut diagnostics: Vec<Diagnostic> = Vec::new();
    let mut seen: HashSet<(usize, usize)> = HashSet::new();
    for (key, members) in &built.members {
        let Some(array) = built.structures.get(key) else {
            continue;
        };
        let body = Body::of(members, array, &lines, edition, registry);
        for diagnostic in body.findings(edition) {
            if seen.insert((diagnostic.span.start, diagnostic.span.end)) {
                diagnostics.push(diagnostic);
            }
        }
    }
    diagnostics.sort_by_key(|d| (d.span.start, d.span.end));
    diagnostics
}

/// Every member line of the module, by span, with the scope that declares it and the actuators
/// the module's bindings drive.
struct DeclaredLines<'a> {
    members: HashMap<(usize, usize), (&'a Member, String)>,
    /// Each driven actuator, by span, with what drives it.
    driven: HashMap<(usize, usize), Drive>,
}

/// What drives an actuator.
struct Drive {
    signal: String,
    /// Where the signal is bound to the actuator.
    bound: Span,
    /// Where the sensor whose signal reaches the actuator unchanged is bound, if one's does.
    sensor: Option<Span>,
}

impl<'a> DeclaredLines<'a> {
    fn of(module: &'a IntentModule, netlist: &ScopedEditionNetlistIr) -> Self {
        let mut lines = Self {
            members: HashMap::new(),
            driven: HashMap::new(),
        };
        let bodies = module
            .structs
            .iter()
            .map(|s| (ScopeKind::Struct, &s.name, &s.members))
            .chain(
                module
                    .defs
                    .iter()
                    .map(|d| (ScopeKind::Def, &d.name, &d.members)),
            );
        for (kind, name, members) in bodies {
            let scope = format!("{}={name}:", kind.label());
            let candidates = patch_candidates(members);
            for member in &candidates {
                lines
                    .members
                    .insert(key_of(&member.span), (*member, scope.clone()));
                for (key, value) in member.written_fields() {
                    let drives = member.role.actuator().map(Actuator::key) == Some(key);
                    let Some(signal) = signal_named_by(&value.value).filter(|_| drives) else {
                        continue;
                    };
                    if let Ok(host) = actuator_host(member, &candidates) {
                        lines
                            .driven
                            .entry(key_of(&host.span))
                            .or_insert_with(|| Drive {
                                signal: signal.to_string(),
                                bound: value.span.clone(),
                                sensor: (netlist.scopes.iter())
                                    .find_map(|scope| scope.ir.sensor_driving(&value.span))
                                    .map(|sensor| sensor.span.clone()),
                            });
                    }
                }
            }
        }
        lines
    }
}

fn key_of(span: &Span) -> (usize, usize) {
    (span.start, span.end)
}

/// One sensor or actuator as built: its line, the cells it holds and the way it was turned.
struct Component<'a> {
    member: &'a Member,
    scope: &'a str,
    cells: Vec<Cell>,
    facing: Option<Face>,
    /// What drives it, for an actuator a binding drives.
    driven_by: Option<&'a Drive>,
}

impl Component<'_> {
    fn keyword(&self) -> &str {
        self.member.role.keyword()
    }

    fn cell(&self) -> Option<Cell> {
        self.cells.first().copied()
    }

    /// What this component is called in a finding: its keyword and its `id=`, if it has one.
    fn named(&self) -> String {
        match &self.member.id {
            Some(id) => format!("the {} `{}`", self.keyword(), shown_text(id)),
            None => format!("the {}", self.keyword()),
        }
    }
}

/// One built body's components and the array they stand in.
struct Body<'a> {
    components: Vec<Component<'a>>,
    givers: Givers<'a>,
    array: &'a BlockArray,
    registry: Option<&'a dyn TargetRegistry>,
}

impl<'a> Body<'a> {
    fn of(
        members: &'a [ResolvedMember],
        array: &'a BlockArray,
        lines: &'a DeclaredLines<'_>,
        edition: Edition,
        registry: Option<&'a dyn TargetRegistry>,
    ) -> Self {
        let components = members
            .iter()
            .filter_map(|resolved| {
                let (member, scope) = lines.members.get(&key_of(&resolved.span))?;
                let keyword = member.role.keyword();
                if member.role.actuator().is_none() && !SENSOR_HOSTS.contains(&keyword) {
                    return None;
                }
                let first = resolved.resolved_state.first()?;
                Some(Component {
                    member,
                    scope,
                    cells: resolved
                        .resolved_state
                        .iter()
                        .flat_map(ResolvedBlock::cells)
                        .collect(),
                    facing: first
                        .state
                        .properties
                        .get("facing")
                        .map(String::as_str)
                        .and_then(Face::from_name),
                    driven_by: lines.driven.get(&key_of(&member.span)),
                })
            })
            .collect();
        Self {
            components,
            givers: Givers::of(array, members, edition, registry),
            array,
            registry,
        }
    }

    fn findings(&self, edition: Edition) -> Vec<Diagnostic> {
        let mut found: Vec<Diagnostic> = self
            .components
            .iter()
            .filter_map(|observer| self.read_back(observer))
            .collect();
        if edition == Edition::Java {
            found.extend(
                self.components
                    .iter()
                    .filter_map(|actuator| self.quasi_connected(actuator)),
            );
        }
        found
    }

    /// The observer `observer`'s finding when it watches an actuator the circuit drives, or the
    /// cell a driven piston's head moves into.
    fn read_back(&self, observer: &Component<'_>) -> Option<Diagnostic> {
        let senses = observer.member.selector.is_none()
            && observer
                .member
                .binding
                .as_ref()
                .is_some_and(|binding| signal_named_by(binding).is_some());
        if observer.keyword() != "observer" || !senses {
            return None;
        }
        let watched = step(observer.cell()?, observer.facing?, self.array.dims)?;
        let (actuator, target) = self.components.iter().find_map(|actuator| {
            if actuator.driven_by.is_none() {
                None
            } else if actuator.cells.contains(&watched) {
                Some((
                    actuator,
                    format!("{}, which the circuit drives", actuator.named()),
                ))
            } else {
                (head_cell(actuator, self.array.dims) == Some(watched)).then(|| {
                    let head = format!("the cell {}'s head moves into", actuator.named());
                    (
                        actuator,
                        format!("{head}, and the circuit drives that piston"),
                    )
                })
            }
        })?;
        let Drive { signal, bound, .. } = actuator.driven_by?;
        Some(
            Diagnostic::new(
                DiagnosticCode::NoPortableImpl,
                observer.member.span.clone(),
                format!(
                    "{} this observer watches {target}, so its signal is the circuit's own \
                     change read back through a block update: this circuit requires update-order \
                     (BUD) semantics",
                    observer.scope,
                ),
            )
            .with_note(
                bound.clone(),
                format!("{} is driven by {signal} here", actuator.named()),
            )
            .with_footer(format!(
                "Fix: redesign the logic to be order-independent: an observer pulses on each \
                 change, as `edge_rising({signal}) or edge_falling({signal})` does in `logic`; \
                 or build the observer by hand as a raw member"
            )),
        )
    }

    /// The driven piston or dispenser `actuator`'s finding when a block outside the circuit powers
    /// the cell above it and not the actuator itself.
    fn quasi_connected(&self, actuator: &Component<'_>) -> Option<Diagnostic> {
        let sources = self.powering_over(actuator);
        if sources.is_empty() {
            return None;
        }
        let named = actuator.named();
        let mut distinct: Vec<String> = Vec::new();
        for (_, source) in &sources {
            if !distinct.contains(source) {
                distinct.push(source.clone());
            }
        }
        let listed = prose_list(&distinct);
        let found = Diagnostic::new(
            DiagnosticCode::NoPortableImpl,
            actuator.member.span.clone(),
            format!(
                "{} on java, {named} also takes power from {listed} through the cell above it, \
                 and acts on it only once a block update reaches it: this circuit requires \
                 update-order (quasi-connectivity) semantics",
                actuator.scope,
            ),
        );
        let found = sources.iter().fold(found, |found, (span, source)| {
            found.with_note(
                (*span).clone(),
                format!("{source} powers the cell above {named} from here"),
            )
        });
        Some(
            found
                .with_footer(
                    "bedrock has no quasi-connectivity, so this is no dependence on order there",
                )
                .with_footer(format!(
                    "Fix: move {listed} so that no block that gives power, and no block it powers \
                     through, stands beside the cell above {named}, or redesign the logic to be \
                     order-independent; or build it by hand as raw members under an `@edition \
                     java` guard"
                )),
        )
    }

    /// The members that lay a block powering the cell above `actuator`, a driven piston or
    /// dispenser, and not the actuator itself, each by its line and what a finding calls it, but
    /// the sensor whose signal drives the actuator unchanged.
    fn powering_over(&self, actuator: &Component<'_>) -> Vec<(&'a Span, String)> {
        let quasi = matches!(actuator.keyword(), "piston" | "dispenser");
        let (Some(drive), Some(at)) = (actuator.driven_by.filter(|_| quasi), actuator.cell())
        else {
            return Vec::new();
        };
        let Some(above) = step(at, Face::Up, self.array.dims) else {
            return Vec::new();
        };
        // A piston takes no power through its front; a dispenser takes it through every face.
        let front = head_cell(actuator, self.array.dims);
        let over = |_: Cell, to: Cell| to == above;
        let into = |from: Cell, to: Cell| to == at && Some(from) != front;
        let passes = |cell: Cell| self.conducts(cell);
        // Coupling refuses power it knows reaches the actuator, so only that is left to it.
        let surely = |cell: Cell| self.says_conducts(cell) == Some(true);
        let mut sources: Vec<(&'a Span, String)> = Vec::new();
        for source in self.givers.near(&[above]) {
            if self.givers.reach(source, over, passes).is_none()
                || self.givers.reach(source, into, surely).is_some()
            {
                continue;
            }
            let (Some(span), Some(state)) =
                (self.givers.laid_by(source), state_at(self.array, source))
            else {
                continue;
            };
            let sensor = (self.components.iter()).find(|sensor| sensor.member.span == *span);
            let drives = sensor
                .and_then(|sensor| sensor.member.binding.as_ref())
                .is_some_and(|tail| Some(&tail.span) == drive.sensor.as_ref());
            if !drives && sources.iter().all(|(seen, _)| *seen != span) {
                let named =
                    sensor.map_or_else(|| format!("the block `{}`", state.id), Component::named);
                sources.push((span, named));
            }
        }
        sources.sort_by_key(|(span, _)| key_of(span));
        sources
    }

    /// Whether the block at `cell` passes on the power it is given, as the registry says, or where
    /// it cannot say, any block but air, a sensor, a piston and a door.
    fn conducts(&self, cell: Cell) -> bool {
        if state_at(self.array, cell).is_none() {
            return false;
        }
        self.says_conducts(cell).unwrap_or_else(|| {
            !self.components.iter().any(|component| {
                component.cells.contains(&cell)
                    && !matches!(component.keyword(), "lamp" | "dispenser")
            })
        })
    }

    /// Whether the registry says the block at `cell` passes on the power it is given; `None` where
    /// it cannot say or no block stands.
    fn says_conducts(&self, cell: Cell) -> Option<bool> {
        self.registry?.conducts(state_at(self.array, cell)?)
    }
}

/// The cell `actuator`'s head moves into, if it is a piston.
fn head_cell(actuator: &Component<'_>, dims: Dims) -> Option<Cell> {
    if actuator.keyword() != "piston" {
        return None;
    }
    step(actuator.cell()?, actuator.facing?, dims)
}

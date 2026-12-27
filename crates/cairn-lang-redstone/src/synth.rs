//! Intent IR → Logic IR lowering: sensor and actuator bindings become ports and each `logic` line a
//! DAG of gates, one gate shared by every line that builds it. A scope with an error is left out,
//! and each root cause is reported once.

use std::collections::{HashMap, HashSet};

use crate::diagnostic::{Diagnostic, DiagnosticCode, latency_text};
use crate::logic_ir::{
    GateKind, GateNode, InputPort, LogicIr, OutputPort, ScopeKind, ScopedLogicIr,
    ScopedLogicIrEntry, SignalRef,
};
use crate::saturating_index;
use cairn_lang_core::ast::{DottedRef, Expr, NamedOperand, SIGNAL_HEAD, Value, ValueKind};
use cairn_lang_core::check::Severity;
use cairn_lang_core::error::Span;
use cairn_lang_core::ids::shown_text;
use cairn_lang_core::intent::{
    AssertIr, DefIr, IntentModule, LogicBinding, Member, MemberBody, MemberRole, PatchTargetError,
    SiteIr, StructIr, ValueWithSpan, actuator_patch_target,
};
use cairn_lang_core::logic_library::{CallSignature, LogicPrimitive, Notation, StageCount};
use cairn_lang_core::suggest::{did_you_mean, nearest_match};

/// The components a signal drives, each with the key its line reads it from.
pub use cairn_lang_core::intent::Actuator;

/// The component keywords that may carry a `->` sensor tail.
pub use cairn_lang_core::intent::SENSOR_HOSTS;

/// The per-scope Logic IR and every diagnostic of the module.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SynthOutput {
    /// Per-scope Logic IR, without the scopes that hit an error.
    pub scoped: ScopedLogicIr,
    /// Every finding, errors and warnings, in source order.
    pub diagnostics: Vec<Diagnostic>,
}

/// Lowers an [`IntentModule`] to a [`SynthOutput`], one [`LogicIr`] per scope with redstone in it.
/// Expects `cairn_lang_core::check` to have passed.
pub fn synthesize(module: &IntentModule) -> SynthOutput {
    let mut scopes: Vec<ModuleScope<'_>> =
        Vec::with_capacity(module.structs.len() + module.defs.len() + module.sites.len());
    scopes.extend(module.structs.iter().map(ModuleScope::Struct));
    scopes.extend(module.defs.iter().map(ModuleScope::Def));
    scopes.extend(module.sites.iter().map(ModuleScope::Site));
    scopes.sort_by_key(ModuleScope::span);

    let mut out = SynthOutput::default();
    for scope in scopes {
        scope.lower(&mut out);
    }
    out
}

/// One top-level scope of a module, of any kind.
enum ModuleScope<'a> {
    Struct(&'a StructIr),
    Def(&'a DefIr),
    Site(&'a SiteIr),
}

impl ModuleScope<'_> {
    /// Byte range of the scope's block, the sort key.
    fn span(&self) -> (usize, usize) {
        match self {
            Self::Struct(struct_ir) => (struct_ir.span.start, struct_ir.span.end),
            Self::Def(def_ir) => (def_ir.span.start, def_ir.span.end),
            Self::Site(site_ir) => (site_ir.span.start, site_ir.span.end),
        }
    }

    /// Collects the scope's body and finishes it into `out`.
    fn lower(&self, out: &mut SynthOutput) {
        let (kind, name, members, logic, asserts) = match self {
            Self::Struct(struct_ir) => (
                ScopeKind::Struct,
                &struct_ir.name,
                &struct_ir.members,
                &struct_ir.logic,
                &struct_ir.asserts,
            ),
            Self::Def(def_ir) => (
                ScopeKind::Def,
                &def_ir.name,
                &def_ir.members,
                &def_ir.logic,
                &def_ir.asserts,
            ),
            Self::Site(site_ir) => (
                ScopeKind::Site,
                &site_ir.name,
                &site_ir.placements,
                &site_ir.logic,
                &site_ir.asserts,
            ),
        };
        let scope = ScopeRef { kind, name };
        let mut collected = ScopeCollected::default();
        let candidates = patch_candidates(members);
        collect_body(members, logic, asserts, &candidates, scope, &mut collected);
        finish_scope(scope, collected, out);
    }
}

impl ScopeCollected<'_> {
    /// Whether the finish step has anything to do; destructured, so a new field must be added here.
    fn has_work(&self) -> bool {
        let Self {
            sensors,
            actuators,
            bindings,
            asserts,
            diagnostics,
            refused_drivers,
            refused_consumers,
        } = self;
        !(sensors.is_empty()
            && actuators.is_empty()
            && bindings.is_empty()
            && asserts.is_empty()
            && diagnostics.is_empty()
            && refused_drivers.is_empty()
            && refused_consumers.is_empty())
    }
}

/// One scope's bindings as collected, before [`finish_scope`] decides whether they become an IR.
#[derive(Debug, Default)]
struct ScopeCollected<'a> {
    /// Findings raised while walking the body, where a binding's host is still known.
    diagnostics: Vec<Diagnostic>,
    /// `assert` properties, in source order.
    asserts: Vec<&'a AssertIr>,
    /// Signals a refused binding would have driven, so a reference to one is not reported unbound.
    refused_drivers: HashSet<DottedRef>,
    /// Signals a refused binding would have consumed, which the unused-signal audit counts as read.
    refused_consumers: HashSet<DottedRef>,
    /// Sensors, in source order.
    sensors: Vec<PendingSensor>,
    /// Accepted actuator bindings, each filed under the component it drives.
    actuators: Vec<BoundActuator<'a>>,
    /// `logic sig.X = <expr>` lines, in source order.
    bindings: Vec<PendingBinding<'a>>,
}

#[derive(Debug)]
struct PendingSensor {
    name: DottedRef,
    span: Span,
}

/// One accepted actuator binding, filed under the component it drives.
#[derive(Debug)]
struct BoundActuator<'a> {
    /// The member the binding drives: itself, or the actuator a patch picks.
    host: &'a Member,
    key: &'a str,
    driver_name: &'a DottedRef,
    span: Span,
}

#[derive(Debug)]
struct PendingBinding<'a> {
    lhs: &'a DottedRef,
    rhs: &'a Expr,
    span: Span,
}

fn collect_body<'a>(
    members: &'a [Member],
    logic: &'a [LogicBinding],
    asserts: &'a [AssertIr],
    candidates: &[&'a Member],
    scope: ScopeRef<'_>,
    out: &mut ScopeCollected<'a>,
) {
    for m in members {
        collect_member(m, candidates, scope, out);
    }
    for b in logic {
        collect_binding(b, scope, out);
    }
    // Nested `logic` lines are reached before the scope's own; sorting restores source order.
    out.bindings.sort_by_key(|b| (b.span.start, b.span.end));
    // Sorted so an unbound name is reported at its first `assert` in the file.
    out.asserts.extend(asserts);
    out.asserts.sort_by_key(|a| (a.span().start, a.span().end));
}

fn collect_member<'a>(
    m: &'a Member,
    candidates: &[&'a Member],
    scope: ScopeRef<'_>,
    out: &mut ScopeCollected<'a>,
) {
    // An unknown keyword is `check`'s to report; its bindings are only recorded as refused.
    let unknown_keyword = matches!(m.role, MemberRole::Other(_));

    // The host is asked before the value: no edit to the value makes `walls` carry a tail.
    if let Some(binding) = &m.binding {
        let named = signal_named_by(binding);
        if unknown_keyword || !SENSOR_HOSTS.contains(&m.role.keyword()) || m.selector.is_some() {
            // `check` reports this tail; only its driver is recorded here.
            if let Some(dr) = named {
                out.refused_drivers.insert(dr.clone());
            }
        } else if let Some(dr) = named {
            out.sensors.push(PendingSensor {
                name: dr.clone(),
                span: binding.span.clone(),
            });
        } else {
            out.diagnostics
                .push(diag_tail_names_no_signal(m, binding, scope));
        }
    }

    for (key, vspan) in m.written_fields() {
        let named = signal_named_by(&vspan.value);
        let Some(claim) = binding_claim(key, named) else {
            continue;
        };
        match claim {
            BindingClaim::UnreadKey => {
                if !unknown_keyword {
                    out.diagnostics
                        .push(diag_unknown_binding_key(m, key, vspan, scope));
                }
            }
            BindingClaim::Actuator(actuator) => {
                if unknown_keyword || m.role.actuator() != Some(actuator) {
                    if !unknown_keyword {
                        out.diagnostics.push(diag_misplaced_actuator(
                            m,
                            key,
                            actuator.keyword(),
                            vspan,
                            scope,
                        ));
                    }
                } else if let Some(dr) = named {
                    if accept_actuator(m, key, dr, vspan, candidates, scope, out) {
                        continue;
                    }
                } else {
                    out.diagnostics
                        .push(diag_argument_names_no_signal(m, key, vspan, scope));
                }
            }
        }
        if let Some(dr) = named {
            out.refused_consumers.insert(dr.clone());
        }
    }

    // The `[selector]` is never a binding site (`spec/redstone` "Signal binding").
    for (key, vspan) in m.selector.iter().flatten() {
        let named = signal_named_by(&vspan.value);
        let Some(claim) = binding_claim(key, named) else {
            continue;
        };
        if !unknown_keyword {
            // Report the fault that moving the pair out of the brackets would not fix.
            out.diagnostics.push(match claim {
                BindingClaim::Actuator(actuator) if m.role.actuator() == Some(actuator) => {
                    diag_binding_inside_selector(m, key, vspan, scope)
                }
                BindingClaim::Actuator(actuator) => {
                    diag_misplaced_actuator(m, key, actuator.keyword(), vspan, scope)
                }
                BindingClaim::UnreadKey => diag_unknown_binding_key(m, key, vspan, scope),
            });
        }
        if let Some(dr) = named {
            out.refused_consumers.insert(dr.clone());
        }
    }

    let MemberBody {
        members: children,
        logic,
        asserts,
    } = &m.children;
    for child in children {
        collect_member(child, candidates, scope, out);
    }
    for b in logic {
        collect_binding(b, scope, out);
    }
    out.asserts.extend(asserts);
}

/// Registers a well-formed actuator binding on the component it drives, or refuses it with `false`.
/// Of two bindings on one component, the one on its own line is kept.
fn accept_actuator<'a>(
    m: &'a Member,
    key: &'a str,
    driver: &'a DottedRef,
    vspan: &ValueWithSpan,
    candidates: &[&'a Member],
    scope: ScopeRef<'_>,
    out: &mut ScopeCollected<'a>,
) -> bool {
    let host = match actuator_host(m, candidates) {
        Ok(host) => host,
        Err(reason) => {
            out.diagnostics
                .push(diag_unresolved_patch(m, key, &reason, vspan, scope));
            return false;
        }
    };
    let incoming = BoundActuator {
        host,
        key,
        driver_name: driver,
        span: vspan.span.clone(),
    };
    let Some(slot) = out
        .actuators
        .iter_mut()
        .find(|b| std::ptr::eq(b.host, host) && b.key == key)
    else {
        out.actuators.push(incoming);
        return true;
    };
    // A duplicate always involves a patch; the other line is the component's own.
    let declares = std::ptr::eq(m, host);
    let refused = if declares {
        std::mem::replace(slot, incoming)
    } else {
        incoming
    };
    out.diagnostics
        .push(diag_duplicate_binding(slot, &refused, scope));
    if declares {
        out.refused_consumers.insert(refused.driver_name.clone());
    }
    declares
}

/// The members a selector-form patch in this scope may pick: every member, at any depth.
pub(crate) fn patch_candidates(members: &[Member]) -> Vec<&Member> {
    fn walk<'a>(members: &'a [Member], out: &mut Vec<&'a Member>) {
        for m in members {
            out.push(m);
            walk(&m.children.members, out);
        }
    }
    let mut out = Vec::with_capacity(members.len());
    walk(members, &mut out);
    out
}

/// The member an actuator binding on `m` drives: `m`, or the actuator its brackets pick.
pub(crate) fn actuator_host<'a>(
    m: &'a Member,
    candidates: &[&'a Member],
) -> Result<&'a Member, PatchTargetError> {
    if m.selector.is_none() {
        return Ok(m);
    }
    actuator_patch_target(m, candidates.iter().copied())
}

/// Whether a dotted name is a signal name: `sig.` and exactly one segment after it
/// (`spec/redstone` "Signal binding").
fn is_signal_name(dr: &DottedRef) -> bool {
    dr.head() == SIGNAL_HEAD && dr.tail().len() == 1
}

/// The signal a value names, if any.
pub(crate) fn signal_named_by(value: &Value) -> Option<&DottedRef> {
    match &value.kind {
        ValueKind::DotRef(dr) if is_signal_name(dr) => Some(dr),
        _ => None,
    }
}

/// Why a `key=value` pair is read as a binding the author meant to write.
#[derive(Debug, Clone, Copy)]
enum BindingClaim {
    /// The key is the one an [`Actuator`] reads; carries that actuator.
    Actuator(Actuator),
    /// A signal value under a key nothing reads.
    UnreadKey,
}

/// Whether a pair claims to be a binding, by its key or by its signal value.
fn binding_claim(key: &str, named: Option<&DottedRef>) -> Option<BindingClaim> {
    if let Some(actuator) = Actuator::reading(key) {
        return Some(BindingClaim::Actuator(actuator));
    }
    named.map(|_| BindingClaim::UnreadKey)
}

/// Collects one `logic` line, or refuses a left-hand side that is not a signal name.
fn collect_binding<'a>(b: &'a LogicBinding, scope: ScopeRef<'_>, out: &mut ScopeCollected<'a>) {
    if !is_signal_name(&b.lhs) {
        let LhsRefusal { why, fix } = lhs_refusal(&b.lhs);
        out.diagnostics.push(
            Diagnostic::new(
                DiagnosticCode::LogicInvalidSignal,
                b.span.clone(),
                format!(
                    "{label} `logic {lhs} = ...` names `{lhs}`, {why}",
                    label = scope.label(),
                    lhs = b.lhs,
                ),
            )
            .with_footer(format!(
                "Fix: {fix}, or delete the binding if nothing was meant to read it."
            )),
        );
        out.refused_drivers.insert(b.lhs.clone());
        // Its operands still count as read, or this mistake would be reported twice.
        let mut refs = HashSet::new();
        collect_refs(&b.rhs, &mut refs);
        out.refused_consumers.extend(refs);
        // Not collected, so an undefined name on the right is reported once the left is fixed.
        return;
    }
    out.bindings.push(PendingBinding {
        lhs: &b.lhs,
        rhs: &b.rhs,
        span: b.span.clone(),
    });
}

/// Why a `logic` left-hand side is not a signal name, and its repair.
struct LhsRefusal {
    /// Completes "names `<lhs>`, ..." in the primary message.
    why: String,
    /// Completes "Fix: ..." in the footer.
    fix: String,
}

/// The refusal for a `logic` left-hand side that fails [`is_signal_name`].
fn lhs_refusal(lhs: &DottedRef) -> LhsRefusal {
    debug_assert!(!is_signal_name(lhs), "`{lhs}` is a signal name");
    if lhs.head() != SIGNAL_HEAD {
        return LhsRefusal {
            why: format!(
                "which is outside the `{SIGNAL_HEAD}.` namespace sensors emit into and \
                 actuators read from"
            ),
            fix: format!("rename the left-hand side to `{SIGNAL_HEAD}.<name>`"),
        };
    }
    let segments = lhs.tail();
    match segments.first() {
        None => LhsRefusal {
            why: format!(
                "which is the `{SIGNAL_HEAD}.` namespace itself rather than a signal in it; a \
                 signal name is `{SIGNAL_HEAD}.` and exactly one segment after it"
            ),
            fix: format!("add a name, as in `{SIGNAL_HEAD}.<name>`"),
        },
        Some(first) => LhsRefusal {
            why: format!(
                "which has {count} segments after `{SIGNAL_HEAD}.`; a signal name is \
                 `{SIGNAL_HEAD}.` and exactly one segment after it",
                count = segments.len(),
            ),
            fix: format!(
                "keep one segment after `{SIGNAL_HEAD}.`, as in `{SIGNAL_HEAD}.{first}` or \
                 `{SIGNAL_HEAD}.{joined}`",
                joined = segments.join("_"),
            ),
        },
    }
}

/// The repair for a value naming no signal: `sig.<ident>` for a bare identifier other than `sig`.
fn signal_spelling_for(value: &Value) -> Option<String> {
    match &value.kind {
        ValueKind::Ident(name) if name != SIGNAL_HEAD => Some(format!("{SIGNAL_HEAD}.{name}")),
        _ => None,
    }
}

/// The `Fix:` line both value-side refusals share.
fn signal_value_fix(value: &Value, drop_advice: &str) -> String {
    match signal_spelling_for(value) {
        Some(spelling) => format!("Fix: write `{spelling}`, or {drop_advice}"),
        None => format!("Fix: name a signal as `{SIGNAL_HEAD}.<name>`, or {drop_advice}"),
    }
}

/// A sensor's `-> value` tail that names no signal, reported at the value.
fn diag_tail_names_no_signal(member: &Member, binding: &Value, scope: ScopeRef<'_>) -> Diagnostic {
    diag_names_no_signal(
        member,
        binding,
        binding.span.clone(),
        format!(
            "{label} `{keyword}` emits into a signal, but its `->` tail is \
             {found} rather than a name in the `{SIGNAL_HEAD}.` namespace \
             sensors emit into and actuators read from",
            label = scope.label(),
            keyword = member.role.keyword(),
            found = binding.describe(),
        ),
        "drop the `->` tail if this sensor drives nothing.",
    )
}

/// An actuator key on its own host whose value names no signal.
fn diag_argument_names_no_signal(
    member: &Member,
    key: &str,
    vspan: &ValueWithSpan,
    scope: ScopeRef<'_>,
) -> Diagnostic {
    diag_names_no_signal(
        member,
        &vspan.value,
        vspan.span.clone(),
        format!(
            "{label} `{key}=` wires this `{keyword}` to a signal, but names \
             {found} rather than a name in the `{SIGNAL_HEAD}.` namespace \
             sensors emit into and actuators read from",
            label = scope.label(),
            keyword = member.role.keyword(),
            found = vspan.value.describe(),
        ),
        "drop the argument if this component is not wired.",
    )
}

/// The two value-side refusals, reported at `span`, which may cover more than `value` itself.
fn diag_names_no_signal(
    member: &Member,
    value: &Value,
    span: Span,
    primary: String,
    drop_advice: &str,
) -> Diagnostic {
    Diagnostic::new(DiagnosticCode::LogicInvalidSignal, span, primary)
        .with_note(member.span.clone(), "declared here")
        .with_footer(signal_value_fix(value, drop_advice))
}

/// A binding written inside the `[selector]`, its one fault, so the `Fix:` can rebuild the line.
fn diag_binding_inside_selector(
    member: &Member,
    key: &str,
    vspan: &ValueWithSpan,
    scope: ScopeRef<'_>,
) -> Diagnostic {
    debug_assert!(
        member.role.actuator().map(Actuator::key) == Some(key),
        "the `Fix:` below rebuilds the line with this key on this member, which only \
         compiles for a key `spec/redstone` \"Signal binding\" pairs with it",
    );
    Diagnostic::new(
        DiagnosticCode::LogicMisplacedBinding,
        vspan.span.clone(),
        format!(
            "{label} `{key}=` is inside `{keyword}`'s `[selector]`, where \
             nothing reads it; the brackets pick the member and the binding \
             is written after them",
            label = scope.label(),
            keyword = member.role.keyword(),
        ),
    )
    .with_note(member.span.clone(), "declared here")
    .with_footer(format!(
        "Fix: move `{key}=` out of the brackets, as in \
         `{keyword}[id=<label>] {key}={SIGNAL_HEAD}.<name>`.",
        keyword = member.role.keyword(),
    ))
}

/// An actuator key on a member that is not the component it pairs with.
fn diag_misplaced_actuator(
    member: &Member,
    key: &str,
    host: &str,
    vspan: &ValueWithSpan,
    scope: ScopeRef<'_>,
) -> Diagnostic {
    Diagnostic::new(
        DiagnosticCode::LogicMisplacedBinding,
        vspan.span.clone(),
        format!(
            "{label} `{key}=` binds a signal to a `{host}`, and this member is a \
             `{keyword}`",
            label = scope.label(),
            keyword = member.role.keyword(),
        ),
    )
    .with_note(member.span.clone(), "declared here")
    .with_footer(format!(
        "Fix: move the `{key}=` argument onto the `{host}` it drives."
    ))
}

/// An actuator patch whose selector picks no single actuator, anchored on its `id=` when it has one.
fn diag_unresolved_patch(
    member: &Member,
    key: &str,
    reason: &PatchTargetError,
    vspan: &ValueWithSpan,
    scope: ScopeRef<'_>,
) -> Diagnostic {
    let span = member
        .selector
        .as_ref()
        .and_then(|s| s.get("id"))
        .map_or_else(|| member.span.clone(), |id| id.span.clone());
    let keyword = member.role.keyword();
    let fix = match reason {
        PatchTargetError::Ambiguous { count, .. } => format!(
            "Fix: give the {count} `{keyword}` members distinct ids, so the selector names one.",
        ),
        PatchTargetError::NoSuchId {
            id,
            known,
            unlabelled,
            ..
        } if *unlabelled > 0 => {
            if known.is_empty() {
                format!(
                    "Fix: add `id={}` to the `{keyword}` this patch is meant to bind, or \
                     write `{key}=` on that `{keyword}`'s own line.",
                    shown_text(id),
                )
            } else {
                format!(
                    "Fix: set `[id=<label>]` to one of the ids listed, or add `id={}` to \
                     the `{keyword}` without one that this patch is meant to bind.",
                    shown_text(id),
                )
            }
        }
        _ => format!(
            "Fix: set `[id=<label>]` to the id of one `{keyword}` declared in this scope \
             without brackets, or write `{key}=` on that `{keyword}`'s own line.",
        ),
    };
    Diagnostic::new(
        DiagnosticCode::LogicUnresolvedPatch,
        span,
        format!(
            "{label} {reason}, so its `{key}=` binding drives nothing",
            label = scope.label(),
        ),
    )
    .with_note(vspan.span.clone(), "the binding the patch carries")
    .with_footer(fix)
}

/// A second binding under one actuator key on one component, anchored on `refused`.
fn diag_duplicate_binding(
    kept: &BoundActuator<'_>,
    refused: &BoundActuator<'_>,
    scope: ScopeRef<'_>,
) -> Diagnostic {
    let keyword = kept.host.role.keyword();
    let named = kept.host.id.as_deref().map_or_else(
        || format!("this `{keyword}`"),
        |id| format!("`{keyword}` `{}`", shown_text(id)),
    );
    let label = scope.label();
    let key = kept.key;
    let first_driver = kept.driver_name;
    let driver = refused.driver_name;
    let (primary, fix) = if first_driver == driver {
        (
            format!(
                "{label} {named} is already bound by `{key}={first_driver}`, and this line \
                 binds it to the same signal again",
            ),
            format!("Fix: delete the duplicate line; {named} is already bound to `{driver}`."),
        )
    } else {
        (
            format!(
                "{label} {named} is already bound by `{key}={first_driver}`, and a second \
                 `{key}=` would drive it from two wires at once",
            ),
            format!(
                "Fix: combine the signals in the logic layer, as in \
                 `logic {SIGNAL_HEAD}.<name> = {first_driver} or {driver}`, and bind `{key}=` \
                 once to `{SIGNAL_HEAD}.<name>`.",
            ),
        )
    };
    Diagnostic::new(
        DiagnosticCode::LogicDuplicateBinding,
        refused.span.clone(),
        primary,
    )
    .with_note(kept.span.clone(), "first bound here")
    .with_footer(fix)
}

/// An argument whose value is a signal, under a key nothing reads.
fn diag_unknown_binding_key(
    member: &Member,
    key: &str,
    vspan: &ValueWithSpan,
    scope: ScopeRef<'_>,
) -> Diagnostic {
    let keys: Vec<&str> = Actuator::ALL
        .iter()
        .map(|actuator| actuator.key())
        .collect();
    let diag = Diagnostic::new(
        DiagnosticCode::LogicUnknownBindingKey,
        vspan.span.clone(),
        format!(
            "{label} `{key}=` is bound to a signal, but no binding key by that name is \
             read by anything",
            label = scope.label(),
        ),
    )
    .with_note(member.span.clone(), "declared here");
    match nearest_match(key, keys.iter().copied()) {
        Some(near) => diag.with_footer(did_you_mean(&format!("{near}="))),
        None => diag.with_footer(format!(
            "Fix: use one of `{}=`, or drop the argument if this member is not an actuator.",
            keys.join("=`, `"),
        )),
    }
}

/// Finishes one scope: its entry goes to `out.scoped` unless a finding is an error.
fn finish_scope(scope: ScopeRef<'_>, mut collected: ScopeCollected<'_>, out: &mut SynthOutput) {
    if !collected.has_work() {
        return;
    }

    let ScopeRef { kind, name } = scope;
    let mut ir = LogicIr::new();
    let mut diagnostics = std::mem::take(&mut collected.diagnostics);

    let winners = resolve_drivers(
        &collected.sensors,
        &collected.bindings,
        scope,
        &mut diagnostics,
    );

    let bindings_by_lhs = winners.bindings();

    register_sensors(&collected.sensors, &winners, &mut ir);

    let failed_lhs = lower_all_bindings(
        &collected.bindings,
        &bindings_by_lhs,
        &collected.refused_drivers,
        scope,
        &mut ir,
        &mut diagnostics,
    );

    resolve_actuators(
        &collected.actuators,
        &bindings_by_lhs,
        &failed_lhs,
        &collected.refused_drivers,
        scope,
        &mut ir,
        &mut diagnostics,
    );

    audit_unused_signals(
        &collected,
        &ir,
        &bindings_by_lhs,
        &failed_lhs,
        scope,
        &mut diagnostics,
    );

    check_assert_refs(
        &collected.asserts,
        &ir,
        &bindings_by_lhs,
        &collected.refused_drivers,
        &failed_lhs,
        scope,
        &mut diagnostics,
    );

    check_latency_paths(
        &collected.asserts,
        &ir,
        &collected.bindings,
        &bindings_by_lhs,
        scope,
        &mut diagnostics,
    );

    // Into source order; stable, so findings on one span keep the order they were raised in.
    diagnostics.sort_by_key(|d| (d.span.start, d.span.end));

    let scope_has_error = diagnostics.iter().any(|d| d.severity() == Severity::Error);
    out.diagnostics.extend(diagnostics);
    if !scope_has_error {
        out.scoped.scopes.push(ScopedLogicIrEntry {
            kind,
            name: name.to_owned(),
            ir,
        });
    }
}

/// Which source drives a signal, as an index into the scope's sensors or its bindings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DriverSource {
    /// Index into the scope's collected sensors — a `-> sig.X` tail.
    Sensor(usize),
    /// Index into the scope's collected bindings — a `logic sig.X = ...` left-hand side.
    Binding(usize),
}

/// One source that drives one signal.
#[derive(Debug)]
struct Driver<'a> {
    name: &'a DottedRef,
    source: DriverSource,
    span: &'a Span,
}

/// The single driver each signal keeps, once the collisions are reported.
#[derive(Debug, Default)]
struct Winners(HashMap<DottedRef, DriverSource>);

impl Winners {
    /// Whether the sensor at `index` is the one its signal kept.
    fn owns_sensor(&self, index: usize) -> bool {
        self.0
            .values()
            .any(|source| *source == DriverSource::Sensor(index))
    }

    /// Left-hand side → index of the binding that owns it.
    fn bindings(&self) -> HashMap<DottedRef, usize> {
        self.0
            .iter()
            .filter_map(|(name, source)| match source {
                DriverSource::Binding(index) => Some((name.clone(), *index)),
                DriverSource::Sensor(_) => None,
            })
            .collect()
    }
}

/// Reduces every source driving a signal to the first in the file, reporting the second.
fn resolve_drivers(
    sensors: &[PendingSensor],
    bindings: &[PendingBinding<'_>],
    scope: ScopeRef<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Winners {
    let mut drivers: Vec<Driver<'_>> = Vec::with_capacity(sensors.len() + bindings.len());
    drivers.extend(sensors.iter().enumerate().map(|(index, s)| Driver {
        name: &s.name,
        source: DriverSource::Sensor(index),
        span: &s.span,
    }));
    drivers.extend(bindings.iter().enumerate().map(|(index, b)| Driver {
        name: b.lhs,
        source: DriverSource::Binding(index),
        span: &b.span,
    }));
    // By where the author wrote them, which makes "first declared here" true.
    drivers.sort_by_key(|d| (d.span.start, d.span.end));

    let mut winners = Winners::default();
    let mut first: HashMap<&DottedRef, &Driver<'_>> = HashMap::new();
    let mut reported: HashSet<&DottedRef> = HashSet::new();
    for driver in &drivers {
        let Some(incumbent) = first.get(driver.name) else {
            first.insert(driver.name, driver);
            winners.0.insert(driver.name.clone(), driver.source);
            continue;
        };
        // One finding per signal.
        if reported.insert(driver.name) {
            diagnostics.push(diag_multiple_drivers(driver, incumbent, scope));
        }
    }
    winners
}

/// Two sources drive one signal: anchored at the later, with a note at the one that keeps it.
fn diag_multiple_drivers(
    later: &Driver<'_>,
    first: &Driver<'_>,
    scope: ScopeRef<'_>,
) -> Diagnostic {
    use DriverSource::{Binding, Sensor};
    let label = scope.label();
    let name = later.name;
    let primary = match (later.source, first.source) {
        (Binding(_), Binding(_)) => format!(
            "{label} `logic {name} = ...` redefines a signal already driven earlier in this scope",
        ),
        (Binding(_), Sensor(_)) => {
            format!("{label} `logic {name} = ...` conflicts with a sensor already driving `{name}`")
        }
        (Sensor(_), Binding(_)) => {
            format!("{label} this sensor emits `{name}`, which a `logic` line already drives")
        }
        (Sensor(_), Sensor(_)) => {
            format!("{label} this sensor emits `{name}`, which another sensor already emits")
        }
    };
    let note = match first.source {
        Sensor(_) => "sensor emits this signal here",
        Binding(_) => "first declared here",
    };
    let fix = match (later.source, first.source) {
        (Sensor(_), Sensor(_)) => format!(
            "Fix: a signal carries one driver. Emit the two sensors into names of their own and combine them, e.g. `logic {name} = {name}1 or {name}2`.",
        ),
        (Binding(_), Binding(_)) => {
            "Fix: rename this binding, or delete one of the `logic` lines so the signal has a single driver."
                .to_owned()
        }
        _ => "Fix: rename the `logic` LHS, or remove the sensor's `-> sig.<name>` tail."
            .to_owned(),
    };
    Diagnostic::new(
        DiagnosticCode::LogicMultipleDrivers,
        later.span.clone(),
        primary,
    )
    .with_note(first.span.clone(), note)
    .with_footer(fix)
}

/// Reports every signal an `assert` names that nothing in the scope defines.
fn check_assert_refs(
    asserts: &[&AssertIr],
    ir: &LogicIr,
    bindings_by_lhs: &HashMap<DottedRef, usize>,
    refused_drivers: &HashSet<DottedRef>,
    failed_lhs: &HashSet<DottedRef>,
    scope: ScopeRef<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut reported: HashSet<&DottedRef> = HashSet::new();
    for assertion in asserts {
        let span = assertion.span();
        for name in assertion.signal_refs() {
            if ir.signal_defs.contains_key(name)
                || refused_drivers.contains(name)
                || failed_lhs.contains(name)
                || !reported.insert(name)
            {
                continue;
            }
            diagnostics.push(unbound_signal_diagnostic(
                scope,
                name,
                span.clone(),
                ir,
                bindings_by_lhs,
                |name| failed_lhs.contains(name),
                "an `assert`",
            ));
        }
    }
}

/// Refuses each `assert latency` whose end does not depend on its start: no circuit carries a
/// change from one to the other, so the bound fails on every edition.
fn check_latency_paths(
    asserts: &[&AssertIr],
    ir: &LogicIr,
    bindings: &[PendingBinding<'_>],
    bindings_by_lhs: &HashMap<DottedRef, usize>,
    scope: ScopeRef<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for assertion in asserts {
        let AssertIr::Latency {
            from,
            to,
            bound,
            span,
        } = assertion
        else {
            continue;
        };
        // A name nothing defines is reported unbound instead.
        let (Some(&start), Some(&end)) = (ir.signal_defs.get(from), ir.signal_defs.get(to)) else {
            continue;
        };
        if depends_on(ir, end, start) {
            continue;
        }
        // A merged gate or an alias carries the span of another name's line.
        let driven_at = match bindings_by_lhs.get(to) {
            Some(&binding) => bindings[binding].span.clone(),
            None => match end {
                SignalRef::Input(i) => ir.inputs[i as usize].span.clone(),
                SignalRef::Gate(j) => ir.nodes[j as usize].span.clone(),
            },
        };
        diagnostics.push(
            Diagnostic::new(
                DiagnosticCode::SimAssertionFailed,
                span.clone(),
                format!(
                    "{label} {text} fails on every edition: {to} does not depend on {from}, so no \
                     path carries a change at {from} to it",
                    label = scope.label(),
                    text = latency_text(from, to, *bound),
                ),
            )
            .with_note(driven_at, format!("{to} is driven here"))
            .with_footer(format!(
                "Fix: start the path at a signal {to} is computed from, or delete the assertion"
            )),
        );
    }
}

/// Whether `signal` is `source` or computed from it.
fn depends_on(ir: &LogicIr, signal: SignalRef, source: SignalRef) -> bool {
    let mut computed_from = vec![false; ir.nodes.len()];
    let reaches = |s: SignalRef, gates: &[bool]| {
        s == source || matches!(s, SignalRef::Gate(j) if gates[j as usize])
    };
    // Gates are in topological order, so every operand is decided before the gate reading it.
    for (j, node) in ir.nodes.iter().enumerate() {
        let mut any = false;
        node.kind
            .each_input(|input| any |= reaches(input, &computed_from));
        computed_from[j] = any;
    }
    reaches(signal, &computed_from)
}

/// Registers each sensor that kept its signal as an [`InputPort`] with its `signal_defs` entry.
fn register_sensors(sensors: &[PendingSensor], winners: &Winners, ir: &mut LogicIr) {
    for (index, sensor) in sensors.iter().enumerate() {
        if !winners.owns_sensor(index) {
            continue;
        }
        let idx = saturating_index(ir.inputs.len());
        ir.inputs.push(InputPort {
            name: sensor.name.clone(),
            span: sensor.span.clone(),
        });
        ir.signal_defs
            .insert(sensor.name.clone(), SignalRef::Input(idx));
    }
}

/// Lowers each binding that owns its left-hand side into the DAG, returning the names that failed.
fn lower_all_bindings<'a>(
    bindings: &'a [PendingBinding<'a>],
    bindings_by_lhs: &HashMap<DottedRef, usize>,
    refused_drivers: &HashSet<DottedRef>,
    scope: ScopeRef<'_>,
    ir: &mut LogicIr,
    diagnostics: &mut Vec<Diagnostic>,
) -> HashSet<DottedRef> {
    let mut ctx = LoweringCtx {
        scope,
        bindings,
        bindings_by_lhs,
        refused_drivers,
        in_progress: HashSet::new(),
        chain: Vec::new(),
        failed_lhs: HashSet::new(),
        cycle_reported: HashSet::new(),
        readers: None,
        cse: HashMap::new(),
        depth: 0,
        depth_reported: HashSet::new(),
    };

    for (idx, b) in bindings.iter().enumerate() {
        if bindings_by_lhs.get(b.lhs).copied() != Some(idx) {
            continue;
        }
        if ir.signal_defs.contains_key(b.lhs) || ctx.failed_lhs.contains(b.lhs) {
            continue;
        }
        if lower_binding(b.lhs, ir, &mut ctx, diagnostics).is_err() {
            // A depth refusal lands here too: harmless only while any error drops the scope.
            ctx.failed_lhs.insert(b.lhs.clone());
        }
    }

    ctx.failed_lhs
}

/// Resolves each actuator's driver to an [`OutputPort`], reporting a missing one once.
fn resolve_actuators(
    actuators: &[BoundActuator<'_>],
    bindings_by_lhs: &HashMap<DottedRef, usize>,
    failed_lhs: &HashSet<DottedRef>,
    refused_drivers: &HashSet<DottedRef>,
    scope: ScopeRef<'_>,
    ir: &mut LogicIr,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for act in actuators {
        match ir.signal_defs.get(act.driver_name).copied() {
            Some(driver) => ir.outputs.push(OutputPort {
                name: act.driver_name.clone(),
                driver,
                span: act.span.clone(),
            }),
            None if failed_lhs.contains(act.driver_name)
                || refused_drivers.contains(act.driver_name) => {}
            None => diagnostics.push(unbound_signal_diagnostic(
                scope,
                act.driver_name,
                act.span.clone(),
                ir,
                bindings_by_lhs,
                |name| failed_lhs.contains(name),
                "actuator argument",
            )),
        }
    }
}

/// Warns about every sensor and owning `logic` binding whose signal nothing consumes.
fn audit_unused_signals(
    collected: &ScopeCollected<'_>,
    ir: &LogicIr,
    bindings_by_lhs: &HashMap<DottedRef, usize>,
    failed_lhs: &HashSet<DottedRef>,
    scope: ScopeRef<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let ScopeCollected {
        bindings,
        actuators,
        asserts,
        refused_consumers,
        ..
    } = collected;
    let mut consumed: HashSet<DottedRef> = HashSet::new();
    for b in bindings {
        collect_refs(b.rhs, &mut consumed);
    }
    for act in actuators {
        consumed.insert(act.driver_name.clone());
    }
    // An `assert` observes wires (`spec/redstone` "Verification"), so its names are consumed.
    for assertion in asserts {
        consumed.extend(assertion.signal_refs().into_iter().cloned());
    }
    // A refused actuator still says what the author meant to wire.
    consumed.extend(refused_consumers.iter().cloned());

    for input in &ir.inputs {
        if !consumed.contains(&input.name) {
            diagnostics.push(
                Diagnostic::new(
                    DiagnosticCode::LogicUnusedSignal,
                    input.span.clone(),
                    format!(
                        "{label} this sensor emits `{name}`, which is never consumed by an \
                         actuator, downstream logic, or an `assert`",
                        label = scope.label(),
                        name = input.name,
                    ),
                )
                .with_footer(
                    "Fix: wire an actuator to this signal, reference it from a `logic` binding \
                     or an `assert`, or remove the sensor's `-> sig.<name>` tail.",
                ),
            );
        }
    }
    for (idx, b) in bindings.iter().enumerate() {
        if bindings_by_lhs.get(b.lhs).copied() != Some(idx) || failed_lhs.contains(b.lhs) {
            continue;
        }
        if consumed.contains(b.lhs) {
            continue;
        }
        let label = scope.label();
        diagnostics.push(
            Diagnostic::new(
                DiagnosticCode::LogicUnusedSignal,
                b.span.clone(),
                format!(
                    "{label} `logic {lhs} = ...` is defined but never consumed by an actuator or downstream logic",
                    lhs = b.lhs,
                ),
            )
            .with_footer(
                "Fix: wire an actuator to this signal, reference it from another `logic` binding, or remove the binding if it is dead code.",
            ),
        );
    }
}

/// Depth-first lowering state for one scope.
struct LoweringCtx<'a> {
    scope: ScopeRef<'a>,
    bindings: &'a [PendingBinding<'a>],
    bindings_by_lhs: &'a HashMap<DottedRef, usize>,
    /// Signals a refused binding would have driven, suppressed like [`Self::failed_lhs`].
    refused_drivers: &'a HashSet<DottedRef>,
    /// Signals being lowered; meeting one again is a cycle.
    in_progress: HashSet<DottedRef>,
    /// The bindings being lowered, outermost first, as indices into [`Self::bindings`].
    chain: Vec<usize>,
    /// Signals whose resolution already failed, so the root cause is reported once.
    failed_lhs: HashSet<DottedRef>,
    /// The lines that already carry an `E_LOGIC_CYCLE`, as indices into [`Self::bindings`].
    cycle_reported: HashSet<usize>,
    /// The [`reader_graph`] of [`Self::bindings`], once a finding has needed it.
    readers: Option<ReaderGraph<'a>>,
    /// Common-subexpression cache; symmetric gates are canonicalised first.
    cse: HashMap<GateKind, u32>,
    /// Open [`lower_expr`] frames, bounded by [`MAX_LOWERING_DEPTH`].
    depth: usize,
    /// Spans of the deepest binding of each chain that already reported the depth limit.
    depth_reported: HashSet<(usize, usize)>,
}

/// Deepest `logic` lowering recursion, in `lower_expr` frames, before the pass refuses with
/// `E_LOGIC_NESTING_TOO_DEEP`.
pub const MAX_LOWERING_DEPTH: usize = 256;

const _: () = assert!(
    cairn_lang_core::MAX_EXPR_DEPTH < MAX_LOWERING_DEPTH,
    "an expression the parser accepts must not be able to exhaust the lowering budget on its own",
);

/// Returned once a diagnostic has been queued, so the caller abandons the branch.
struct LoweringFailed;

fn lower_binding<'a>(
    lhs: &'a DottedRef,
    ir: &mut LogicIr,
    ctx: &mut LoweringCtx<'a>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Result<SignalRef, LoweringFailed> {
    let Some(&binding_idx) = ctx.bindings_by_lhs.get(lhs) else {
        unreachable!(
            "lower_binding called for `{lhs}`, which owns no binding — the caller must test \
             `bindings_by_lhs` first"
        )
    };
    let binding_span = ctx.bindings[binding_idx].span.clone();
    let rhs = ctx.bindings[binding_idx].rhs;

    ctx.in_progress.insert(lhs.clone());
    ctx.chain.push(binding_idx);
    let result = lower_expr(rhs, &binding_span, ir, ctx, diagnostics);
    ctx.chain.pop();
    ctx.in_progress.remove(lhs);

    match result {
        Ok(sig) => {
            ir.signal_defs.insert(lhs.clone(), sig);
            Ok(sig)
        }
        Err(err) => Err(err),
    }
}

/// Lowers a boolean expression one level deeper, the one place [`MAX_LOWERING_DEPTH`] is enforced.
fn lower_expr<'a>(
    expr: &'a Expr,
    binding_span: &Span,
    ir: &mut LogicIr,
    ctx: &mut LoweringCtx<'a>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Result<SignalRef, LoweringFailed> {
    if ctx.depth >= MAX_LOWERING_DEPTH {
        if let Some(diagnostic) = nesting_too_deep(ctx) {
            diagnostics.push(diagnostic);
        }
        return Err(LoweringFailed);
    }
    ctx.depth += 1;
    let result = lower_expr_inner(expr, binding_span, ir, ctx, diagnostics);
    ctx.depth -= 1;
    result
}

/// How many lines after the one it stands on `E_LOGIC_NESTING_TOO_DEEP` or `E_LOGIC_CYCLE` notes.
const CHAIN_NOTES: usize = 3;

/// `E_LOGIC_NESTING_TOO_DEEP` for `ctx`'s chain, anchored on its outermost binding, or `None` when
/// already reported.
fn nesting_too_deep(ctx: &mut LoweringCtx<'_>) -> Option<Diagnostic> {
    let (Some(&outermost), Some(&deepest)) = (ctx.chain.first(), ctx.chain.last()) else {
        unreachable!("an expression is lowered only inside `lower_binding`, which opens the chain")
    };
    let deepest = &ctx.bindings[deepest].span;
    if !ctx.depth_reported.insert((deepest.start, deepest.end)) {
        return None;
    }
    let count = ctx.chain.len();
    debug_assert!(
        count >= 2,
        "one expression cannot exhaust the lowering budget, so a chain that does holds two \
         bindings or more",
    );
    let label = ctx.scope.label();
    let mut diagnostic = Diagnostic::new(
        DiagnosticCode::LogicNestingTooDeep,
        ctx.bindings[outermost].span.clone(),
        format!(
            "{label} `logic` lowering nested past {MAX_LOWERING_DEPTH} levels inside {count} \
             chained bindings, starting with this one",
        ),
    );
    for (position, &index) in ctx.chain.iter().enumerate().skip(1).take(CHAIN_NOTES) {
        diagnostic = diagnostic.with_note(
            ctx.bindings[index].span.clone(),
            format!(
                "chained binding {} of {count}, declared after the first",
                position + 1
            ),
        );
    }
    let unnoted = count.saturating_sub(1 + CHAIN_NOTES);
    if unnoted == 1 {
        diagnostic = diagnostic.with_footer("and 1 more chained binding, declared after the first");
    } else if unnoted > 1 {
        diagnostic = diagnostic.with_footer(format!(
            "and {unnoted} more chained bindings, each declared after the first"
        ));
    }
    Some(diagnostic.with_footer(
        "Fix: declare each `logic` binding after the ones it references. A binding is lowered by \
         descending into whatever it names, so a chain written in reverse nests each binding's \
         expression inside the one that references it, while the same graph in dependency order \
         nests none.",
    ))
}

/// Lowers one boolean expression, lowering every operand even after one fails.
fn lower_expr_inner<'a>(
    expr: &'a Expr,
    binding_span: &Span,
    ir: &mut LogicIr,
    ctx: &mut LoweringCtx<'a>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Result<SignalRef, LoweringFailed> {
    match expr {
        Expr::Ref(dr) => resolve_ref(dr, binding_span, ir, ctx, diagnostics),
        Expr::Infix {
            primitive,
            lhs,
            rhs,
        } => {
            let operands = lower_binary(lhs, rhs, binding_span, ir, ctx, diagnostics);
            let Some(gate) = infix_gate(*primitive) else {
                return Err(no_gate(
                    *primitive,
                    "between two operands",
                    binding_span,
                    ctx,
                    diagnostics,
                ));
            };
            let (a, b) = operands?;
            let (a, b) = canonicalize_pair(a, b);
            Ok(intern_gate(ir, ctx, gate(a, b), binding_span.clone()))
        }
        Expr::Prefix { primitive, operand } => {
            let operand = lower_expr(operand, binding_span, ir, ctx, diagnostics);
            match primitive {
                LogicPrimitive::Not => {
                    let a = operand?;
                    Ok(intern_gate(
                        ir,
                        ctx,
                        GateKind::Not { a },
                        binding_span.clone(),
                    ))
                }
                LogicPrimitive::And
                | LogicPrimitive::Or
                | LogicPrimitive::Xor
                | LogicPrimitive::Nand
                | LogicPrimitive::Nor
                | LogicPrimitive::Mux
                | LogicPrimitive::Latch
                | LogicPrimitive::Delay
                | LogicPrimitive::Pulse
                | LogicPrimitive::EdgeRising
                | LogicPrimitive::EdgeFalling
                | LogicPrimitive::Counter => Err(no_gate(
                    *primitive,
                    "before one operand",
                    binding_span,
                    ctx,
                    diagnostics,
                )),
            }
        }
        Expr::Call {
            primitive,
            operands,
        } => lower_call(*primitive, operands, binding_span, ir, ctx, diagnostics),
        Expr::Apply {
            primitive,
            operand,
            stages,
        } => lower_apply(
            *primitive,
            operand,
            *stages,
            binding_span,
            ir,
            ctx,
            diagnostics,
        ),
        _ => {
            let label = ctx.scope.label();
            diagnostics.push(
                Diagnostic::new(
                    DiagnosticCode::LogicUnsupportedPrimitive,
                    binding_span.clone(),
                    format!(
                        "{label} logic expression uses a primitive the logic lowering has no gate for",
                    ),
                )
                .with_footer(format!(
                    "Fix: rewrite the expression with {}",
                    library_words(),
                )),
            );
            Err(LoweringFailed)
        }
    }
}

/// Lowers a called primitive, every operand before failing.
fn lower_call<'a>(
    primitive: LogicPrimitive,
    operands: &'a [NamedOperand],
    binding_span: &Span,
    ir: &mut LogicIr,
    ctx: &mut LoweringCtx<'a>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Result<SignalRef, LoweringFailed> {
    let lowered: Vec<(&str, Option<SignalRef>)> = operands
        .iter()
        .map(|operand| {
            let signal = lower_expr(&operand.value, binding_span, ir, ctx, diagnostics);
            (operand.name, signal.ok())
        })
        .collect();
    let Some(signature) = primitive.call_signature() else {
        return Err(no_gate(
            primitive,
            "called with named operands",
            binding_span,
            ctx,
            diagnostics,
        ));
    };
    let signals = match signals_by_name(signature, &lowered) {
        Ok(signals) => signals,
        Err(as_written) => {
            return Err(no_gate(
                primitive,
                &as_written,
                binding_span,
                ctx,
                diagnostics,
            ));
        }
    };
    let Some(signals) = signals.into_iter().collect::<Option<Vec<SignalRef>>>() else {
        return Err(LoweringFailed);
    };
    let gate = match (primitive, signals.as_slice()) {
        (LogicPrimitive::Mux, &[sel, a, b]) => GateKind::Mux { sel, a, b },
        (LogicPrimitive::Latch, &[set, reset]) => GateKind::Latch { set, reset },
        (
            LogicPrimitive::And
            | LogicPrimitive::Or
            | LogicPrimitive::Not
            | LogicPrimitive::Xor
            | LogicPrimitive::Nand
            | LogicPrimitive::Nor
            | LogicPrimitive::Mux
            | LogicPrimitive::Latch
            | LogicPrimitive::Delay
            | LogicPrimitive::Pulse
            | LogicPrimitive::EdgeRising
            | LogicPrimitive::EdgeFalling
            | LogicPrimitive::Counter,
            _,
        ) => unreachable!(
            "`{}` reaches here only with a call signature and one signal per operand it names",
            primitive.name()
        ),
    };
    Ok(intern_gate(ir, ctx, gate, binding_span.clone()))
}

/// The signal of each operand `signature` names, in its order, looked up by name in `lowered`, or
/// how the call is written when it names one twice, names one the signature lacks, or leaves one out.
fn signals_by_name(
    signature: CallSignature,
    lowered: &[(&str, Option<SignalRef>)],
) -> Result<Vec<Option<SignalRef>>, String> {
    let takes = signature.operands();
    let count = |name: &str| lowered.iter().filter(|(named, _)| *named == name).count();
    let mut unknown: Vec<&str> = Vec::new();
    for (name, _) in lowered {
        if !takes.contains(name) && !unknown.contains(name) {
            unknown.push(name);
        }
    }
    let repeated: Vec<&str> = takes
        .iter()
        .copied()
        .filter(|name| count(name) > 1)
        .collect();
    let missing: Vec<&str> = takes
        .iter()
        .copied()
        .filter(|name| count(name) == 0)
        .collect();
    let mut defects = Vec::new();
    if !unknown.is_empty() {
        let operands = if unknown.len() == 1 {
            "operand"
        } else {
            "operands"
        };
        defects.push(format!(
            "with the unknown {operands} {}",
            quoted_list(unknown)
        ));
    }
    if !repeated.is_empty() {
        defects.push(format!("naming {} more than once", quoted_list(repeated)));
    }
    if !missing.is_empty() {
        let operands = if missing.len() == 1 {
            "operand"
        } else {
            "operands"
        };
        defects.push(format!("without its {operands} {}", quoted_list(missing)));
    }
    if !defects.is_empty() {
        return Err(prose_list(&defects));
    }
    Ok(takes
        .iter()
        .map(|name| {
            lowered
                .iter()
                .find(|(named, _)| named == name)
                .and_then(|(_, signal)| *signal)
        })
        .collect())
}

/// The gate an infix `primitive` builds from its two operands, or `None` for one written
/// otherwise.
fn infix_gate(primitive: LogicPrimitive) -> Option<fn(SignalRef, SignalRef) -> GateKind> {
    match primitive {
        LogicPrimitive::And => Some(|a, b| GateKind::And2 { a, b }),
        LogicPrimitive::Or => Some(|a, b| GateKind::Or2 { a, b }),
        LogicPrimitive::Xor => Some(|a, b| GateKind::Xor2 { a, b }),
        LogicPrimitive::Nand => Some(|a, b| GateKind::Nand2 { a, b }),
        LogicPrimitive::Nor => Some(|a, b| GateKind::Nor2 { a, b }),
        LogicPrimitive::Not
        | LogicPrimitive::Mux
        | LogicPrimitive::Latch
        | LogicPrimitive::Delay
        | LogicPrimitive::Pulse
        | LogicPrimitive::EdgeRising
        | LogicPrimitive::EdgeFalling
        | LogicPrimitive::Counter => None,
    }
}

/// Lowers an applied primitive, its operand before failing.
fn lower_apply<'a>(
    primitive: LogicPrimitive,
    operand: &'a Expr,
    stages: Option<StageCount>,
    binding_span: &Span,
    ir: &mut LogicIr,
    ctx: &mut LoweringCtx<'a>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Result<SignalRef, LoweringFailed> {
    let operand = lower_expr(operand, binding_span, ir, ctx, diagnostics);
    let gate = match (primitive, stages) {
        (LogicPrimitive::EdgeRising, None) => GateKind::EdgeRising { a: operand? },
        (LogicPrimitive::EdgeFalling, None) => GateKind::EdgeFalling { a: operand? },
        (LogicPrimitive::Delay, Some(stages)) => GateKind::Delay {
            a: operand?,
            stages,
        },
        (LogicPrimitive::Pulse, Some(stages)) => GateKind::Pulse {
            a: operand?,
            stages,
        },
        (LogicPrimitive::Counter, Some(stages)) => GateKind::Counter {
            a: operand?,
            stages,
        },
        // Only an intent built by hand gets here: the parser applies these to nothing else.
        (
            LogicPrimitive::And
            | LogicPrimitive::Or
            | LogicPrimitive::Not
            | LogicPrimitive::Xor
            | LogicPrimitive::Nand
            | LogicPrimitive::Nor
            | LogicPrimitive::Mux
            | LogicPrimitive::Latch,
            _,
        )
        | (LogicPrimitive::EdgeRising | LogicPrimitive::EdgeFalling, Some(_))
        | (LogicPrimitive::Delay | LogicPrimitive::Pulse | LogicPrimitive::Counter, None) => {
            let as_written = match stages {
                None => "to one operand".to_owned(),
                Some(StageCount::ONE) => "to one operand and 1 stage".to_owned(),
                Some(stages) => format!("to one operand and {stages} stages"),
            };
            return Err(no_gate(
                primitive,
                &as_written,
                binding_span,
                ctx,
                diagnostics,
            ));
        }
    };
    Ok(intern_gate(ir, ctx, gate, binding_span.clone()))
}

/// Reports `primitive` written `as_written`, a notation it has no gate in, once its operands are
/// lowered.
fn no_gate(
    primitive: LogicPrimitive,
    as_written: &str,
    binding_span: &Span,
    ctx: &LoweringCtx<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) -> LoweringFailed {
    let label = ctx.scope.label();
    let name = primitive.name();
    let template = || {
        primitive
            .parenthesised_template()
            .expect("a called or applied primitive is written with parentheses")
    };
    let written = match primitive.notation() {
        Notation::Prefix => "before its one operand".to_owned(),
        Notation::Infix { .. } => "between its two operands".to_owned(),
        Notation::Call(_) => format!("with every operand named once, as in `{}`", template()),
        Notation::Apply { counted: false } => {
            format!("applied to its one operand, as in `{}`", template())
        }
        Notation::Apply { counted: true } => format!(
            "applied to its operand and a stage count of at least 1, as in `{}`",
            template()
        ),
    };
    diagnostics.push(
        Diagnostic::new(
            DiagnosticCode::LogicUnsupportedPrimitive,
            binding_span.clone(),
            format!(
                "{label} logic expression applies `{name}` {as_written}, which the logic lowering has no gate for",
            ),
        )
        .with_footer(format!("Fix: write `{name}` {written}")),
    );
    LoweringFailed
}

/// Every primitive of the built-in logic library, as a prose list of its words.
fn library_words() -> String {
    quoted_list(LogicPrimitive::ALL.iter().map(|primitive| primitive.name()))
}

/// `words`, each in backticks, as a prose list joined by `and`, or empty for none.
fn quoted_list<'w>(words: impl IntoIterator<Item = &'w str>) -> String {
    let words: Vec<String> = words.into_iter().map(|word| format!("`{word}`")).collect();
    prose_list(&words)
}

/// `items` as a prose list joined by `and`, or empty for none.
pub(crate) fn prose_list(items: &[String]) -> String {
    match items.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, head)) => format!("{} and {last}", head.join(", ")),
        None => String::new(),
    }
}

/// Lowers both operands of a binary gate before failing, so one run reports every root cause.
fn lower_binary<'a>(
    a: &'a Expr,
    b: &'a Expr,
    binding_span: &Span,
    ir: &mut LogicIr,
    ctx: &mut LoweringCtx<'a>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Result<(SignalRef, SignalRef), LoweringFailed> {
    let ai = lower_expr(a, binding_span, ir, ctx, diagnostics);
    let bi = lower_expr(b, binding_span, ir, ctx, diagnostics);
    match (ai, bi) {
        (Ok(a), Ok(b)) => Ok((a, b)),
        _ => Err(LoweringFailed),
    }
}

fn resolve_ref<'a>(
    dr: &'a DottedRef,
    binding_span: &Span,
    ir: &mut LogicIr,
    ctx: &mut LoweringCtx<'a>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Result<SignalRef, LoweringFailed> {
    if let Some(sig) = ir.signal_defs.get(dr).copied() {
        return Ok(sig);
    }

    // Still being lowered: a cycle.
    if ctx.in_progress.contains(dr) {
        diagnostics.extend(logic_cycle(ctx, dr));
        ctx.failed_lhs.insert(dr.clone());
        return Err(LoweringFailed);
    }

    // Already reported, here or where a refused binding was written.
    if ctx.failed_lhs.contains(dr) || ctx.refused_drivers.contains(dr) {
        return Err(LoweringFailed);
    }

    if ctx.bindings_by_lhs.contains_key(dr) {
        return match lower_binding(dr, ir, ctx, diagnostics) {
            Ok(sig) => Ok(sig),
            Err(err) => {
                ctx.failed_lhs.insert(dr.clone());
                Err(err)
            }
        };
    }

    // Unbound. Recorded so a later reference does not repeat the finding.
    let Some(&line) = ctx.chain.last() else {
        unreachable!("a reference is resolved only inside `lower_binding`, which opens the chain")
    };
    // A rename to the line's own signal, or to one that reads it, would make the line read itself
    // back.
    let own = ctx.bindings[line].lhs;
    let (bindings, bindings_by_lhs) = (ctx.bindings, ctx.bindings_by_lhs);
    let graph = ctx
        .readers
        .get_or_insert_with(|| reader_graph(bindings, bindings_by_lhs));
    let readers = readers_of(own, graph);
    let failed = &ctx.failed_lhs;
    diagnostics.push(unbound_signal_diagnostic(
        ctx.scope,
        dr,
        binding_span.clone(),
        ir,
        ctx.bindings_by_lhs,
        |name| readers.contains(name) || failed.contains(name),
        "`logic` binding",
    ));
    ctx.failed_lhs.insert(dr.clone());
    Err(LoweringFailed)
}

/// `E_LOGIC_CYCLE` for the loop `ctx`'s chain closes on `dr`, on the loop's first line in source
/// order and noting the lines after it, or `None` when that line already carries one.
fn logic_cycle(ctx: &mut LoweringCtx<'_>, dr: &DottedRef) -> Option<Diagnostic> {
    let start = ctx
        .chain
        .iter()
        .position(|&index| ctx.bindings[index].lhs == dr)
        .expect("a signal being lowered has its binding on the chain");
    let mut indices = ctx.chain[start..].to_vec();
    let first = (0..indices.len())
        .min_by_key(|&position| ctx.bindings[indices[position]].span.start)
        .unwrap_or_default();
    indices.rotate_left(first);
    if !ctx.cycle_reported.insert(indices[0]) {
        return None;
    }
    let lines: Vec<&PendingBinding<'_>> =
        indices.iter().map(|&index| &ctx.bindings[index]).collect();
    let own = lines[0].lhs;
    let noted = (lines.len() - 1).min(CHAIN_NOTES);
    let path = if lines.len() == 1 {
        format!("`{own}` reads itself")
    } else {
        let named: Vec<String> = lines[1..=noted]
            .iter()
            .map(|line| format!("`{}`", line.lhs))
            .collect();
        let back = match lines.len() - 1 - noted {
            0 => format!("which reads `{own}`"),
            1 => format!("which leads back to `{own}` through 1 more line"),
            more => format!("which leads back to `{own}` through {more} more lines"),
        };
        format!("`{own}` reads {}, {back}", named.join(", which reads "))
    };
    let label = ctx.scope.label();
    let mut diagnostic = Diagnostic::new(
        DiagnosticCode::LogicCycle,
        lines[0].span.clone(),
        format!("{label} `logic {own} = ...` depends on itself through the signal graph: {path}"),
    );
    for (position, line) in lines.iter().enumerate().skip(1).take(CHAIN_NOTES) {
        let read = lines.get(position + 1).map_or(own, |next| next.lhs);
        diagnostic = diagnostic.with_note(
            line.span.clone(),
            format!("`{}` reads `{read}` here", line.lhs),
        );
    }
    Some(diagnostic.with_footer(
        "Fix: break the cycle by driving one of the signals from a sensor. A `latch` or `counter` holds its state inside its own cell, so it stands in for a loop of `logic` lines, and one that reads its own output back closes the loop again.",
    ))
}

/// Each signal with the signals of the owning `logic` lines that read it.
type ReaderGraph<'a> = HashMap<&'a DottedRef, Vec<&'a DottedRef>>;

/// The [`ReaderGraph`] of `bindings`.
fn reader_graph<'a>(
    bindings: &'a [PendingBinding<'a>],
    bindings_by_lhs: &HashMap<DottedRef, usize>,
) -> ReaderGraph<'a> {
    let mut readers = ReaderGraph::new();
    for (index, binding) in bindings.iter().enumerate() {
        if bindings_by_lhs.get(binding.lhs).copied() != Some(index) {
            continue;
        }
        for_each_ref(binding.rhs, &mut |read| {
            readers.entry(read).or_default().push(binding.lhs);
        });
    }
    readers
}

/// `own` and every signal whose owning `logic` line reads it, directly or through other lines.
fn readers_of<'a>(own: &'a DottedRef, graph: &ReaderGraph<'a>) -> HashSet<&'a DottedRef> {
    let mut found = HashSet::from([own]);
    let mut frontier = vec![own];
    while let Some(name) = frontier.pop() {
        for &reader in graph.get(name).into_iter().flatten() {
            if found.insert(reader) {
                frontier.push(reader);
            }
        }
    }
    found
}

/// Reuses the node of an already interned [`GateKind`], or pushes a new one.
fn intern_gate(
    ir: &mut LogicIr,
    ctx: &mut LoweringCtx<'_>,
    kind: GateKind,
    span: Span,
) -> SignalRef {
    if let Some(&idx) = ctx.cse.get(&kind) {
        return SignalRef::Gate(idx);
    }
    let idx = saturating_index(ir.nodes.len());
    ir.nodes.push(GateNode { kind, span });
    ctx.cse.insert(kind, idx);
    SignalRef::Gate(idx)
}

/// Orders a symmetric gate's operands so `and(a, b)` and `and(b, a)` share a CSE slot.
fn canonicalize_pair(a: SignalRef, b: SignalRef) -> (SignalRef, SignalRef) {
    if signal_rank(a) <= signal_rank(b) {
        (a, b)
    } else {
        (b, a)
    }
}

fn signal_rank(s: SignalRef) -> (u8, u32) {
    match s {
        SignalRef::Input(i) => (0, i),
        SignalRef::Gate(i) => (1, i),
    }
}

/// `E_LOGIC_UNBOUND_SIGNAL` for `dr`, offering as renames the signals in scope except the `logic`
/// lines' names `unusable` holds.
fn unbound_signal_diagnostic(
    scope: ScopeRef<'_>,
    dr: &DottedRef,
    span: Span,
    ir: &LogicIr,
    bindings_by_lhs: &HashMap<DottedRef, usize>,
    unusable: impl Fn(&DottedRef) -> bool,
    source_label: &str,
) -> Diagnostic {
    let mut candidates: Vec<String> = ir
        .inputs
        .iter()
        .map(|p| p.name.to_string())
        .chain(
            bindings_by_lhs
                .keys()
                .filter(|lhs| !unusable(lhs))
                .map(std::string::ToString::to_string),
        )
        .collect();
    candidates.sort();
    candidates.dedup();
    let label = scope.label();
    let mut diag = Diagnostic::new(
        DiagnosticCode::LogicUnboundSignal,
        span,
        format!(
            "{label} {source_label} references `{dr}`, but no sensor emits it and no `logic` line defines it in this scope",
        ),
    );
    if candidates.is_empty() {
        diag = diag.with_footer(
            "Fix: add a sensor row such as `pressure_plate ... -> sig.<name>` or a `logic sig.<name> = ...` binding in this scope.",
        );
    } else if is_signal_name(dr) {
        let joined = candidates.join(", ");
        diag = diag.with_footer(format!(
            "Valid signals in scope: {joined}. Fix: rename to a defined signal, or drive `{dr}` from a sensor / `logic` line.",
        ));
    } else {
        // A non-signal name cannot be driven, so only a rename is offered.
        let joined = candidates.join(", ");
        diag = diag.with_footer(format!(
            "Valid signals in scope: {joined}. Fix: rename to a defined signal.",
        ));
    }
    diag
}

/// Adds every signal an expression references to `out`.
fn collect_refs(expr: &Expr, out: &mut HashSet<DottedRef>) {
    for_each_ref(expr, &mut |dr| {
        out.insert(dr.clone());
    });
}

/// Calls `visit` with each signal an expression references, in the order it is written.
fn for_each_ref<'e>(expr: &'e Expr, visit: &mut impl FnMut(&'e DottedRef)) {
    match expr {
        Expr::Ref(dr) => visit(dr),
        Expr::Infix { lhs, rhs, .. } => {
            for_each_ref(lhs, visit);
            for_each_ref(rhs, visit);
        }
        Expr::Prefix { operand, .. } | Expr::Apply { operand, .. } => for_each_ref(operand, visit),
        Expr::Call { operands, .. } => {
            for operand in operands {
                for_each_ref(&operand.value, visit);
            }
        }
        _ => {}
    }
}

/// Which scope the pass is working on, as the diagnostics name it.
#[derive(Debug, Clone, Copy)]
struct ScopeRef<'a> {
    kind: ScopeKind,
    name: &'a str,
}

impl ScopeRef<'_> {
    /// `struct=gatehouse:`, the prefix of every finding's primary message.
    fn label(self) -> String {
        format!("{}={}:", self.kind.label(), self.name)
    }
}

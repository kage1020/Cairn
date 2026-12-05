//! `synthesize`: gates in topological order, common subexpressions shared, and one finding per
//! root cause.

use std::fmt::Write as _;

use cairn_lang_core::ast::{DottedRef, Expr, NamedOperand};
use cairn_lang_core::check::Severity;
use cairn_lang_core::intent::IntentModule;
use cairn_lang_core::logic_library::LogicPrimitive;
use cairn_lang_core::{lower, parse};
use cairn_lang_redstone::{DiagnosticCode, GateKind, ScopeKind, SignalRef, synthesize};

use crate::common::{codes, findings, gate_source, line_of, load_example, only, synth_source};

fn count_code(out: &cairn_lang_redstone::SynthOutput, code: DiagnosticCode) -> usize {
    out.diagnostics.iter().filter(|d| d.code == code).count()
}

#[test]
fn redstone_door_synthesises_two_inputs_one_or_gate_one_output() {
    let source = load_example("redstone-door.crn");
    let out = synth_source(&source);

    assert!(
        out.diagnostics
            .iter()
            .all(|d| d.severity() != Severity::Error),
        "clean example must not raise errors: {:?}",
        out.diagnostics,
    );

    let entry = out
        .scoped
        .scopes
        .iter()
        .find(|e| e.kind == ScopeKind::Struct && e.name == "gatehouse")
        .expect("gatehouse struct produced a Logic IR entry");
    let ir = &entry.ir;

    assert_eq!(ir.inputs.len(), 2, "sig.step + sig.exit → 2 input ports");
    let input_names: Vec<String> = ir.inputs.iter().map(|p| p.name.to_string()).collect();
    assert!(
        input_names.contains(&"sig.step".to_string())
            && input_names.contains(&"sig.exit".to_string()),
        "expected sig.step and sig.exit, got {input_names:?}",
    );

    assert_eq!(
        ir.outputs.len(),
        1,
        "one actuator (`door opened_by=sig.open`)"
    );
    assert_eq!(ir.outputs[0].name.to_string(), "sig.open");

    assert_eq!(ir.nodes.len(), 1, "one combinational OR gate");
    assert!(
        matches!(ir.nodes[0].kind, GateKind::Or2 { .. }),
        "gate 0 should be Or2, got {:?}",
        ir.nodes[0].kind,
    );

    let SignalRef::Gate(driver_idx) = ir.outputs[0].driver else {
        panic!(
            "actuator driver should be a gate, got {:?}",
            ir.outputs[0].driver
        );
    };
    assert_eq!(driver_idx, 0);
}

#[test]
fn unbound_signal_reports_e_logic_unbound_signal() {
    let source = "\
@cairn 2026.06

struct s size=1x1
  door id=front side=front at=center
  logic sig.open = sig.undefined
  door[id=front] opened_by=sig.open
";
    let out = synth_source(source);
    let unbound: Vec<_> = out
        .diagnostics
        .iter()
        .filter(|d| d.code == DiagnosticCode::LogicUnboundSignal)
        .collect();
    assert_eq!(
        unbound.len(),
        1,
        "expected exactly one E_LOGIC_UNBOUND_SIGNAL, got: {:?}",
        out.diagnostics,
    );
    assert!(
        unbound[0].primary.contains("sig.undefined"),
        "diagnostic should name the missing signal, got: {}",
        unbound[0].primary,
    );
}

#[test]
fn multiple_drivers_report_e_logic_multiple_drivers() {
    let source = "\
@cairn 2026.06

struct s size=1x1
  pressure_plate id=p1 at=front.outside offset=0 y=0 -> sig.a
  pressure_plate id=p2 at=inside.front offset=0 y=0 -> sig.b
  logic sig.dup = sig.a
  logic sig.dup = sig.b
  door id=front side=front at=center
  door[id=front] opened_by=sig.dup
";
    let out = synth_source(source);
    let duplicates: Vec<_> = out
        .diagnostics
        .iter()
        .filter(|d| d.code == DiagnosticCode::LogicMultipleDrivers)
        .collect();
    assert_eq!(
        duplicates.len(),
        1,
        "expected one E_LOGIC_MULTIPLE_DRIVERS, got: {:?}",
        out.diagnostics,
    );
    assert!(
        duplicates[0]
            .notes
            .iter()
            .any(|n| n.message == "first declared here"),
        "duplicate diagnostic should include a `first declared here` note",
    );
}

#[test]
fn cyclic_bindings_report_e_logic_cycle() {
    let source = "\
@cairn 2026.06

struct s size=1x1
  logic sig.a = sig.b
  logic sig.b = sig.a
  door id=front side=front at=center
  door[id=front] opened_by=sig.a
";
    let out = synth_source(source);
    assert_eq!(
        findings(source, &out.diagnostics),
        [(
            "E_LOGIC_CYCLE",
            "logic sig.a = sig.b",
            "struct=s: `logic sig.a = ...` depends on itself through the signal graph: `sig.a` \
             reads `sig.b`, which reads `sig.a`"
                .to_owned(),
            vec![
                (
                    Some("logic sig.b = sig.a"),
                    "`sig.b` reads `sig.a` here".to_owned()
                ),
                (None, CYCLE_FIX.to_owned()),
            ],
        )],
    );
}

const CYCLE_FIX: &str = "Fix: break the cycle by driving one of the signals from a sensor. A \
                         `latch` or `counter` holds its state inside its own cell, so it stands \
                         in for a loop of `logic` lines, and one that reads its own output back \
                         closes the loop again.";

#[test]
fn a_cycle_names_each_signal_on_its_loop_and_notes_each_other_line() {
    let source = gate_source(concat!(
        "  pressure_plate id=p at=front.outside offset=0 y=0 -> sig.a\n",
        "  logic sig.o = sig.q\n",
        "  logic sig.q = sig.p and sig.a\n",
        "  logic sig.p = delay(sig.r, 1)\n",
        "  logic sig.r = not sig.q\n",
        "  door id=front side=front at=center\n",
        "  door[id=front] opened_by=sig.o\n",
    ));
    let out = synth_source(&source);
    assert_eq!(
        findings(&source, &out.diagnostics),
        [(
            "E_LOGIC_CYCLE",
            "logic sig.q = sig.p and sig.a",
            "struct=gate: `logic sig.q = ...` depends on itself through the signal graph: \
             `sig.q` reads `sig.p`, which reads `sig.r`, which reads `sig.q`"
                .to_owned(),
            vec![
                (
                    Some("logic sig.p = delay(sig.r, 1)"),
                    "`sig.p` reads `sig.r` here".to_owned(),
                ),
                (
                    Some("logic sig.r = not sig.q"),
                    "`sig.r` reads `sig.q` here".to_owned(),
                ),
                (None, CYCLE_FIX.to_owned()),
            ],
        )],
    );
}

#[test]
fn a_signal_whose_line_reads_it_is_named_alone_on_its_loop() {
    let source = gate_source(concat!(
        "  pressure_plate id=p at=front.outside offset=0 y=0 -> sig.a\n",
        "  logic sig.q = sig.q and sig.a\n",
        "  door id=front side=front at=center\n",
        "  door[id=front] opened_by=sig.q\n",
    ));
    let out = synth_source(&source);
    assert_eq!(
        findings(&source, &out.diagnostics),
        [(
            "E_LOGIC_CYCLE",
            "logic sig.q = sig.q and sig.a",
            "struct=gate: `logic sig.q = ...` depends on itself through the signal graph: \
             `sig.q` reads itself"
                .to_owned(),
            vec![(None, CYCLE_FIX.to_owned())],
        )],
    );
}

#[test]
fn a_cycle_stands_on_its_first_line_whichever_line_lowering_enters_it_by() {
    let source = gate_source(concat!(
        "  pressure_plate id=p at=front.outside offset=0 y=0 -> sig.a\n",
        "  logic sig.o = sig.p\n",
        "  logic sig.q = sig.p and sig.a\n",
        "  logic sig.p = delay(sig.q, 1)\n",
        "  door id=front side=front at=center\n",
        "  door[id=front] opened_by=sig.o\n",
    ));
    let out = synth_source(&source);
    assert_eq!(
        findings(&source, &out.diagnostics),
        [(
            "E_LOGIC_CYCLE",
            "logic sig.q = sig.p and sig.a",
            "struct=gate: `logic sig.q = ...` depends on itself through the signal graph: \
             `sig.q` reads `sig.p`, which reads `sig.q`"
                .to_owned(),
            vec![
                (
                    Some("logic sig.p = delay(sig.q, 1)"),
                    "`sig.p` reads `sig.q` here".to_owned(),
                ),
                (None, CYCLE_FIX.to_owned()),
            ],
        )],
    );
}

#[test]
fn a_line_several_cycles_run_through_carries_one_finding() {
    let source = gate_source(concat!(
        "  logic sig.x = sig.y1 and sig.y2 and sig.y3\n",
        "  logic sig.y1 = not sig.x\n",
        "  logic sig.y2 = not sig.x\n",
        "  logic sig.y3 = not sig.x\n",
        "  door id=front side=front at=center\n",
        "  door[id=front] opened_by=sig.x\n",
    ));
    let out = synth_source(&source);
    assert_eq!(
        findings(&source, &out.diagnostics),
        [(
            "E_LOGIC_CYCLE",
            "logic sig.x = sig.y1 and sig.y2 and sig.y3",
            "struct=gate: `logic sig.x = ...` depends on itself through the signal graph: \
             `sig.x` reads `sig.y1`, which reads `sig.x`"
                .to_owned(),
            vec![
                (
                    Some("logic sig.y1 = not sig.x"),
                    "`sig.y1` reads `sig.x` here".to_owned(),
                ),
                (None, CYCLE_FIX.to_owned()),
            ],
        )],
    );
}

/// A cycle of `count` lines, `sig.c1` reading `sig.c2` and so on back to `sig.c1`.
fn ring(count: usize) -> String {
    let mut body = String::new();
    for line in 1..=count {
        let next = line % count + 1;
        writeln!(body, "  logic sig.c{line} = not sig.c{next}").expect("writing to a String");
    }
    body.push_str("  door id=front side=front at=center\n  door[id=front] opened_by=sig.c1\n");
    gate_source(&body)
}

#[test]
fn a_long_cycle_notes_three_lines_and_counts_the_rest() {
    let source = ring(6);
    let out = synth_source(&source);
    let lines: Vec<String> = (1..=6)
        .map(|line| format!("logic sig.c{line} = not sig.c{}", line % 6 + 1))
        .collect();
    let noted = |line: usize| {
        (
            Some(lines[line - 1].as_str()),
            format!("`sig.c{line}` reads `sig.c{}` here", line + 1),
        )
    };
    assert_eq!(
        findings(&source, &out.diagnostics),
        [(
            "E_LOGIC_CYCLE",
            "logic sig.c1 = not sig.c2",
            "struct=gate: `logic sig.c1 = ...` depends on itself through the signal graph: \
             `sig.c1` reads `sig.c2`, which reads `sig.c3`, which reads `sig.c4`, which leads \
             back to `sig.c1` through 2 more lines"
                .to_owned(),
            vec![noted(2), noted(3), noted(4), (None, CYCLE_FIX.to_owned())],
        )],
    );
    let path = |count| {
        only(&synth_source(&ring(count)), DiagnosticCode::LogicCycle)
            .primary
            .clone()
    };
    assert_eq!(
        path(4),
        "struct=gate: `logic sig.c1 = ...` depends on itself through the signal graph: `sig.c1` \
         reads `sig.c2`, which reads `sig.c3`, which reads `sig.c4`, which reads `sig.c1`",
    );
    assert_eq!(
        path(5),
        "struct=gate: `logic sig.c1 = ...` depends on itself through the signal graph: `sig.c1` \
         reads `sig.c2`, which reads `sig.c3`, which reads `sig.c4`, which leads back to `sig.c1` \
         through 1 more line",
    );
}

#[test]
fn an_unbound_signal_with_no_rename_left_asks_for_a_driver() {
    let source = gate_source(concat!(
        "  logic sig.x = not sig.zz\n",
        "  logic sig.o = sig.x\n",
        "  door id=front side=front at=center\n",
        "  door[id=front] opened_by=sig.o\n",
    ));
    let out = synth_source(&source);
    assert_eq!(
        findings(&source, &out.diagnostics),
        [(
            "E_LOGIC_UNBOUND_SIGNAL",
            "logic sig.x = not sig.zz",
            "struct=gate: `logic` binding references `sig.zz`, but no sensor emits it and no \
             `logic` line defines it in this scope"
                .to_owned(),
            vec![(
                None,
                "Fix: add a sensor row such as `pressure_plate ... -> sig.<name>` or a `logic \
                 sig.<name> = ...` binding in this scope."
                    .to_owned(),
            )],
        )],
    );
}

#[test]
fn an_unbound_signal_is_offered_no_line_that_already_failed() {
    let source = gate_source(concat!(
        "  pressure_plate id=p at=front.outside offset=0 y=0 -> sig.a\n",
        "  logic sig.x = not sig.u1\n",
        "  logic sig.y = not sig.u2\n",
        "  logic sig.o = sig.a and sig.y or sig.x\n",
        "  door id=front side=front at=center\n",
        "  door[id=front] opened_by=sig.o\n",
    ));
    let out = synth_source(&source);
    let footers: Vec<(&str, &str)> = out
        .diagnostics
        .iter()
        .map(|d| (&source[d.span.clone()], d.notes[0].message.as_str()))
        .collect();
    assert_eq!(
        footers,
        [
            (
                "logic sig.x = not sig.u1",
                "Valid signals in scope: sig.a, sig.y. Fix: rename to a defined signal, or drive \
                 `sig.u1` from a sensor / `logic` line.",
            ),
            (
                "logic sig.y = not sig.u2",
                "Valid signals in scope: sig.a. Fix: rename to a defined signal, or drive \
                 `sig.u2` from a sensor / `logic` line.",
            ),
        ],
    );
}

#[test]
fn a_line_that_loses_to_another_driver_reads_nothing_for_the_rename_list() {
    let source = gate_source(concat!(
        "  pressure_plate id=p at=front.outside offset=0 y=0 -> sig.a\n",
        "  logic sig.k = not sig.a\n",
        "  logic sig.k = sig.p\n",
        "  logic sig.p = not sig.zz\n",
        "  logic sig.o = sig.k or sig.p\n",
        "  door id=front side=front at=center\n",
        "  door[id=front] opened_by=sig.o\n",
    ));
    let out = synth_source(&source);
    let unbound = only(&out, DiagnosticCode::LogicUnboundSignal);
    assert_eq!(
        unbound.notes[0].message,
        "Valid signals in scope: sig.a, sig.k. Fix: rename to a defined signal, or drive `sig.zz` \
         from a sensor / `logic` line.",
    );
}

#[test]
fn an_unbound_line_upstream_of_a_cycle_is_offered_nothing_on_or_past_it() {
    let source = gate_source(concat!(
        "  pressure_plate id=s at=front.outside offset=0 y=0 -> sig.a\n",
        "  logic sig.p = not sig.zz\n",
        "  logic sig.q = sig.p and sig.r\n",
        "  logic sig.r = not sig.q\n",
        "  logic sig.o = sig.q or sig.a\n",
        "  door id=front side=front at=center\n",
        "  door[id=front] opened_by=sig.o\n",
    ));
    let out = synth_source(&source);
    assert_eq!(
        findings(&source, &out.diagnostics),
        [
            (
                "E_LOGIC_UNBOUND_SIGNAL",
                "logic sig.p = not sig.zz",
                "struct=gate: `logic` binding references `sig.zz`, but no sensor emits it and no \
                 `logic` line defines it in this scope"
                    .to_owned(),
                vec![(
                    None,
                    "Valid signals in scope: sig.a. Fix: rename to a defined signal, or drive \
                     `sig.zz` from a sensor / `logic` line."
                        .to_owned(),
                )],
            ),
            (
                "E_LOGIC_CYCLE",
                "logic sig.q = sig.p and sig.r",
                "struct=gate: `logic sig.q = ...` depends on itself through the signal graph: \
                 `sig.q` reads `sig.r`, which reads `sig.q`"
                    .to_owned(),
                vec![
                    (
                        Some("logic sig.r = not sig.q"),
                        "`sig.r` reads `sig.q` here".to_owned(),
                    ),
                    (None, CYCLE_FIX.to_owned()),
                ],
            ),
        ],
    );
}

/// `sig.k` reads only the sensor, so it stays on the list beside it.
#[test]
fn an_unbound_signal_is_offered_no_rename_that_would_read_its_line_back() {
    let source = gate_source(concat!(
        "  pressure_plate id=p at=front.outside offset=0 y=0 -> sig.a\n",
        "  logic sig.k = not sig.a\n",
        "  logic sig.q = sig.p and sig.a\n",
        "  logic sig.p = not sig.zz\n",
        "  logic sig.o = sig.q or sig.k\n",
        "  door id=front side=front at=center\n",
        "  door[id=front] opened_by=sig.o\n",
    ));
    let out = synth_source(&source);
    assert_eq!(
        findings(&source, &out.diagnostics),
        [(
            "E_LOGIC_UNBOUND_SIGNAL",
            "logic sig.p = not sig.zz",
            "struct=gate: `logic` binding references `sig.zz`, but no sensor emits it and no \
             `logic` line defines it in this scope"
                .to_owned(),
            vec![(
                None,
                "Valid signals in scope: sig.a, sig.k. Fix: rename to a defined signal, or drive \
                 `sig.zz` from a sensor / `logic` line."
                    .to_owned(),
            )],
        )],
    );
}

#[test]
fn unused_logic_binding_warns_and_still_synthesises() {
    let source = "\
@cairn 2026.06

struct s size=1x1
  pressure_plate id=p at=front.outside offset=0 y=0 -> sig.step
  logic sig.dead = sig.step
  door id=front side=front at=center
  door[id=front] opened_by=sig.step
";
    let out = synth_source(source);
    let warns: Vec<_> = out
        .diagnostics
        .iter()
        .filter(|d| d.code == DiagnosticCode::LogicUnusedSignal)
        .collect();
    assert_eq!(
        warns.len(),
        1,
        "expected one W_LOGIC_UNUSED_SIGNAL, got: {:?}",
        out.diagnostics,
    );

    let has_error = out
        .diagnostics
        .iter()
        .any(|d| d.severity() == Severity::Error);
    assert!(!has_error, "warning must not block IR construction");

    assert!(
        out.scoped.scopes.iter().any(|e| e.name == "s"),
        "the scope should still round-trip a Logic IR when only warnings fire",
    );
}

/// `E_UNSUPPORTED_NESTING`'s note says these members produce no blocks, not that they are gone;
/// this holds the note to that.
#[test]
fn signals_reach_synthesis_from_a_body_that_produces_no_blocks() {
    let source = "@cairn 2026.06

struct s size=1x1
  walls class=outer mat_slot=wall height=3
    pressure_plate id=p at=front.outside offset=0 y=0 -> sig.step
    logic sig.open = sig.step
    door id=front side=front at=center
    door[id=front] opened_by=sig.open
";
    let out = synth_source(source);
    let entry = out
        .scoped
        .scopes
        .iter()
        .find(|e| e.name == "s")
        .expect("a body under a non-`level` member still produces a scope entry");
    assert_eq!(entry.ir.inputs.len(), 1);
    assert_eq!(entry.ir.outputs.len(), 1);
    assert!(
        out.diagnostics
            .iter()
            .all(|d| d.severity() != Severity::Error),
        "synthesis must not raise errors: {:?}",
        out.diagnostics,
    );
}

#[test]
fn nested_level_body_collects_signals() {
    let source = "\
@cairn 2026.06

struct s size=1x1
  level y=0
    pressure_plate id=p at=front.outside offset=0 y=0 -> sig.step
    logic sig.open = sig.step
    door id=front side=front at=center
    door[id=front] opened_by=sig.open
";
    let out = synth_source(source);
    let entry = out
        .scoped
        .scopes
        .iter()
        .find(|e| e.name == "s")
        .expect("nested body still produces a scope entry");
    assert_eq!(entry.ir.inputs.len(), 1);
    assert_eq!(entry.ir.outputs.len(), 1);
    assert!(
        out.diagnostics
            .iter()
            .all(|d| d.severity() != Severity::Error),
        "nested lowering must not raise errors: {:?}",
        out.diagnostics,
    );
}

#[test]
fn common_subexpressions_share_a_single_gate() {
    let source = "\
@cairn 2026.06

struct s size=1x1
  pressure_plate id=p1 at=front.outside offset=0 y=0 -> sig.a
  pressure_plate id=p2 at=inside.front offset=0 y=0 -> sig.b
  logic sig.x = sig.a or sig.b
  logic sig.y = sig.a or sig.b
  door id=front side=front at=center
  door id=back side=back at=center
  door[id=front] opened_by=sig.x
  door[id=back] opened_by=sig.y
";
    let out = synth_source(source);
    let entry = out
        .scoped
        .scopes
        .iter()
        .find(|e| e.name == "s")
        .expect("scope entry present");
    assert_eq!(entry.ir.nodes.len(), 1, "single OR2 gate after CSE");
    assert!(matches!(entry.ir.nodes[0].kind, GateKind::Or2 { .. }));
}

#[test]
fn commutative_cse_shares_a_gate_when_operand_order_flips() {
    let source = "\
@cairn 2026.06

struct s size=1x1
  pressure_plate id=p1 at=front.outside offset=0 y=0 -> sig.a
  pressure_plate id=p2 at=inside.front offset=0 y=0 -> sig.b
  logic sig.x = sig.a or sig.b
  logic sig.y = sig.b or sig.a
  door id=front side=front at=center
  door id=back side=back at=center
  door[id=front] opened_by=sig.x
  door[id=back] opened_by=sig.y
";
    let out = synth_source(source);
    let entry = out
        .scoped
        .scopes
        .iter()
        .find(|e| e.name == "s")
        .expect("scope entry present");
    assert_eq!(
        entry.ir.nodes.len(),
        1,
        "commutative CSE should collapse to a single OR node, got {:?}",
        entry.ir.nodes,
    );
}

#[test]
fn and_gate_lowers_with_two_inputs() {
    let source = "\
@cairn 2026.06

struct s size=1x1
  pressure_plate id=p1 at=front.outside offset=0 y=0 -> sig.a
  pressure_plate id=p2 at=inside.front offset=0 y=0 -> sig.b
  logic sig.out = sig.a and sig.b
  door id=front side=front at=center
  door[id=front] opened_by=sig.out
";
    let out = synth_source(source);
    let entry = out
        .scoped
        .scopes
        .iter()
        .find(|e| e.name == "s")
        .expect("scope entry present");
    assert_eq!(entry.ir.nodes.len(), 1);
    let GateKind::And2 { a, b } = entry.ir.nodes[0].kind else {
        panic!("expected And2, got {:?}", entry.ir.nodes[0].kind);
    };
    assert!(matches!(a, SignalRef::Input(_)));
    assert!(matches!(b, SignalRef::Input(_)));
}

#[test]
fn not_gate_lowers_with_one_input() {
    let source = "\
@cairn 2026.06

struct s size=1x1
  pressure_plate id=p at=front.outside offset=0 y=0 -> sig.a
  logic sig.out = not sig.a
  door id=front side=front at=center
  door[id=front] opened_by=sig.out
";
    let out = synth_source(source);
    let entry = out
        .scoped
        .scopes
        .iter()
        .find(|e| e.name == "s")
        .expect("scope entry present");
    assert_eq!(entry.ir.nodes.len(), 1);
    let GateKind::Not { a } = entry.ir.nodes[0].kind else {
        panic!("expected Not, got {:?}", entry.ir.nodes[0].kind);
    };
    assert!(matches!(a, SignalRef::Input(_)));
}

#[test]
fn topologically_ordered_multi_gate_dag() {
    let source = "\
@cairn 2026.06

struct s size=1x1
  pressure_plate id=p1 at=front.outside offset=0 y=0 -> sig.a
  pressure_plate id=p2 at=inside.front offset=0 y=0 -> sig.b
  logic sig.out = sig.mid and sig.tail
  logic sig.mid = sig.a or sig.b
  logic sig.tail = not sig.a
  door id=front side=front at=center
  door[id=front] opened_by=sig.out
";
    let out = synth_source(source);
    let entry = out
        .scoped
        .scopes
        .iter()
        .find(|e| e.name == "s")
        .expect("scope entry present");
    let ir = &entry.ir;
    assert_eq!(ir.nodes.len(), 3, "three gates: OR, NOT, AND");

    for (idx, node) in ir.nodes.iter().enumerate() {
        let this_idx = u32::try_from(idx).expect("small index");
        let mut seen = Vec::new();
        node.kind.each_input(|r| seen.push(r));
        for r in seen {
            match r {
                SignalRef::Input(i) => assert!(
                    (i as usize) < ir.inputs.len(),
                    "input index out of range at gate {idx}",
                ),
                SignalRef::Gate(j) => assert!(
                    j < this_idx,
                    "gate {idx} operand references gate {j} which is not earlier",
                ),
            }
        }
    }
}

#[test]
fn cascade_suppression_reports_single_root_cause_for_shared_unbound() {
    let source = "\
@cairn 2026.06

struct s size=1x1
  logic sig.x = sig.undef
  door id=front side=front at=center
  door[id=front] opened_by=sig.undef
";
    let out = synth_source(source);
    assert_eq!(
        count_code(&out, DiagnosticCode::LogicUnboundSignal),
        1,
        "cascade suppression should collapse to a single finding, got: {:?}",
        out.diagnostics,
    );
}

#[test]
fn actuator_side_unbound_signal_flags_the_driver_arg() {
    let source = "\
@cairn 2026.06

struct s size=1x1
  door id=front side=front at=center
  door[id=front] opened_by=sig.ghost
";
    let out = synth_source(source);
    let unbound: Vec<_> = out
        .diagnostics
        .iter()
        .filter(|d| d.code == DiagnosticCode::LogicUnboundSignal)
        .collect();
    assert_eq!(unbound.len(), 1);
    assert!(
        unbound[0].primary.contains("sig.ghost"),
        "expected the signal name in the primary, got: {}",
        unbound[0].primary,
    );
    assert!(
        unbound[0].primary.contains("actuator argument"),
        "primary should distinguish the actuator source, got: {}",
        unbound[0].primary,
    );
}

#[test]
fn sensor_and_logic_lhs_collision_reports_e_logic_multiple_drivers() {
    let source = "\
@cairn 2026.06

struct s size=1x1
  pressure_plate id=p at=front.outside offset=0 y=0 -> sig.step
  logic sig.step = sig.step
  door id=front side=front at=center
  door[id=front] opened_by=sig.step
";
    let out = synth_source(source);
    let dups: Vec<_> = out
        .diagnostics
        .iter()
        .filter(|d| d.code == DiagnosticCode::LogicMultipleDrivers)
        .collect();
    assert_eq!(dups.len(), 1);
    assert!(
        dups[0]
            .notes
            .iter()
            .any(|n| n.message == "sensor emits this signal here"),
        "sensor-collision diagnostic should note the sensor source, got: {:?}",
        dups[0].notes,
    );
}

#[test]
fn self_referential_binding_reports_e_logic_cycle() {
    let source = "\
@cairn 2026.06

struct s size=1x1
  logic sig.a = sig.a
  door id=front side=front at=center
  door[id=front] opened_by=sig.a
";
    let out = synth_source(source);
    assert_eq!(
        findings(source, &out.diagnostics),
        [(
            "E_LOGIC_CYCLE",
            "logic sig.a = sig.a",
            "struct=s: `logic sig.a = ...` depends on itself through the signal graph: `sig.a` \
             reads itself"
                .to_owned(),
            vec![(None, CYCLE_FIX.to_owned())],
        )],
    );
}

#[test]
fn multiple_independent_unbound_refs_in_one_rhs_all_reported() {
    let source = "\
@cairn 2026.06

struct s size=1x1
  logic sig.out = sig.undef1 or sig.undef2
  door id=front side=front at=center
  door[id=front] opened_by=sig.out
";
    let out = synth_source(source);
    let unbound: Vec<_> = out
        .diagnostics
        .iter()
        .filter(|d| d.code == DiagnosticCode::LogicUnboundSignal)
        .collect();
    assert_eq!(
        unbound.len(),
        2,
        "expected two independent unbound findings, got: {:?}",
        out.diagnostics,
    );
    let primaries: String = unbound.iter().map(|d| d.primary.as_str()).collect();
    assert!(primaries.contains("sig.undef1"), "sig.undef1 must be named");
    assert!(primaries.contains("sig.undef2"), "sig.undef2 must be named");
}

#[test]
fn a_primitive_in_a_notation_it_has_no_gate_in_still_reports_its_operands() {
    let unbound = "E_LOGIC_UNBOUND_SIGNAL";
    let unsupported = "E_LOGIC_UNSUPPORTED_PRIMITIVE";
    for (expression, primitive, expected_codes, primary, footer) in [
        (
            "sig.nope1 and sig.nope2",
            LogicPrimitive::Not,
            &[unbound, unbound, unsupported][..],
            "struct=s: logic expression applies `not` between two operands, which the logic \
             lowering has no gate for",
            "Fix: write `not` before its one operand",
        ),
        (
            "not sig.nope1",
            LogicPrimitive::And,
            &[unbound, unsupported][..],
            "struct=s: logic expression applies `and` before one operand, which the logic \
             lowering has no gate for",
            "Fix: write `and` between its two operands",
        ),
        (
            "sig.nope1 and sig.nope2",
            LogicPrimitive::Mux,
            &[unbound, unbound, unsupported][..],
            "struct=s: logic expression applies `mux` between two operands, which the logic \
             lowering has no gate for",
            "Fix: write `mux` with every operand named once, as in `mux(sel=…, a=…, b=…)`",
        ),
        (
            "mux(sel=sig.nope1, a=sig.nope2, b=sig.nope3)",
            LogicPrimitive::Or,
            &[unbound, unbound, unbound, unsupported][..],
            "struct=s: logic expression applies `or` called with named operands, which the logic \
             lowering has no gate for",
            "Fix: write `or` between its two operands",
        ),
        (
            "delay(sig.nope1, 2)",
            LogicPrimitive::EdgeRising,
            &[unbound, unsupported][..],
            "struct=s: logic expression applies `edge_rising` to one operand and 2 stages, which \
             the logic lowering has no gate for",
            "Fix: write `edge_rising` applied to its one operand, as in `edge_rising(…)`",
        ),
        (
            "edge_rising(sig.nope1)",
            LogicPrimitive::Delay,
            &[unbound, unsupported][..],
            "struct=s: logic expression applies `delay` to one operand, which the logic lowering \
             has no gate for",
            "Fix: write `delay` applied to its operand and a stage count of at least 1, as in \
             `delay(…, N)`",
        ),
        (
            "edge_falling(sig.nope1)",
            LogicPrimitive::Latch,
            &[unbound, unsupported][..],
            "struct=s: logic expression applies `latch` to one operand, which the logic lowering \
             has no gate for",
            "Fix: write `latch` with every operand named once, as in `latch(set=…, reset=…)`",
        ),
        (
            "latch(set=sig.nope1, reset=sig.nope2)",
            LogicPrimitive::Counter,
            &[unbound, unbound, unsupported][..],
            "struct=s: logic expression applies `counter` called with named operands, which the \
             logic lowering has no gate for",
            "Fix: write `counter` applied to its operand and a stage count of at least 1, as in \
             `counter(…, N)`",
        ),
    ] {
        let source = format!(
            "struct s size=1x1\n  logic sig.out = {expression}\n  \
             door id=front side=front at=center\n  door[id=front] opened_by=sig.out\n"
        );
        let mut intent = lower(&parse(&source).expect("parse"));
        match &mut intent.structs[0].logic[0].rhs {
            Expr::Infix { primitive: p, .. }
            | Expr::Prefix { primitive: p, .. }
            | Expr::Call { primitive: p, .. }
            | Expr::Apply { primitive: p, .. } => *p = primitive,
            other => panic!("{expression:?}: expected a primitive, got {other:?}"),
        }
        let out = synthesize(&intent);
        assert_eq!(codes(&out), expected_codes, "{expression:?}");
        let finding = only(&out, DiagnosticCode::LogicUnsupportedPrimitive);
        assert_eq!(finding.primary, primary, "{expression:?}");
        let notes: Vec<&str> = finding.notes.iter().map(|n| n.message.as_str()).collect();
        assert_eq!(notes, [footer], "{expression:?}");
    }
}

/// The intent of `logic sig.out = mux(…)` feeding a door below `lines`, its call rebuilt with an
/// operand per pair of `operands`, each valued its signal.
fn hand_built_call(lines: &str, operands: &[(&'static str, &str)]) -> IntentModule {
    let source = format!(
        "struct s size=1x1\n{lines}  logic sig.out = mux(sel=sig.s, a=sig.a, b=sig.b)\n  \
         door id=front side=front at=center\n  door[id=front] opened_by=sig.out\n"
    );
    let mut intent = lower(&parse(&source).expect("parse"));
    let Expr::Call { operands: held, .. } = &mut intent.structs[0].logic[0].rhs else {
        panic!("expected a call");
    };
    *held = operands
        .iter()
        .map(|&(name, signal)| NamedOperand {
            name,
            value: Expr::Ref(DottedRef::new("sig".to_owned(), vec![signal.to_owned()])),
        })
        .collect();
    intent
}

#[test]
fn a_call_built_with_its_operands_out_of_order_lowers_each_by_name() {
    let plates = "  pressure_plate id=p0 at=front.outside offset=0 y=0 -> sig.s\n  \
                  pressure_plate id=p1 at=inside.front offset=0 y=0 -> sig.a\n  \
                  pressure_plate id=p2 at=inside.back offset=0 y=0 -> sig.b\n";
    let intent = hand_built_call(plates, &[("b", "b"), ("a", "a"), ("sel", "s")]);
    let out = synthesize(&intent);
    assert_eq!(codes(&out), Vec::<&str>::new());
    let gates: Vec<GateKind> = out.scoped.scopes[0]
        .ir
        .nodes
        .iter()
        .map(|node| node.kind)
        .collect();
    assert_eq!(
        gates,
        [GateKind::Mux {
            sel: SignalRef::Input(0),
            a: SignalRef::Input(1),
            b: SignalRef::Input(2),
        }],
    );
}

#[test]
fn a_call_built_with_the_wrong_operands_is_refused_for_what_is_wrong_with_them() {
    let unbound = "E_LOGIC_UNBOUND_SIGNAL";
    let unsupported = "E_LOGIC_UNSUPPORTED_PRIMITIVE";
    for (operands, expected_codes, as_written) in [
        (
            &[("sel", "x0"), ("a", "x1")][..],
            &[unbound, unbound, unsupported][..],
            "without its operand `b`",
        ),
        (
            &[][..],
            &[unsupported][..],
            "without its operands `sel`, `a` and `b`",
        ),
        (
            &[("sel", "x0"), ("a", "x1"), ("a", "x2")][..],
            &[unbound, unbound, unbound, unsupported][..],
            "naming `a` more than once and without its operand `b`",
        ),
        (
            &[("sel", "x0"), ("a", "x1"), ("c", "x2")][..],
            &[unbound, unbound, unbound, unsupported][..],
            "with the unknown operand `c` and without its operand `b`",
        ),
        (
            &[
                ("sel", "x0"),
                ("a", "x1"),
                ("b", "x2"),
                ("c", "x3"),
                ("a", "x4"),
            ][..],
            &[unbound, unbound, unbound, unbound, unbound, unsupported][..],
            "with the unknown operand `c` and naming `a` more than once",
        ),
    ] {
        let out = synthesize(&hand_built_call("", operands));
        assert_eq!(codes(&out), expected_codes, "{operands:?}");
        let finding = only(&out, DiagnosticCode::LogicUnsupportedPrimitive);
        assert_eq!(
            finding.primary,
            format!(
                "struct=s: logic expression applies `mux` {as_written}, which the logic lowering \
                 has no gate for"
            ),
            "{operands:?}",
        );
        let notes: Vec<&str> = finding.notes.iter().map(|n| n.message.as_str()).collect();
        assert_eq!(
            notes,
            ["Fix: write `mux` with every operand named once, as in `mux(sel=…, a=…, b=…)`"],
            "{operands:?}",
        );
    }
}

/// The walk reaches the `level`-nested `assert` first, though it is written below.
#[test]
fn an_unbound_assert_signal_is_reported_at_its_first_use_in_the_file() {
    let source = "\
struct s size=5x5
  pressure_plate id=p at=front.outside offset=0 y=0 -> sig.a
  logic sig.o = not sig.a
  assert truth(sig.zz -> sig.o) { 0 -> 1; 1 -> 0 }
  level y=0
    assert truth(sig.zz -> sig.o) { 0 -> 1; 1 -> 0 }
";
    let out = synth_source(source);
    let unbound: Vec<_> = out
        .diagnostics
        .iter()
        .filter(|d| d.code == DiagnosticCode::LogicUnboundSignal)
        .collect();
    assert_eq!(
        unbound.len(),
        1,
        "one name, one finding: {:?}",
        out.diagnostics
    );
    assert_eq!(
        line_of(source, unbound[0].span.start),
        4,
        "the first `assert` naming `sig.zz` is on line 4: {:?}",
        unbound[0],
    );
}

const NESTING_FIX: &str = "Fix: declare each `logic` binding after the ones it references. A \
                           binding is lowered by descending into whatever it names, so a chain \
                           written in reverse nests each binding's expression inside the one \
                           that references it, while the same graph in dependency order nests \
                           none.";

#[derive(Debug)]
struct NestingRefusal {
    line: usize,
    primary: String,
    noted: Vec<(usize, String)>,
    footers: Vec<String>,
}

fn nesting_refusals(source: &str) -> Vec<NestingRefusal> {
    synth_source(source)
        .diagnostics
        .iter()
        .filter(|d| d.code == DiagnosticCode::LogicNestingTooDeep)
        .map(|d| NestingRefusal {
            line: line_of(source, d.span.start),
            primary: d.primary.clone(),
            noted: d
                .notes
                .iter()
                .filter_map(|n| {
                    n.span
                        .as_ref()
                        .map(|span| (line_of(source, span.start), n.message.clone()))
                })
                .collect(),
            footers: d
                .notes
                .iter()
                .filter(|n| n.span.is_none())
                .map(|n| n.message.clone())
                .collect(),
        })
        .collect()
}

/// `stages` bindings of `ands` `and`s each, in reverse dependency order from line 4, after an
/// unrelated binding on line 3 that the chain's count and anchor must leave out.
fn reverse_chain_after_an_unrelated_binding(stages: usize, ands: usize) -> String {
    let tail = " and sig.a".repeat(ands);
    let mut source = String::from(
        "struct s size=5x5\n  \
         pressure_plate id=p at=front.outside offset=0 y=0 -> sig.a\n  \
         logic sig.u = not sig.a\n",
    );
    for stage in 1..stages {
        let _ = writeln!(source, "  logic sig.x{stage} = sig.x{}{tail}", stage + 1);
    }
    let _ = writeln!(source, "  logic sig.x{stages} = sig.a{tail}");
    source.push_str("  door id=d side=front at=center\n  door[id=d] opened_by=sig.x1\n");
    source
}

#[test]
fn a_nesting_refusal_counts_its_chain_and_stands_on_where_it_starts() {
    let found = nesting_refusals(&reverse_chain_after_an_unrelated_binding(3, 90));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0]
            .primary
            .contains("inside 3 chained bindings, starting with this one"),
        "the count is the chain's own: {}",
        found[0].primary,
    );
    assert_eq!(found[0].line, 4, "on `sig.x1`, not on `sig.u`");
    assert_eq!(
        found[0].noted,
        [
            (
                5,
                "chained binding 2 of 3, declared after the first".to_owned()
            ),
            (
                6,
                "chained binding 3 of 3, declared after the first".to_owned()
            ),
        ],
    );
    assert_eq!(found[0].footers, [NESTING_FIX]);
}

#[test]
fn a_nesting_refusal_notes_three_bindings_and_counts_the_rest() {
    for (stages, ands, more) in [
        (4, 84, None),
        (
            5,
            55,
            Some("and 1 more chained binding, declared after the first"),
        ),
        (
            6,
            50,
            Some("and 2 more chained bindings, each declared after the first"),
        ),
    ] {
        let found = nesting_refusals(&reverse_chain_after_an_unrelated_binding(stages, ands));
        assert_eq!(found.len(), 1, "{stages} x {ands}: {found:?}");
        let found = &found[0];
        assert!(
            found.primary.contains(&format!(
                "inside {stages} chained bindings, starting with this one"
            )),
            "{stages} x {ands}: the count is the chain's, not the scope's: {}",
            found.primary,
        );
        assert_eq!(found.line, 4, "{stages} x {ands}: on `sig.x1`");
        assert_eq!(
            found.noted,
            (2..=4)
                .map(|position| (
                    position + 3,
                    format!("chained binding {position} of {stages}, declared after the first"),
                ))
                .collect::<Vec<_>>(),
            "{stages} x {ands}: a note on each of the next three, in the order entered",
        );
        let footers: Vec<&str> = found.footers.iter().map(String::as_str).collect();
        let expected: Vec<&str> = more.into_iter().chain([NESTING_FIX]).collect();
        assert_eq!(footers, expected, "{stages} x {ands}");
    }
}

#[test]
fn two_chains_from_one_binding_are_two_nesting_refusals() {
    let tail = " and sig.a".repeat(63);
    let mut source = String::from(
        "struct s size=5x5\n  \
         pressure_plate id=p at=front.outside offset=0 y=0 -> sig.a\n  \
         logic sig.top = sig.p1 or sig.q1\n",
    );
    for branch in ["p", "q"] {
        for stage in 1..5 {
            let _ = writeln!(
                source,
                "  logic sig.{branch}{stage} = sig.{branch}{}{tail}",
                stage + 1
            );
        }
        let _ = writeln!(source, "  logic sig.{branch}5 = sig.a{tail}");
    }
    source.push_str("  door id=d side=front at=center\n  door[id=d] opened_by=sig.top\n");

    let found = nesting_refusals(&source);
    assert_eq!(found.len(), 2, "one finding per chain: {found:?}");
    for (refusal, first_line) in found.iter().zip([4, 9]) {
        assert_eq!(refusal.line, 3, "on `sig.top`: {refusal:?}");
        assert!(
            refusal
                .primary
                .contains("inside 5 chained bindings, starting with this one"),
            "{refusal:?}",
        );
        assert_eq!(
            refusal
                .noted
                .iter()
                .map(|(line, _)| *line)
                .collect::<Vec<_>>(),
            [first_line, first_line + 1, first_line + 2],
            "each finding notes its own branch: {refusal:?}",
        );
        assert_eq!(
            refusal.footers[0],
            "and 1 more chained binding, declared after the first"
        );
    }
}

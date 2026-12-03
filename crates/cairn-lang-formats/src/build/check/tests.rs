use cairn_lang_core::{lower, parse};

use super::super::circuits::synthesized;

use super::*;

/// A lamp lit through a misspelt signal.
const MISSPELT: &str = "theme t:\n  slot f -> @oak_planks\n\nstruct s size=12x10\n  \
                        floor mat_slot=f\n  \
                        pressure_plate id=p at=inside.front offset=2 y=0 -> sig.step\n  \
                        lamp id=l at=inside.back offset=2 y=0 lit_by=sig.open\n  \
                        logic sig.open = sig.step and sig.stpe\n";

/// A dispenser Java refuses because its lever powers only the cell above it, and Bedrock for the
/// lever no route reaches.
const DISPENSER: &str = "theme t:\n  slot wall -> @cobblestone\n\nstruct s size=7x5\n  \
                         floor mat_slot=wall\n  walls mat_slot=wall height=4\n  \
                         roof kind=flat mat_slot=wall overhang=1\n  \
                         dispenser id=p at=inside.back offset=2 y=1 fired_by=sig.p\n  \
                         lever id=sw at=inside.back offset=2 y=3 -> sig.a\n  \
                         logic sig.p = not sig.a\n  circuit region=floor void=4\n";

/// Each finding [`check_source`] reports on `source` with no target, as its code and the line its
/// span starts on.
fn found(
    source: &str,
    edition: Option<Edition>,
    circuits: CircuitStage,
) -> Vec<(&'static str, usize)> {
    let module = parse(source).expect("the source parses");
    let raised = |edition| format!("raised for `--edition {edition}`");
    check_source(&module, edition, None, circuits, &raised)
        .findings
        .iter()
        .map(|d| {
            let line = source[..d.span_start()].matches('\n').count() + 1;
            (d.code_str(), line)
        })
        .collect()
}

#[test]
fn either_stage_reports_what_synthesis_finds() {
    for circuits in [CircuitStage::Synthesized, CircuitStage::Laid] {
        for edition in [None, Some(Edition::Java), Some(Edition::Bedrock)] {
            assert_eq!(
                found(MISSPELT, edition, circuits),
                [("E_LOGIC_UNBOUND_SIGNAL", 8)],
                "{circuits:?} {edition:?}",
            );
        }
    }
}

#[test]
fn only_a_laid_circuit_is_refused_by_the_passes_after_synthesis() {
    assert_eq!(
        found(DISPENSER, Some(Edition::Java), CircuitStage::Laid),
        [("E_NO_PORTABLE_IMPL", 8)],
    );
    assert_eq!(
        found(DISPENSER, Some(Edition::Bedrock), CircuitStage::Laid),
        [("E_ROUTE_UNREACHABLE_COMPONENT", 9)],
    );
    assert_eq!(
        found(DISPENSER, None, CircuitStage::Laid),
        [
            ("E_NO_PORTABLE_IMPL", 8),
            ("E_ROUTE_UNREACHABLE_COMPONENT", 9)
        ],
    );
    for edition in [None, Some(Edition::Java), Some(Edition::Bedrock)] {
        assert_eq!(
            found(DISPENSER, edition, CircuitStage::Synthesized),
            [],
            "{edition:?}",
        );
    }
}

/// [`MISSPELT`] walled, with an `item_display` ended by `item`, which Bedrock refuses as a display
/// and Java refuses with no `item=`.
fn misspelt_beside_a_display(item: &str) -> String {
    MISSPELT
        .replace(
            "floor mat_slot=f\n",
            "floor mat_slot=f\n  walls mat_slot=f height=3\n",
        )
        .replace(
            "  logic",
            &format!("  item_display id=d at=1,1,1{item}\n  logic"),
        )
}

#[test]
fn a_source_every_edition_refuses_by_its_lowering_is_reported_alike_at_either_stage() {
    let source = misspelt_beside_a_display("");
    for circuits in [CircuitStage::Synthesized, CircuitStage::Laid] {
        assert_eq!(
            found(&source, None, circuits),
            [("E_INVALID_MEMBER", 9), ("E_PARITY_UNSUPPORTED", 9)],
            "{circuits:?}",
        );
    }
}

#[test]
fn an_edition_synthesis_refuses_counts_beside_one_its_lowering_refuses_at_either_stage() {
    let source = misspelt_beside_a_display(" item=diamond_sword");
    for circuits in [CircuitStage::Synthesized, CircuitStage::Laid] {
        assert_eq!(
            found(&source, None, circuits),
            [("E_LOGIC_UNBOUND_SIGNAL", 10), ("E_PARITY_UNSUPPORTED", 9)],
            "{circuits:?}",
        );
    }
}

#[test]
fn an_error_before_synthesis_holds_it_back_at_either_stage() {
    let source = MISSPELT.replace("floor mat_slot=f", "floor mat_slot=g");
    for circuits in [CircuitStage::Synthesized, CircuitStage::Laid] {
        for edition in [None, Some(Edition::Java), Some(Edition::Bedrock)] {
            assert_eq!(
                found(&source, edition, circuits),
                [("E_UNRESOLVED_SLOT", 5)],
                "{circuits:?} {edition:?}",
            );
        }
    }
}

#[test]
fn synthesis_is_held_back_by_an_error_and_not_by_a_warning() {
    let ir = lower(&parse(MISSPELT).expect("the source parses"));
    let codes = |found: &[Severity]| -> Vec<&'static str> {
        synthesized(&ir, found.iter().copied())
            .iter()
            .map(|d| d.code.as_str())
            .collect()
    };
    assert_eq!(codes(&[Severity::Warning]), ["E_LOGIC_UNBOUND_SIGNAL"]);
    assert_eq!(codes(&[Severity::Warning, Severity::Error]), [""; 0]);
}

/// A def nothing places, a signal nothing reads, and a latency bound whose end does not depend
/// on its start.
const WARNED: &str = "theme t:\n  slot f -> @oak_planks\n\ndef spare size=2x2:\n  \
                      floor mat_slot=f\n\nstruct s size=12x10\n  floor mat_slot=f\n  \
                      pressure_plate id=p at=inside.front offset=2 y=0 -> sig.step\n  \
                      pressure_plate id=q at=inside.front offset=4 y=0 -> sig.knock\n  \
                      lamp id=l at=inside.back offset=2 y=0 lit_by=sig.open\n  \
                      logic sig.open = not sig.step\n  \
                      logic sig.spare = sig.step and sig.knock\n  \
                      assert latency(sig.knock -> sig.open) <= 4\n";

#[test]
fn a_warning_holds_back_no_synthesis_and_synthesis_reports_its_own_at_either_stage() {
    for circuits in [CircuitStage::Synthesized, CircuitStage::Laid] {
        for edition in [None, Some(Edition::Java), Some(Edition::Bedrock)] {
            assert_eq!(
                found(WARNED, edition, circuits),
                [
                    ("W_UNUSED_DEF", 4),
                    ("W_LOGIC_UNUSED_SIGNAL", 13),
                    ("E_SIM_ASSERTION_FAILED", 14),
                ],
                "{circuits:?} {edition:?}",
            );
        }
    }
}

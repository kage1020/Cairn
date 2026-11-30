use cairn_lang_core::{lower, parse};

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
    check_source(&module, &lower(&module), edition, None, circuits, &raised)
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

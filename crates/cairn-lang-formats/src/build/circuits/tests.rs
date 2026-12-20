use cairn_lang_core::{Edition, lower, parse};

use super::super::fixtures::DISPENSER;
use super::*;

/// Each of `findings` as its code and the line of `source` its span starts on.
fn placed(source: &str, findings: &[CircuitDiagnostic]) -> Vec<(&'static str, usize)> {
    findings
        .iter()
        .map(|d| {
            let line = source[..d.span.start].matches('\n').count() + 1;
            (d.code.as_str(), line)
        })
        .collect()
}

#[test]
fn an_unpinned_build_holds_each_editions_circuit_findings_as_a_check_pinned_to_it_reports_them() {
    let ir = lower(&parse(DISPENSER).expect("the source parses"));
    let built = EditionCircuits::build(&ir, None, None, CircuitStage::Laid);
    let every = built
        .every_edition()
        .expect("an unpinned build weighs every edition");
    for (edition, found) in [
        (Edition::Java, ("E_NO_PORTABLE_IMPL", 8)),
        (Edition::Bedrock, ("E_ROUTE_UNREACHABLE_COMPONENT", 9)),
    ] {
        let pinned = check_circuits(&ir, Some(edition), None, CircuitStage::Laid);
        assert_eq!(placed(DISPENSER, &pinned), [found], "{edition}");
        assert_eq!(every.of(edition), pinned, "{edition}");
    }
}

#[test]
fn a_build_pinned_to_one_edition_reads_as_no_other() {
    let ir = lower(&parse(DISPENSER).expect("the source parses"));
    for edition in [Edition::Java, Edition::Bedrock] {
        let built = EditionCircuits::build(&ir, Some(edition), None, CircuitStage::Laid);
        assert!(built.every_edition().is_none(), "{edition}");
    }
}

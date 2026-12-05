use cairn_lang_core::check::DiagnosticNote;
use cairn_lang_core::{lower, parse};

use super::*;
use crate::build::lowering::check_lowering;

/// A plate and a lever that open a door, in `keyword s`, its `circuit` line writing `void`.
fn gate(keyword: &str, void: &str) -> String {
    format!(
        "theme t:\n  slot wall -> @oak_planks\n\n\
         {keyword} s size=15x11\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  \
         door id=d side=front at=center\n  \
         pressure_plate id=p at=inside.front offset=3 y=0 -> sig.a\n  \
         lever id=l at=inside.back offset=4 y=0 -> sig.b\n  \
         logic sig.open = sig.a or sig.b\n  door[id=d] opened_by=sig.open\n  \
         circuit region=floor void={void}\n"
    )
}

/// A finding as its code, the text it points at, its primary and its notes.
type Finding<'a> = (&'static str, &'a str, String, Vec<String>);

fn finding<'a>(
    source: &'a str,
    (code, span, primary, notes): (&'static str, &Span, &str, &[DiagnosticNote]),
) -> Finding<'a> {
    let notes = notes.iter().map(|note| note.message.clone()).collect();
    (code, &source[span.clone()], primary.to_owned(), notes)
}

/// `cairn check --edition java` on `source`: the lowering's findings, then the circuits'.
fn checked(source: &str) -> (Vec<Finding<'_>>, Vec<Finding<'_>>) {
    let ir = lower(&parse(source).expect("the source parses"));
    let lowering = check_lowering(&ir, Some(Edition::Java), None)
        .diagnostics
        .iter()
        .map(|d| finding(source, (d.code.as_str(), &d.span, &d.primary, &d.notes)))
        .collect();
    let circuits = check_circuits(&ir, Some(Edition::Java), None)
        .iter()
        .map(|d| finding(source, (d.code.as_str(), &d.span, &d.primary, &d.notes)))
        .collect();
    (lowering, circuits)
}

const FIX: &str = "Fix: set `void=3`, or `void=4` when the logic holds a `counter`";

#[test]
fn a_placed_scope_whose_void_reserves_nothing_is_refused_by_the_lowering_alone() {
    let source = gate("struct", "0");
    assert_eq!(
        checked(&source),
        (
            vec![(
                "E_INVALID_MEMBER",
                "circuit region=floor void=0",
                "this `circuit` line reserves nothing: its `void=` must be a whole number from 1 \
                 to 4294967295, the layers it reserves under the base plane, not integer `0`"
                    .to_owned(),
                vec![FIX.to_owned()],
            )],
            Vec::new(),
        ),
    );
}

#[test]
fn an_unplaced_def_whose_void_reserves_nothing_gets_the_same_reason_and_fix() {
    let source = gate("def", "3.5");
    assert_eq!(
        checked(&source),
        (
            Vec::new(),
            vec![(
                "E_NO_CIRCUIT_REGION",
                "circuit region=floor void=3.5",
                "this `circuit` line reserves no room for the scope's redstone cells or \
                 actuators: its `void=` must be a whole number from 1 to 4294967295, the layers it \
                 reserves under the base plane, not decimal `3.5`"
                    .to_owned(),
                vec![FIX.to_owned()],
            )],
        ),
    );
}

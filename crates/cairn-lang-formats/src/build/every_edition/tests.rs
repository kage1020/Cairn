use cairn_lang_core::{Severity, lower, parse};

use super::super::circuits::{CircuitStage, check_circuits};
use super::*;

/// An `item_display` with no `item=`, which Java refuses for the missing item and Bedrock for the
/// display, then `extra` on its line.
fn trophy(extra: &str) -> String {
    format!(
        "theme t:\n  slot floor -> @oak_planks\n  slot wall -> @stone_bricks\n\n\
         struct room size=5x5:\n  floor mat_slot=floor\n  walls mat_slot=wall height=3\n  \
         item_display id=a at=1,1,1{extra}\n"
    )
}

/// A dispenser Java refuses because its lever powers only the cell above it, and Bedrock for the
/// lever no route reaches.
const DISPENSER: &str = "theme t:\n  slot wall -> @cobblestone\n\nstruct s size=7x5\n  \
                         floor mat_slot=wall\n  walls mat_slot=wall height=4\n  \
                         roof kind=flat mat_slot=wall overhang=1\n  \
                         dispenser id=p at=inside.back offset=2 y=1 fired_by=sig.p\n  \
                         lever id=sw at=inside.back offset=2 y=3 -> sig.a\n  \
                         logic sig.p = not sig.a\n  circuit region=floor void=4\n";

/// Each error [`refused_by_every_edition`] reports on `source` beside findings of `reported`, as
/// its code, the line its span starts on and its last note.
fn refused_beside(
    source: &str,
    reported: &[Severity],
    circuits: CircuitStage,
) -> Vec<(&'static str, usize, String)> {
    let module = parse(source).expect("the source parses");
    let ir = lower(&module);
    let raised = |edition| format!("raised for `--edition {edition}`");
    let built = EditionCircuits::build(&ir, None, None, circuits);
    refused_by_every_edition(&module, &ir, reported.iter().copied(), &built, &raised)
        .iter()
        .map(|d| {
            let line = source[..d.span_start()].matches('\n').count() + 1;
            let note = d.notes().last().expect("a note").message.clone();
            (d.code_str(), line, note)
        })
        .collect()
}

/// [`refused_beside`] with nothing else reported.
fn refused(source: &str, circuits: CircuitStage) -> Vec<(&'static str, usize, String)> {
    refused_beside(source, &[], circuits)
}

fn raised_for(edition: &str) -> String {
    format!(
        "raised for `--edition {edition}`; every edition refuses this source, each with errors \
         of its own"
    )
}

#[test]
fn a_line_each_edition_refuses_with_its_own_code_reports_each_editions_error() {
    assert_eq!(
        refused(&trophy(""), CircuitStage::Laid),
        [
            ("E_INVALID_MEMBER", 8, raised_for("java")),
            ("E_PARITY_UNSUPPORTED", 8, raised_for("bedrock")),
        ],
    );
}

#[test]
fn a_spawn_each_edition_refuses_with_its_own_code_reports_each_editions_error() {
    let source = trophy("").replace(
        "item_display id=a at=1,1,1",
        "spawn at=1,1,1 type=text_display facing=sideways",
    );
    assert_eq!(
        refused(&source, CircuitStage::Laid),
        [
            ("E_INVALID_MEMBER", 8, raised_for("java")),
            ("E_PARITY_UNSUPPORTED", 8, raised_for("bedrock")),
        ],
    );
}

#[test]
fn a_source_each_edition_refuses_at_its_own_line_reports_each_editions_circuit_error() {
    assert_eq!(
        refused(DISPENSER, CircuitStage::Laid),
        [
            ("E_NO_PORTABLE_IMPL", 8, raised_for("java")),
            ("E_ROUTE_UNREACHABLE_COMPONENT", 9, raised_for("bedrock")),
        ],
    );
    assert_eq!(refused(DISPENSER, CircuitStage::Synthesized), []);
}

#[test]
fn a_source_one_edition_builds_reports_nothing() {
    assert_eq!(
        refused(&trophy(" item=diamond_sword"), CircuitStage::Laid),
        []
    );
}

#[test]
fn a_warning_reported_beside_them_still_lets_each_editions_errors_through() {
    let each = [
        ("E_INVALID_MEMBER", 8, raised_for("java")),
        ("E_PARITY_UNSUPPORTED", 8, raised_for("bedrock")),
    ];
    assert_eq!(
        refused_beside(&trophy(""), &[Severity::Warning], CircuitStage::Laid),
        each
    );
    assert_eq!(
        refused_beside(
            &trophy(""),
            &[Severity::Warning, Severity::Error],
            CircuitStage::Laid
        ),
        []
    );
}

#[test]
fn a_source_only_the_second_edition_builds_reports_nothing() {
    let source = "theme t_java:\n  slot stone -> @cobblestone\n  slot ft -> @cobblestone\n\n\
                  theme t_bedrock:\n  slot stone -> @cobblestone\n  slot ft -> sign glowing=true\n\n\
                  struct shop size=9x7\n  floor mat_slot=stone\n  walls mat_slot=stone height=4\n  \
                  hologram id=s at=4,1,2 text=\"W\" mat_slot=ft\n";
    assert_eq!(refused(source, CircuitStage::Laid), []);
}

#[test]
fn a_hologram_only_the_bedrock_variants_row_refuses_reports_nothing() {
    let source = "theme t_java:\n  slot stone -> @cobblestone\n  slot ft -> text_display\n\n\
                  theme t_bedrock:\n  slot stone -> @cobblestone\n  slot ft -> text_display\n\n\
                  struct shop size=9x7\n  floor mat_slot=stone\n  walls mat_slot=stone height=4\n  \
                  hologram id=s at=4,1,2 text=\"W\" mat_slot=ft\n";
    assert_eq!(refused(source, CircuitStage::Laid), []);
}

#[test]
fn an_edition_refused_only_by_its_circuit_counts_beside_one_refused_by_its_lowering() {
    let source = DISPENSER.replace(
        "  logic",
        "  item_display id=d at=1,1,1 item=diamond_sword\n  logic",
    );
    assert_eq!(
        refused(&source, CircuitStage::Laid),
        [
            ("E_NO_PORTABLE_IMPL", 8, raised_for("java")),
            ("E_PARITY_UNSUPPORTED", 10, raised_for("bedrock")),
        ],
    );
    assert_eq!(refused(&source, CircuitStage::Synthesized), []);
}

#[test]
fn a_slot_only_the_other_editions_variant_declares_refuses_each_edition_where_it_is_read() {
    let source = "theme t_java:\n  slot wall -> @stone_bricks\n\n\
                  theme t_bedrock:\n  slot roofs -> @oak_planks\n\n\
                  struct s size=5x5\n  walls mat_slot=wall height=3\n  \
                  roof kind=flat mat_slot=roofs\n";
    assert_eq!(
        refused(source, CircuitStage::Laid),
        [
            ("E_UNRESOLVED_SLOT", 9, raised_for("java")),
            ("E_UNRESOLVED_SLOT", 8, raised_for("bedrock")),
        ],
    );
}

#[test]
fn an_unpinned_build_holds_each_editions_circuit_findings_as_a_check_pinned_to_it_reports_them() {
    let ir = lower(&parse(DISPENSER).expect("the source parses"));
    let built = EditionCircuits::build(&ir, None, None, CircuitStage::Laid);
    for (edition, code) in [
        (Edition::Java, "E_NO_PORTABLE_IMPL"),
        (Edition::Bedrock, "E_ROUTE_UNREACHABLE_COMPONENT"),
    ] {
        let pinned = check_circuits(&ir, Some(edition), None, CircuitStage::Laid);
        assert_eq!(
            pinned.iter().map(|d| d.code.as_str()).collect::<Vec<_>>(),
            [code],
            "{edition}",
        );
        assert_eq!(built.of(edition), Some(pinned), "{edition}");
    }
    let java = EditionCircuits::build(&ir, Some(Edition::Java), None, CircuitStage::Laid);
    assert_eq!(java.of(Edition::Bedrock), None);
}

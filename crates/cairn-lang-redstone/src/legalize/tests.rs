use cairn_lang_core::Edition;

use crate::fixtures;

/// A `width` by `depth` room whose lamp is lit by `logic` over the levers `sig.a`, `sig.b` and
/// `sig.c`.
fn room(width: u32, depth: u32, logic: &str) -> String {
    format!(
        "theme t:\n  slot wall -> @oak_planks\n\n\
         struct s size={width}x{depth}\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  \
         lever id=la at=inside.back offset=2 y=0 -> sig.a\n  \
         lever id=lb at=inside.back offset=5 y=0 -> sig.b\n  \
         lever id=lc at=inside.back offset=8 y=0 -> sig.c\n  \
         lamp id=lp at=inside.front offset=5 y=0 lit_by=sig.o\n  \
         logic sig.o = {logic}\n  \
         circuit region=floor void=4\n"
    )
}

#[test]
fn a_circuit_rests_with_its_counters_and_latches_as_its_levers_off_leave_them() {
    for (logic, lit) in [
        ("counter(edge_falling(sig.a and sig.b), 1)", false),
        ("counter(pulse(sig.a and sig.b, 2), 1)", false),
        ("counter(edge_rising(sig.a and sig.b), 1)", false),
        ("counter(not sig.a, 1)", false),
        (
            "latch(set=edge_falling(sig.a and sig.b), reset=sig.c)",
            false,
        ),
        ("latch(set=not sig.a, reset=sig.c)", true),
        ("latch(set=not sig.a, reset=not sig.c)", false),
        ("counter(latch(set=not sig.a, reset=sig.c), 1)", false),
        (
            "latch(set=edge_rising(latch(set=not sig.a, reset=sig.c)), reset=sig.b)",
            false,
        ),
    ] {
        for edition in [Edition::Java, Edition::Bedrock] {
            for (width, depth) in [(24, 20), (30, 20), (34, 24)] {
                let legalized = fixtures::legalized(&room(width, depth, logic), edition);
                let outputs = fixtures::drive(&legalized.scopes[0].ir, &[]);
                assert_eq!(
                    outputs,
                    [("sig.o".to_owned(), lit)],
                    "{logic} on {edition:?} in {width}x{depth}"
                );
            }
        }
    }
}

/// Each circuit leaves its counter no way out but beside the counter's own feedback.
#[test]
fn a_counter_counts_in_a_circuit_with_little_room_beside_its_output() {
    for (depth, logic, after_each_rise) in [
        (
            9,
            "counter(counter(sig.a, 1), 1)",
            [true, true, false, false],
        ),
        (
            11,
            "counter(sig.a, 2) xor sig.b",
            [false, true, true, false],
        ),
    ] {
        for edition in [Edition::Java, Edition::Bedrock] {
            for width in [23, 29] {
                let source = format!(
                    "theme t:\n  slot wall -> @oak_planks\n\n\
                     struct s size={width}x{depth}\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  \
                     door id=d side=front at=center\n  \
                     lever id=la at=inside.back offset=2 y=0 -> sig.a\n  \
                     lever id=lb at=inside.left offset=3 y=0 -> sig.b\n  \
                     logic sig.o = {logic}\n  \
                     door[id=d] opened_by=sig.o\n  \
                     circuit region=floor void=4\n"
                );
                let legalized = fixtures::legalized(&source, edition);
                let on: &[&str] = &["sig.a"];
                let trace = fixtures::drive_in_turn(&legalized.scopes[0].ir, &[on, &[]].repeat(4));
                let expected: Vec<Vec<(String, bool)>> = after_each_rise
                    .iter()
                    .flat_map(|lit| [*lit, *lit])
                    .map(|lit| vec![("sig.o".to_owned(), lit)])
                    .collect();
                assert_eq!(trace, expected, "{logic} on {edition:?} in {width}x{depth}");
            }
        }
    }
}

//! A finding that names a component or a patch by an `id=`, which a string literal may spell with
//! a character that would not read as itself, writes that character as its escape.

use cairn_lang_core::Edition;
use cairn_lang_redstone::verify_portable;

use crate::common::{
    Finding, Named, built, edition_netlist_from_source, findings, placement_of, synth_source,
};

/// A floored and walled struct `room size=15x11`, `body` after its walls, and a circuit under it.
fn room(body: &str) -> String {
    format!(
        "theme t:\n  slot wall -> @oak_planks\n\n\
         struct room size=15x11\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n\
         {body}  circuit region=floor void=3\n"
    )
}

/// The plate driving `sig.a` that every case below wires.
const PLATE: &str = "  pressure_plate id=p at=inside.front offset=3 y=0 -> sig.a\n";

#[test]
fn a_patch_no_door_answers_quotes_its_id_and_the_known_ids_as_their_escapes() {
    let patch = "  door[id=\"zz\u{200b}q\"] opened_by=sig.a\n";
    for (doors, reason, fix) in [
        (
            "  door side=front at=center\n  door id=\"ev\u{202e}il\" side=back at=center\n",
            "known door ids: ev\\u{202e}il; 1 more without an `id=`",
            "Fix: set `[id=<label>]` to one of the ids listed, or add `id=zz\\u{200b}q` to the \
             `door` without one that this patch is meant to bind.",
        ),
        (
            "  door side=front at=center\n",
            "1 physical door is declared in this scope, without an `id=`",
            "Fix: add `id=zz\\u{200b}q` to the `door` this patch is meant to bind, or write \
             `opened_by=` on that `door`'s own line.",
        ),
    ] {
        let src = room(&format!("{doors}{PLATE}{patch}"));
        let expected: Vec<Finding<'_>> = vec![(
            "E_LOGIC_UNRESOLVED_PATCH",
            "\"zz\u{200b}q\"",
            format!(
                "struct=room: door actuator patch selects `id=zz\\u{{200b}}q` but no physical door \
                 with that id exists ({reason}), so its `opened_by=` binding drives nothing"
            ),
            vec![
                (Some("sig.a"), "the binding the patch carries".to_owned()),
                (None, fix.to_owned()),
            ],
        )];
        assert_eq!(findings(&src, &synth_source(&src).diagnostics), expected);
    }
}

#[test]
fn a_second_binding_names_the_door_by_its_id_escaped() {
    let src = room(&format!(
        "  door id=\"ev\u{202e}il\" side=front at=center opened_by=sig.a\n{PLATE}  \
         lever id=l at=inside.back offset=4 y=0 -> sig.b\n  \
         door[id=\"ev\u{202e}il\"] opened_by=sig.b\n"
    ));
    let expected: Vec<Finding<'_>> = vec![(
        "E_LOGIC_DUPLICATE_BINDING",
        "sig.b",
        "struct=room: `door` `ev\\u{202e}il` is already bound by `opened_by=sig.a`, and a second \
         `opened_by=` would drive it from two wires at once"
            .to_owned(),
        vec![
            (Some("sig.a"), "first bound here".to_owned()),
            (
                None,
                "Fix: combine the signals in the logic layer, as in `logic sig.<name> = sig.a or \
                 sig.b`, and bind `opened_by=` once to `sig.<name>`."
                    .to_owned(),
            ),
        ],
    )];
    assert_eq!(findings(&src, &synth_source(&src).diagnostics), expected);
}

#[test]
fn a_component_out_of_reach_is_named_by_its_id_escaped() {
    let lever = "lever id=\"ev\u{202e}il\" at=inside.back offset=4 y=2 -> sig.a";
    let src = room(&format!(
        "  door id=d side=front at=center\n  {lever}\n  door[id=d] opened_by=sig.a\n"
    ));
    let expected: Vec<Finding<'_>> = vec![(
        "E_ROUTE_UNREACHABLE_COMPONENT",
        lever,
        "struct=room: the lever `ev\\u{202e}il` at y=2 cannot reach the circuit under the floor: \
         a lever or button reaches the layer under the floor from the floor row `y = 0`, or from \
         `y = 1` standing up, `facing=up`, on a block that passes power, which it powers whole"
            .to_owned(),
        vec![(
            None,
            "Fix: set `y=1 facing=up` on it over a floor block that passes power, or `y=0`"
                .to_owned(),
        )],
    )];
    assert_eq!(
        findings(&src, &placement_of(&src, Edition::Java).diagnostics),
        expected,
    );
}

#[test]
fn a_quasi_connected_piston_and_its_source_are_named_by_their_ids_escaped() {
    let piston = "piston id=\"p\u{202e}1\" at=inside.back offset=2 y=1 powered_by=sig.p";
    let src = format!(
        "theme t:\n  slot wall -> @cobblestone\n\n\
         struct s size=7x5\n  walls mat_slot=wall height=4\n  \
         roof kind=flat mat_slot=wall overhang=1\n  {piston}\n  \
         lever id=\"s\u{200b}w\" at=inside.back offset=2 y=3 -> sig.a\n  \
         logic sig.p = not sig.a\n  circuit region=floor void=2\n"
    );
    let (netlist, intent) = edition_netlist_from_source(&src, Edition::Java);
    let found: Vec<(String, String)> = verify_portable(
        &netlist,
        &intent,
        &built(&intent, Edition::Java),
        Some(&Named),
    )
    .into_iter()
    .map(|d| (src[d.span].to_owned(), d.primary))
    .collect();
    assert_eq!(
        found,
        [(
            piston.to_owned(),
            "struct=s: on java, the piston `p\\u{202e}1` also takes power from the lever \
             `s\\u{200b}w` through the cell above it, and acts on it only once a block update \
             reaches it: this circuit requires update-order (quasi-connectivity) semantics"
                .to_owned(),
        )],
    );
}

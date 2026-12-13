//! `E_UNKNOWN_SLOT_TARGET` on a slot or selector binding value that binds no material token, and
//! the value it most likely meant.

use cairn_lang_core::check::DiagnosticCode;
use cairn_lang_core::resolve::resolve;

use crate::common::{findings_in, ir};

const SLOT_EXPECTED: &str = "expected a `@canonical_block` or `@abstract.material` value, or the \
                             member form `text_display` or `sign`, which a `hologram` is built as";

/// What resolution says of slot `slot` of theme `t`, which binds no material token.
fn slot_primary(slot: &str) -> String {
    format!("slot `{slot}` in theme `t` does not bind to a canonical or abstract material token")
}

/// A theme `t` declaring `rows`, bound by a struct whose walls read its one well-formed slot.
fn themed(rows: &str) -> String {
    format!(
        "theme t:\n  slot w -> @stone\n{rows}\nstruct s size=4x4\n  walls class=outer mat_slot=w \
         height=3\n"
    )
}

#[test]
fn a_bare_word_or_dotted_slot_value_is_answered_with_the_member_form_it_misspells_or_as_a_token() {
    let src = themed(
        "  slot a -> oak_planks\n  slot b -> text_dispaly\n  slot c -> sing\n  \
         slot d -> floor.wood.broadleaf\n",
    );
    let found = resolve(&ir(&src), None).diagnostics;
    let primaries = ["a", "b", "c", "d"].map(slot_primary);
    assert_eq!(
        findings_in(&src, &found),
        [
            (
                DiagnosticCode::UnknownSlotTarget,
                "oak_planks",
                primaries[0].as_str(),
                vec!["did you mean `@oak_planks`?", SLOT_EXPECTED],
            ),
            (
                DiagnosticCode::UnknownSlotTarget,
                "text_dispaly",
                primaries[1].as_str(),
                vec!["did you mean `text_display`?", SLOT_EXPECTED],
            ),
            (
                DiagnosticCode::UnknownSlotTarget,
                "sing",
                primaries[2].as_str(),
                vec!["did you mean `sign`?", SLOT_EXPECTED],
            ),
            (
                DiagnosticCode::UnknownSlotTarget,
                "floor.wood.broadleaf",
                primaries[3].as_str(),
                vec!["did you mean `@floor.wood.broadleaf`?", SLOT_EXPECTED],
            ),
        ],
    );
}

#[test]
fn a_slot_value_that_is_no_word_is_offered_no_value() {
    let src = themed("  slot a -> 5\n  slot b -> \"stone\"\n");
    let found = resolve(&ir(&src), None).diagnostics;
    let primaries = ["a", "b"].map(slot_primary);
    assert_eq!(
        findings_in(&src, &found),
        [
            (
                DiagnosticCode::UnknownSlotTarget,
                "5",
                primaries[0].as_str(),
                vec![SLOT_EXPECTED],
            ),
            (
                DiagnosticCode::UnknownSlotTarget,
                "\"stone\"",
                primaries[1].as_str(),
                vec![SLOT_EXPECTED],
            ),
        ],
    );
}

#[test]
fn a_selector_binding_is_answered_as_a_token_since_it_takes_no_member_form() {
    for selector in [
        "walls[class=outer]",
        "walls[class=inner,mat_slot=w,class=outer]",
    ] {
        let src = themed(&format!("  {selector} -> trim=sing\n"));
        let found = resolve(&ir(&src), None).diagnostics;
        let primary = format!(
            "`trim=` on `{selector}` in theme `t` does not bind to a canonical or abstract \
             material token"
        );
        assert_eq!(
            findings_in(&src, &found),
            [(
                DiagnosticCode::UnknownSlotTarget,
                "sing",
                primary.as_str(),
                vec![
                    "did you mean `@sing`?",
                    "expected a `@canonical_block` or `@abstract.material` value",
                ],
            )],
            "{selector}",
        );
    }
}

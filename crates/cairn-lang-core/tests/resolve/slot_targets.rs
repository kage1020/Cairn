//! `E_UNKNOWN_SLOT_TARGET` on a slot or selector binding value that binds no material token, and
//! the value it most likely meant.

use cairn_lang_core::check::{Diagnostic, DiagnosticCode};
use cairn_lang_core::resolve::resolve;
use cairn_lang_core::{lower, parse};

use crate::common::{notes, slice};

const SLOT_EXPECTED: &str = "expected a `@canonical_block` or `@abstract.material` value, or the \
                             member form `text_display` or `sign`, which a `hologram` is built as";

/// Every finding resolution raises over `src`.
fn resolved(src: &str) -> Vec<Diagnostic> {
    let module = parse(src).unwrap_or_else(|e| panic!("parse failed: {e}\nsource:\n{src}"));
    resolve(&lower(&module), None).diagnostics
}

/// Each of `found` as its code, the text of `src` it points at and its notes.
fn described<'a>(
    src: &'a str,
    found: &'a [Diagnostic],
) -> Vec<(DiagnosticCode, &'a str, Vec<&'a str>)> {
    found
        .iter()
        .map(|d| (d.code, slice(src, d), notes(d)))
        .collect()
}

/// A theme `t` declaring `rows`, bound by a struct whose walls read its one well-formed slot.
fn themed(rows: &str) -> String {
    format!(
        "theme t:\n  slot w -> @stone\n{rows}\nstruct s size=4x4\n  walls class=outer mat_slot=w \
         height=3\n"
    )
}

#[test]
fn a_bare_word_slot_value_is_answered_with_the_member_form_it_misspells_or_else_as_a_token() {
    let src = themed(
        "  slot a -> oak_planks\n  slot b -> text_dispaly\n  slot c -> sing\n  \
         slot d -> floor.wood.broadleaf\n",
    );
    let found = resolved(&src);
    assert_eq!(
        described(&src, &found),
        [
            (
                DiagnosticCode::UnknownSlotTarget,
                "oak_planks",
                vec!["did you mean `@oak_planks`?", SLOT_EXPECTED],
            ),
            (
                DiagnosticCode::UnknownSlotTarget,
                "text_dispaly",
                vec!["did you mean `text_display`?", SLOT_EXPECTED],
            ),
            (
                DiagnosticCode::UnknownSlotTarget,
                "sing",
                vec!["did you mean `sign`?", SLOT_EXPECTED],
            ),
            (
                DiagnosticCode::UnknownSlotTarget,
                "floor.wood.broadleaf",
                vec!["did you mean `@floor.wood.broadleaf`?", SLOT_EXPECTED],
            ),
        ],
    );
}

#[test]
fn a_slot_value_that_is_no_word_is_offered_no_value() {
    let src = themed("  slot a -> 5\n  slot b -> \"stone\"\n");
    let found = resolved(&src);
    assert_eq!(
        described(&src, &found),
        [
            (DiagnosticCode::UnknownSlotTarget, "5", vec![SLOT_EXPECTED]),
            (
                DiagnosticCode::UnknownSlotTarget,
                "\"stone\"",
                vec![SLOT_EXPECTED],
            ),
        ],
    );
}

#[test]
fn a_selector_binding_is_answered_as_a_token_since_it_takes_no_member_form() {
    let src = themed("  walls[class=outer] -> trim=sing\n");
    let found = resolved(&src);
    assert_eq!(
        described(&src, &found),
        [(
            DiagnosticCode::UnknownSlotTarget,
            "sing",
            vec![
                "did you mean `@sing`?",
                "expected a `@canonical_block` or `@abstract.material` value",
            ],
        )],
    );
}

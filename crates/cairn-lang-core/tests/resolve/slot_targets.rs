//! `E_UNKNOWN_SLOT_TARGET` on a slot or selector binding value that binds no material token, and
//! the value it most likely meant.

use std::fmt::Write as _;

use cairn_lang_core::check::DiagnosticCode;
use cairn_lang_core::resolve::resolve;

use crate::common::{findings_in, ir};

const SLOT_EXPECTED: &str = "expected a `@canonical_block` or `@abstract.material` value, or the \
                             member form `text_display` or `sign`, which a `hologram` is built as";

/// What a value bound to a slot no `hologram` reads, or by a selector row, may be.
const TOKEN_EXPECTED: &str = "expected a `@canonical_block` or `@abstract.material` value";

/// What resolution says of slot `slot` of theme `t`, which binds no material token.
fn slot_primary(slot: &str) -> String {
    format!("slot `{slot}` in theme `t` does not bind to a canonical or abstract material token")
}

/// A theme `t` declaring `rows`, bound by a struct whose walls read its one well-formed slot and
/// whose `readers` lines follow them.
fn themed(rows: &str, readers: &str) -> String {
    format!(
        "theme t:\n  slot w -> @stone\n{rows}\nstruct s size=7x7\n  walls class=outer mat_slot=w \
         height=3\n{readers}"
    )
}

/// A `hologram` line reading each slot of `slots`, one cell apart.
fn holograms(slots: &[&str]) -> String {
    let mut lines = String::new();
    for (slot, x) in slots.iter().zip(1..) {
        writeln!(lines, "  hologram at={x},1,1 text=\"x\" mat_slot={slot}")
            .expect("a string takes it");
    }
    lines
}

#[test]
fn a_bare_word_or_dotted_slot_value_is_answered_with_the_member_form_it_misspells_or_as_a_token() {
    let src = themed(
        "  slot a -> oak_planks\n  slot b -> text_dispaly\n  slot c -> sing\n  \
         slot d -> floor.wood.broadleaf\n",
        &holograms(&["a", "b", "c", "d"]),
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
    let src = themed(
        "  slot a -> 5\n  slot b -> \"stone\"\n  slot c -> 5\n",
        &holograms(&["a", "b"]),
    );
    let found = resolve(&ir(&src), None).diagnostics;
    let primaries = ["a", "b", "c"].map(slot_primary);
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
            (
                DiagnosticCode::UnknownSlotTarget,
                "5",
                primaries[2].as_str(),
                vec![TOKEN_EXPECTED],
            ),
        ],
    );
}

/// Only a `hologram` is built as a member form, so taking one for another reader's slot would
/// trade this finding for `E_INVALID_MEMBER`.
#[test]
fn a_slot_no_hologram_reads_is_answered_as_a_token_whatever_form_it_misspells() {
    let src = themed(
        "  slot seat -> text_dsplay\n  slot spare -> text_dsplay\n  slot label -> text_dsplay\n",
        &format!(
            "  fill mat_slot=seat from=1,1,1 to=1,1,1\n{}",
            holograms(&["label"])
        ),
    );
    let found = resolve(&ir(&src), None).diagnostics;
    let primaries = ["seat", "spare", "label"].map(slot_primary);
    assert_eq!(
        findings_in(&src, &found),
        [
            (
                DiagnosticCode::UnknownSlotTarget,
                "text_dsplay",
                primaries[0].as_str(),
                vec!["did you mean `@text_dsplay`?", TOKEN_EXPECTED],
            ),
            (
                DiagnosticCode::UnknownSlotTarget,
                "text_dsplay",
                primaries[1].as_str(),
                vec!["did you mean `@text_dsplay`?", TOKEN_EXPECTED],
            ),
            (
                DiagnosticCode::UnknownSlotTarget,
                "text_dsplay",
                primaries[2].as_str(),
                vec!["did you mean `text_display`?", SLOT_EXPECTED],
            ),
        ],
    );
}

/// The variant a build binds stands for its theme, so its sibling's slot is answered alike.
#[test]
fn a_slot_a_hologram_reads_through_one_variant_takes_a_member_form_in_each() {
    let src = format!(
        "theme t_java:\n  slot w -> @stone\n  slot label -> text_dsplay\n\
         theme t_bedrock:\n  slot w -> @stone\n  slot label -> text_dsplay\n\
         struct s size=7x7\n  walls class=outer mat_slot=w height=3\n{}",
        holograms(&["label"])
    );
    let found = resolve(&ir(&src), None).diagnostics;
    let primary = |theme: &str| {
        format!(
            "slot `label` in theme `{theme}` does not bind to a canonical or abstract material \
             token"
        )
    };
    let notes = vec!["did you mean `text_display`?", SLOT_EXPECTED];
    assert_eq!(
        findings_in(&src, &found),
        [
            (
                DiagnosticCode::UnknownSlotTarget,
                "text_dsplay",
                primary("t_java").as_str(),
                notes.clone(),
            ),
            (
                DiagnosticCode::UnknownSlotTarget,
                "text_dsplay",
                primary("t_bedrock").as_str(),
                notes,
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
        let src = themed(&format!("  {selector} -> trim=sing\n"), "");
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
                vec!["did you mean `@sing`?", TOKEN_EXPECTED],
            )],
            "{selector}",
        );
    }
}

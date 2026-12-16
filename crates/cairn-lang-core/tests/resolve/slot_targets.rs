//! `E_UNKNOWN_SLOT_TARGET` on a slot or selector binding value that binds no material token, and
//! the value it most likely meant among the member forms and the tokens a vocabulary names.

use std::fmt::Write as _;

use cairn_lang_core::check::{DiagnosticCode, VersionTables, check_with_intended_targets};
use cairn_lang_core::resolve::{resolve, resolve_suggesting};
use cairn_lang_core::{Edition, lower, parse};

use crate::common::{Vocabulary, findings_in, ir};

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

/// The tokens the slot and selector tests below take a pack to name, and the Bedrock ids it reads.
fn vocabulary() -> Vocabulary {
    Vocabulary::of(&[
        "floor.wood.broadleaf",
        "oak_planks",
        "sand",
        "spruce_planks",
        "stone",
    ])
    .reading(
        "minecraft:acacia_standing_sign",
        Edition::Bedrock,
        "acacia_sign",
    )
    .reading(
        "minecraft:lit_furnace",
        Edition::Bedrock,
        "furnace[lit=true]",
    )
    .reading("minecraft:border_block", Edition::Bedrock, "border_block")
}

#[test]
fn a_bare_word_or_dotted_slot_value_is_answered_with_the_token_it_means_or_a_near_value() {
    let rows = [
        ("oak_planks", Some("`@oak_planks`")),
        ("Oak_Planks", Some("`@oak_planks`")),
        ("STONE", Some("`@stone`")),
        ("acacia_standing_sign", Some("`@acacia_sign`")),
        ("Lit_Furnace", Some("`@furnace[lit=true]`")),
        ("border_block", Some("`@border_block`")),
        ("text_dispaly", Some("`text_display`")),
        ("sing", Some("`sign`")),
        ("floor.wood.broadleaf", Some("`@floor.wood.broadleaf`")),
        ("FLOOR.WOOD.BROADLEAF", Some("`@floor.wood.broadleaf`")),
        ("floor.wood.broadleef", Some("`@floor.wood.broadleaf`")),
        ("stne", None),
        ("obsidianite", None),
    ];
    let mut slots = String::new();
    for (i, (value, _)) in rows.iter().enumerate() {
        writeln!(slots, "  slot s{i} -> {value}").expect("a String takes the row");
    }
    let src = themed(&slots);
    let found = resolve_suggesting(&ir(&src), None, &vocabulary()).diagnostics;
    let primaries: Vec<String> = (0..rows.len())
        .map(|i| slot_primary(&format!("s{i}")))
        .collect();
    let notes: Vec<Vec<String>> = rows
        .iter()
        .map(|(_, meant)| {
            meant
                .iter()
                .map(|meant| format!("did you mean {meant}?"))
                .chain([SLOT_EXPECTED.to_owned()])
                .collect()
        })
        .collect();
    let expected: Vec<(DiagnosticCode, &str, &str, Vec<&str>)> = rows
        .iter()
        .zip(&primaries)
        .zip(&notes)
        .map(|(((value, _), primary), notes)| {
            (
                DiagnosticCode::UnknownSlotTarget,
                *value,
                primary.as_str(),
                notes.iter().map(String::as_str).collect(),
            )
        })
        .collect();
    assert_eq!(findings_in(&src, &found), expected);
}

/// Version tables a source with no `@intended_targets` never reads.
const UNREAD: VersionTables<'static> = VersionTables {
    order_of: &|_| unreachable!("a source with no `@intended_targets` reads no version order"),
    targetable_of: &|_| unreachable!("a source with no `@intended_targets` reads no versions"),
};

#[test]
fn a_check_of_a_guarded_source_with_no_edition_answers_a_slot_value_from_the_vocabulary() {
    let src = "theme t:\n  slot w -> @stone\n  slot a -> acacia_standing_sign\n\nstruct s \
               size=4x4\n  walls class=outer mat_slot=w height=3\n  @edition java\n    \
               raw_block mat=minecraft:stone at=1,1,1\n";
    let module = parse(src).expect("the source parses");
    let ir = lower(&module);
    let found = check_with_intended_targets(&module, &ir, None, &[], &UNREAD, &vocabulary());
    let primary = slot_primary("a");
    assert_eq!(
        findings_in(src, &found),
        [(
            DiagnosticCode::UnknownSlotTarget,
            "acacia_standing_sign",
            primary.as_str(),
            vec!["did you mean `@acacia_sign`?", SLOT_EXPECTED],
        )],
    );
}

#[test]
fn without_a_vocabulary_a_slot_value_is_offered_only_the_member_form_it_misspells() {
    let src = themed("  slot a -> oak_planks\n  slot b -> text_dispaly\n");
    let found = resolve(&ir(&src), None).diagnostics;
    let primaries = ["a", "b"].map(slot_primary);
    assert_eq!(
        findings_in(&src, &found),
        [
            (
                DiagnosticCode::UnknownSlotTarget,
                "oak_planks",
                primaries[0].as_str(),
                vec![SLOT_EXPECTED],
            ),
            (
                DiagnosticCode::UnknownSlotTarget,
                "text_dispaly",
                primaries[1].as_str(),
                vec!["did you mean `text_display`?", SLOT_EXPECTED],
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
fn a_selector_binding_is_answered_only_with_a_token_since_it_takes_no_member_form() {
    const EXPECTED: &str = "expected a `@canonical_block` or `@abstract.material` value";
    for selector in [
        "walls[class=outer]",
        "walls[class=inner,mat_slot=w,class=outer]",
    ] {
        let primary = format!(
            "`trim=` on `{selector}` in theme `t` does not bind to a canonical or abstract \
             material token"
        );
        for (value, notes) in [
            (
                "Spruce_Planks",
                vec!["did you mean `@spruce_planks`?", EXPECTED],
            ),
            ("sing", vec![EXPECTED]),
            (
                "acacia_standing_sign",
                vec!["did you mean `@acacia_sign`?", EXPECTED],
            ),
            (
                "floor.wood.broadleef",
                vec!["did you mean `@floor.wood.broadleaf`?", EXPECTED],
            ),
        ] {
            let src = themed(&format!("  {selector} -> trim={value}\n"));
            let found = resolve_suggesting(&ir(&src), None, &vocabulary()).diagnostics;
            assert_eq!(
                findings_in(&src, &found),
                [(
                    DiagnosticCode::UnknownSlotTarget,
                    value,
                    primary.as_str(),
                    notes
                )],
                "{selector} -> trim={value}",
            );
        }
    }
}

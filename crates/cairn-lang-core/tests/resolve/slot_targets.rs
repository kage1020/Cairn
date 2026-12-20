//! `E_UNKNOWN_SLOT_TARGET` on a slot or selector binding value that binds no material token or
//! member form, judged by the lines that read the slot, and the value it most likely meant among
//! the member forms and the tokens a vocabulary names.

use std::fmt::Write as _;

use cairn_lang_core::check::{DiagnosticCode, VersionTables, check_with_intended_targets};
use cairn_lang_core::resolve::{resolve, resolve_suggesting};
use cairn_lang_core::{Edition, lower, parse};

use crate::common::{Vocabulary, findings_in, ir, of_code};

/// What a value bound to a slot only members of other keywords read, or none, or by a selector
/// row, may be.
const TOKEN_EXPECTED: &str = "expected a `@canonical_block` or `@abstract.material` value";

/// What a value bound to a slot only a `hologram` reads may be.
const FORM_EXPECTED: &str =
    "expected the member form `text_display` or `sign`, which a `hologram` is built as";

/// What a value bound to a slot that a `hologram` and a member of another keyword both read may be.
const EITHER_EXPECTED: &str = "expected a `@canonical_block` or `@abstract.material` value, or the \
                               member form `text_display` or `sign`, which a `hologram` is built as";

const TOKEN: &str = "a canonical or abstract material token";
const FORM: &str = "a member form";
const EITHER: &str = "a canonical or abstract material token or a member form";

/// What resolution says of slot `slot` of theme `theme`, which binds none of `kinds`.
fn primary(theme: &str, slot: &str, kinds: &str) -> String {
    format!("slot `{slot}` in theme `{theme}` does not bind to {kinds}")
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

/// A `fill` of one cell reading each slot of `slots`, one cell apart.
fn fills(slots: &[&str]) -> String {
    let mut lines = String::new();
    for (slot, x) in slots.iter().zip(1..) {
        writeln!(lines, "  fill mat_slot={slot} from={x},1,3 to={x},1,3")
            .expect("a string takes it");
    }
    lines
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

/// Each slot is read by a `hologram` and a `fill`, so it takes a token or a member form alike.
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
    let numbered: Vec<String> = (0..rows.len()).map(|i| format!("s{i}")).collect();
    let names: Vec<&str> = numbered.iter().map(String::as_str).collect();
    let mut slots = String::new();
    for ((value, _), name) in rows.iter().zip(&names) {
        writeln!(slots, "  slot {name} -> {value}").expect("a String takes the row");
    }
    let src = themed(&slots, &format!("{}{}", holograms(&names), fills(&names)));
    let found = resolve_suggesting(&ir(&src), None, &vocabulary()).diagnostics;
    let primaries: Vec<String> = names
        .iter()
        .map(|name| primary("t", name, EITHER))
        .collect();
    let notes: Vec<Vec<String>> = rows
        .iter()
        .map(|(_, meant)| {
            meant
                .iter()
                .map(|meant| format!("did you mean {meant}?"))
                .chain([EITHER_EXPECTED.to_owned()])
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

#[test]
fn each_slot_value_is_answered_with_what_the_lines_reading_it_take() {
    let src = themed(
        "  slot a -> oak_planks\n  slot b -> text_dispaly\n  slot c -> sing\n  \
         slot d -> floor.wood.broadleaf\n",
        &format!("{}{}", fills(&["a", "d"]), holograms(&["b", "c"])),
    );
    let found = resolve_suggesting(&ir(&src), None, &vocabulary()).diagnostics;
    let primaries = [("a", TOKEN), ("b", FORM), ("c", FORM), ("d", TOKEN)]
        .map(|(slot, kinds)| primary("t", slot, kinds));
    assert_eq!(
        findings_in(&src, &found),
        [
            (
                DiagnosticCode::UnknownSlotTarget,
                "oak_planks",
                primaries[0].as_str(),
                vec!["did you mean `@oak_planks`?", TOKEN_EXPECTED],
            ),
            (
                DiagnosticCode::UnknownSlotTarget,
                "text_dispaly",
                primaries[1].as_str(),
                vec!["did you mean `text_display`?", FORM_EXPECTED],
            ),
            (
                DiagnosticCode::UnknownSlotTarget,
                "sing",
                primaries[2].as_str(),
                vec!["did you mean `sign`?", FORM_EXPECTED],
            ),
            (
                DiagnosticCode::UnknownSlotTarget,
                "floor.wood.broadleaf",
                primaries[3].as_str(),
                vec!["did you mean `@floor.wood.broadleaf`?", TOKEN_EXPECTED],
            ),
        ],
    );
}

/// A `hologram` whose slot binds a token is refused, so the token is no fix for its slot.
#[test]
fn a_slot_only_a_hologram_reads_is_offered_a_member_form_alone() {
    let src = themed(
        "  slot label -> oak_planks\n  slot plate -> floor.wood.broadleaf\n",
        &holograms(&["label", "plate"]),
    );
    let found = resolve_suggesting(&ir(&src), None, &vocabulary()).diagnostics;
    let primaries = ["label", "plate"].map(|slot| primary("t", slot, FORM));
    assert_eq!(
        findings_in(&src, &found),
        [
            (
                DiagnosticCode::UnknownSlotTarget,
                "oak_planks",
                primaries[0].as_str(),
                vec![FORM_EXPECTED],
            ),
            (
                DiagnosticCode::UnknownSlotTarget,
                "floor.wood.broadleaf",
                primaries[1].as_str(),
                vec![FORM_EXPECTED],
            ),
        ],
    );
}

#[test]
fn a_slot_value_that_is_no_word_is_offered_no_value() {
    let src = themed(
        "  slot a -> 5\n  slot b -> \"stone\"\n  slot c -> 5\n",
        &format!("{}{}", holograms(&["a"]), fills(&["b"])),
    );
    let found = resolve(&ir(&src), None).diagnostics;
    let primaries =
        [("a", FORM), ("b", TOKEN), ("c", TOKEN)].map(|(slot, kinds)| primary("t", slot, kinds));
    assert_eq!(
        findings_in(&src, &found),
        [
            (
                DiagnosticCode::UnknownSlotTarget,
                "5",
                primaries[0].as_str(),
                vec![FORM_EXPECTED],
            ),
            (
                DiagnosticCode::UnknownSlotTarget,
                "\"stone\"",
                primaries[1].as_str(),
                vec![TOKEN_EXPECTED],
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
fn a_slot_no_hologram_reads_is_offered_no_member_form_it_misspells() {
    let src = themed(
        "  slot seat -> text_dsplay\n  slot spare -> sing\n  slot label -> text_dispaly\n",
        &format!("{}{}", fills(&["seat"]), holograms(&["label"])),
    );
    let found = resolve_suggesting(&ir(&src), None, &vocabulary()).diagnostics;
    let primaries = [("seat", TOKEN), ("spare", TOKEN), ("label", FORM)]
        .map(|(slot, kinds)| primary("t", slot, kinds));
    assert_eq!(
        findings_in(&src, &found),
        [
            (
                DiagnosticCode::UnknownSlotTarget,
                "text_dsplay",
                primaries[0].as_str(),
                vec![TOKEN_EXPECTED],
            ),
            (
                DiagnosticCode::UnknownSlotTarget,
                "sing",
                primaries[1].as_str(),
                vec![TOKEN_EXPECTED],
            ),
            (
                DiagnosticCode::UnknownSlotTarget,
                "text_dispaly",
                primaries[2].as_str(),
                vec!["did you mean `text_display`?", FORM_EXPECTED],
            ),
        ],
    );
}

#[test]
fn a_slot_a_hologram_and_another_member_both_read_takes_either() {
    let src = themed(
        "  slot label -> text_dsplay\n  slot plate -> oak_planks\n",
        &format!(
            "{}{}  fill mat_slot=plate from=2,1,3 to=2,1,3\n",
            fills(&["label"]),
            holograms(&["label", "plate"])
        ),
    );
    let found = resolve_suggesting(&ir(&src), None, &vocabulary()).diagnostics;
    let primaries = ["label", "plate"].map(|slot| primary("t", slot, EITHER));
    assert_eq!(
        findings_in(&src, &found),
        [
            (
                DiagnosticCode::UnknownSlotTarget,
                "text_dsplay",
                primaries[0].as_str(),
                vec!["did you mean `text_display`?", EITHER_EXPECTED],
            ),
            (
                DiagnosticCode::UnknownSlotTarget,
                "oak_planks",
                primaries[1].as_str(),
                vec!["did you mean `@oak_planks`?", EITHER_EXPECTED],
            ),
        ],
    );
}

#[test]
fn a_slot_a_library_def_and_a_hologram_both_read_takes_either() {
    let src = themed(
        "  slot chair_seat -> text_dsplay\n",
        &format!("  place use=chair at=3,1,2\n{}", holograms(&["chair_seat"])),
    );
    let found = resolve(&ir(&src), None).diagnostics;
    let primary = primary("t", "chair_seat", EITHER);
    assert_eq!(
        findings_in(&src, &found),
        [(
            DiagnosticCode::UnknownSlotTarget,
            "text_dsplay",
            primary.as_str(),
            vec!["did you mean `text_display`?", EITHER_EXPECTED],
        )],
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
    let notes = vec!["did you mean `text_display`?", FORM_EXPECTED];
    let primaries = ["t_java", "t_bedrock"].map(|theme| primary(theme, "label", FORM));
    assert_eq!(
        findings_in(&src, &found),
        [
            (
                DiagnosticCode::UnknownSlotTarget,
                "text_dsplay",
                primaries[0].as_str(),
                notes.clone(),
            ),
            (
                DiagnosticCode::UnknownSlotTarget,
                "text_dsplay",
                primaries[1].as_str(),
                notes,
            ),
        ],
    );
}

#[test]
fn a_slot_only_the_variant_left_unbound_declares_is_judged_by_the_line_that_reads_it() {
    let src = format!(
        "theme t_java:\n  slot w -> @stone\n\
         theme t_bedrock:\n  slot w -> @stone\n  slot label -> text_dsplay\n\
         struct s size=7x7\n  walls class=outer mat_slot=w height=3\n{}",
        holograms(&["label"])
    );
    let found = resolve(&ir(&src), None).diagnostics;
    let primary = primary("t_bedrock", "label", FORM);
    assert_eq!(
        findings_in(&src, &found),
        [(
            DiagnosticCode::UnknownSlotTarget,
            "text_dsplay",
            primary.as_str(),
            vec!["did you mean `text_display`?", FORM_EXPECTED],
        )],
    );
}

#[test]
fn a_slot_is_judged_by_the_lines_of_the_scopes_bound_to_its_own_logical_theme() {
    let src = "theme t:\n  slot w -> @stone\n  slot label -> text_dsplay\n\
               theme u:\n  slot w -> @stone\n  slot label -> text_dsplay\n\
               def hut size=7x7:\n  walls class=outer mat_slot=w height=3\n  \
               hologram at=1,1,1 text=\"x\" mat_slot=label\n\
               site s:\n  place id=a use=hut theme=t at=origin\n";
    let found = resolve(&ir(src), None).diagnostics;
    let primaries = [primary("t", "label", FORM), primary("u", "label", TOKEN)];
    assert_eq!(
        findings_in(src, &found),
        [
            (
                DiagnosticCode::UnknownSlotTarget,
                "text_dsplay",
                primaries[0].as_str(),
                vec!["did you mean `text_display`?", FORM_EXPECTED],
            ),
            (
                DiagnosticCode::UnknownSlotTarget,
                "text_dsplay",
                primaries[1].as_str(),
                vec![TOKEN_EXPECTED],
            ),
        ],
    );
}

#[test]
fn a_pinned_edition_with_no_variant_to_bind_still_judges_the_slot_by_its_readers() {
    let src = format!(
        "theme t_java:\n  slot w -> @stone\n  slot label -> text_dsplay\n\
         struct s size=7x7\n  walls class=outer mat_slot=w height=3\n{}",
        holograms(&["label"])
    );
    let found = resolve(&ir(&src), Some(Edition::Bedrock)).diagnostics;
    let slot_target: Vec<_> = found
        .into_iter()
        .filter(|d| d.code == DiagnosticCode::UnknownSlotTarget)
        .collect();
    let primary = primary("t_java", "label", FORM);
    assert_eq!(
        findings_in(&src, &slot_target),
        [(
            DiagnosticCode::UnknownSlotTarget,
            "text_dsplay",
            primary.as_str(),
            vec!["did you mean `text_display`?", FORM_EXPECTED],
        )],
    );
}

/// Each edition's branch judges the row by the readers of both, so the row is answered once.
#[test]
fn a_reader_one_edition_drops_still_judges_the_slot_for_the_other() {
    let nested = themed(
        "  slot label -> text_dsplay\n",
        "  @edition java\n    raw_block mat=minecraft:stone at=1,1,1\n      \
         hologram at=2,1,1 text=\"x\" mat_slot=label\n",
    );
    let guarded = themed(
        "  slot label -> text_dsplay\n",
        &format!(
            "{}  @edition bedrock\n    raw_block mat=minecraft:stone at=1,1,1\n    {}",
            holograms(&["label"]),
            fills(&["label"])
        ),
    );
    let form = primary("t", "label", FORM);
    let either = primary("t", "label", EITHER);
    for (src, primary, expected) in [
        (&nested, &form, FORM_EXPECTED),
        (&guarded, &either, EITHER_EXPECTED),
    ] {
        assert_eq!(
            findings_in(src, &of_code(src, DiagnosticCode::UnknownSlotTarget)),
            [(
                DiagnosticCode::UnknownSlotTarget,
                "text_dsplay",
                primary.as_str(),
                vec!["did you mean `text_display`?", expected],
            )],
            "{src}",
        );
    }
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
    let primary = primary("t", "a", TOKEN);
    assert_eq!(
        findings_in(src, &found),
        [(
            DiagnosticCode::UnknownSlotTarget,
            "acacia_standing_sign",
            primary.as_str(),
            vec!["did you mean `@acacia_sign`?", TOKEN_EXPECTED],
        )],
    );
}

#[test]
fn without_a_vocabulary_a_slot_value_is_offered_only_the_member_form_it_misspells() {
    let src = themed(
        "  slot a -> oak_planks\n  slot b -> text_dispaly\n",
        &format!("{}{}", holograms(&["a", "b"]), fills(&["a", "b"])),
    );
    let found = resolve(&ir(&src), None).diagnostics;
    let primaries = ["a", "b"].map(|slot| primary("t", slot, EITHER));
    assert_eq!(
        findings_in(&src, &found),
        [
            (
                DiagnosticCode::UnknownSlotTarget,
                "oak_planks",
                primaries[0].as_str(),
                vec![EITHER_EXPECTED],
            ),
            (
                DiagnosticCode::UnknownSlotTarget,
                "text_dispaly",
                primaries[1].as_str(),
                vec!["did you mean `text_display`?", EITHER_EXPECTED],
            ),
        ],
    );
}

#[test]
fn a_selector_binding_is_answered_only_with_a_token_since_it_takes_no_member_form() {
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
                vec!["did you mean `@spruce_planks`?", TOKEN_EXPECTED],
            ),
            ("sing", vec![TOKEN_EXPECTED]),
            (
                "acacia_standing_sign",
                vec!["did you mean `@acacia_sign`?", TOKEN_EXPECTED],
            ),
            (
                "floor.wood.broadleef",
                vec!["did you mean `@floor.wood.broadleaf`?", TOKEN_EXPECTED],
            ),
        ] {
            let src = themed(&format!("  {selector} -> trim={value}\n"), "");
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

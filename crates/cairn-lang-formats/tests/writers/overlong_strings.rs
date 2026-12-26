//! A string longer than an NBT string holds: refused by lowering at the line that writes it, and
//! by the writer of an array that holds it (`spec/entities` "Two tiers").

use cairn_lang_core::block_array::{BlockArray, findings_without_target};
use cairn_lang_core::check::LineStarts;
use cairn_lang_core::{Edition, lower, parse};
use cairn_lang_formats::bedrock_structure::build_mcstructure_tag;
use cairn_lang_formats::data_version::{resolve_bedrock_target, resolve_java_target};
use cairn_lang_formats::java_structure::build_structure_tag;
use cairn_lang_formats::registry::BuiltinEditions;

use crate::common::{lower_source, states_for};

/// The most bytes an NBT string holds.
const HELD: usize = 65_535;

/// A 7x5 room whose last line is `line`.
fn room(line: &str) -> String {
    format!(
        "theme t:\n  slot wall -> @cobblestone\n\nstruct s size=7x5\n  floor mat_slot=wall\n  \
         walls mat_slot=wall height=3\n  {line}\n"
    )
}

/// `line` under `edition`'s guard, as the escape-hatch layer is written.
fn guarded(edition: Edition, line: &str) -> String {
    format!("@edition {}\n    {line}", edition.as_str())
}

/// Whether the structure writer of `edition` at `mc_version` takes `array`.
fn writes(array: &BlockArray, edition: Edition, mc_version: &str) -> bool {
    match edition {
        Edition::Java => {
            let target = resolve_java_target(mc_version).expect("a shipped target");
            build_structure_tag(array, &target).is_ok()
        }
        Edition::Bedrock => {
            let target = resolve_bedrock_target(mc_version).expect("a shipped target");
            build_mcstructure_tag(array, &target, &states_for(&target)).is_ok()
        }
    }
}

/// Assert that `line`, holding `text`, builds at `mc_version`, and that with one more `a` in it
/// both lowering, whose finding begins with `found`, and the writer refuse it.
fn assert_holds_no_more(
    edition: Edition,
    mc_version: &str,
    line: impl Fn(&str) -> String,
    text: &str,
    found: &str,
) {
    let source = room(&line(text));
    let ir = lower_source(&source, edition, Some(mc_version));
    assert_eq!(ir.diagnostics, [], "{found}");
    assert!(writes(&ir.structures["struct::s"], edition, mc_version));

    let source = room(&line(&format!("{text}a")));
    let ir = lower_source(&source, edition, Some(mc_version));
    let lines = LineStarts::new(&source);
    let findings: Vec<(&str, usize, &str)> = ir
        .diagnostics
        .iter()
        .map(|finding| {
            (
                finding.code.as_str(),
                lines.line_of(finding.span.start) + 1,
                finding.primary.as_str(),
            )
        })
        .collect();
    let encoding = match edition {
        Edition::Java => "Modified UTF-8",
        Edition::Bedrock => "UTF-8",
    };
    let primary = format!(
        "{found}, which takes 65536 bytes of {encoding}, past the 65535 an NBT string holds"
    );
    assert_eq!(
        findings,
        [("E_INVALID_MEMBER", source.lines().count(), primary.as_str())]
    );
    assert!(!writes(&ir.structures["struct::s"], edition, mc_version));
}

#[test]
fn a_sign_face_is_measured_as_each_target_saves_it() {
    let sign = |text: &str| format!("sign at=2,1,2 back={text:?}");
    let shown = "a".repeat(32);
    let found = format!("`sign` at 2,1,2 keeps the string `{shown}…`");
    assert_holds_no_more(Edition::Java, "26.3", sign, &"a".repeat(HELD), &found);
    // The quotes of the JSON string take two bytes, and the escape of a `\` inside it one more.
    assert_holds_no_more(Edition::Java, "1.21.4", sign, &"a".repeat(HELD - 2), &found);
    let escaped = |text: &str| format!(r#"sign at=2,1,2 back="{text}\""#);
    assert_holds_no_more(
        Edition::Java,
        "1.21.4",
        escaped,
        &"a".repeat(HELD - 4),
        &found,
    );
    assert_holds_no_more(Edition::Bedrock, "1.21.60", sign, &"a".repeat(HELD), &found);
}

#[test]
fn bedrock_measures_a_sign_face_whole_and_java_line_by_line() {
    let half = "a".repeat(HELD / 2);
    let sign = |text: &str| format!("sign at=2,1,2 text=[{half:?}, {text:?}]");
    let found = format!("`sign` at 2,1,2 keeps the string `{}…`", "a".repeat(32));
    assert_holds_no_more(Edition::Bedrock, "1.21.60", sign, &half, &found);

    let source = room(&sign(&"a".repeat(HELD)));
    let ir = lower_source(&source, Edition::Java, Some("26.3"));
    assert_eq!(ir.diagnostics, []);
}

#[test]
fn every_string_an_entity_line_spells_is_measured() {
    let shown = "a".repeat(32);
    let full = "a".repeat(HELD);
    let named = "a".repeat(HELD - "minecraft:".len());
    let excerpt = format!("minecraft:{}…", "a".repeat(22));
    for (line, text, found) in [
        (
            "text_display at=3,2,2 text=\"TEXT\"",
            &full,
            format!("`text_display` at 3,2,2 keeps the string `{shown}…`"),
        ),
        (
            "@edition java\n    armor_stand at=3,1,2 nbt={Tags:[\"b\", \"TEXT\"]}",
            &full,
            format!("`armor_stand` at 3,1,2 keeps the string `{shown}…`"),
        ),
        (
            "@edition java\n    raw_block mat=minecraft:chest at=3,1,2 nbt={Items:[{TEXT:1b}]}",
            &full,
            format!("`raw_block` at 3,1,2 keeps the string `{shown}…`"),
        ),
        (
            "@edition java\n    spawn type=minecraft:TEXT at=3,1,2",
            &named,
            format!("`spawn` at 3,1,2 keeps the string `{excerpt}`"),
        ),
        (
            "item_frame at=inside.back offset=3 y=1 item=TEXT",
            &named,
            format!("`item_frame` at 3,1,1 keeps the string `{excerpt}`"),
        ),
        (
            "item_display at=3,1,2 item=TEXT",
            &named,
            format!("`item_display` at 3,1,2 keeps the string `{excerpt}`"),
        ),
        (
            "villager id=v at=3,1,2\n  trade villager=v buy=emerald sell=TEXT",
            &named,
            format!("`trade` at 3,1,2 keeps the string `{excerpt}`"),
        ),
        (
            "villager id=v at=3,1,2\n  \
             trade villager=v buy=emerald sell=enchanted_book enchant=TEXT",
            &named,
            format!("`trade` at 3,1,2 keeps the string `{excerpt}`"),
        ),
    ] {
        assert_holds_no_more(
            Edition::Java,
            "26.3",
            |text| line.replace("TEXT", text),
            text,
            &found,
        );
    }
    // Bedrock saves the id a second time, with a `+` before it.
    assert_holds_no_more(
        Edition::Bedrock,
        "1.21.60",
        |text| {
            guarded(
                Edition::Bedrock,
                &format!("spawn type=minecraft:{text} at=3,1,2"),
            )
        },
        &"a".repeat(HELD - "+minecraft:".len()),
        &format!("`spawn` at 3,1,2 keeps the string `{excerpt}`"),
    );
}

#[test]
fn each_trade_line_is_refused_for_its_own_strings() {
    let long = "a".repeat(HELD);
    let source = room(&format!(
        "villager id=v at=2,1,2\n  trade villager=v buy={long} sell=emerald\n  \
         trade villager=v buy=emerald sell=bread\n  trade villager=v buy=emerald sell={long}"
    ));
    let ir = lower_source(&source, Edition::Java, Some("26.3"));
    let lines = LineStarts::new(&source);
    let found: Vec<(&str, usize)> = ir
        .diagnostics
        .iter()
        .map(|d| (d.code.as_str(), lines.line_of(d.span.start) + 1))
        .collect();
    assert_eq!(found, [("E_INVALID_MEMBER", 8), ("E_INVALID_MEMBER", 10)]);
}

#[test]
fn with_no_target_a_string_every_target_refuses_is_refused_as_each_edition_counts_it() {
    let refusal = |encoding: &str, bytes: usize| {
        format!(
            "`sign` at 2,1,2 keeps the string `{}…`, which takes {bytes} bytes of {encoding}, \
             past the 65535 an NBT string holds",
            "a".repeat(32)
        )
    };
    let (java, bedrock) = ("Modified UTF-8", "UTF-8");
    let half = "a".repeat(HELD / 2 + 1);
    // Java counts the two UTF-16 surrogates of an emoji as three bytes each.
    let emoji = format!("{}{}", "a".repeat(32), "\u{1f3f0}".repeat(HELD / 5));
    for (line, edition, found) in [
        (
            format!("sign at=2,1,2 text={:?}", "a".repeat(HELD + 1)),
            None,
            vec![refusal(java, HELD + 1), refusal(bedrock, HELD + 1)],
        ),
        // Java before 1.21.5 counts the quotes of its JSON string, which no later release saves.
        (
            format!("sign at=2,1,2 text={:?}", "a".repeat(HELD)),
            None,
            vec![],
        ),
        // Bedrock alone saves the two lines as one string, and only Java's count of the emoji is
        // past the limit.
        (
            format!("sign at=2,1,2 text=[{half:?}, {half:?}]"),
            None,
            vec![],
        ),
        (
            format!("sign at=2,1,2 text=[{half:?}, {half:?}]"),
            Some(Edition::Bedrock),
            vec![refusal(bedrock, 2 * half.len() + 1)],
        ),
        (format!("sign at=2,1,2 text=\"{emoji}\""), None, vec![]),
        (
            format!("sign at=2,1,2 text=\"{emoji}\""),
            Some(Edition::Java),
            vec![refusal(java, 32 + HELD / 5 * 6)],
        ),
    ] {
        let module = parse(&room(&line)).expect("parse");
        let findings = findings_without_target(&lower(&module), edition, &BuiltinEditions);
        let primaries: Vec<&str> = findings.iter().map(|d| d.primary.as_str()).collect();
        assert_eq!(primaries, found, "{edition:?}");
    }
}

#[test]
fn a_repeated_line_is_refused_once_at_its_first_copy() {
    let long = "a".repeat(HELD + 1);
    let source = room(&guarded(
        Edition::Java,
        &format!(
            "raw_repeat count=3 step=1,0,0\n      \
             raw_block mat=minecraft:chest at=2,1,2 nbt={{Lock:{long:?}}}"
        ),
    ));
    let ir = lower_source(&source, Edition::Java, Some("26.3"));
    let found: Vec<&str> = ir.diagnostics.iter().map(|d| d.primary.as_str()).collect();
    assert_eq!(
        found,
        [format!(
            "`raw_block` at 2,1,2 keeps the string `{}…`, which takes 65536 bytes of Modified \
             UTF-8, past the 65535 an NBT string holds",
            "a".repeat(32)
        )]
    );
}

#[test]
fn a_json_string_is_said_to_count_its_quotes() {
    let source = room(&format!("sign at=2,1,2 text={:?}", "a".repeat(HELD)));
    for (mc_version, notes) in [
        (
            "1.21.4",
            &[
                "the target saves text as a JSON string, whose quotes and escapes count too",
                "shorten the string",
            ][..],
        ),
        ("26.3", &[]),
    ] {
        let ir = lower_source(&source, Edition::Java, Some(mc_version));
        let found: Vec<&str> = ir
            .diagnostics
            .iter()
            .flat_map(|finding| &finding.notes)
            .map(|note| note.message.as_str())
            .collect();
        assert_eq!(found, notes, "{mc_version}");
    }
}

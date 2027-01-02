//! Source text to LSP diagnostics, checked against what `cairn-lang-core` reports.

use std::str::FromStr;

use cairn_lang_core::block_array::lower_to_block_array;
use cairn_lang_core::{Edition, check, lower, resolve};
use cairn_lang_formats::builtin_pack;

use super::*;
use crate::test_fixtures::{CLEAN, DUPLICATE, PALE_OAK, SIGN, VARIANTS, bedrock, java};

fn uri() -> lsp_types::Uri {
    lsp_types::Uri::from_str("file:///test.crn").expect("valid uri")
}

fn code_of(d: &lsp_types::Diagnostic) -> &str {
    match d.code.as_ref().expect("code present") {
        lsp_types::NumberOrString::String(s) => s,
        lsp_types::NumberOrString::Number(_) => panic!("expected string code"),
    }
}

#[test]
fn duplicate_fixture_reports_e_duplicate_size_with_error_severity() {
    let diagnostics = compute_diagnostics(&uri(), DUPLICATE, &Pin::Nothing);
    let dup = diagnostics
        .iter()
        .find(|d| code_of(d) == "E_DUPLICATE_SIZE")
        .expect("E_DUPLICATE_SIZE reported");
    assert_eq!(dup.severity, Some(lsp_types::DiagnosticSeverity::ERROR));
    assert_eq!(dup.source.as_deref(), Some("cairn"));
    assert_eq!(dup.range.start.line, 0);
    let second_size =
        u32::try_from(DUPLICATE.find("size=5x5").expect("second size")).expect("offset fits u32");
    assert_eq!(dup.range.start.character, second_size);
}

#[test]
fn span_notes_become_related_information() {
    let diagnostics = compute_diagnostics(&uri(), DUPLICATE, &Pin::Nothing);
    let dup = diagnostics
        .iter()
        .find(|d| code_of(d) == "E_DUPLICATE_SIZE")
        .expect("E_DUPLICATE_SIZE reported");
    let related = dup
        .related_information
        .as_ref()
        .expect("relatedInformation present");
    assert_eq!(related[0].location.uri, uri());
    let first_size =
        u32::try_from(DUPLICATE.find("size=4x4").expect("first size")).expect("offset fits u32");
    assert_eq!(related[0].location.range.start.character, first_size);
    assert!(
        related[0].message.contains("first"),
        "note should reference the first declaration, got: {}",
        related[0].message,
    );
}

#[test]
fn spanless_notes_append_to_message_as_note_lines() {
    // The "expected one of" footer on E_UNKNOWN_KEYWORD has no span.
    let source = "struct s size=2x2\n  wals height=4\n";
    let diagnostics = compute_diagnostics(&uri(), source, &Pin::Nothing);
    let unknown = diagnostics
        .iter()
        .find(|d| code_of(d) == "E_UNKNOWN_KEYWORD")
        .expect("E_UNKNOWN_KEYWORD reported");
    assert!(
        unknown.message.contains("\nnote: "),
        "spanless note should be folded into the message, got: {}",
        unknown.message,
    );
}

#[test]
fn parse_error_yields_exactly_one_error_diagnostic() {
    let source = "struct s size=2x2\n\tfloor\n";
    let err = parse(source).expect_err("tab indent should be rejected");
    let diagnostics = compute_diagnostics(&uri(), source, &Pin::Nothing);
    assert_eq!(diagnostics.len(), 1);
    let d = &diagnostics[0];
    assert_eq!(d.severity, Some(lsp_types::DiagnosticSeverity::ERROR));
    assert_eq!(d.message, err.user_message());
    assert_eq!(code_of(d), "E_PARSE");
    assert_eq!(d.range.start.line, 1);
    assert!(
        d.range.end > d.range.start,
        "range should be non-empty, got {:?}",
        d.range,
    );
}

#[test]
fn artifacts_that_share_a_file_name_report_e_output_name_collision() {
    let source = "theme t:\n  slot floor -> @oak_planks\n\n\
                  struct hut size=3x3\n  floor mat_slot=floor\n\n\
                  def house size=3x3:\n  floor mat_slot=floor\n\n\
                  site s:\n  place id=hut use=house theme=t at=origin\n";
    let diagnostics = compute_diagnostics(&uri(), source, &Pin::Nothing);
    let found: Vec<&lsp_types::Diagnostic> = diagnostics
        .iter()
        .filter(|d| code_of(d) == "E_OUTPUT_NAME_COLLISION")
        .collect();
    assert_eq!(found.len(), 1, "one collision expected: {diagnostics:?}");
    assert_eq!(
        found[0].severity,
        Some(lsp_types::DiagnosticSeverity::ERROR)
    );
    assert_eq!(found[0].range.start.line, 10);
    let related = found[0]
        .related_information
        .as_ref()
        .expect("relatedInformation present");
    assert_eq!(
        related[0].location.range.start.line, 3,
        "the related pointer names the struct",
    );
}

/// A shed roof outside the stair family, and a door whose side is a number.
const SHED_ON_COBBLESTONE: &str = "\
@cairn 2026.06

theme t:
  slot wall -> @cobblestone
  slot roof -> @cobblestone

struct hut size=5x5
  walls mat_slot=wall height=3 to_roof=false
  roof kind=shed slope_to=front mat_slot=roof
  door side=3
";

/// Each diagnostic as its code, severity and range.
fn located(
    diagnostics: &[lsp_types::Diagnostic],
) -> Vec<(&str, lsp_types::DiagnosticSeverity, lsp_types::Range)> {
    diagnostics
        .iter()
        .map(|d| (code_of(d), d.severity.expect("severity present"), d.range))
        .collect()
}

/// The range from `start` to `end`, each a `(line, character)` pair.
fn range(start: (u32, u32), end: (u32, u32)) -> lsp_types::Range {
    lsp_types::Range::new(
        lsp_types::Position::new(start.0, start.1),
        lsp_types::Position::new(end.0, end.1),
    )
}

#[test]
fn a_lowering_finding_every_target_raises_is_reported_as_a_pinned_check_words_it() {
    let source = SHED_ON_COBBLESTONE;
    let diagnostics = compute_diagnostics(&uri(), source, &Pin::Nothing);
    assert_eq!(
        located(&diagnostics),
        [
            (
                "E_INCOMPATIBLE_MATERIAL",
                lsp_types::DiagnosticSeverity::ERROR,
                range((4, 15), (4, 27)),
            ),
            (
                "E_INVALID_MEMBER",
                lsp_types::DiagnosticSeverity::ERROR,
                range((9, 2), (9, 13)),
            ),
        ],
    );

    let module = parse(source).expect("parses");
    let ir = lower(&module);
    let registry = builtin_pack(Edition::Java).view(Some("1.21.4"));
    let pinned = lower_to_block_array(&ir, &resolve(&ir, Some(Edition::Java)), Some(&registry));
    let index = LineIndex::new(source);
    let expected: Vec<lsp_types::Diagnostic> = check(&module, &ir, None)
        .iter()
        .chain(&pinned.diagnostics)
        .map(|d| to_lsp_diagnostic(&uri(), source, &index, &Found::Core(d.clone())))
        .collect();
    assert_eq!(diagnostics, expected);
}

#[test]
fn a_line_each_edition_refuses_with_its_own_code_is_reported_for_each_edition_unpinned() {
    let source = "theme t:\n  slot floor -> @oak_planks\n  slot wall -> @stone_bricks\n\n\
                  struct room size=5x5:\n  floor mat_slot=floor\n  walls mat_slot=wall height=3\n  \
                  item_display id=a at=1,1,1\n";
    let display = range((7, 2), (7, 28));
    assert_eq!(
        located(&compute_diagnostics(&uri(), source, &Pin::Nothing)),
        [
            (
                "E_INVALID_MEMBER",
                lsp_types::DiagnosticSeverity::ERROR,
                display
            ),
            (
                "E_PARITY_UNSUPPORTED",
                lsp_types::DiagnosticSeverity::ERROR,
                display
            ),
        ],
    );
    assert_eq!(
        located(&compute_diagnostics(
            &uri(),
            source,
            &Pin::Edition(Edition::Java)
        )),
        [(
            "E_INVALID_MEMBER",
            lsp_types::DiagnosticSeverity::ERROR,
            display
        )],
    );
}

/// Each diagnostic's code and last line of message.
fn last_lines(diagnostics: &[lsp_types::Diagnostic]) -> Vec<(&str, &str)> {
    diagnostics
        .iter()
        .map(|d| (code_of(d), d.message.lines().last().unwrap_or_default()))
        .collect()
}

#[test]
fn a_source_every_edition_refuses_beside_a_warning_is_reported_for_each_edition_unpinned() {
    let source = "theme t:\n  slot floor -> @oak_planks\n  slot wall -> @stone_bricks\n\n\
                  def unused size=4x4:\n  walls mat_slot=wall height=3\n\n\
                  struct room size=5x5:\n  floor mat_slot=floor\n  walls mat_slot=wall height=3\n  \
                  item_display id=a at=1,1,1\n";
    let raised = |edition| {
        format!(
            "note: raised with `cairn.edition` set to `{edition}`; every edition refuses this \
             source, each with errors of its own"
        )
    };
    let (java, bedrock) = (raised("java"), raised("bedrock"));
    let diagnostics = compute_diagnostics(&uri(), source, &Pin::Nothing);
    assert_eq!(
        last_lines(&diagnostics),
        [
            (
                "W_UNUSED_DEF",
                "note: remove the def, or place an instance via `site ... place use=...`, or \
                 build one inside a body with `place use=...` there"
            ),
            ("E_INVALID_MEMBER", java.as_str()),
            ("E_PARITY_UNSUPPORTED", bedrock.as_str()),
        ],
    );
}

#[test]
fn an_edition_only_its_circuit_refuses_is_left_to_cairn_check() {
    let dispenser = "theme t:\n  slot wall -> @cobblestone\n\nstruct s size=7x5\n  \
                     floor mat_slot=wall\n  walls mat_slot=wall height=4\n  \
                     roof kind=flat mat_slot=wall overhang=1\n  \
                     dispenser id=p at=inside.back offset=2 y=1 fired_by=sig.p\n  \
                     lever id=sw at=inside.back offset=2 y=3 -> sig.a\n  \
                     logic sig.p = not sig.a\n  circuit region=floor void=4\n";
    let beside_a_bedrock_refusal = dispenser.replace(
        "  logic",
        "  item_display id=d at=1,1,1 item=diamond_sword\n  logic",
    );
    for source in [dispenser, &beside_a_bedrock_refusal] {
        assert_eq!(
            located(&compute_diagnostics(&uri(), source, &Pin::Nothing)),
            [],
            "{source}"
        );
    }
}

/// A lamp lit through a misspelt signal, and two `logic` lines that read each other.
const MISSPELT_SIGNAL: &str = "\
theme t:
  slot f -> @oak_planks
struct s size=12x10
  floor mat_slot=f
  pressure_plate id=p at=inside.front offset=2 y=0 -> sig.step
  lamp id=l at=inside.back offset=2 y=0 lit_by=sig.open
  logic sig.open = sig.step and sig.stpe
  logic sig.x = not sig.y
  logic sig.y = not sig.x
";

#[test]
fn every_pin_reports_what_synthesizing_the_logic_lines_finds() {
    let source = MISSPELT_SIGNAL;
    for pin in [
        Pin::Nothing,
        Pin::Edition(Edition::Java),
        Pin::Edition(Edition::Bedrock),
        java("26.3"),
        bedrock("1.26.60"),
    ] {
        let found = compute_diagnostics(&uri(), source, &pin);
        assert_eq!(
            covered(source, &found),
            [
                (
                    "E_LOGIC_UNBOUND_SIGNAL".to_owned(),
                    "logic sig.open = sig.step and sig.stpe"
                ),
                ("E_LOGIC_CYCLE".to_owned(), "logic sig.x = not sig.y"),
            ],
            "{pin:?}",
        );
        assert_eq!(
            found
                .iter()
                .map(|d| (d.severity, d.message.as_str()))
                .collect::<Vec<_>>(),
            [
                (
                    Some(lsp_types::DiagnosticSeverity::ERROR),
                    "struct=s: `logic` binding references `sig.stpe`, but no sensor emits it and \
                     no `logic` line defines it in this scope\n\
                     note: Valid signals in scope: sig.step, sig.x, sig.y. Fix: rename to a \
                     defined signal, or drive `sig.stpe` from a sensor / `logic` line."
                ),
                (
                    Some(lsp_types::DiagnosticSeverity::ERROR),
                    "struct=s: `logic sig.x = ...` depends on itself through the signal graph: \
                     `sig.x` reads `sig.y`, which reads `sig.x`\n\
                     note: Fix: break the cycle by driving one of the signals from a sensor. A \
                     `latch` or `counter` holds its state inside its own cell, so it stands in \
                     for a loop of `logic` lines, and one that reads its own output back closes \
                     the loop again."
                ),
            ],
            "{pin:?}",
        );
    }
}

#[test]
fn the_logic_lines_are_synthesized_only_where_the_passes_before_report_no_error() {
    let source = MISSPELT_SIGNAL.replace("  floor mat_slot=f\n", "  floor mat_slot=g\n");
    for pin in [Pin::Nothing, Pin::Edition(Edition::Java), java("26.3")] {
        assert_eq!(
            covered(&source, &compute_diagnostics(&uri(), &source, &pin)),
            [("E_UNRESOLVED_SLOT".to_owned(), "floor mat_slot=g")],
            "{pin:?}",
        );
    }
}

#[test]
fn a_floor_refusing_the_target_holds_back_no_synthesis() {
    let source = format!(
        "@requires version>=1.21.4\n{}",
        MISSPELT_SIGNAL.replace("@oak_planks", "@pale_oak_planks")
    );
    let found = compute_diagnostics(&uri(), &source, &java("1.21"));
    assert_eq!(
        located(&found),
        [
            (
                "E_LOGIC_UNBOUND_SIGNAL",
                lsp_types::DiagnosticSeverity::ERROR,
                range((7, 2), (7, 40))
            ),
            (
                "E_LOGIC_CYCLE",
                lsp_types::DiagnosticSeverity::ERROR,
                range((8, 2), (8, 25))
            ),
            (
                "E_VERSION_CAP",
                lsp_types::DiagnosticSeverity::ERROR,
                range((0, 0), (0, 25))
            ),
        ],
    );
}

/// [`MISSPELT_SIGNAL`] walled, with an `item_display` ended by `item`, which Bedrock refuses as a
/// display and Java refuses with no `item=`.
fn misspelt_beside_a_display(item: &str) -> String {
    MISSPELT_SIGNAL
        .replace(
            "floor mat_slot=f\n",
            "floor mat_slot=f\n  walls mat_slot=f height=3\n",
        )
        .replace(
            "  logic sig.open",
            &format!("  item_display id=d at=1,1,1{item}\n  logic sig.open"),
        )
}

#[test]
fn a_source_every_edition_refuses_is_reported_unpinned_as_cairn_check_reports_it() {
    let raised = |edition| {
        format!(
            "note: raised with `cairn.edition` set to `{edition}`; every edition refuses this \
             source, each with errors of its own"
        )
    };
    let (java, bedrock) = (raised("java"), raised("bedrock"));
    let by_lowering = misspelt_beside_a_display("");
    assert_eq!(
        last_lines(&compute_diagnostics(&uri(), &by_lowering, &Pin::Nothing)),
        [
            ("E_INVALID_MEMBER", java.as_str()),
            ("E_PARITY_UNSUPPORTED", bedrock.as_str()),
        ],
    );
    let by_synthesis = misspelt_beside_a_display(" item=diamond_sword");
    assert_eq!(
        last_lines(&compute_diagnostics(&uri(), &by_synthesis, &Pin::Nothing)),
        [
            ("E_LOGIC_UNBOUND_SIGNAL", java.as_str()),
            ("E_LOGIC_CYCLE", java.as_str()),
            ("E_PARITY_UNSUPPORTED", bedrock.as_str()),
        ],
    );
}

/// A def nothing places, a signal nothing reads, and a latency bound whose end does not depend
/// on its start.
const WARNED: &str = "\
theme t:
  slot f -> @oak_planks
def spare size=2x2:
  floor mat_slot=f
struct s size=12x10
  floor mat_slot=f
  pressure_plate id=p at=inside.front offset=2 y=0 -> sig.step
  pressure_plate id=q at=inside.front offset=4 y=0 -> sig.knock
  lamp id=l at=inside.back offset=2 y=0 lit_by=sig.open
  logic sig.open = not sig.step
  logic sig.spare = sig.step and sig.knock
  assert latency(sig.knock -> sig.open) <= 4
";

#[test]
fn a_synthesis_warning_shows_as_a_warning_and_its_assertion_points_at_the_driving_line() {
    for pin in [
        Pin::Nothing,
        Pin::Edition(Edition::Java),
        Pin::Edition(Edition::Bedrock),
        java("26.3"),
        bedrock("1.26.60"),
    ] {
        let found = compute_diagnostics(&uri(), WARNED, &pin);
        assert_eq!(
            located(&found),
            [
                (
                    "W_UNUSED_DEF",
                    lsp_types::DiagnosticSeverity::WARNING,
                    range((2, 0), (3, 18))
                ),
                (
                    "W_LOGIC_UNUSED_SIGNAL",
                    lsp_types::DiagnosticSeverity::WARNING,
                    range((10, 2), (10, 42))
                ),
                (
                    "E_SIM_ASSERTION_FAILED",
                    lsp_types::DiagnosticSeverity::ERROR,
                    range((11, 2), (11, 44))
                ),
            ],
            "{pin:?}",
        );
        assert_eq!(
            found[2].related_information,
            Some(vec![lsp_types::DiagnosticRelatedInformation {
                location: lsp_types::Location {
                    uri: uri(),
                    range: range((9, 2), (9, 31)),
                },
                message: "sig.open is driven here".to_owned(),
            }]),
            "{pin:?}",
        );
    }
}

#[test]
fn an_id_no_shipped_version_declares_is_left_to_a_pinned_check() {
    let source = "theme t:\n  slot wall -> @cobblestone\n  slot roof -> @oak_stair\n\n\
                  struct hut size=5x5\n  walls mat_slot=wall height=3 to_roof=false\n  \
                  roof kind=gable mat_slot=roof\n";
    assert_eq!(compute_diagnostics(&uri(), source, &Pin::Nothing), vec![]);
}

#[test]
fn a_token_bedrock_writes_under_another_id_is_weighed_as_its_block() {
    let source = "theme t:\n  slot wall -> @cobblestone\n  slot roof -> @oak_sign\n\n\
                  struct hut size=5x5\n  walls mat_slot=wall height=3 to_roof=false\n  \
                  roof kind=shed slope_to=front mat_slot=roof\n";
    for pin in [
        Pin::Nothing,
        Pin::Edition(Edition::Bedrock),
        bedrock("1.21.60"),
    ] {
        assert_eq!(
            located(&compute_diagnostics(&uri(), source, &pin)),
            [(
                "E_INCOMPATIBLE_MATERIAL",
                lsp_types::DiagnosticSeverity::ERROR,
                range((2, 15), (2, 24)),
            )],
            "{pin:?}",
        );
    }
}

#[test]
fn clean_fixture_reports_no_diagnostics() {
    assert_eq!(compute_diagnostics(&uri(), CLEAN, &Pin::Nothing), vec![]);
}

#[test]
fn ranges_count_utf16_code_units_on_non_ascii_lines() {
    let source = "struct s size=2x2\n  door id=\"😀\" id=x\n";
    let diagnostics = compute_diagnostics(&uri(), source, &Pin::Nothing);
    let dup = diagnostics
        .iter()
        .find(|d| code_of(d) == "E_DUPLICATE_ARG")
        .expect("E_DUPLICATE_ARG reported");
    let line = "  door id=\"😀\" id=x";
    let byte_col = line.find("id=x").expect("second id");
    let utf16_col = line[..byte_col].encode_utf16().count();
    let scalar_col = line[..byte_col].chars().count();
    assert_ne!(utf16_col, byte_col, "test must discriminate byte columns");
    assert_ne!(
        utf16_col, scalar_col,
        "test must discriminate scalar columns",
    );
    assert_eq!(dup.range.start.line, 1);
    assert_eq!(
        dup.range.start.character,
        u32::try_from(utf16_col).expect("fits u32"),
    );
}

#[test]
fn a_diagnostic_covers_the_same_text_whatever_the_line_ending() {
    let base = "struct s size=2x2\n  floor\n  wals height=4\nstruct t size=3x3 size=4x4\n";
    let mut selected = Vec::new();
    for rendering in [
        base.to_owned(),
        base.replace('\n', "\r\n"),
        base.replace('\n', "\r"),
    ] {
        let source = rendering.as_str();
        let index = LineIndex::new(source);
        let covered: Vec<(String, String)> = compute_diagnostics(&uri(), source, &Pin::Nothing)
            .iter()
            .map(|d| {
                let start = index
                    .offset_at(source, d.range.start)
                    .expect("range start is inside the document");
                let end = index
                    .offset_at(source, d.range.end)
                    .expect("range end is inside the document");
                (code_of(d).to_owned(), source[start..end].to_owned())
            })
            .collect();
        selected.push(covered);
    }
    assert_eq!(selected[1], selected[0], "CRLF disagrees with LF");
    assert_eq!(selected[2], selected[0], "lone CR disagrees with LF");
    assert!(
        selected[0]
            .iter()
            .any(|(code, text)| code == "E_UNKNOWN_KEYWORD" && text == "wals height=4"),
        "expected the unknown keyword itself to be covered, got {:?}",
        selected[0],
    );
}

#[test]
fn a_parse_error_lands_on_its_own_line_whatever_the_line_ending() {
    let base = "struct s size=2x2\n  floor mat_slot=\n  walls height=4\n";
    for rendering in [
        base.to_owned(),
        base.replace('\n', "\r\n"),
        base.replace('\n', "\r"),
    ] {
        let source = rendering.as_str();
        let diagnostics = compute_diagnostics(&uri(), source, &Pin::Nothing);
        assert_eq!(diagnostics.len(), 1, "{source:?}");
        let range = diagnostics[0].range;
        // The end of `  floor mat_slot=`, not the start of line 2.
        assert_eq!(range.start.line, 1, "{source:?}");
        assert_eq!(range.start.character, 17, "{source:?}");
        assert_eq!(range.end, range.start, "{source:?}");
    }
}

#[test]
fn a_parse_error_inside_a_line_covers_the_rest_of_it() {
    let source = "struct s size=2x2\n\tfloor\n";
    let diagnostics = compute_diagnostics(&uri(), source, &Pin::Nothing);
    assert_eq!(diagnostics.len(), 1);
    let range = diagnostics[0].range;
    assert_eq!(range.start.line, 1);
    assert!(range.end > range.start, "{range:?}");
}

/// Each finding's code and the source text its range covers.
fn covered<'s>(source: &'s str, diagnostics: &[lsp_types::Diagnostic]) -> Vec<(String, &'s str)> {
    let index = LineIndex::new(source);
    diagnostics
        .iter()
        .map(|d| {
            let start = index.offset_at(source, d.range.start).expect("in the text");
            let end = index.offset_at(source, d.range.end).expect("in the text");
            (code_of(d).to_owned(), &source[start..end])
        })
        .collect()
}

#[test]
fn a_pinned_target_reports_an_id_it_does_not_declare_with_the_payload_a_quick_fix_reads() {
    let found = compute_diagnostics(&uri(), SIGN, &java("1.21.4"));
    assert_eq!(
        covered(SIGN, &found),
        [("E_UNKNOWN_ID".to_owned(), "@standing_sign")],
    );
    assert_eq!(
        found[0].data,
        Some(serde_json::json!({
            "kind": "unknown_id",
            "id": "minecraft:standing_sign",
            "registry": "java 1.21.4",
            "origin": "authored",
            "aliases": ["minecraft:oak_sign"],
            "mapped": ["minecraft:oak_sign"],
        })),
    );
}

#[test]
fn no_id_is_refused_unless_a_version_is_pinned() {
    assert_eq!(compute_diagnostics(&uri(), SIGN, &Pin::Nothing), vec![]);
    assert_eq!(
        compute_diagnostics(&uri(), SIGN, &Pin::Edition(Edition::Java)),
        vec![],
    );
}

#[test]
fn an_edition_or_a_target_pin_binds_that_edition_s_theme_variant() {
    let rebound = [("W_THEME_VARIANT_REBOUND".to_owned(), "t_java")];
    for pin in [Pin::Edition(Edition::Bedrock), bedrock("1.21.60")] {
        let found = compute_diagnostics(&uri(), VARIANTS, &pin);
        assert_eq!(covered(VARIANTS, &found), rebound, "{pin:?}");
    }
    for pin in [Pin::Edition(Edition::Java), java("1.21.4"), Pin::Nothing] {
        assert_eq!(
            compute_diagnostics(&uri(), VARIANTS, &pin),
            vec![],
            "{pin:?}"
        );
    }
}

#[test]
fn a_target_a_floor_refuses_is_refused_at_the_floor_and_pins_no_version() {
    let found = compute_diagnostics(&uri(), PALE_OAK, &java("1.21"));
    assert_eq!(
        covered(PALE_OAK, &found),
        [("E_VERSION_CAP".to_owned(), "@requires version>=1.21.4")],
    );
    assert_eq!(
        found[0].message,
        "this file requires version>=1.21.4 (target 1.21)\n\
         note: valid java targets: 1.21.4, 26.3, 26.4.1\n\
         note: fix: set `cairn.target` to 1.21.4, or lower the `@requires` floor",
    );
    assert_eq!(
        found[0].data,
        Some(serde_json::json!({
            "kind": "version_cap",
            "edition": "java",
            "target": "1.21",
            "floor": "version>=1.21.4",
            "valid": ["1.21.4", "26.3", "26.4.1"],
        })),
    );
    assert_eq!(
        compute_diagnostics(&uri(), PALE_OAK, &java("1.21.4")),
        vec![]
    );
}

#[test]
fn a_target_no_floor_refuses_is_checked_for_the_ids_it_declares() {
    let source = PALE_OAK.replace("@requires version>=1.21.4\n", "");
    assert_eq!(
        covered(
            &source,
            &compute_diagnostics(&uri(), &source, &java("1.21"))
        ),
        [("E_UNKNOWN_ID".to_owned(), "@pale_oak_planks")],
    );
}

#[test]
fn a_bedrock_target_checks_ids_and_floors_against_bedrock_s_table() {
    assert_eq!(
        compute_diagnostics(&uri(), SIGN, &bedrock("1.21.60")),
        vec![]
    );
    let found = compute_diagnostics(&uri(), PALE_OAK, &bedrock("1.21.60"));
    assert_eq!(
        covered(PALE_OAK, &found),
        [(
            "E_REQUIRES_UNORDERABLE".to_owned(),
            "@requires version>=1.21.4"
        )],
    );
}

/// A floor above the one version the header intends.
const INTENDED_BELOW_THE_FLOOR: &str = "\
@requires version>=1.21
@intended_targets [\"1.20.4\"]
theme t:
  slot wall -> @oak_planks
struct s size=3x3
  walls mat_slot=wall height=2
";

#[test]
fn every_pin_weighs_intended_targets_in_the_editions_it_is_about() {
    let source = INTENDED_BELOW_THE_FLOOR;
    for (pin, expected) in [
        (Pin::Nothing, vec!["E_INTENDED_TARGET_CAP"]),
        (Pin::Edition(Edition::Java), vec!["E_INTENDED_TARGET_CAP"]),
        (java("1.21.4"), vec!["E_INTENDED_TARGET_CAP"]),
        (
            Pin::Edition(Edition::Bedrock),
            vec!["W_INTENDED_TARGET_UNSUPPORTED"],
        ),
    ] {
        let found = compute_diagnostics(&uri(), source, &pin);
        assert_eq!(
            found.iter().map(code_of).collect::<Vec<_>>(),
            expected,
            "{pin:?}",
        );
        assert_eq!(
            covered(source, &found),
            [(expected[0].to_owned(), "@intended_targets [\"1.20.4\"]")],
            "{pin:?}",
        );
    }
}

#[test]
fn a_pinned_target_runs_the_constraint_checks_and_no_other_pin_does() {
    let source = "theme t:\n  slot wall -> @cobblestone\n\n\
                  struct s size=5x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  \
                  raw_block mat=minecraft:glass_pane at=2,1,2\n  \
                  raw_block mat=minecraft:lever[face=wall, facing=south] at=2,1,3\n";
    for pin in [java("1.21.4"), bedrock("1.21.60")] {
        let found = compute_diagnostics(&uri(), source, &pin);
        assert_eq!(
            covered(source, &found),
            [(
                "W_NO_ATTACHMENT_FACE".to_owned(),
                "raw_block mat=minecraft:lever[face=wall, facing=south] at=2,1,3",
            )],
        );
    }
    for pin in [Pin::Nothing, Pin::Edition(Edition::Java)] {
        assert_eq!(compute_diagnostics(&uri(), source, &pin), vec![]);
    }
}

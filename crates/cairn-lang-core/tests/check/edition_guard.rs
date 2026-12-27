//! `E_SEMANTIC_IN_EDITION_GUARD`: an `@edition` guard holds only the escape-hatch layer, since the
//! semantic layer is edition-neutral, and `E_NBT_OUTSIDE_EDITION_GUARD`: an `nbt={...}` compound
//! stands under one (`spec/versioning-editions` "An `@edition` guard holds the escape hatch").

use cairn_lang_core::check::check;
use cairn_lang_core::{DiagnosticCode, Edition, lower, parse};

use crate::common::{diagnose, notes, slice};

const THEME: &str = "theme t\n  slot f -> @stone\n\n";

/// [`THEME`] and a struct whose body is a floor and then `lines`.
fn struct_with(lines: &str) -> String {
    format!("{THEME}struct s size=5x5\n  floor mat_slot=f\n{lines}")
}

/// Each finding of `source` as its code and the text it points at.
fn located(source: &str) -> Vec<(&'static str, &str)> {
    diagnose(source)
        .iter()
        .map(|d| (d.code.as_str(), slice(source, d)))
        .collect()
}

#[test]
fn a_guard_of_raw_members_is_clean() {
    let source = struct_with(
        "  @edition java\n    raw_block mat=minecraft:light[level=15] at=2,1,2\n  \
         @edition bedrock\n    raw_fill mat=minecraft:light_block_15 from=0,1,0 to=1,1,1\n",
    );
    assert_eq!(located(&source), []);
}

#[test]
fn a_guard_of_tier0_parts_is_clean() {
    let source = struct_with(
        "  @edition java\n    repeater at=1,1,1 facing=east delay=2\n    \
         comparator at=2,1,1 facing=east\n  @edition bedrock\n    redstone_torch at=3,1,1\n    \
         redstone_dust at=1,1,2\n",
    );
    assert_eq!(located(&source), []);
}

#[test]
fn a_semantic_member_under_a_guard_is_refused_at_its_line() {
    let source = struct_with(
        "  @edition java\n    walls mat_slot=f height=2\n    \
         raw_block mat=minecraft:stone at=1,0,1\n",
    );
    let found = diagnose(&source);
    let [d] = found.as_slice() else {
        panic!("expected one finding, got {found:#?}");
    };
    assert_eq!(d.code, DiagnosticCode::SemanticInEditionGuard);
    assert_eq!(slice(&source, d), "walls mat_slot=f height=2");
    assert_eq!(
        d.primary,
        "a `walls` stands under an `@edition java` guard, which holds only the escape-hatch layer: \
         the semantic layer is edition-neutral",
    );
    assert_eq!(
        notes(d),
        [
            "the guard opens here",
            "dedent the line out of the guard so that every edition builds it, and bind what \
             differs per edition from a `theme NAME_java` and a `theme NAME_bedrock`; the guard is \
             for `raw_block`, `raw_fill`, `raw_repeat`, `spawn`, the Tier 0 parts `repeater`, \
             `comparator`, `redstone_torch` and `redstone_dust`, and an entity's line that writes \
             `nbt={...}`",
        ],
    );
    assert_eq!(
        d.notes[0].span.clone().map(|span| &source[span]),
        Some("@edition java"),
    );
}

#[test]
fn a_logic_or_assert_line_under_a_guard_is_refused() {
    let source = struct_with(
        "  @edition bedrock\n    logic sig.a = sig.b\n    \
         assert always(sig.a -> eventually sig.b within 4)\n    \
         assert latency(sig.b -> sig.a) <= 2\n",
    );
    let found = diagnose(&source);
    let refused: Vec<(&str, &str, &str)> = found
        .iter()
        .map(|d| (d.code.as_str(), slice(&source, d), d.primary.as_str()))
        .collect();
    assert_eq!(
        refused,
        [
            (
                "E_SEMANTIC_IN_EDITION_GUARD",
                "logic sig.a = sig.b",
                "a `logic` line stands under an `@edition bedrock` guard, which holds only the \
                 escape-hatch layer: the semantic layer is edition-neutral",
            ),
            (
                "E_SEMANTIC_IN_EDITION_GUARD",
                "assert always(sig.a -> eventually sig.b within 4)",
                "an `assert` line stands under an `@edition bedrock` guard, which holds only the \
                 escape-hatch layer: the semantic layer is edition-neutral",
            ),
            (
                "E_SEMANTIC_IN_EDITION_GUARD",
                "assert latency(sig.b -> sig.a) <= 2",
                "an `assert` line stands under an `@edition bedrock` guard, which holds only the \
                 escape-hatch layer: the semantic layer is edition-neutral",
            ),
        ],
    );
}

#[test]
fn a_logic_or_assert_line_under_a_guarded_raw_member_is_refused() {
    let source = struct_with(
        "  @edition java\n    raw_block mat=minecraft:stone at=1,0,1\n      \
         logic sig.a = sig.b\n      assert always(sig.a -> eventually sig.b within 4)\n      \
         assert latency(sig.b -> sig.a) <= 2\n",
    );
    assert_eq!(
        located(&source),
        [
            ("E_SEMANTIC_IN_EDITION_GUARD", "logic sig.a = sig.b"),
            (
                "E_SEMANTIC_IN_EDITION_GUARD",
                "assert always(sig.a -> eventually sig.b within 4)",
            ),
            (
                "E_SEMANTIC_IN_EDITION_GUARD",
                "assert latency(sig.b -> sig.a) <= 2"
            ),
        ],
    );
}

#[test]
fn a_logic_line_under_a_guarded_tier0_part_is_refused() {
    let source = struct_with(
        "  @edition java\n    repeater at=1,1,1 facing=east delay=2\n      logic sig.a = sig.b\n",
    );
    assert_eq!(
        located(&source),
        [("E_SEMANTIC_IN_EDITION_GUARD", "logic sig.a = sig.b")],
    );
}

#[test]
fn a_logic_line_in_a_guard_under_a_guarded_raw_member_is_refused_and_lowered_into_no_body() {
    let source = struct_with(
        "  @edition java\n    raw_block mat=minecraft:stone at=1,0,1\n      @edition bedrock\n        \
         logic sig.a = sig.b\n        assert always(sig.a -> eventually sig.b within 4)\n",
    );
    let found = diagnose(&source);
    let refused: Vec<(&str, &str, &str)> = found
        .iter()
        .map(|d| (d.code.as_str(), slice(&source, d), d.primary.as_str()))
        .collect();
    assert_eq!(
        refused,
        [
            (
                "E_SEMANTIC_IN_EDITION_GUARD",
                "logic sig.a = sig.b",
                "a `logic` line stands under an `@edition bedrock` guard, which holds only the \
                 escape-hatch layer: the semantic layer is edition-neutral",
            ),
            (
                "E_SEMANTIC_IN_EDITION_GUARD",
                "assert always(sig.a -> eventually sig.b within 4)",
                "an `assert` line stands under an `@edition bedrock` guard, which holds only the \
                 escape-hatch layer: the semantic layer is edition-neutral",
            ),
        ],
    );
    let ir = lower(&parse(&source).expect("parses"));
    let built = &ir.structs[0];
    assert_eq!((built.logic.len(), built.asserts.len()), (0, 0));
    assert!(
        built.members[1].children.is_empty(),
        "{:#?}",
        built.members[1]
    );
}

#[test]
fn a_member_under_a_guarded_raw_member_is_unsupported_nesting_guarded_again_or_not() {
    for (under, nested) in [
        (
            "@edition bedrock\n        raw_block mat=minecraft:dirt at=2,0,2",
            "raw_block mat=minecraft:dirt at=2,0,2",
        ),
        ("walls mat_slot=f height=2", "walls mat_slot=f height=2"),
    ] {
        let source = struct_with(&format!(
            "  @edition java\n    raw_block mat=minecraft:stone at=1,0,1\n      {under}\n"
        ));
        assert_eq!(
            located(&source),
            [("E_UNSUPPORTED_NESTING", nested)],
            "{under}"
        );
    }
}

#[test]
fn a_raw_member_under_a_guard_gets_each_check_it_gets_outside_one() {
    let lines = [
        "raw_block id=@stone mat=minecraft:stone at=1,0,1",
        "raw_block mat=minecraft:stone mat=minecraft:dirt at=2,0,2",
    ];
    let expected = [
        ("E_TYPE_MISMATCH_LABEL", "@stone"),
        ("E_DUPLICATE_ARG", "mat=minecraft:dirt"),
    ];
    let bare = struct_with(&format!("  {}\n  {}\n", lines[0], lines[1]));
    let guarded = struct_with(&format!(
        "  @edition java\n    {}\n    {}\n",
        lines[0], lines[1]
    ));
    assert_eq!(located(&bare), expected);
    assert_eq!(located(&guarded), expected);
}

#[test]
fn a_refused_line_draws_no_finding_but_its_own() {
    let source = format!(
        "{THEME}struct s size=5x5\n  floor mat_slot=f\n  circuit region=floor void=2\n  \
         @edition java\n    walls mat_slot=f height=3 height=4\n    floor mat_slot=nope\n    \
         circuit id=c\n\ndef d size=3x3\n  floor mat_slot=f\n\nsite v\n  \
         place id=p use=d theme=t at=origin\n  @edition bedrock\n    \
         place id=q use=missing theme=t east_of=p gap=2\n"
    );
    assert_eq!(
        located(&source),
        [
            (
                "E_SEMANTIC_IN_EDITION_GUARD",
                "walls mat_slot=f height=3 height=4"
            ),
            ("E_SEMANTIC_IN_EDITION_GUARD", "floor mat_slot=nope"),
            ("E_SEMANTIC_IN_EDITION_GUARD", "circuit id=c"),
            (
                "E_SEMANTIC_IN_EDITION_GUARD",
                "place id=q use=missing theme=t east_of=p gap=2"
            ),
        ],
    );
}

/// A def placed under `theme=`, after `themes`, whose body is a floor, `body` and a raw member,
/// under a Java guard when `guarded` says so.
fn placed(themes: &str, body: &str, theme: &str, guarded: bool) -> String {
    let raw = if guarded {
        "  @edition java\n    raw_block mat=minecraft:stone at=1,0,1\n"
    } else {
        "  raw_block mat=minecraft:stone at=1,0,1\n"
    };
    format!(
        "{themes}def d size=5x5:\n  floor mat_slot=f\n{body}{raw}\nsite s:\n  \
         place id=a use=d theme={theme} at=origin\n"
    )
}

#[test]
fn a_guard_elsewhere_leaves_an_unguarded_lines_unpinned_verdict_as_it_was() {
    let java = "theme t_java:\n  slot f -> @stone\n\n";
    let both = "theme t_java:\n  slot f -> @stone\n\ntheme t_bedrock:\n  slot f -> @stone\n  \
                slot g -> @dirt\n\n";
    let cases = [
        (
            java,
            "",
            "t_bedrock",
            (
                "E_UNRESOLVED_THEME_REF",
                "`theme=t_bedrock` is not a declared theme",
            ),
        ),
        (
            both,
            "  walls class=outer mat_slot=g height=3\n",
            "t_java",
            (
                "E_UNRESOLVED_SLOT",
                "`mat_slot=g` is not declared in theme `t_java`",
            ),
        ),
        (
            both,
            "  walls class=outer mat_slot=nope height=3\n",
            "t",
            (
                "E_UNRESOLVED_SLOT",
                "`mat_slot=nope` is not declared in any variant of theme `t`",
            ),
        ),
    ];
    for (themes, body, theme, expected) in cases {
        for guarded in [false, true] {
            let source = placed(themes, body, theme, guarded);
            let diagnostics = diagnose(&source);
            let found: Vec<(&str, &str)> = diagnostics
                .iter()
                .map(|d| (d.code.as_str(), d.primary.as_str()))
                .collect();
            assert_eq!(found, [expected], "guarded: {guarded}\n{source}");
        }
    }
}

/// The note on every refusal that says how to repair it.
const DEDENT: &str = "dedent the line out of the guard so that every edition builds it, and bind \
                      what differs per edition from a `theme NAME_java` and a `theme \
                      NAME_bedrock`; the guard is for `raw_block`, `raw_fill`, `raw_repeat`, \
                      `spawn`, the Tier 0 parts `repeater`, `comparator`, `redstone_torch` and \
                      `redstone_dust`, and an entity's line that writes `nbt={...}`";

/// The note a refusal carries at an edit that selects nothing but would select the line.
const WOULD_SELECT: &str = "this edit would select this line, or one indented under it, were \
                            every guard's lines written outside it, so it changes nothing while \
                            the line stands under the guard";

/// A note as its message and the text it points at.
type Note<'a> = (String, Option<&'a str>);

/// Each finding of `source` as its code, the text it points at, and its notes.
fn noted(source: &str) -> Vec<(&'static str, &str, Vec<Note<'_>>)> {
    diagnose(source)
        .into_iter()
        .map(|d| {
            let notes = d
                .notes
                .iter()
                .map(|note| {
                    (
                        note.message.clone(),
                        note.span.clone().map(|at| &source[at]),
                    )
                })
                .collect();
            (d.code.as_str(), slice(source, &d), notes)
        })
        .collect()
}

/// The notes of a refusal under the guard `guard` opens, then one at each of `edits`.
fn refusal_notes<'a>(guard: &'a str, edits: &[&'a str]) -> Vec<Note<'a>> {
    [("the guard opens here", Some(guard)), (DEDENT, None)]
        .into_iter()
        .chain(edits.iter().map(|edit| (WOULD_SELECT, Some(*edit))))
        .map(|(message, at)| (message.to_owned(), at))
        .collect()
}

#[test]
fn an_edit_that_would_select_only_a_refused_line_is_noted_on_the_refusal() {
    let source = struct_with(
        "  @edition java\n    door id=d side=front at=center\n    \
         level id=up y=1\n      window side=back offset=2 y=1\n\n\
         edit door[id=d] set at=left\n\
         edit level[0].window@back[0] set y=2\n\
         edit door[id=x] set at=left\n",
    );
    assert_eq!(
        noted(&source),
        [
            (
                "E_SEMANTIC_IN_EDITION_GUARD",
                "door id=d side=front at=center",
                refusal_notes("@edition java", &["edit door[id=d] set at=left"]),
            ),
            (
                "E_SEMANTIC_IN_EDITION_GUARD",
                "level id=up y=1",
                refusal_notes("@edition java", &["edit level[0].window@back[0] set y=2"]),
            ),
            (
                "E_EDIT_UNMATCHED",
                "door[id=x]",
                vec![
                    (
                        "an edit selects among the members of every `struct` and `def` body as \
                         their lines write them, before any edit applies: check each attribute \
                         against the lines it means, or name one member by its address"
                            .to_owned(),
                        None,
                    ),
                    (
                        "no `door` member stands in a `struct` or `def` body".to_owned(),
                        None,
                    ),
                ],
            ),
        ],
    );
}

#[test]
fn a_refusal_notes_each_edit_that_selects_nothing_else_in_edit_order() {
    let source = struct_with(
        "  door id=a class=gate side=back at=left\n  @edition java\n    \
         door id=d class=gate side=front at=center\n\n\
         edit door[id=d] set at=right\n\
         edit door[side=front] set at=left\n\
         edit door[class=gate] set at=right\n",
    );
    assert_eq!(
        noted(&source),
        [(
            "E_SEMANTIC_IN_EDITION_GUARD",
            "door id=d class=gate side=front at=center",
            refusal_notes(
                "@edition java",
                &[
                    "edit door[id=d] set at=right",
                    "edit door[side=front] set at=left"
                ],
            ),
        )],
    );
}

#[test]
fn a_line_refused_in_a_def_body_notes_the_edit_that_would_select_it() {
    let source = format!(
        "{THEME}def d size=3x3\n  floor mat_slot=f\n  @edition java\n    \
         walls mat_slot=f height=2\n\nedit walls[height=2] set height=3\n"
    );
    assert_eq!(
        noted(&source),
        [
            (
                "W_UNUSED_DEF",
                "def d size=3x3\n  floor mat_slot=f\n  @edition java\n    walls mat_slot=f height=2",
                vec![(
                    "remove the def, or place an instance via `site ... place use=...`, or build \
                     one inside a body with `place use=...` there"
                        .to_owned(),
                    None
                )],
            ),
            (
                "E_SEMANTIC_IN_EDITION_GUARD",
                "walls mat_slot=f height=2",
                refusal_notes("@edition java", &["edit walls[height=2] set height=3"]),
            ),
        ],
    );
}

#[test]
fn an_edit_of_a_line_under_a_guard_in_a_refused_line_is_noted_on_the_outer_refusal() {
    let source = struct_with(
        "  @edition java\n    level id=up y=1\n      @edition bedrock\n        \
         door id=d side=front at=center\n\nedit door[id=d] set at=left\n",
    );
    assert_eq!(
        noted(&source),
        [(
            "E_SEMANTIC_IN_EDITION_GUARD",
            "level id=up y=1",
            refusal_notes("@edition java", &["edit door[id=d] set at=left"]),
        )],
    );
}

#[test]
fn a_line_refused_by_a_guard_under_a_level_is_noted_by_address_and_selector_alike() {
    let source = struct_with(
        "  level id=up y=1\n    @edition java\n      door id=d side=front at=center\n\n\
         edit level[0].door@front[0] set at=left\n\
         edit door[id=d] set at=right\n",
    );
    assert_eq!(
        noted(&source),
        [(
            "E_SEMANTIC_IN_EDITION_GUARD",
            "door id=d side=front at=center",
            refusal_notes(
                "@edition java",
                &[
                    "edit level[0].door@front[0] set at=left",
                    "edit door[id=d] set at=right"
                ],
            ),
        )],
    );
}

#[test]
fn a_guard_under_a_line_a_guard_holds_refuses_its_own_lines_and_notes_the_edit() {
    let door = "door id=d side=front at=center";
    for (holder, others) in [
        (
            "raw_repeat count=2 step=1,0,0\n      raw_block mat=minecraft:stone at=1,0,1",
            vec![],
        ),
        (
            "raw_block mat=minecraft:stone at=1,0,1\n      walls mat_slot=f height=2",
            vec![("E_UNSUPPORTED_NESTING", "walls mat_slot=f height=2")],
        ),
        (
            "raw_blok mat=minecraft:stone at=1,0,1\n      walls mat_slot=f height=2",
            vec![("E_UNKNOWN_KEYWORD", "raw_blok mat=minecraft:stone at=1,0,1")],
        ),
    ] {
        let source = struct_with(&format!(
            "  @edition java\n    {holder}\n        @edition bedrock\n          {door}\n\n\
             edit door[id=d] set at=left\n"
        ));
        let found = noted(&source);
        let refused: Vec<_> = found
            .iter()
            .filter(|(code, ..)| *code == "E_SEMANTIC_IN_EDITION_GUARD")
            .cloned()
            .collect();
        let rest: Vec<(&str, &str)> = found
            .iter()
            .filter(|(code, ..)| *code != "E_SEMANTIC_IN_EDITION_GUARD")
            .map(|(code, at, _)| (*code, *at))
            .collect();
        assert_eq!(
            (refused, rest),
            (
                vec![(
                    "E_SEMANTIC_IN_EDITION_GUARD",
                    door,
                    refusal_notes("@edition bedrock", &["edit door[id=d] set at=left"]),
                )],
                others
            ),
            "{holder}"
        );
    }
}

#[test]
fn a_refused_line_takes_what_is_indented_under_it_along() {
    let source = struct_with(
        "  @edition java\n    level y=1\n      walls mat_slot=f height=2\n      \
         @edition bedrock\n        raw_block mat=minecraft:stone at=1,0,1\n",
    );
    assert_eq!(
        located(&source),
        [("E_SEMANTIC_IN_EDITION_GUARD", "level y=1")],
    );
}

#[test]
fn a_refused_line_and_the_lines_under_it_name_no_missing_material() {
    let source = "struct s size=5x5\n  @edition java\n    walls class=outer height=3\n    \
                  level y=1\n      floor\n";
    assert_eq!(
        located(source),
        [
            ("E_SEMANTIC_IN_EDITION_GUARD", "walls class=outer height=3"),
            ("E_SEMANTIC_IN_EDITION_GUARD", "level y=1"),
        ],
    );
}

#[test]
fn a_guard_under_a_level_holds_raw_members_as_one_in_the_body_does() {
    let source = struct_with(
        "  walls mat_slot=f height=3\n  level y=1\n    @edition java\n      \
         raw_block mat=minecraft:stone at=1,0,1\n",
    );
    assert_eq!(located(&source), []);
}

#[test]
fn in_a_site_body_a_place_is_refused_for_its_guard_and_a_raw_member_for_its_body() {
    let source = format!(
        "{THEME}def d size=3x3\n  floor mat_slot=f\n\nsite v\n  \
         place id=p use=d theme=t at=origin\n  @edition java\n    \
         place id=q use=d theme=t east_of=p gap=2\n    raw_block mat=minecraft:stone at=1,0,1\n"
    );
    assert_eq!(
        located(&source),
        [
            (
                "E_SEMANTIC_IN_EDITION_GUARD",
                "place id=q use=d theme=t east_of=p gap=2"
            ),
            (
                "E_MISPLACED_MEMBER",
                "raw_block mat=minecraft:stone at=1,0,1"
            ),
        ],
    );
}

#[test]
fn an_unknown_keyword_under_a_guard_is_offered_what_a_guard_body_holds() {
    let source = struct_with("  @edition java\n    raw_blok mat=minecraft:stone at=1,0,1\n");
    let found = diagnose(&source);
    let [d] = found.as_slice() else {
        panic!("expected one finding, got {found:#?}");
    };
    assert_eq!(
        (d.code, slice(&source, d), d.primary.as_str()),
        (
            DiagnosticCode::UnknownKeyword,
            "raw_blok mat=minecraft:stone at=1,0,1",
            "unknown keyword `raw_blok`"
        ),
    );
    assert_eq!(
        notes(d),
        [
            "did you mean `raw_block`?",
            "expected one of: painting, item_frame, armor_stand, villager, text_display, \
             block_display, item_display, spawn, repeater, comparator, redstone_torch, \
             redstone_dust, raw_block, raw_fill, raw_repeat"
        ],
    );
}

#[test]
fn an_unknown_keyword_under_a_guard_in_a_site_body_is_offered_nothing() {
    let source = "site v\n  @edition java\n    raw_blok mat=minecraft:stone at=1,0,1\n";
    let found = diagnose(source);
    let [d] = found.as_slice() else {
        panic!("expected one finding, got {found:#?}");
    };
    assert_eq!(
        (d.code, slice(source, d)),
        (
            DiagnosticCode::UnknownKeyword,
            "raw_blok mat=minecraft:stone at=1,0,1"
        ),
    );
    assert_eq!(
        notes(d),
        [
            "nothing builds under an `@edition` guard in a `site` body: the escape-hatch lines a \
             guard holds go in a `struct` or `def` body"
        ],
    );
}

#[test]
fn guards_for_different_editions_may_reuse_an_id_and_nothing_else_may() {
    let branches = struct_with(
        "  @edition java\n    raw_block id=lamp mat=minecraft:light at=1,0,1\n  \
         @edition bedrock\n    raw_block id=lamp mat=minecraft:light_block_15 at=1,0,1\n",
    );
    assert_eq!(located(&branches), []);
    let shared = struct_with(
        "  @edition java\n    raw_block id=lamp mat=minecraft:light at=1,0,1\n    \
         raw_block id=lamp mat=minecraft:glowstone at=2,0,1\n  @edition bedrock\n    \
         raw_block id=lamp mat=minecraft:light_block_15 at=1,0,1\n  \
         raw_block id=lamp mat=minecraft:glowstone at=3,0,1\n",
    );
    let at = |n: usize| shared.match_indices("id=lamp").nth(n).expect("an id").0;
    let repeats: Vec<(&str, usize, Option<usize>)> = diagnose(&shared)
        .iter()
        .map(|d| {
            (
                d.code.as_str(),
                d.span.start,
                d.notes[0].span.as_ref().map(|span| span.start),
            )
        })
        .collect();
    assert_eq!(
        repeats,
        [
            ("E_DUPLICATE_ID", at(1), Some(at(0))),
            ("E_DUPLICATE_ID", at(3), Some(at(0))),
        ],
    );
}

#[test]
fn an_unguarded_id_clashes_with_the_line_under_each_guard_wherever_it_stands() {
    let java = "  @edition java\n    raw_block id=a mat=minecraft:stone at=1,0,1\n";
    let bare = "  raw_block id=a mat=minecraft:stone at=2,0,1\n";
    let bedrock = "  @edition bedrock\n    raw_block id=a mat=minecraft:stone at=3,0,1\n";
    // Each repeat as (the `id=a` it is, the `id=a` its note names), counted in source order.
    for (body, expected) in [
        (format!("{java}{bare}{bedrock}"), [(1, 0), (2, 1)]),
        (format!("{bare}{java}{bedrock}"), [(1, 0), (2, 0)]),
    ] {
        let src = struct_with(&body);
        let at = |n: usize| src.match_indices("id=a").nth(n).expect("an id").0;
        let repeats: Vec<(&str, usize, Option<usize>)> = diagnose(&src)
            .iter()
            .map(|d| {
                (
                    d.code.as_str(),
                    d.span.start,
                    d.notes[0].span.as_ref().map(|span| span.start),
                )
            })
            .collect();
        let expected: Vec<(&str, usize, Option<usize>)> = expected
            .iter()
            .map(|&(repeat, first)| ("E_DUPLICATE_ID", at(repeat), Some(at(first))))
            .collect();
        assert_eq!(repeats, expected, "{body}");
    }
}

#[test]
fn a_raw_member_under_an_edition_guard_is_no_port() {
    let src = "theme t:\n  slot wall -> @cobblestone\n\n\
               def cottage size=3x3:\n  walls mat_slot=wall height=2\n  \
               door id=entry side=front at=center\n  \
               @edition java\n    raw_block id=p mat=minecraft:stone at=1,0,1\n  \
               @edition bedrock\n    raw_block id=p mat=minecraft:stone at=0,0,0\n\n\
               site s:\n  place id=a use=cottage theme=t at=origin\n  \
               place id=b use=cottage theme=t east_of=a gap=2\n  \
               connect a.p to b.entry path=@gravel\n";
    let module = parse(src).expect("parses");
    let ir = lower(&module);
    let java = "raw_block id=p mat=minecraft:stone at=1,0,1";
    let bedrock = "raw_block id=p mat=minecraft:stone at=0,0,0";
    for (edition, lines) in [
        (None, vec![java, bedrock]),
        (Some(Edition::Java), vec![java]),
        (Some(Edition::Bedrock), vec![bedrock]),
    ] {
        let found: Vec<(&str, &str, Vec<&str>)> = check(&module, &ir, edition)
            .iter()
            .map(|d| {
                let at = d.notes.iter().filter_map(|n| n.span.clone());
                (
                    d.code.as_str(),
                    slice(src, d),
                    at.map(|span| &src[span]).collect(),
                )
            })
            .collect();
        let expected: Vec<(&str, &str, Vec<&str>)> = lines
            .into_iter()
            .map(|line| ("E_UNRESOLVED_PORT", "a.p", vec![line]))
            .collect();
        assert_eq!(found, expected, "{edition:?}");
    }
}

#[test]
fn an_nbt_compound_outside_a_guard_is_refused_at_its_value() {
    let source = struct_with(
        "  painting at=1,1,1 facing=north variant=kebab nbt={Invisible:1b}\n  \
         raw_block mat=minecraft:chest at=2,1,2 nbt={Lock:\"key\"}\n",
    );
    let found = diagnose(&source);
    let fix = "indent the line under `@edition java` or `@edition bedrock`, the edition whose \
               field names the compound spells, or drop `nbt=`";
    assert_eq!(
        found
            .iter()
            .map(|d| (
                d.code.as_str(),
                slice(&source, d),
                d.primary.as_str(),
                notes(d)
            ))
            .collect::<Vec<_>>(),
        [
            (
                "E_NBT_OUTSIDE_EDITION_GUARD",
                "{Invisible:1b}",
                "`painting` writes an `nbt={...}` compound outside an `@edition` guard: the \
                 compound spells one edition's field names, and the semantic layer is \
                 edition-neutral",
                vec![fix],
            ),
            (
                "E_NBT_OUTSIDE_EDITION_GUARD",
                "{Lock:\"key\"}",
                "`raw_block` writes an `nbt={...}` compound outside an `@edition` guard: the \
                 compound spells one edition's field names, and the semantic layer is \
                 edition-neutral",
                vec![fix],
            ),
        ],
    );
}

#[test]
fn an_entity_line_stands_under_a_guard_only_when_it_writes_nbt() {
    let source = struct_with(
        "  @edition java\n    painting at=1,1,1 facing=north variant=kebab nbt={Invisible:1b}\n    \
         raw_block mat=minecraft:chest at=2,1,2 nbt={Lock:\"key\"}\n    \
         spawn type=cat at=3,1,3\n    armor_stand at=2,1,3\n",
    );
    assert_eq!(
        located(&source),
        [("E_SEMANTIC_IN_EDITION_GUARD", "armor_stand at=2,1,3")],
    );
}

#[test]
fn an_nbt_value_that_is_no_compound_is_semantic_inside_a_guard_and_unrefused_outside_one() {
    let source =
        struct_with("  villager at=1,1,1 nbt=5\n  @edition java\n    armor_stand at=2,1,3 nbt=5\n");
    assert_eq!(
        located(&source),
        [("E_SEMANTIC_IN_EDITION_GUARD", "armor_stand at=2,1,3 nbt=5")],
    );
}

#[test]
fn a_compound_under_a_raw_repeat_is_judged_only_on_a_line_it_writes_again() {
    let source = struct_with(
        "  raw_repeat count=2 step=1,0,0\n    \
         raw_block mat=minecraft:chest at=1,1,1 nbt={Lock:\"key\"}\n    \
         painting at=2,1,1 facing=north variant=kebab nbt={Invisible:1b}\n",
    );
    assert_eq!(
        located(&source),
        [
            ("E_NBT_OUTSIDE_EDITION_GUARD", "{Lock:\"key\"}"),
            (
                "E_UNSUPPORTED_NESTING",
                "painting at=2,1,1 facing=north variant=kebab nbt={Invisible:1b}"
            ),
        ],
    );
}

#[test]
fn an_nbt_compound_on_a_line_refused_for_where_it_stands_draws_only_that_refusal() {
    let source = format!(
        "{THEME}def d size=5x5\n  floor mat_slot=f\n  \
         sign at=1,1,1 facing=north text=\"a\"\n    \
         painting at=2,1,1 facing=north variant=kebab nbt={{Invisible:1b}}\n\n\
         site v\n  place id=p use=d theme=t at=origin\n  \
         raw_block mat=minecraft:chest at=1,0,1 nbt={{}}\n"
    );
    assert_eq!(
        located(&source),
        [
            (
                "E_UNSUPPORTED_NESTING",
                "painting at=2,1,1 facing=north variant=kebab nbt={Invisible:1b}"
            ),
            (
                "E_MISPLACED_MEMBER",
                "raw_block mat=minecraft:chest at=1,0,1 nbt={}"
            ),
        ],
    );
}

/// Two placements of a def whose body is a floor and then `lines`, joined at the port `d`.
fn joined(lines: &str) -> String {
    format!(
        "{THEME}def hut size=5x5\n  floor mat_slot=f\n{lines}\nsite v\n  \
         place id=a use=hut theme=t at=origin\n  place id=b use=hut theme=t east_of=a gap=3\n  \
         connect a.d to b.d path=@stone\n"
    )
}

/// Each finding of `source` as its code, the text it points at, and the text each of its notes
/// does.
fn located_notes(source: &str) -> Vec<(&'static str, &str, Vec<&str>)> {
    diagnose(source)
        .iter()
        .map(|d| {
            let notes = d.notes.iter().filter_map(|n| n.span.clone());
            (
                d.code.as_str(),
                slice(source, d),
                notes.map(|span| &source[span]).collect(),
            )
        })
        .collect()
}

#[test]
fn a_connect_end_naming_a_refused_door_is_noted_on_the_doors_line() {
    for edition in ["java", "bedrock"] {
        let guard = format!("@edition {edition}");
        let source = joined(&format!("  {guard}\n    door id=d side=front at=center\n"));
        assert_eq!(
            located_notes(&source),
            [(
                "E_SEMANTIC_IN_EDITION_GUARD",
                "door id=d side=front at=center",
                vec![guard.as_str(), "a.d", "b.d"],
            )],
        );
        assert_eq!(
            diagnose(&source)[0].notes[2].message,
            "this end of the `connect` would name this line, or one indented under it, were every \
             guard's lines written outside it, so it names no port while the line stands under the \
             guard",
        );
    }
}

#[test]
fn a_connect_end_naming_a_door_under_a_refused_level_is_noted_on_the_level() {
    let source = joined("  @edition java\n    level y=0\n      door id=d side=front at=center\n");
    assert_eq!(
        located_notes(&source),
        [(
            "E_SEMANTIC_IN_EDITION_GUARD",
            "level y=0",
            vec!["@edition java", "a.d", "b.d"],
        )],
    );
}

#[test]
fn a_connect_end_naming_two_refused_doors_is_noted_as_ambiguous_on_each_refused_line() {
    let ambiguous = "this end of the `connect` would name 2 doors or windows, this line or one \
                     indented under it among them, were every guard's lines written outside it: \
                     rename all but one, so that each port is uniquely addressable";
    let one_per_edition = joined(
        "  @edition java\n    door id=d side=front at=center\n  \
         @edition bedrock\n    door id=d side=front at=center kind=iron\n",
    );
    let one_level = joined(
        "  @edition java\n    level y=0\n      door id=d side=front at=center\n      \
         window id=d side=back at=center\n",
    );
    for (source, refused) in [
        (
            &one_per_edition,
            vec![
                ("@edition java", "door id=d side=front at=center"),
                (
                    "@edition bedrock",
                    "door id=d side=front at=center kind=iron",
                ),
            ],
        ),
        (&one_level, vec![("@edition java", "level y=0")]),
    ] {
        let expected: Vec<_> = refused
            .into_iter()
            .map(|(guard, line)| {
                let notes = vec![guard, "a.d", "b.d"];
                ("E_SEMANTIC_IN_EDITION_GUARD", line, notes)
            })
            .collect();
        assert_eq!(located_notes(source), expected);
        for finding in diagnose(source) {
            assert_eq!(finding.notes[2].message, ambiguous);
        }
    }
}

#[test]
fn a_connect_end_naming_a_refused_door_where_no_port_stands_is_told_where_one_does() {
    let door = "door id=d side=front at=center";
    for (lines, refused, others) in [
        (
            format!("  @edition java\n    level y=0\n      level y=1\n        {door}\n"),
            "level y=0",
            vec![],
        ),
        (
            format!("  level y=0\n    @edition java\n      level y=1\n        {door}\n"),
            "level y=1",
            vec![],
        ),
        (
            format!("  level y=0\n    level y=1\n      @edition java\n        {door}\n"),
            door,
            vec!["E_UNSUPPORTED_NESTING"],
        ),
        (
            format!("  @edition java\n    walls mat_slot=f height=2\n      {door}\n"),
            "walls mat_slot=f height=2",
            vec![],
        ),
    ] {
        let source = joined(&lines);
        let found = diagnose(&source);
        let (guarded, rest): (Vec<_>, Vec<_>) = found
            .iter()
            .partition(|d| d.code == DiagnosticCode::SemanticInEditionGuard);
        let rest: Vec<_> = rest.iter().map(|d| d.code.as_str()).collect();
        assert_eq!(rest, others, "{lines}");
        let [d] = guarded.as_slice() else {
            panic!("expected one refused line, got {found:#?}");
        };
        assert_eq!(slice(&source, d), refused);
        let ends: Vec<_> = d.notes[2..]
            .iter()
            .map(|n| (n.span.clone().map(|s| &source[s]), n.message.as_str()))
            .collect();
        let no_port = "this end of the `connect` names the `id=` of this line, or of one indented \
                       under it, which would be no port even were every guard's lines written \
                       outside it: a port is a door or window in the body of the `def` or directly \
                       under one of its `level`s, so move it there too";
        assert_eq!(ends, [(Some("a.d"), no_port), (Some("b.d"), no_port)]);
    }
}

#[test]
fn only_the_refused_door_that_would_be_the_port_is_noted_at_a_connect_end() {
    let door = "door id=d side=front at=center";
    for other in [
        "walls id=d mat_slot=f height=2",
        "level y=0\n      level y=1\n        door id=d side=back at=center",
    ] {
        let source = joined(&format!("  @edition java\n    {other}\n    {door}\n"));
        let first_line = other.lines().next().expect("a line");
        assert_eq!(
            located_notes(&source),
            [
                (
                    "E_SEMANTIC_IN_EDITION_GUARD",
                    first_line,
                    vec!["@edition java"]
                ),
                (
                    "E_SEMANTIC_IN_EDITION_GUARD",
                    door,
                    vec!["@edition java", "a.d", "b.d"],
                ),
            ],
        );
    }
}

#[test]
fn a_connect_end_no_refused_door_answers_is_unresolved() {
    let refused_walls = joined("  @edition java\n    walls id=d mat_slot=f height=2\n");
    let read_walls = joined(
        "  walls id=d mat_slot=f height=2\n  @edition java\n    door id=d side=front at=center\n",
    );
    for (source, refused) in [
        (&refused_walls, "walls id=d mat_slot=f height=2"),
        (&read_walls, "door id=d side=front at=center"),
    ] {
        assert_eq!(
            located(source),
            [
                ("E_SEMANTIC_IN_EDITION_GUARD", refused),
                ("E_UNRESOLVED_PORT", "a.d"),
                ("E_UNRESOLVED_PORT", "b.d"),
            ],
        );
        assert_eq!(located_notes(source)[0].2, ["@edition java"]);
    }
}

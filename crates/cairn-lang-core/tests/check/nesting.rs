//! `E_UNSUPPORTED_NESTING`: only a `level y=N` directly in a `struct` or `def` body has a reader
//! for its indented body, so any other indented body is reported.

use cairn_lang_core::{Diagnostic, DiagnosticCode, Severity};

use crate::common::{PRELUDE, checked_and_lowered, diagnose, of_code, one_of_code, slice};

/// The note that ends a finding about members dropped from a `struct` or `def` body.
const NOT_GONE: &str = "these members are not gone: they still take a theme binding, and any \
                        `-> sig.NAME` tail, `logic` line, or binding under `opened_by=`, \
                        `powered_by=`, `lit_by=`, or `fired_by=` still reaches redstone \
                        synthesis. What they do not produce is blocks";

/// The advice note, the one without a span; the `declared here` note quotes the same keyword.
fn advice(diag: &Diagnostic) -> &str {
    diag.notes.iter().find(|n| n.span.is_none()).map_or_else(
        || panic!("no span-less advice note in {diag:#?}"),
        |n| n.message.as_str(),
    )
}

#[test]
fn every_nested_row_in_a_site_body_is_reported() {
    let cases = [
        (
            "place",
            "site duo:\n  place id=anchor use=hut theme=plain at=origin\n    \
             place id=peer use=hut theme=plain east_of=anchor gap=4\n",
        ),
        (
            "connect",
            "site duo:\n  place id=anchor use=hut theme=plain at=origin\n  \
             place id=peer use=hut theme=plain east_of=anchor gap=4\n  \
             connect anchor.entry to peer.entry path=@gravel\n    \
             place id=third use=hut theme=plain east_of=peer gap=4\n",
        ),
    ];
    for (keyword, body) in cases {
        let src = format!("{PRELUDE}{body}");
        let d = one_of_code(&src, DiagnosticCode::UnsupportedNesting);
        assert_eq!(d.severity(), Severity::Error);
        assert_eq!(
            d.primary,
            format!(
                "`{keyword}` does not group members: the 1 member indented under it is not part of the site"
            ),
        );
        assert!(
            advice(&d).contains("site"),
            "the advice should name the scope, got: {}",
            advice(&d),
        );
    }
}

/// Dedented by two spaces, the `door` would cut its opening.
#[test]
fn a_member_nested_under_a_geometry_member_is_reported() {
    let src = format!(
        "{PRELUDE}struct s size=5x5\n  floor mat_slot=floor\n  \
         walls class=outer mat_slot=wall height=3\n    \
         door id=d side=front at=center\n"
    );
    let d = one_of_code(&src, DiagnosticCode::UnsupportedNesting);
    assert_eq!(d.severity(), Severity::Error);
    assert_eq!(
        d.primary,
        "`walls` does not group members: the 1 member indented under it produces no blocks",
    );
    assert_eq!(slice(&src, &d), "door id=d side=front at=center");
    let notes: Vec<(Option<&str>, &str)> = d
        .notes
        .iter()
        .map(|n| (n.span.clone().map(|span| &src[span]), n.message.as_str()))
        .collect();
    assert_eq!(
        notes,
        [
            (
                Some("walls class=outer mat_slot=wall height=3"),
                "`walls` declared here"
            ),
            (
                None,
                "only a `level` groups members inside a `struct` or `def` body — move these out to \
                 the enclosing body, or into a `level`",
            ),
            (None, NOT_GONE),
        ],
    );
}

#[test]
fn the_rule_reaches_def_bodies_too() {
    let src = format!(
        "{PRELUDE}def lodge size=5x5:\n  floor mat_slot=floor\n  \
         walls class=outer mat_slot=wall height=3\n    \
         door id=d side=front at=center\n"
    );
    let d = one_of_code(&src, DiagnosticCode::UnsupportedNesting);
    assert_eq!(
        d.primary,
        "`walls` does not group members: the 1 member indented under it produces no blocks",
    );
}

#[test]
fn level_groups_its_children_and_the_walk_continues_inside() {
    let ok = format!(
        "{PRELUDE}struct s size=5x5\n  floor mat_slot=floor\n  \
         level y=0\n    walls class=outer mat_slot=wall height=3\n    \
         door id=d side=front at=center\n"
    );
    assert!(
        of_code(&ok, DiagnosticCode::UnsupportedNesting).is_empty(),
        "got {:#?}",
        of_code(&ok, DiagnosticCode::UnsupportedNesting)
    );

    let nested = format!(
        "{PRELUDE}struct s size=5x5\n  floor mat_slot=floor\n  \
         level y=0\n    walls class=outer mat_slot=wall height=3\n      \
         door id=d side=front at=center\n"
    );
    let d = one_of_code(&nested, DiagnosticCode::UnsupportedNesting);
    assert!(
        d.primary.starts_with("`walls` does not group members"),
        "got: {}",
        d.primary,
    );
}

#[test]
fn level_in_a_site_body_is_reported_as_a_misplaced_row_not_as_nesting() {
    let src = format!(
        "{PRELUDE}site duo:\n  level y=0\n    \
         place id=anchor use=hut theme=plain at=origin\n"
    );
    assert!(
        of_code(&src, DiagnosticCode::UnsupportedNesting).is_empty(),
        "a `site` body has no reader for `level` at all, so the finding is \
         about the row rather than about what is indented under it — \
         reporting both would bill one mistake twice, got {:#?}",
        of_code(&src, DiagnosticCode::UnsupportedNesting),
    );
    assert_eq!(
        diagnose(&src)
            .iter()
            .filter(|d| d.code == DiagnosticCode::MisplacedMember)
            .count(),
        1,
        "`member_scope` owns the row, and its advice is the one that fits: \
         the indented `place` belongs in the site, one indent to the left",
    );
}

/// A `Member`'s own span stops at its header line.
#[test]
fn a_subtree_is_reported_once_at_its_root_and_underlined_whole() {
    let src = format!(
        "{PRELUDE}site duo:\n  place id=anchor use=hut theme=plain at=origin\n    \
         place id=peer use=hut theme=plain east_of=anchor gap=4\n      \
         connect anchor.entry to peer.entry path=@gravel\n"
    );
    let d = one_of_code(&src, DiagnosticCode::UnsupportedNesting);
    let text = slice(&src, &d);
    assert!(
        text.starts_with("place id=peer"),
        "the span should start at the outermost dropped member, got {text:?}",
    );
    assert!(
        text.ends_with("path=@gravel"),
        "the span should reach the end of the dropped subtree, got {text:?}",
    );
}

#[test]
fn sibling_nested_members_are_underlined_as_one_run() {
    let src = format!(
        "{PRELUDE}struct s size=5x5\n  floor mat_slot=floor\n  \
         walls class=outer mat_slot=wall height=3\n    \
         door id=d side=front at=center\n    \
         window id=w side=front y=1 offset=1 size=1x1\n"
    );
    let d = one_of_code(&src, DiagnosticCode::UnsupportedNesting);
    assert_eq!(
        d.primary,
        "`walls` does not group members: the 2 members indented under it produce no blocks",
    );
    let text = slice(&src, &d);
    assert!(
        text.starts_with("door") && text.ends_with("size=1x1"),
        "the span should cover both members, got {text:?}",
    );
}

/// `check` does not lower, and a `def` no site places is not lowered at all.
#[test]
fn a_level_inside_a_level_is_reported_by_check_not_left_to_lowering() {
    for (label, body) in [
        (
            "struct",
            "struct s size=5x5\n  floor mat_slot=floor\n  \
             level y=0\n    level y=1\n      walls class=outer mat_slot=wall height=3\n",
        ),
        (
            "unplaced def",
            "def lodge size=5x5:\n  floor mat_slot=floor\n  \
             level y=0\n    level y=1\n      walls class=outer mat_slot=wall height=3\n",
        ),
    ] {
        let src = format!("{PRELUDE}{body}");
        let d = one_of_code(&src, DiagnosticCode::UnsupportedNesting);
        assert_eq!(
            d.primary,
            "a `level` inside another `level` does not group members: the 1 member indented under it produces no blocks",
            "{label}",
        );
    }
}

/// Lowering skips a `level` among a level's children, so `check` is the only reader of its line.
#[test]
fn an_empty_level_inside_a_level_is_reported_at_its_line_whatever_its_y() {
    for y in ["", " y=2", " y=abc"] {
        let src = format!(
            "theme t:\n  slot wall -> @cobblestone\n\nstruct s size=5x5\n  \
             walls class=outer mat_slot=wall height=3\n  \
             level y=1\n    walls class=outer mat_slot=wall height=1\n    level{y}\n"
        );
        let found = checked_and_lowered(&src, None);
        let at: Vec<_> = found.iter().map(|d| (d.code, slice(&src, d))).collect();
        assert_eq!(
            at,
            [(
                DiagnosticCode::UnsupportedNesting,
                format!("level{y}").as_str()
            )],
            "for `level{y}`",
        );
        let d = &found[0];
        assert_eq!(
            d.primary,
            "a `level` inside another `level` does not group members: the line produces no blocks",
        );
        assert_eq!(
            d.notes
                .iter()
                .map(|n| (n.span.clone(), n.message.as_str()))
                .collect::<Vec<_>>(),
            [(
                None,
                "delete the line, or move it out to the enclosing body as a `level y=N` with the \
                 members it should raise indented under it",
            )],
        );
    }
}

/// The door of `examples/redstone-door.crn`, with its `logic` and `assert` lines as given.
fn door(logic: &str, asserts: &str) -> String {
    format!(
        "theme entry:\n  slot wall -> @oak_planks\n\nstruct gatehouse size=7x5\n  \
         floor mat_slot=wall\n  walls class=outer mat_slot=wall height=3\n  \
         roof kind=flat mat_slot=wall overhang=1\n  door id=front side=front at=center\n  \
         pressure_plate id=plate at=front.outside offset=3 y=0 -> sig.step\n  \
         pressure_plate id=inner at=inside.front offset=2 y=1 -> sig.exit\n{logic}  \
         door[id=front] opened_by=sig.open\n  circuit region=floor void=3\n{asserts}"
    )
}

#[test]
fn a_level_inside_a_level_holding_only_logic_or_asserts_is_not_reported() {
    const LOGIC: &[&str] = &["logic sig.open = sig.step or sig.exit"];
    const ASSERTS: &[&str] = &[
        "assert truth(sig.step, sig.exit -> sig.open) { 00->0; 01->1; 10->1; 11->1 }",
        "assert latency(sig.step -> sig.open) <= 3",
    ];
    let flat = |lines: &[&str]| {
        lines
            .iter()
            .fold(String::new(), |body, line| body + "  " + line + "\n")
    };
    let nested = |lines: &[&str]| {
        let under = "  level y=0\n    level y=1\n".to_owned();
        lines
            .iter()
            .fold(under, |body, line| body + "      " + line + "\n")
    };
    for src in [
        door(&nested(LOGIC), &flat(ASSERTS)),
        door(&flat(LOGIC), &nested(ASSERTS)),
    ] {
        let found: Vec<_> = checked_and_lowered(&src, None)
            .iter()
            .map(|d| (d.code, slice(&src, d).to_owned()))
            .collect();
        assert_eq!(found, [], "{src}");
    }
}

#[test]
fn an_empty_level_inside_a_level_beside_lines_a_guard_refuses_is_reported_at_its_line() {
    let src = "theme t:\n  slot wall -> @cobblestone\n\nstruct s size=5x5\n  \
               walls class=outer mat_slot=wall height=3\n  level y=1\n    \
               walls class=outer mat_slot=wall height=1\n    level y=2\n      @edition java\n        \
               walls mat_slot=wall height=1\n";
    let found: Vec<_> = checked_and_lowered(src, None)
        .iter()
        .map(|d| (d.code, slice(src, d), d.primary.clone()))
        .collect();
    assert_eq!(
        found,
        [
            (
                DiagnosticCode::UnsupportedNesting,
                "level y=2",
                "a `level` inside another `level` does not group members: the line produces no \
                 blocks"
                    .to_owned(),
            ),
            (
                DiagnosticCode::SemanticInEditionGuard,
                "walls mat_slot=wall height=1",
                "a `walls` stands under an `@edition java` guard, which holds only the \
                 escape-hatch layer: the semantic layer is edition-neutral"
                    .to_owned(),
            ),
        ],
    );
}

#[test]
fn a_level_without_a_usable_offset_is_reported() {
    const ROW: &str =
        "write `y=N`, where N is a non-negative integer height above the body's floor";
    // No value position reads a `-`, so `y=-3` fails in the parser.
    for (place, reason, advised) in [
        (
            "",
            "`level` has no `y=` or `at=`",
            "add `y=N`, where N is a non-negative integer height above the body's floor, or \
             `at=x,y,z size=WxH` to stand them on a footprint of their own",
        ),
        (
            " y=abc",
            "the `level`'s `y=` is identifier `abc`, not a row",
            ROW,
        ),
        (
            " y=99999999999",
            "the `level`'s `y=` is integer `99999999999`, not a row",
            ROW,
        ),
        (
            " y=plain",
            "the `level`'s `y=` is identifier `plain`, not a row",
            ROW,
        ),
        (
            " y=1,2,3",
            "the `level`'s `y=` is coordinate `1,2,3`, not a row",
            ROW,
        ),
        (
            " at=corner size=3x3",
            "the `level`'s `at=` is identifier `corner`, not a cell",
            "write `at=x,y,z`, the low corner of the footprint its `size=` gives and the row it \
             stands on",
        ),
    ] {
        let src = format!(
            "{PRELUDE}struct s size=5x5\n  floor mat_slot=floor\n  \
             level{place}\n    walls class=outer mat_slot=wall height=3\n"
        );
        let d = one_of_code(&src, DiagnosticCode::UnsupportedNesting);
        assert_eq!(
            d.primary,
            format!(
                "{reason} to place its children at: the 1 member indented under it produces no \
                 blocks"
            ),
            "for `level{place}`",
        );
        assert_eq!(advice(&d), advised, "for `level{place}`");
    }
}

#[test]
fn an_unknown_keyword_parent_is_left_to_the_allowlist() {
    let src = format!(
        "{PRELUDE}struct s size=5x5\n  floor mat_slot=floor\n  \
         room name=hall\n    walls class=outer mat_slot=wall height=3\n"
    );
    assert!(
        of_code(&src, DiagnosticCode::UnsupportedNesting).is_empty(),
        "got {:#?}",
        of_code(&src, DiagnosticCode::UnsupportedNesting)
    );
    let codes: Vec<&str> = diagnose(&src).iter().map(|d| d.code.as_str()).collect();
    assert!(
        codes.contains(&"E_UNKNOWN_KEYWORD"),
        "the keyword itself must still be reported, got {codes:?}",
    );
}

#[test]
fn a_malformed_nested_connect_earns_both_findings_once() {
    let src = format!(
        "{PRELUDE}site duo:\n  place id=anchor use=hut theme=plain at=origin\n  \
         place id=peer use=hut theme=plain east_of=anchor gap=4\n  \
         connect anchor.entry to peer.entry path=@gravel\n    \
         connect 1 to 2 path=@gravel\n"
    );
    let codes: Vec<&str> = diagnose(&src).iter().map(|d| d.code.as_str()).collect();
    assert_eq!(
        codes
            .iter()
            .filter(|c| **c == "E_UNSUPPORTED_NESTING")
            .count(),
        1,
        "got {codes:?}",
    );
    assert_eq!(
        codes.iter().filter(|c| **c == "E_CONNECT_ARITY").count(),
        2,
        "both endpoints of the nested row are still checked, got {codes:?}",
    );
}

#[test]
fn flat_bodies_are_silent() {
    let src = format!(
        "{PRELUDE}struct s size=5x5\n  floor mat_slot=floor\n  \
         walls class=outer mat_slot=wall height=3\n  \
         door id=d side=front at=center\n\n\
         site duo:\n  place id=anchor use=hut theme=plain at=origin\n  \
         place id=peer use=hut theme=plain east_of=anchor gap=4\n  \
         connect anchor.entry to peer.entry path=@gravel\n"
    );
    let found = of_code(&src, DiagnosticCode::UnsupportedNesting);
    assert!(found.is_empty(), "got {found:#?}");
}

mod lowering {
    //! What an indented body costs, measured by lowering each source beside its dedented twin.

    use cairn_lang_core::{lower, parse, resolve};

    use crate::common::{PRELUDE, lowered, state_at};

    /// The ids in the two cells a `door side=front at=center` stands in on `struct s size=5x5`.
    fn front_door_cells(source: &str) -> [String; 2] {
        let built = lowered(source);
        let array = &built.structures["struct::s"];
        [1, 2].map(|y| state_at(array, 2, y, 4).id.clone())
    }

    /// The id of the front wall's cell beside the door, at `y=1`.
    fn front_wall_id(source: &str) -> String {
        state_at(&lowered(source).structures["struct::s"], 1, 1, 4)
            .id
            .clone()
    }

    const DOOR: [&str; 2] = ["minecraft:oak_door", "minecraft:oak_door"];

    #[test]
    fn a_nested_door_sets_no_door_block_into_the_wall() {
        let flat = format!(
            "{PRELUDE}struct s size=5x5\n  floor mat_slot=floor\n  \
         walls class=outer mat_slot=wall height=3\n  \
         door id=d side=front at=center\n"
        );
        let nested = format!(
            "{PRELUDE}struct s size=5x5\n  floor mat_slot=floor\n  \
         walls class=outer mat_slot=wall height=3\n    \
         door id=d side=front at=center\n"
        );
        assert_eq!(front_door_cells(&flat), DOOR);
        let wall = front_wall_id(&nested);
        assert_eq!(front_door_cells(&nested), [wall.clone(), wall]);
    }

    #[test]
    fn a_door_under_a_level_still_stands_in_its_opening() {
        let levelled = format!(
            "{PRELUDE}struct s size=5x5\n  floor mat_slot=floor\n  \
         walls class=outer mat_slot=wall height=3\n  \
         level y=0\n    door id=d side=front at=center\n"
        );
        assert_eq!(front_door_cells(&levelled), DOOR);
    }

    #[test]
    fn a_nested_site_row_produces_neither_a_placement_nor_a_walkway() {
        let flat = format!(
            "{PRELUDE}site duo:\n  \
         place id=anchor use=hut theme=plain at=origin\n  \
         place id=peer use=hut theme=plain east_of=anchor gap=4\n  \
         connect anchor.entry to peer.entry path=@gravel\n"
        );
        let built = lowered(&flat);
        assert_eq!(built.placements.len(), 2, "baseline: both places build");
        assert_eq!(built.walkways.len(), 1, "baseline: the walkway is laid");

        let nested_place = format!(
            "{PRELUDE}site duo:\n  \
         place id=anchor use=hut theme=plain at=origin\n    \
         place id=peer use=hut theme=plain east_of=anchor gap=4\n"
        );
        assert_eq!(
            lowered(&nested_place).placements.len(),
            1,
            "the nested place must not reach the build",
        );

        let nested_connect = format!(
            "{PRELUDE}site duo:\n  \
         place id=anchor use=hut theme=plain at=origin\n  \
         place id=peer use=hut theme=plain east_of=anchor gap=4\n    \
         connect anchor.entry to peer.entry path=@gravel\n"
        );
        assert_eq!(
            lowered(&nested_connect).walkways.len(),
            0,
            "the nested connect must lay no walkway",
        );
    }

    #[test]
    fn a_nested_geometry_member_still_takes_a_theme_binding() {
        let src = format!(
            "{PRELUDE}struct s size=5x5\n  floor mat_slot=floor\n  \
         walls class=outer mat_slot=wall height=3\n    \
         window id=w side=front offset=1 y=1 size=1x1 mat_slot=wall\n"
        );
        let module = parse(&src).expect("parse");
        let ir = lower(&module);
        let resolution = resolve(&ir, None);
        let scope = &resolution.scopes["struct::s"];
        let nested_window = src
            .find("window id=w")
            .expect("the nested window is in the source");
        let binding = scope
            .members
            .get(&nested_window)
            .expect("the nested member is resolved");
        assert!(
            binding.slot_value.is_some(),
            "the nested member's `mat_slot=` should still resolve through the theme",
        );
    }
}

/// A finding as its code, the text it points at, its primary, and its notes with their spans.
type Nested<'a> = (
    &'static str,
    &'a str,
    &'a str,
    Vec<(Option<&'a str>, &'a str)>,
);

#[test]
fn a_raw_repeat_reads_the_raw_members_under_it_and_reports_any_other_line() {
    let src = "theme plain:\n  slot floor -> @oak_planks\n  slot wall -> @cobblestone\n\n\
               struct s size=5x5\n  floor mat_slot=floor\n  \
               raw_repeat count=2 step=1,0,0\n    raw_block mat=minecraft:stone at=0,1,0\n    \
               walls mat_slot=wall height=3\n    raw_repeat count=2 step=0,1,0\n      \
               raw_block mat=minecraft:stone at=1,1,1\n    \
               raw_fill mat=minecraft:stone from=0,1,1 to=0,1,2\n      \
               raw_block mat=minecraft:stone at=2,1,2\n";
    let diags = diagnose(src);
    let found: Vec<Nested<'_>> = diags
        .iter()
        .map(|d| {
            let notes = d
                .notes
                .iter()
                .map(|n| (n.span.clone().map(|span| &src[span]), n.message.as_str()))
                .collect();
            (d.code.as_str(), slice(src, d), d.primary.as_str(), notes)
        })
        .collect();
    assert_eq!(
        found,
        [
            (
                "E_UNSUPPORTED_NESTING",
                "walls mat_slot=wall height=3",
                "`raw_repeat` writes again only the `raw_block` and `raw_fill` lines under it, \
                 not a `walls`: the 1 member indented under it produces no blocks",
                vec![
                    (
                        Some("raw_repeat count=2 step=1,0,0"),
                        "`raw_repeat` declared here"
                    ),
                    (
                        None,
                        "move the `walls` out of the `raw_repeat`, to the body that holds the \
                         `raw_repeat`",
                    ),
                    (None, NOT_GONE),
                ],
            ),
            (
                "E_UNSUPPORTED_NESTING",
                "raw_repeat count=2 step=0,1,0\n      raw_block mat=minecraft:stone at=1,1,1",
                "`raw_repeat` writes again only the `raw_block` and `raw_fill` lines under it, \
                 not a `raw_repeat`: the 1 member indented under it produces no blocks",
                vec![
                    (
                        Some("raw_repeat count=2 step=1,0,0"),
                        "`raw_repeat` declared here"
                    ),
                    (
                        None,
                        "move the `raw_repeat` out of the `raw_repeat`, to the body that holds \
                         the `raw_repeat`",
                    ),
                    (None, NOT_GONE),
                ],
            ),
            (
                "E_UNSUPPORTED_NESTING",
                "raw_block mat=minecraft:stone at=2,1,2",
                "`raw_fill` does not group members: the 1 member indented under it produces no \
                 blocks",
                vec![
                    (
                        Some("raw_fill mat=minecraft:stone from=0,1,1 to=0,1,2"),
                        "`raw_fill` declared here",
                    ),
                    (
                        None,
                        "only a `level` groups members inside a `struct` or `def` body — move \
                         these out to the enclosing body, or into a `level`",
                    ),
                    (None, NOT_GONE),
                ],
            ),
        ],
    );
}

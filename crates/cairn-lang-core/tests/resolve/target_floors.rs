//! A pinned target weighed against the version floors a build of its edition is held to:
//! `E_VERSION_CAP` below one, `E_REQUIRES_UNORDERABLE` for one the edition's table cannot place.

use cairn_lang_core::check::{VersionTables, weigh_target};
use cairn_lang_core::resolve::{VersionOrder, declared_version_floors};
use cairn_lang_core::{Diagnostic, Edition, parse};
use serde_json::json;

use crate::common::slice;

fn java_order() -> VersionOrder {
    VersionOrder::new([
        ("1.20.4".to_owned(), 3700),
        ("1.21".to_owned(), 3953),
        ("1.21.4".to_owned(), 4189),
        ("26.3".to_owned(), 4800),
        ("26.4".to_owned(), 4900),
    ])
}

fn bedrock_order() -> VersionOrder {
    VersionOrder::new([
        ("1.21.0".to_owned(), 18_153_475),
        ("1.21.40".to_owned(), 18_163_713),
        ("1.21.60".to_owned(), 18_168_865),
    ])
}

fn order_of(edition: Edition) -> VersionOrder {
    match edition {
        Edition::Java => java_order(),
        Edition::Bedrock => bedrock_order(),
    }
}

/// Every row of the Java table but `26.4`, which it orders and no build targets.
fn java_targetable() -> Vec<String> {
    ["1.20.4", "1.21", "1.21.4", "26.3"]
        .iter()
        .map(|v| (*v).to_owned())
        .collect()
}

const BUILD: &str = "\
theme t:
  slot wall -> @oak_planks

struct hut size=5x5
  walls mat_slot=wall height=3
";

fn targetable_of(edition: Edition) -> Vec<String> {
    match edition {
        Edition::Java => java_targetable(),
        Edition::Bedrock => ["1.21.0", "1.21.40", "1.21.60"]
            .iter()
            .map(|v| (*v).to_owned())
            .collect(),
    }
}

/// How `cairn compile` has its user pin `version`.
fn flag(version: &str) -> String {
    format!("--target {version}")
}

/// `source` weighed for a Java build at `target`.
fn weighed(source: &str, target: &str) -> Option<Diagnostic> {
    weighed_for(source, Edition::Java, target)
}

/// `source` weighed for a build of `edition` at `target`.
fn weighed_for(source: &str, edition: Edition, target: &str) -> Option<Diagnostic> {
    let module = parse(source).expect("the fixtures all parse");
    weigh_target(
        &declared_version_floors(&module, edition),
        &declared_version_floors(&module, edition.other()),
        edition,
        target,
        &VersionTables {
            order_of: &order_of,
            targetable_of: &targetable_of,
        },
        &flag,
    )
}

fn notes(d: &Diagnostic) -> Vec<&str> {
    d.notes.iter().map(|n| n.message.as_str()).collect()
}

#[test]
fn a_target_every_floor_admits_is_not_refused() {
    let source = format!("@requires version>=1.21\n{BUILD}");
    assert_eq!(weighed(&source, "1.21"), None);
    assert_eq!(weighed(&source, "26.3"), None);
}

#[test]
fn a_source_with_no_floor_reads_no_version_table() {
    let module = parse(BUILD).expect("parses");
    let refusal = weigh_target(
        &declared_version_floors(&module, Edition::Java),
        &declared_version_floors(&module, Edition::Bedrock),
        Edition::Java,
        "1.20.4",
        &VersionTables {
            order_of: &|_| panic!("no floor to place"),
            targetable_of: &|_| panic!("no floor to weigh"),
        },
        &flag,
    );
    assert_eq!(refusal, None);
}

#[test]
fn a_target_below_a_floor_is_refused_at_the_floor_with_the_targets_that_meet_it() {
    let source = format!("@cairn 2026.7\n@requires version>=1.21.4\n{BUILD}");
    let d = weighed(&source, "1.21").expect("1.21 is below the floor");
    assert_eq!(d.code.as_str(), "E_VERSION_CAP");
    assert_eq!(slice(&source, &d), "@requires version>=1.21.4");
    assert_eq!(
        d.primary,
        "this file requires version>=1.21.4 (target 1.21)"
    );
    assert_eq!(
        notes(&d),
        [
            "valid java targets: 1.21.4, 26.3",
            "fix: --target 1.21.4, or lower the `@requires` floor",
        ],
    );
    assert_eq!(
        serde_json::to_value(&d.data).expect("serialises"),
        json!({
            "kind": "version_cap",
            "edition": "java",
            "target": "1.21",
            "floor": "version>=1.21.4",
            "valid": ["1.21.4", "26.3"],
        }),
    );
}

#[test]
fn a_floor_a_def_declares_names_the_part_and_the_line_to_lower() {
    let source = "\
def hut size=3x3:
  requires java version>=1.21.4
  walls mat_slot=wall height=3

theme t:
  slot wall -> @oak_planks

site v:
  place id=a use=hut theme=t at=origin
";
    let d = weighed(source, "1.20.4").expect("1.20.4 is below the def's floor");
    assert_eq!(d.code.as_str(), "E_VERSION_CAP");
    assert_eq!(slice(source, &d), "requires java version>=1.21.4");
    assert_eq!(
        d.primary,
        "`def hut` requires java version>=1.21.4 (target 1.20.4)",
    );
    assert_eq!(
        notes(&d),
        [
            "`def hut` declares it, and every `place use=hut` inherits it",
            "valid java targets: 1.21.4, 26.3",
            "fix: --target 1.21.4, or lower the `requires` floor",
        ],
    );
    assert_eq!(
        serde_json::to_value(&d.data).expect("serialises"),
        json!({
            "kind": "version_cap",
            "edition": "java",
            "target": "1.20.4",
            "floor": "java version>=1.21.4",
            "valid": ["1.21.4", "26.3"],
        }),
    );
}

/// A `blob` def floored at 1.21.4, a struct whose body is `places`, and `edits` after it.
fn placed(places: &str, edits: &str) -> String {
    format!(
        "theme t:\n  slot a -> @oak_planks\n\ndef blob size=1x1:\n  requires version>=1.21.4\n  \
         fill mat_slot=a from=0,0,0 to=0,0,0\n\nstruct s size=5x5:\n  walls mat_slot=a \
         height=3\n{places}\n{edits}"
    )
}

/// Every note of `d`, the text its span covers beside its message.
fn spanned_notes<'a>(source: &'a str, d: &'a Diagnostic) -> Vec<(Option<&'a str>, &'a str)> {
    d.notes
        .iter()
        .map(|note| {
            let at = note.span.clone().map(|span| &source[span]);
            (at, note.message.as_str())
        })
        .collect()
}

/// `blob`'s refusal of 1.20.4 with a note at each of `edits`, which set `use=blob`.
fn refused_with_notes_at(source: &str, edits: &[&str]) {
    let d = weighed(source, "1.20.4").expect("a place builds the floored def");
    let mut expected = vec![(
        None,
        "`def blob` declares it, and every `place use=blob` inherits it",
    )];
    expected.extend(edits.iter().map(|edit| {
        (
            Some(*edit),
            "this `edit` sets `use=blob`, so the `place` it selects builds `def blob` and inherits \
             its floor",
        )
    }));
    expected.extend([
        (None, "valid java targets: 1.21.4, 26.3"),
        (None, "fix: --target 1.21.4, or lower the `requires` floor"),
    ]);
    assert_eq!(
        (
            d.code.as_str(),
            slice(source, &d),
            spanned_notes(source, &d)
        ),
        ("E_VERSION_CAP", "requires version>=1.21.4", expected),
    );
}

#[test]
fn an_edit_that_sets_a_body_places_use_to_a_floored_def_adds_its_floor_noted_at_the_edit() {
    let source = placed(
        "  place use=table at=1,1,1\n",
        "edit place[0] set use=blob\n",
    );
    refused_with_notes_at(&source, &["edit place[0] set use=blob"]);
}

#[test]
fn an_edit_that_sets_a_body_places_use_away_from_a_floored_def_frees_its_floor() {
    let source = placed(
        "  place use=blob at=1,1,1\n",
        "edit place[0] set use=table\n",
    );
    assert_eq!(weighed(&source, "1.20.4"), None, "no place builds `blob`");
}

#[test]
fn the_note_names_the_last_edit_to_set_each_moved_places_use() {
    let source = placed(
        "  place id=p use=table at=1,1,1\n  place id=q use=table at=3,3,1\n",
        "edit place[id=p] set use=other\nedit place[id=p] set use=blob\nedit place[id=q] set \
         use=blob\n",
    );
    refused_with_notes_at(
        &source,
        &[
            "edit place[id=p] set use=blob",
            "edit place[id=q] set use=blob",
        ],
    );
}

#[test]
fn a_floor_a_written_place_brings_notes_no_edit_a_later_edit_undid() {
    let source = placed(
        "  place id=p use=table at=1,1,1\n  place id=q use=blob at=3,3,1\n",
        "edit place[id=p] set use=blob\nedit place[id=p] set use=other\n",
    );
    refused_with_notes_at(&source, &[]);
}

#[test]
fn a_floor_a_written_place_brings_notes_no_edit_in_a_def_nothing_places() {
    let source = format!(
        "{}\ndef shed size=3x3:\n  place id=p use=table at=1,1,1\n\nedit place[id=p] set \
         use=blob\n",
        placed("  place use=blob at=1,1,1\n", "")
    );
    refused_with_notes_at(&source, &[]);
}

#[test]
fn an_edit_that_sets_use_on_a_member_that_is_no_place_notes_nothing() {
    let source = placed(
        "  place use=blob at=1,1,1\n",
        "edit walls[0] set use=blob\n",
    );
    refused_with_notes_at(&source, &[]);
}

#[test]
fn an_edit_that_repeats_a_places_written_use_notes_nothing() {
    let source = placed(
        "  place id=p use=blob at=1,1,1\n",
        "edit place[id=p] set use=blob\n",
    );
    refused_with_notes_at(&source, &[]);
}

#[test]
fn the_fix_note_pins_the_lowest_valid_target_the_way_the_front_end_says() {
    let module = parse(&format!("@requires version>=1.21.4\n{BUILD}")).expect("parses");
    let d = weigh_target(
        &declared_version_floors(&module, Edition::Java),
        &declared_version_floors(&module, Edition::Bedrock),
        Edition::Java,
        "1.21",
        &VersionTables {
            order_of: &order_of,
            targetable_of: &targetable_of,
        },
        &|version| format!("set `cairn.target` to {version}"),
    )
    .expect("1.21 is below the floor");
    assert_eq!(
        notes(&d),
        [
            "valid java targets: 1.21.4, 26.3",
            "fix: set `cairn.target` to 1.21.4, or lower the `@requires` floor",
        ],
    );
}

/// An unscoped floor holds a build of the other edition too, which no Bedrock target meets.
#[test]
fn a_floor_no_target_of_either_edition_meets_offers_only_lowering_it() {
    let source = format!("@requires version>=99.0\n{BUILD}");
    let d = weighed(&source, "26.3").expect("no target meets 99.0");
    assert_eq!(
        notes(&d),
        [
            "supported java targets: 1.20.4, 1.21, 1.21.4, 26.3, latest; none meets every floor \
             this build is held to",
            "fix: lower the `@requires` floor",
        ],
    );
    assert_eq!(
        serde_json::to_value(&d.data).expect("serialises")["valid"],
        json!([]),
    );
}

/// `@requires` lines of `floors`, in order, over the fixture build.
fn requiring(floors: &[&str]) -> String {
    floors.iter().fold(String::new(), |source, floor| {
        source + "@requires " + floor + "\n"
    }) + BUILD
}

#[test]
fn with_no_target_meeting_every_floor_the_first_one_no_target_meets_is_named() {
    let cases: [(&[&str], &str); 3] = [
        (
            &["version>=1.21", "java version>=100.0", "java version>=99.0"],
            "java version>=100.0",
        ),
        (
            &[
                "java version>=1.21.4",
                "java version>=100.0",
                "java version>=99.0",
            ],
            "java version>=100.0",
        ),
        (
            &["java version>=99.0", "java version>=100.0"],
            "java version>=99.0",
        ),
    ];
    for (floors, named) in cases {
        let source = requiring(floors);
        let d = weighed(&source, "1.20.4").expect("1.20.4 is below every floor");
        assert_eq!(
            (slice(&source, &d), d.primary.clone(), notes(&d)),
            (
                format!("@requires {named}").as_str(),
                format!("this file requires {named} (target 1.20.4)"),
                vec![
                    "supported java targets: 1.20.4, 1.21, 1.21.4, 26.3, latest; none meets \
                     every floor this build is held to",
                    "fix: lower the `@requires` floor, or build against bedrock",
                ],
            ),
            "{floors:?}",
        );
    }
}

#[test]
fn a_floor_the_target_meets_is_not_named_though_no_target_of_the_edition_meets_it() {
    let source = requiring(&["java version>=26.4", "java version>=99.0"]);
    let d = weighed(&source, "26.4").expect("26.4 is below 99.0");
    assert_eq!(
        (slice(&source, &d), d.primary.as_str()),
        (
            "@requires java version>=99.0",
            "this file requires java version>=99.0 (target 26.4)",
        ),
    );
}

/// The fix note a Java build at `26.3` of `source` ends on, below a floor no Java target meets.
fn java_fix(source: &str) -> String {
    let d = weighed(source, "26.3").expect("no Java target meets the floor");
    assert_eq!(d.code.as_str(), "E_VERSION_CAP");
    d.notes.last().expect("a fix note").message.clone()
}

#[test]
fn a_floor_scoped_to_the_edition_offers_the_other_edition_where_a_target_meets_its_floors() {
    let source =
        format!("@requires java version>=99.0\n@requires bedrock version>=1.21.40\n{BUILD}");
    let d = weighed(&source, "26.3").expect("no Java target meets 99.0");
    assert_eq!(
        notes(&d),
        [
            "supported java targets: 1.20.4, 1.21, 1.21.4, 26.3, latest; none meets every floor \
             this build is held to",
            "fix: lower the `@requires` floor, or build against bedrock",
        ],
    );
}

#[test]
fn a_floor_scoped_to_the_other_edition_that_no_target_of_it_meets_keeps_it_from_being_offered() {
    let source = format!("@requires java version>=99.0\n@requires bedrock version>=99.0\n{BUILD}");
    assert_eq!(java_fix(&source), "fix: lower the `@requires` floor");
}

/// A Bedrock build refuses the floor with `E_REQUIRES_UNORDERABLE`, so it has no target to offer.
#[test]
fn a_floor_the_other_edition_cannot_place_keeps_it_from_being_offered() {
    let source = format!("@requires version>=1.21.4\n@requires java version>=99.0\n{BUILD}");
    assert_eq!(java_fix(&source), "fix: lower the `@requires` floor");
}

const SHOP: &str = "\
struct keep size=5x5
  walls mat_slot=wall height=3
";

#[test]
fn a_floor_on_the_theme_variant_only_the_edition_binds_offers_the_other_edition() {
    let source = format!(
        "\
theme shop_java:
  requires version>=99.0
  slot wall -> @oak_planks

theme shop_bedrock:
  slot wall -> @oak_planks

{SHOP}"
    );
    assert_eq!(
        java_fix(&source),
        "fix: lower the `requires` floor, or build against bedrock",
    );
}

#[test]
fn a_floor_on_the_theme_variant_only_the_other_edition_binds_keeps_it_from_being_offered() {
    let source = format!(
        "\
@requires java version>=99.0

theme shop_java:
  slot wall -> @oak_planks

theme shop_bedrock:
  requires version>=99.0
  slot wall -> @oak_planks

{SHOP}"
    );
    assert_eq!(java_fix(&source), "fix: lower the `@requires` floor");
}

/// `26.4` is a row of the Java table, but no Java build targets it.
#[test]
fn only_a_version_the_other_edition_targets_offers_it() {
    let source = format!("@requires version>=26.4\n{BUILD}");
    let d = weighed_for(&source, Edition::Bedrock, "1.21.60").expect("26.4 is above Bedrock");
    assert_eq!(
        notes(&d),
        [
            "supported bedrock targets: 1.21.0, 1.21.40, 1.21.60, latest; none meets every floor \
             this build is held to",
            "fix: lower the `@requires` floor",
        ],
    );
}

#[test]
fn an_unscoped_floor_the_other_edition_meets_offers_it() {
    let source = format!("@requires version>=1.21\n@requires version>=26.3\n{BUILD}");
    let d = weighed_for(&source, Edition::Bedrock, "1.21.60").expect("26.3 is above Bedrock");
    assert_eq!(slice(&source, &d), "@requires version>=26.3");
    assert_eq!(
        notes(&d),
        [
            "supported bedrock targets: 1.21.0, 1.21.40, 1.21.60, latest; none meets every floor \
             this build is held to",
            "fix: lower the `@requires` floor, or build against java",
        ],
    );
}

#[test]
fn an_unscoped_floor_beside_the_scoped_one_keeps_the_other_edition_from_being_offered() {
    let source = format!("@requires java version>=1.21\n@requires version>=99.0\n{BUILD}");
    let d = weighed(&source, "1.20.4").expect("both floors refuse 1.20.4");
    assert_eq!(slice(&source, &d), "@requires version>=99.0");
    assert_eq!(
        notes(&d),
        [
            "supported java targets: 1.20.4, 1.21, 1.21.4, 26.3, latest; none meets every floor \
             this build is held to",
            "fix: lower the `@requires` floor",
        ],
    );
}

#[test]
fn the_first_floor_in_source_order_that_refuses_the_target_is_named() {
    for floors in [
        ["version>=1.21", "version>=1.21.4"],
        ["version>=1.21.4", "version>=1.21"],
    ] {
        let source = requiring(&floors);
        let d = weighed(&source, "1.20.4").expect("both floors refuse 1.20.4");
        assert_eq!(
            (slice(&source, &d), notes(&d)[0]),
            (
                format!("@requires {}", floors[0]).as_str(),
                "valid java targets: 1.21.4, 26.3",
            ),
            "{floors:?}",
        );
    }
}

#[test]
fn a_floor_the_table_cannot_place_is_named_ahead_of_one_the_target_is_below() {
    let source = format!("@requires version>=1.21.4\n@requires version>=1.21.40\n{BUILD}");
    let d = weighed(&source, "1.20.4").expect("1.21.40 names no Java release");
    assert_eq!(d.code.as_str(), "E_REQUIRES_UNORDERABLE");
    assert_eq!(slice(&source, &d), "@requires version>=1.21.40");
    assert_eq!(
        d.primary,
        "this file requires version>=1.21.40, which names no java release",
    );
    assert_eq!(
        notes(&d),
        [
            "java ships 1.21.4 and then 26.3, and nothing between them; Cairn orders versions \
             by DataVersion and a label that names no release has none",
            "`1.21.40` is a bedrock release; if that is the numbering this floor is written in, \
             say so",
            "fix: `@requires bedrock version>=1.21.40`, or name a java release",
        ],
    );
    assert_eq!(d.data, None);
}

#[test]
fn a_parts_unplaceable_floor_is_offered_the_other_edition_on_its_own_line() {
    let source = "theme t:\n  slot a -> @oak_planks\n\ntheme u:\n  requires version>=1.21.40\n  \
                  slot a -> @oak_planks\n\ndef blob size=3x3:\n  requires version>=1.21.40\n  \
                  walls mat_slot=a height=3\n\nsite v:\n  \
                  place id=a use=blob theme=THEME at=origin\n";
    let by_theme = source
        .replace("THEME", "u")
        .replace("size=3x3:\n  requires version>=1.21.40\n", "size=3x3:\n");
    for (source, part) in [
        (source.replace("THEME", "t"), "def blob"),
        (by_theme, "theme u"),
    ] {
        let d = weighed(&source, "1.20.4").expect("1.21.40 names no Java release");
        assert_eq!(d.code.as_str(), "E_REQUIRES_UNORDERABLE");
        assert_eq!(
            d.primary,
            format!("`{part}` requires version>=1.21.40, which names no java release"),
        );
        assert_eq!(slice(&source, &d), "requires version>=1.21.40");
        assert_eq!(
            notes(&d).last(),
            Some(&"fix: `requires bedrock version>=1.21.40`, or name a java release"),
        );
    }
}

/// Scoped to an edition whose builds never bind the theme, the floor would hold no build.
#[test]
fn an_unplaceable_floor_of_a_theme_one_edition_binds_is_not_offered_the_other_one() {
    for (edition, target, version) in [
        (Edition::Java, "1.20.4", "1.21.40"),
        (Edition::Bedrock, "1.21.0", "1.21.4"),
    ] {
        let floor = format!("  requires version>={version}\n");
        let on = |bound: Edition| if bound == edition { floor.as_str() } else { "" };
        let source = format!(
            "theme shop_java:\n{}  slot wall -> @oak_planks\n\n\
             theme shop_bedrock:\n{}  slot wall -> @oak_planks\n\n\
             struct keep size=5x5\n  walls mat_slot=wall height=3\n",
            on(Edition::Java),
            on(Edition::Bedrock),
        );
        let d = weighed_for(&source, edition, target).expect("the floor names no release");
        assert_eq!(d.code.as_str(), "E_REQUIRES_UNORDERABLE");
        assert_eq!(
            d.primary,
            format!(
                "`theme shop_{edition}` requires version>={version}, which names no {edition} \
                 release"
            ),
        );
        assert_eq!(
            notes(&d)[2..],
            [format!("fix: name a {edition} release")],
            "got: {:?}",
            notes(&d),
        );
    }
}

#[test]
fn an_unplaceable_floor_scoped_to_the_edition_is_not_offered_the_other_one() {
    let source = format!("@requires java version>=1.21.40\n{BUILD}");
    let d = weighed(&source, "26.3").expect("1.21.40 names no Java release");
    assert_eq!(d.code.as_str(), "E_REQUIRES_UNORDERABLE");
    assert_eq!(
        notes(&d)[1..],
        ["fix: name a java release"],
        "got: {:?}",
        notes(&d),
    );
}

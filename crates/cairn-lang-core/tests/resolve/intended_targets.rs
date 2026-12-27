//! `@intended_targets` weighed against the floors the same file declares, with labels ordered by
//! `DataVersion` in one edition's table, never as text.

use cairn_lang_core::check::{
    VersionTables, check_with_intended_targets, intended_target_findings, weigh_intended_targets,
};
use cairn_lang_core::resolve::VersionOrder;
use cairn_lang_core::{Diagnostic, Edition, lower, parse};

use crate::common::{Vocabulary, slice};

/// Java's release table, cut to the rows these fixtures name. The top row is past `1.21.4` so
/// that Bedrock's `1.21.40` lands inside the table's span.
fn java_order() -> VersionOrder {
    VersionOrder::new([
        ("1.19".to_owned(), 3105),
        ("1.20".to_owned(), 3463),
        ("1.20.4".to_owned(), 3700),
        ("1.21".to_owned(), 3953),
        ("1.21.4".to_owned(), 4189),
        ("1.21.11".to_owned(), 4536),
        ("26.2".to_owned(), 4700),
    ])
}

/// The Java versions a build in these fixtures may target.
fn java_targetable() -> Vec<String> {
    ["1.20.4", "1.21", "1.21.4"]
        .iter()
        .map(|v| (*v).to_owned())
        .collect()
}

/// Bedrock's release table, cut to the targetable rows and the `1.21.50` floor's. The bottom row
/// is below `1.21.4` so that the floor lands inside the table's span, where it names no row.
fn bedrock_order() -> VersionOrder {
    VersionOrder::new([
        ("1.21.0".to_owned(), 18_153_475),
        ("1.21.40".to_owned(), 18_163_713),
        ("1.21.50".to_owned(), 18_166_272),
        ("1.21.60".to_owned(), 18_168_865),
    ])
}

/// The Bedrock versions a build in these fixtures may target.
fn bedrock_targetable() -> Vec<String> {
    ["1.21.0", "1.21.40", "1.21.60"]
        .iter()
        .map(|v| (*v).to_owned())
        .collect()
}

/// One structure, so the fixtures are files a build would accept.
const BUILD: &str = "\
theme t:
  slot wall -> @oak_planks

struct hut size=5x5
  walls mat_slot=wall height=3
";

fn findings(headers: &str) -> Vec<(&'static str, String)> {
    let module = parse(&format!("{headers}{BUILD}")).expect("the fixtures all parse");
    weigh_intended_targets(&module, Edition::Java, &java_order(), &java_targetable())
        .into_iter()
        .map(|d| (d.code.as_str(), d.primary))
        .collect()
}

fn codes(headers: &str) -> Vec<&'static str> {
    findings(headers)
        .into_iter()
        .map(|(code, _)| code)
        .collect()
}

fn weighed_for_bedrock(source: &str) -> Vec<Diagnostic> {
    let module = parse(source).expect("parse");
    weigh_intended_targets(
        &module,
        Edition::Bedrock,
        &bedrock_order(),
        &bedrock_targetable(),
    )
}

type Rendered<'a> = (
    &'static str,
    &'a str,
    &'a str,
    Vec<(Option<&'a str>, &'a str)>,
);

/// Each finding as its code, the text it points at, its primary, and its notes with theirs.
fn rendered<'a>(source: &'a str, found: &'a [Diagnostic]) -> Vec<Rendered<'a>> {
    found
        .iter()
        .map(|d| {
            let notes = d
                .notes
                .iter()
                .map(|n| (n.span.clone().map(|s| &source[s]), n.message.as_str()))
                .collect();
            (d.code.as_str(), slice(source, d), d.primary.as_str(), notes)
        })
        .collect()
}

// -- the contradiction ----------------------------------------------------

#[test]
fn a_floor_above_every_intended_target_is_an_error() {
    assert_eq!(
        codes("@requires version>=1.21\n@intended_targets [\"1.20.4\"]\n"),
        ["E_INTENDED_TARGET_CAP"],
    );
}

#[test]
fn the_finding_names_the_version_and_the_floor_that_refuses_it() {
    let found = findings("@requires version>=1.21\n@intended_targets [\"1.20.4\"]\n");
    let (_, primary) = found.first().expect("one finding");
    assert!(primary.contains("1.20.4"), "got: {primary}");
    let module = parse(&format!(
        "@requires version>=1.21\n@intended_targets [\"1.20.4\"]\n{BUILD}"
    ))
    .expect("parse");
    let notes =
        &weigh_intended_targets(&module, Edition::Java, &java_order(), &java_targetable())[0].notes;
    assert!(
        notes.iter().any(|n| n.message.contains("version>=1.21")),
        "the floor has to be quoted back: {notes:?}",
    );
    assert!(
        notes
            .iter()
            .any(|n| n.message.contains("valid java targets: 1.21, 1.21.4")),
        "and the closed set of candidates offered: {notes:?}",
    );
}

/// `spec/syntax` "Headers" calls the list a hint, and one half right is not an error.
#[test]
fn a_floor_above_part_of_the_list_is_a_warning() {
    assert_eq!(
        codes("@requires version>=1.21\n@intended_targets [\"1.20.4\",\"1.21.4\"]\n"),
        ["W_INTENDED_TARGET_CAP"],
    );
}

#[test]
fn a_list_at_or_above_the_floor_is_silent() {
    assert_eq!(
        codes("@requires version>=1.21\n@intended_targets [\"1.21\",\"1.21.4\"]\n"),
        [] as [&str; 0]
    );
}

#[test]
fn a_file_without_a_floor_raises_nothing() {
    assert_eq!(codes("@intended_targets [\"1.21.4\"]\n"), [] as [&str; 0]);
}

/// A `def`'s floor is a floor on every `place` naming it, per `spec/versioning-editions`
/// "Fail-loud and minimum-version inference".
#[test]
fn a_floor_a_placed_def_declares_reaches_the_comparison() {
    let source = "\
@intended_targets [\"1.20.4\"]

theme t:
  slot wall -> @oak_planks

def cottage size=5x5:
  requires version>=1.21.4
  walls mat_slot=wall height=3

site hamlet:
  place id=a use=cottage theme=t at=origin
";
    let module = parse(source).expect("parse");
    let found = weigh_intended_targets(&module, Edition::Java, &java_order(), &java_targetable());
    assert_eq!(
        found.iter().map(|d| d.code.as_str()).collect::<Vec<_>>(),
        ["E_INTENDED_TARGET_CAP"],
    );
    assert!(
        found[0]
            .notes
            .iter()
            .any(|n| n.message.contains("`def cottage`")),
        "the part that imposed the floor is where the repair is: {:?}",
        found[0].notes,
    );
}

/// `spec/versioning-editions` "The hint is weighed against the floor": one version, one entry.
#[test]
fn a_version_the_list_names_twice_is_weighed_once() {
    let header = "@intended_targets [\"1.20.4\",\"1.21.0\",\"1.20.4\",\"1.21\"]";
    let source = format!("@requires version>=1.21.4\n{header}\n{BUILD}");
    let module = parse(&source).expect("parse");
    let found = weigh_intended_targets(&module, Edition::Java, &java_order(), &java_targetable());
    assert_eq!(
        rendered(&source, &found),
        [(
            "E_INTENDED_TARGET_CAP",
            header,
            "`@intended_targets` names no java version this file can be built for: 1.20.4, \
             1.21.0 are below a version floor the file declares",
            vec![
                (
                    Some("@requires version>=1.21.4"),
                    "1.20.4 is below `version>=1.21.4`, which this file declares",
                ),
                (
                    Some("@requires version>=1.21.4"),
                    "1.21.0 is below `version>=1.21.4`, which this file declares",
                ),
                (None, "valid java targets: 1.21.4"),
                (
                    None,
                    "fix: name a version at or above the floor in `@intended_targets`, or lower \
                     the `@requires` floor",
                ),
            ],
        )],
    );
    assert_eq!(
        serde_json::to_value(&found[0].data).expect("serialises")["targets"],
        serde_json::json!(["1.20.4", "1.21.0"]),
    );
}

// -- versions no target names ---------------------------------------------

#[test]
fn a_version_the_pack_cannot_build_is_its_own_finding() {
    assert_eq!(
        codes("@intended_targets [\"1.19\"]\n"),
        ["W_INTENDED_TARGET_UNSUPPORTED"],
    );
}

#[test]
fn an_unbuildable_version_named_twice_is_one_note() {
    let header = "@intended_targets [\"1.19\",\"1.19.0\"]";
    let source = format!("{header}\n{BUILD}");
    let module = parse(&source).expect("parse");
    let found = weigh_intended_targets(&module, Edition::Java, &java_order(), &java_targetable());
    assert_eq!(
        rendered(&source, &found),
        [(
            "W_INTENDED_TARGET_UNSUPPORTED",
            header,
            "`@intended_targets` names 1.19, which no java target builds",
            vec![
                (
                    None,
                    "`1.19` is a java release this compiler ships no block data for",
                ),
                (None, "java builds against 1.20.4, 1.21, 1.21.4"),
                (
                    None,
                    "fix: name a version this edition builds, or build for the edition that has \
                     the one you named",
                ),
            ],
        )],
    );
}

#[test]
fn a_label_this_edition_cannot_place_says_so() {
    let found = findings("@intended_targets [\"1.21.40\"]\n");
    assert_eq!(
        found.iter().map(|(code, _)| *code).collect::<Vec<_>>(),
        ["W_INTENDED_TARGET_UNSUPPORTED"],
    );
}

#[test]
fn an_unbuildable_version_below_the_floor_is_not_also_a_cap() {
    assert_eq!(
        codes("@requires version>=1.21\n@intended_targets [\"1.19\"]\n"),
        ["W_INTENDED_TARGET_UNSUPPORTED"],
    );
}

#[test]
fn a_capped_version_beside_an_unbuildable_one_is_two_findings() {
    assert_eq!(
        codes("@requires version>=1.21\n@intended_targets [\"1.20.4\",\"1.19\"]\n"),
        ["E_INTENDED_TARGET_CAP", "W_INTENDED_TARGET_UNSUPPORTED"],
    );
}

#[test]
fn an_unbuildable_name_does_not_demote_the_cap() {
    let capped = "@requires version>=1.21\n@intended_targets [\"1.20.4\"]\n";
    let with_a_name_nothing_builds =
        "@requires version>=1.21\n@intended_targets [\"1.20.4\",\"1.19\",\"1.21.40\"]\n";
    assert_eq!(codes(capped)[0], "E_INTENDED_TARGET_CAP");
    assert_eq!(
        codes(with_a_name_nothing_builds)[0],
        "E_INTENDED_TARGET_CAP",
        "two unbuildable names beside one capped version leave the cap \
         exactly as far-reaching as it was",
    );
}

#[test]
fn a_buildable_version_above_the_floor_keeps_the_finding_a_warning() {
    assert_eq!(
        codes("@requires version>=1.21\n@intended_targets [\"1.20.4\",\"1.21.4\",\"1.19\"]\n"),
        ["W_INTENDED_TARGET_CAP", "W_INTENDED_TARGET_UNSUPPORTED"],
    );
}

// -- the edges ------------------------------------------------------------

#[test]
fn an_empty_list_is_not_a_contradiction() {
    assert_eq!(
        codes("@requires version>=1.21\n@intended_targets []\n"),
        [] as [&str; 0]
    );
}

/// Such a floor is its own `E_REQUIRES_UNORDERABLE`, raised where a target is pinned.
#[test]
fn a_floor_this_table_cannot_place_refuses_no_intended_target() {
    assert_eq!(
        codes("@requires version>=1.21.40\n@intended_targets [\"1.21\"]\n"),
        [] as [&str; 0]
    );
}

/// `version>=1.21.4` falls between two Bedrock rows, so its repair is on its own line.
#[test]
fn a_floor_this_table_cannot_place_takes_no_version_off_the_offered_list() {
    for (intended, code, primary) in [
        (
            "[\"1.21.40\"]",
            "E_INTENDED_TARGET_CAP",
            "`@intended_targets` names no bedrock version this file can be built for: 1.21.40 is \
             below a version floor the file declares",
        ),
        (
            "[\"1.21.40\",\"1.21.60\"]",
            "W_INTENDED_TARGET_CAP",
            "`@intended_targets` names 1.21.40, below a version floor the file declares, so no \
             bedrock build can be made for it",
        ),
    ] {
        let source = format!(
            "@requires version>=1.21.4\n@requires version>=1.21.50\n\
             @intended_targets {intended}\n{BUILD}"
        );
        let found = weighed_for_bedrock(&source);
        let header = format!("@intended_targets {intended}");
        assert_eq!(
            rendered(&source, &found),
            [(
                code,
                header.as_str(),
                primary,
                vec![
                    (
                        Some("@requires version>=1.21.50"),
                        "1.21.40 is below `version>=1.21.50`, which this file declares",
                    ),
                    (None, "valid bedrock targets: 1.21.60"),
                    (
                        None,
                        "fix: name a version at or above the floor in `@intended_targets`, or \
                         lower the `@requires` floor",
                    ),
                ],
            )],
        );
    }
}

#[test]
fn a_floor_this_table_cannot_place_leaves_the_others_to_refuse_every_target() {
    let source = format!(
        "@requires version>=1.21.4\n@requires version>=1.21.70\n\
         @intended_targets [\"1.21.40\"]\n{BUILD}"
    );
    let found = weighed_for_bedrock(&source);
    assert_eq!(
        rendered(&source, &found),
        [(
            "E_INTENDED_TARGET_CAP",
            "@intended_targets [\"1.21.40\"]",
            "`@intended_targets` names no bedrock version this file can be built for: 1.21.40 is \
             below a version floor the file declares",
            vec![
                (
                    Some("@requires version>=1.21.70"),
                    "1.21.40 is below `version>=1.21.70`, which this file declares",
                ),
                (
                    None,
                    "no bedrock target satisfies the floors this file declares: bedrock builds \
                     against 1.21.0, 1.21.40, 1.21.60",
                ),
                (
                    None,
                    "fix: name a version at or above the floor in `@intended_targets`, or lower \
                     the `@requires` floor",
                ),
            ],
        )],
    );
}

#[test]
fn a_floor_scoped_to_the_other_edition_is_inert() {
    assert_eq!(
        codes("@requires bedrock version>=1.21.60\n@intended_targets [\"1.20.4\"]\n"),
        [] as [&str; 0]
    );
}

#[test]
fn a_label_spelled_with_trailing_zeros_finds_its_row() {
    assert_eq!(
        codes("@requires version>=1.21\n@intended_targets [\"1.21.0\"]\n"),
        [] as [&str; 0]
    );
}

#[test]
fn each_edition_answers_for_itself() {
    let module = parse(&format!("@intended_targets [\"1.20.4\"]\n{BUILD}")).expect("parse");
    assert!(
        weigh_intended_targets(&module, Edition::Java, &java_order(), &java_targetable())
            .is_empty(),
        "1.20.4 is an ordinary Java target",
    );
    assert_eq!(
        weigh_intended_targets(
            &module,
            Edition::Bedrock,
            &bedrock_order(),
            &bedrock_targetable()
        )
        .iter()
        .map(|d| d.code.as_str())
        .collect::<Vec<_>>(),
        ["W_INTENDED_TARGET_UNSUPPORTED"],
    );
}

fn order_of(edition: Edition) -> VersionOrder {
    match edition {
        Edition::Java => java_order(),
        Edition::Bedrock => bedrock_order(),
    }
}

fn targetable_of(edition: Edition) -> Vec<String> {
    match edition {
        Edition::Java => java_targetable(),
        Edition::Bedrock => bedrock_targetable(),
    }
}

const TABLES: VersionTables<'static> = VersionTables {
    order_of: &order_of,
    targetable_of: &targetable_of,
};

/// Each finding of `headers` weighed in both editions, as its code, the text it points at and the
/// edition its payload names.
fn weighed_in_both(headers: &str) -> Vec<(&'static str, String, String)> {
    let source = format!("{headers}{BUILD}");
    let module = parse(&source).expect("the fixtures all parse");
    intended_target_findings(&module, &[Edition::Java, Edition::Bedrock], &TABLES)
        .iter()
        .map(|d| {
            let data = serde_json::to_value(&d.data).expect("serialises");
            let edition = data["edition"].as_str().expect("an edition").to_owned();
            (d.code.as_str(), slice(&source, d).to_owned(), edition)
        })
        .collect()
}

#[test]
fn a_header_both_editions_cap_alike_is_reported_once() {
    let headers = "@requires java version>=1.21.4\n@requires bedrock version>=1.21.60\n\
                   @intended_targets [\"1.21\",\"1.21.40\"]\n";
    assert_eq!(
        weighed_in_both(headers),
        [(
            "E_INTENDED_TARGET_CAP",
            "@intended_targets [\"1.21\",\"1.21.40\"]".to_owned(),
            "java".to_owned(),
        )],
    );
}

#[test]
fn one_edition_s_cap_wins_over_the_other_s_partial_answer() {
    let headers = "@requires java version>=1.21\n@requires bedrock version>=1.21.60\n\
                   @intended_targets [\"1.20.4\",\"1.21.4\",\"1.21.40\"]\n";
    assert_eq!(
        weighed_in_both(headers),
        [(
            "E_INTENDED_TARGET_CAP",
            "@intended_targets [\"1.20.4\",\"1.21.4\",\"1.21.40\"]".to_owned(),
            "bedrock".to_owned(),
        )],
    );
}

#[test]
fn a_version_one_edition_does_not_build_waits_for_a_single_edition() {
    assert_eq!(weighed_in_both("@intended_targets [\"1.20.4\"]\n"), []);
    let module = parse(&format!("@intended_targets [\"1.20.4\"]\n{BUILD}")).expect("parses");
    assert_eq!(
        intended_target_findings(&module, &[Edition::Bedrock], &TABLES)
            .iter()
            .map(|d| d.code.as_str())
            .collect::<Vec<_>>(),
        ["W_INTENDED_TARGET_UNSUPPORTED"],
    );
}

#[test]
fn a_source_without_the_header_reads_no_version_table() {
    let module = parse(BUILD).expect("parses");
    let tables = VersionTables {
        order_of: &|_| panic!("no header to weigh"),
        targetable_of: &|_| panic!("no header to weigh"),
    };
    assert_eq!(
        intended_target_findings(&module, &[Edition::Java, Edition::Bedrock], &tables),
        [],
    );
}

/// `cairn check --edition java` on `source`: each finding's code and the text it points at.
fn checked_for_java(source: &str) -> Vec<(&'static str, &str)> {
    let module = parse(source).expect("parses");
    let ir = lower(&module);
    let vocabulary = Vocabulary::of(&[]);
    let asked = [Edition::Java];
    check_with_intended_targets(
        &module,
        &ir,
        Some(Edition::Java),
        &asked,
        &TABLES,
        &vocabulary,
    )
    .iter()
    .map(|d| (d.code.as_str(), slice(source, d)))
    .collect()
}

/// `spec/lint` "Duplicates": the first `@intended_targets` is the one read.
#[test]
fn a_repeated_header_earns_the_duplicate_finding_alone() {
    let source = format!(
        "@requires version>=1.21\n@intended_targets [\"1.21.4\"]\n\
         @intended_targets [\"1.20.4\"]\n@intended_targets [\"1.19\"]\n{BUILD}"
    );
    assert_eq!(
        checked_for_java(&source),
        [
            ("E_DUPLICATE_HEADER", "@intended_targets [\"1.20.4\"]"),
            ("E_DUPLICATE_HEADER", "@intended_targets [\"1.19\"]"),
        ],
    );
}

/// `spec/lint` "Duplicates": an empty first `@intended_targets` is still the one read.
#[test]
fn an_empty_first_header_is_the_one_read() {
    let source = format!(
        "@requires version>=1.21.4\n@intended_targets []\n@intended_targets [\"1.20.4\"]\n{BUILD}"
    );
    assert_eq!(
        checked_for_java(&source),
        [("E_DUPLICATE_HEADER", "@intended_targets [\"1.20.4\"]")],
    );
}

#[test]
fn the_findings_are_merged_into_check_s_by_span() {
    let source = "@cairn 2026.7\n@cairn 2026.7\n@requires version>=1.21.4\n\
                  @intended_targets [\"1.20.4\"]\n\
                  theme t:\n  slot wall -> @oak_planks\n\n\
                  struct hut size=5x5 size=5x5\n  walls mat_slot=wall height=3\n";
    assert_eq!(
        checked_for_java(source),
        [
            ("E_DUPLICATE_HEADER", "@cairn 2026.7"),
            ("E_INTENDED_TARGET_CAP", "@intended_targets [\"1.20.4\"]"),
            ("E_DUPLICATE_SIZE", "size=5x5"),
        ],
    );
}

#[test]
fn a_label_is_quoted_with_what_would_not_read_as_itself_escaped() {
    let module = parse(&format!(
        "@intended_targets [\"1.21.4\u{2028}x\", \"1.20\u{1b}[2J\"]\n{BUILD}"
    ))
    .expect("parses");
    let found = weigh_intended_targets(&module, Edition::Java, &java_order(), &java_targetable());
    let [found] = found.as_slice() else {
        panic!("one finding, not {found:#?}");
    };
    let notes: Vec<&str> = found.notes.iter().map(|n| n.message.as_str()).collect();
    assert_eq!(
        found.primary,
        "`@intended_targets` names 1.21.4\\u{2028}x, 1.20\\u{1b}[2J, which no java target builds",
    );
    assert_eq!(
        notes[..2],
        [
            "`1.21.4\\u{2028}x` names no java release",
            "`1.20\\u{1b}[2J` names no java release",
        ],
    );
}

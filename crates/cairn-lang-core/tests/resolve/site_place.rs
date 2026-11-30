//! A site's `place` rows name a def, a theme and the row each is placed beside, and each finding
//! about one points at its value (`spec/lint` "Sites and placements").

use cairn_lang_core::check::DiagnosticCode;
use cairn_lang_core::resolve::resolve;
use cairn_lang_core::{Edition, IntentModule, lower, parse};

fn ir(source: &str) -> IntentModule {
    lower(&parse(source).expect("parse"))
}

/// A note as the text it points at, when it points at any, and its message.
type Note<'a> = (Option<&'a str>, String);

/// Each finding of `source` resolved for `edition`, as its code, the text it points at, its
/// primary and its notes.
fn found(
    source: &str,
    edition: Option<Edition>,
) -> Vec<(DiagnosticCode, &str, String, Vec<Note<'_>>)> {
    resolve(&ir(source), edition)
        .diagnostics
        .into_iter()
        .map(|d| {
            let notes = d
                .notes
                .into_iter()
                .map(|n| (n.span.map(|span| &source[span]), n.message))
                .collect();
            (d.code, &source[d.span.clone()], d.primary, notes)
        })
        .collect()
}

/// A site `v` of `rows` placing def `d` under theme `t`.
fn site(rows: &[&str]) -> String {
    let mut source = "theme t:\n  slot f -> @stone\n\ndef d size=3x3:\n  floor mat_slot=f\n\n\
                      site v:\n"
        .to_owned();
    for row in rows {
        source.push_str("  ");
        source.push_str(row);
        source.push('\n');
    }
    source
}

#[test]
fn a_reference_to_a_row_further_down_is_noted_at_that_row() {
    let later = "place id=tower use=d theme=t east_of=anchor";
    let source = site(&[
        "place id=anchor use=d theme=t at=origin",
        "place id=shed use=d theme=t east_of=tower",
        later,
        "place id=barn use=d theme=t north_of=tower",
    ]);
    assert_eq!(
        found(&source, None),
        [(
            DiagnosticCode::UnresolvedPlaceRef,
            "tower",
            "`east_of=tower` in site `v` does not name a prior place id".to_owned(),
            vec![(
                Some(later),
                "`tower` is declared here, below the row whose `east_of=` names it: a row is \
                 placed only beside one above it, so move this row above that one"
                    .to_owned(),
            )],
        )],
    );
}

#[test]
fn a_reference_no_row_further_down_declares_carries_only_the_nearest_match() {
    let source = site(&[
        "place id=anchor use=d theme=t at=origin",
        "place id=shed use=d theme=t east_of=ancher",
        "place id=barn use=d theme=t north_of=xyzxyz",
        "place id=mill use=d theme=t east_of=mill",
    ]);
    assert_eq!(
        found(&source, None),
        [
            (
                DiagnosticCode::UnresolvedPlaceRef,
                "ancher",
                "`east_of=ancher` in site `v` does not name a prior place id".to_owned(),
                vec![(None, "did you mean `anchor`?".to_owned())],
            ),
            (
                DiagnosticCode::UnresolvedPlaceRef,
                "xyzxyz",
                "`north_of=xyzxyz` in site `v` does not name a prior place id".to_owned(),
                vec![],
            ),
            (
                DiagnosticCode::UnresolvedPlaceRef,
                "mill",
                "`east_of=mill` in site `v` does not name a prior place id".to_owned(),
                vec![],
            ),
        ],
    );
}

#[test]
fn a_use_or_theme_naming_nothing_is_unresolved_at_its_value() {
    let source = site(&[
        "place id=a use=d at=origin theme=t",
        "place id=b use=d east_of=a theme=zzzzzz",
        "place id=c use=qqqqqq east_of=a theme=t",
    ]);
    assert_eq!(
        found(&source, None),
        [
            (
                DiagnosticCode::UnresolvedThemeRef,
                "zzzzzz",
                "`theme=zzzzzz` is not a declared theme".to_owned(),
                vec![],
            ),
            (
                DiagnosticCode::UnresolvedPlaceRef,
                "qqqqqq",
                "`use=qqqqqq` references an unknown def".to_owned(),
                vec![],
            ),
        ],
    );
}

#[test]
fn a_theme_a_pin_rebinds_is_noticed_at_its_value() {
    let source = site(&["place id=a use=d theme=t_java at=origin"]);
    let rebound: Vec<(DiagnosticCode, &str)> = found(&source, Some(Edition::Java))
        .into_iter()
        .map(|(code, at, _, _)| (code, at))
        .collect();
    assert_eq!(rebound, [(DiagnosticCode::ThemeVariantRebound, "t_java")]);
}

#[test]
fn a_theme_with_no_variant_for_the_pin_is_refused_at_its_value() {
    let source = site(&["place id=a use=d theme=shop at=origin"]).replace(
        "\ndef d",
        "\ntheme shop_bedrock:\n  slot f -> @stone\n\ndef d",
    );
    let missing: Vec<(DiagnosticCode, &str)> = found(&source, Some(Edition::Java))
        .into_iter()
        .map(|(code, at, _, _)| (code, at))
        .collect();
    assert_eq!(missing, [(DiagnosticCode::ThemeVariantMissing, "shop")]);
}

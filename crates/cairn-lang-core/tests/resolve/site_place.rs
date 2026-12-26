//! A site's `place` rows name a def, a theme and the row each is placed beside, and each finding
//! about one points at its value (`spec/lint` "Sites and placements").

use cairn_lang_core::Edition;
use cairn_lang_core::check::DiagnosticCode;
use cairn_lang_core::resolve::resolve;

use crate::common::ir;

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

/// A module declaring theme `t` and def `d`, with site `v` holding `rows`.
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

/// The note a reference by `key=` to `target` carries at the row further down declaring it.
fn declared_below(key: &str, target: &str) -> String {
    format!(
        "`{target}` is declared here, below the row with `{key}={target}`: a row is placed only \
         beside one above it, so move this row above that one"
    )
}

/// The note a `connect` endpoint naming `target` carries at the row further down declaring it.
fn connect_declared_below(target: &str) -> String {
    format!(
        "`{target}` is declared here, below the `connect` row that names it: a `connect` joins \
         only places declared above it, so move the `connect` row below this one"
    )
}

#[test]
fn a_reference_to_a_row_further_down_is_noted_at_that_row_in_place_of_the_nearest_match() {
    let later = "place id=tower use=d theme=t east_of=towers";
    let source = site(&[
        "place id=towers use=d theme=t at=origin",
        "place id=shed use=d theme=t east_of=tower",
        "place id=barn use=d theme=t north_of=tower",
        later,
    ]);
    assert_eq!(
        found(&source, None),
        [
            (
                DiagnosticCode::UnresolvedPlaceRef,
                "tower",
                "`east_of=tower` in site `v` does not name a prior place id".to_owned(),
                vec![(Some(later), declared_below("east_of", "tower"))],
            ),
            (
                DiagnosticCode::UnresolvedPlaceRef,
                "tower",
                "`north_of=tower` in site `v` does not name a prior place id".to_owned(),
                vec![(Some(later), declared_below("north_of", "tower"))],
            ),
        ],
    );
}

#[test]
fn a_row_without_an_id_is_noted_at_the_row_further_down_as_well() {
    let row = "place use=d theme=t east_of=tower";
    let later = "place id=tower use=d theme=t at=origin";
    let source = site(&[row, later]);
    assert_eq!(
        found(&source, None),
        [
            (
                DiagnosticCode::IncompletePlace,
                row,
                "`place` in site `v` is missing `id=`, so no placement is built for it".to_owned(),
                vec![(
                    None,
                    "`id=` is the name every `east_of=` and `connect` refers to, and the name \
                     this placement's `.nbt` is written under — the compiler has no name to \
                     invent for it"
                        .to_owned(),
                )],
            ),
            (
                DiagnosticCode::UnresolvedPlaceRef,
                "tower",
                "`east_of=tower` in site `v` does not name a prior place id".to_owned(),
                vec![(Some(later), declared_below("east_of", "tower"))],
            ),
        ],
    );
}

#[test]
fn a_reference_to_a_row_refused_for_its_id_further_down_is_noted_at_that_row() {
    let later = "place id=\"sub/hut\" use=d theme=t east_of=anchor";
    let source = site(&[
        "place id=anchor use=d theme=t at=origin",
        "place id=b use=d theme=t east_of=\"sub/hut\"",
        later,
    ]);
    let found = found(&source, None);
    let codes: Vec<(DiagnosticCode, &str)> =
        found.iter().map(|(code, at, ..)| (*code, *at)).collect();
    assert_eq!(
        codes,
        [
            (DiagnosticCode::UnresolvedPlaceRef, "\"sub/hut\""),
            (DiagnosticCode::InvalidPlaceId, later),
        ],
    );
    assert_eq!(
        found[0].3,
        [(Some(later), declared_below("east_of", "sub/hut"))],
    );
}

#[test]
fn a_reference_no_row_further_down_declares_carries_only_the_nearest_match() {
    let source = site(&[
        "place id=anchor use=d theme=t at=origin",
        "place id=shed use=d theme=t east_of=ancher",
        "place id=barn use=d theme=t north_of=xyzxyz",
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
        ],
    );
}

#[test]
fn a_reference_closing_a_cycle_carries_only_the_nearest_match() {
    let source = site(&[
        "place id=anchor use=d theme=t at=origin",
        "place id=kiln use=d theme=t east_of=well",
        "place id=well use=d theme=t north_of=kiln",
        "place id=gate use=d theme=t east_of=yard",
        "place id=yard use=d theme=t east_of=pier",
        "place id=pier use=d theme=t north_of=gate",
        "place id=forge use=d theme=t east_of=forge",
        "place id=forge use=d theme=t at=origin",
    ]);
    let unresolved = |target: &'static str| {
        (
            DiagnosticCode::UnresolvedPlaceRef,
            target,
            format!("`east_of={target}` in site `v` does not name a prior place id"),
            Vec::new(),
        )
    };
    assert_eq!(
        found(&source, None),
        [
            unresolved("well"),
            unresolved("yard"),
            unresolved("pier"),
            unresolved("forge"),
            (
                DiagnosticCode::DuplicatePlaceId,
                "place id=forge use=d theme=t at=origin",
                "duplicate `id=forge` in site `v`".to_owned(),
                vec![(
                    Some("place id=forge use=d theme=t east_of=forge"),
                    "first declared here".to_owned(),
                )],
            ),
        ],
    );
}

#[test]
fn a_cycle_further_on_leaves_the_note_on_a_row_outside_it() {
    let later = "place id=kiln use=d theme=t east_of=well";
    let source = site(&[
        "place id=anchor use=d theme=t at=origin",
        "place id=shed use=d theme=t east_of=kiln",
        later,
        "place id=well use=d theme=t north_of=kiln",
    ]);
    assert_eq!(
        found(&source, None),
        [
            (
                DiagnosticCode::UnresolvedPlaceRef,
                "kiln",
                "`east_of=kiln` in site `v` does not name a prior place id".to_owned(),
                vec![(Some(later), declared_below("east_of", "kiln"))],
            ),
            (
                DiagnosticCode::UnresolvedPlaceRef,
                "well",
                "`east_of=well` in site `v` does not name a prior place id".to_owned(),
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
fn a_row_whose_use_and_theme_both_name_nothing_is_told_both() {
    let source = site(&[
        "place id=a use=qqqqqq theme=zzzzzz at=origin",
        "place id=b use=d theme=t east_of=a",
    ]);
    let told: Vec<(DiagnosticCode, &str)> = found(&source, None)
        .into_iter()
        .map(|(code, at, _, _)| (code, at))
        .collect();
    assert_eq!(
        told,
        [
            (DiagnosticCode::UnresolvedPlaceRef, "qqqqqq"),
            (DiagnosticCode::UnresolvedThemeRef, "zzzzzz"),
        ],
    );
}

#[test]
fn a_rows_theme_is_judged_whatever_its_use_holds() {
    let told = |row: &str, edition| {
        let source = site(&["place id=z use=d theme=t at=origin", row]).replace(
            "\ndef d",
            "\ntheme shop_bedrock:\n  slot f -> @stone\n\ndef d",
        );
        found(&source, edition)
            .into_iter()
            .map(|(code, at, _, _)| (code, at.to_owned()))
            .collect::<Vec<_>>()
    };
    let java = Some(Edition::Java);
    let unknown_def = (DiagnosticCode::UnresolvedPlaceRef, "qqqqqq".to_owned());
    let unknown_theme = (DiagnosticCode::UnresolvedThemeRef, "zzzzzz".to_owned());

    let incomplete = "place id=a theme=zzzzzz east_of=z";
    assert_eq!(
        told(incomplete, None),
        [
            (DiagnosticCode::IncompletePlace, incomplete.to_owned()),
            unknown_theme.clone(),
        ],
    );
    // `check` reports the value of the wrong type.
    assert_eq!(
        told("place id=a use=3 theme=zzzzzz east_of=z", None),
        [unknown_theme],
    );
    assert_eq!(
        told("place id=a use=qqqqqq theme=shop east_of=z", java),
        [
            unknown_def.clone(),
            (DiagnosticCode::ThemeVariantMissing, "shop".to_owned()),
        ],
    );
    // The row builds nothing, so no variant is bound in place of the one it names.
    assert_eq!(
        told("place id=a use=qqqqqq theme=t_java east_of=z", java),
        [unknown_def],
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

/// A finding as [`found`] gives it, every text owned.
type OwnedFinding = (
    DiagnosticCode,
    String,
    String,
    Vec<(Option<String>, String)>,
);

/// The note `E_INVALID_PLACE_ID` carries on a forbidden character.
const FORBIDDEN_CHAR_ADVICE: &str = "a place id becomes part of the `site::<site>::<place>` scope \
    key and the stem of the artifact file written into `--out`, so it must be non-empty and free \
    of `.`, `:`, `/`, `\\`, `*`, `|`, `?`, `<`, `>`, `\"`, whitespace, control characters, and \
    format characters; rename it with letters, digits, and `_` (`home1`, `north_tower`)";

/// `E_INVALID_PLACE_ID` at `row`, whose id a message writes as `shown`, for holding `ch`.
fn refused_for(row: &str, shown: &str, ch: &str) -> OwnedFinding {
    (
        DiagnosticCode::InvalidPlaceId,
        row.to_owned(),
        format!("`place id={shown}` in site `v` is not a usable id: it contains `{ch}`"),
        vec![(None, FORBIDDEN_CHAR_ADVICE.to_owned())],
    )
}

/// [`found`] with every text owned, to compare against rows built at run time.
fn found_owned(source: &str) -> Vec<OwnedFinding> {
    found(source, None)
        .into_iter()
        .map(|(code, at, primary, notes)| {
            let notes = notes
                .into_iter()
                .map(|(at, message)| (at.map(str::to_owned), message))
                .collect();
            (code, at.to_owned(), primary, notes)
        })
        .collect()
}

#[test]
fn an_id_holding_a_format_character_is_refused_and_quoted_escaped() {
    for (id, ch) in [("ev\u{202e}il", "\\u{202e}"), ("ev\u{200b}il", "\\u{200b}")] {
        let row = format!("place id=\"{id}\" use=d theme=t at=origin");
        assert_eq!(
            found_owned(&site(&[&row])),
            [refused_for(&row, &format!("ev{ch}il"), ch)],
        );
    }
}

#[test]
fn a_reference_to_an_id_holding_a_format_character_quotes_it_escaped() {
    let refused = "place id=\"ev\u{202e}il\" use=d theme=t at=origin";
    let deferred = found_owned(&site(&[
        refused,
        "place id=b use=d theme=t east_of=\"ev\u{202e}il\"",
    ]));
    assert_eq!(
        deferred,
        [
            refused_for(refused, "ev\\u{202e}il", "\\u{202e}"),
            (
                DiagnosticCode::DeferredPlace,
                "\"ev\u{202e}il\"".to_owned(),
                "`east_of=ev\\u{202e}il` in site `v` names a `place` row refused for its id, so \
                 this row is not placed"
                    .to_owned(),
                vec![(
                    Some(refused.to_owned()),
                    "that row carries its own diagnostic saying what is wrong with its id; \
                     renaming it, and this reference with it, places this row too"
                        .to_owned(),
                )],
            ),
        ],
    );
    let unresolved = found_owned(&site(&[
        "place id=home use=d theme=t at=origin",
        "place id=c use=d theme=t east_of=\"zz\u{200b}q\"",
    ]));
    assert_eq!(
        unresolved,
        [(
            DiagnosticCode::UnresolvedPlaceRef,
            "\"zz\u{200b}q\"".to_owned(),
            "`east_of=zz\\u{200b}q` in site `v` does not name a prior place id".to_owned(),
            vec![],
        )],
    );
    let below = found_owned(&site(&[
        "place id=home use=d theme=t at=origin",
        "place id=b use=d theme=t north_of=\"ev\u{202e}il\"",
        refused,
    ]));
    assert_eq!(
        below,
        [
            (
                DiagnosticCode::UnresolvedPlaceRef,
                "\"ev\u{202e}il\"".to_owned(),
                "`north_of=ev\\u{202e}il` in site `v` does not name a prior place id".to_owned(),
                vec![(
                    Some(refused.to_owned()),
                    declared_below("north_of", "ev\\u{202e}il")
                )],
            ),
            refused_for(refused, "ev\\u{202e}il", "\\u{202e}"),
        ],
    );
}

#[test]
fn a_row_whose_id_holds_a_format_character_is_named_escaped_when_incomplete_or_repeated() {
    let incomplete = "place id=\"ev\u{202e}il\" theme=t at=origin";
    let [missing_use, refused, _unused_def] =
        <[_; 3]>::try_from(found_owned(&site(&[incomplete]))).expect("three findings");
    assert_eq!(
        [missing_use, refused],
        [
            (
                DiagnosticCode::IncompletePlace,
                incomplete.to_owned(),
                "`place id=ev\\u{202e}il` in site `v` is missing `use=`, so no placement is \
                 built for it"
                    .to_owned(),
                vec![(
                    None,
                    "`use=DEF` names the `def` this placement instantiates".to_owned()
                )],
            ),
            refused_for(incomplete, "ev\\u{202e}il", "\\u{202e}"),
        ],
    );
    let row = "place id=\"ev\u{202e}il\" use=d theme=t at=origin";
    assert_eq!(
        found_owned(&site(&[row, row])),
        [
            refused_for(row, "ev\\u{202e}il", "\\u{202e}"),
            refused_for(row, "ev\\u{202e}il", "\\u{202e}"),
            (
                DiagnosticCode::DuplicatePlaceId,
                row.to_owned(),
                "duplicate `id=ev\\u{202e}il` in site `v`".to_owned(),
                vec![(Some(row.to_owned()), "first declared here".to_owned())],
            ),
        ],
    );
}

#[test]
fn a_connect_endpoint_naming_a_row_further_down_is_noted_at_that_row() {
    let later = "place id=b use=d theme=t east_of=a";
    let source = site(&[
        "place id=a use=d theme=t at=origin",
        "connect a.entry to b.entry path=@gravel",
        "connect c.entry to a.entry path=@gravel",
        later,
    ]);
    assert_eq!(
        found(&source, None),
        [
            (
                DiagnosticCode::UnresolvedPlaceRef,
                "b.entry",
                "the `to` endpoint `b.entry` does not name a prior place in this site".to_owned(),
                vec![(Some(later), connect_declared_below("b"))],
            ),
            (
                DiagnosticCode::UnresolvedPlaceRef,
                "c.entry",
                "the `from` endpoint `c.entry` does not name a prior place in this site".to_owned(),
                vec![(None, "did you mean `a`?".to_owned())],
            ),
        ],
    );
}

#[test]
fn a_connect_endpoint_naming_a_row_refused_for_its_id_further_down_is_noted_at_that_row() {
    let later = "place id=con use=d theme=t east_of=a";
    let source = site(&[
        "place id=a use=d theme=t at=origin",
        "connect a.entry to con.entry path=@gravel",
        later,
    ]);
    let found = found(&source, None);
    let codes: Vec<(DiagnosticCode, &str)> =
        found.iter().map(|(code, at, ..)| (*code, *at)).collect();
    assert_eq!(
        codes,
        [
            (DiagnosticCode::UnresolvedPlaceRef, "con.entry"),
            (DiagnosticCode::InvalidPlaceId, later),
        ],
    );
    assert_eq!(found[0].3, [(Some(later), connect_declared_below("con"))]);
}

#[test]
fn a_connect_whose_endpoints_both_name_rows_further_down_is_noted_at_each_row() {
    let first = "place id=a use=d theme=t at=origin";
    let second = "place id=b use=d theme=t east_of=a";
    let source = site(&["connect a.entry to b.entry path=@gravel", first, second]);
    assert_eq!(
        found(&source, None),
        [
            (
                DiagnosticCode::UnresolvedPlaceRef,
                "a.entry",
                "the `from` endpoint `a.entry` does not name a prior place in this site".to_owned(),
                vec![(Some(first), connect_declared_below("a"))],
            ),
            (
                DiagnosticCode::UnresolvedPlaceRef,
                "b.entry",
                "the `to` endpoint `b.entry` does not name a prior place in this site".to_owned(),
                vec![(Some(second), connect_declared_below("b"))],
            ),
        ],
    );
}

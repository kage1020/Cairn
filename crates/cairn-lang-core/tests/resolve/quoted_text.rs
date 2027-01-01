//! A finding that quotes an `id=` or another value, which a string literal may spell with a
//! character that would not read as itself, writes that character as its escape.

use cairn_lang_core::check::DiagnosticCode;
use cairn_lang_core::resolve::resolve;

use crate::common::ir;

/// A site of two `hut`s, whose def carries `members`, and the `connect` row `row`.
fn site(members: &str, row: &str) -> String {
    format!(
        "theme t:\n  slot floor -> @oak_planks\n  slot wall -> @stone_bricks\n\n\
         def hut size=5x5:\n  floor mat_slot=floor\n  walls mat_slot=wall height=3\n{members}\n\
         site s:\n  place id=a use=hut theme=t at=origin\n  \
         place id=b use=hut theme=t east_of=a gap=2\n  {row}\n"
    )
}

/// Each finding of `source` as its code, its primary and its notes.
fn found(source: &str) -> Vec<(DiagnosticCode, String, Vec<String>)> {
    resolve(&ir(source), None)
        .diagnostics
        .into_iter()
        .map(|d| {
            let notes = d.notes.into_iter().map(|n| n.message).collect();
            (d.code, d.primary, notes)
        })
        .collect()
}

#[test]
fn a_self_connect_offers_another_port_with_its_id_escaped() {
    let members =
        "  door id=d side=front at=center\n  door id=\"ev\u{202e}il\" side=back at=center\n";
    assert_eq!(
        found(&site(members, "connect a.d to a.d path=@gravel")),
        [(
            DiagnosticCode::SelfConnect,
            "`connect a.d to a.d` joins port `a.d` to itself".to_owned(),
            vec![
                "a walkway runs between two different ports: write another port of `def hut` \
                 (used by `place a`) at one end, such as `a.ev\\u{202e}il`, or a port of another \
                 `place` of site `s`"
                    .to_owned()
            ],
        )],
    );
}

#[test]
fn an_undeclared_port_suggests_a_port_with_its_id_escaped() {
    let members = "  door id=\"ev\u{202e}il\" side=back at=center\n";
    let refused = |place: &str| {
        (
            DiagnosticCode::UnresolvedPort,
            format!("port `evil` is not declared by `def hut` (used by `place {place}`)"),
            vec![
                format!("did you mean `{place}.ev\\u{{202e}}il`?"),
                "add `id=evil` to a `door` or `window` of `def hut` (e.g. `door id=evil ...`)"
                    .to_owned(),
            ],
        )
    };
    assert_eq!(
        found(&site(members, "connect a.evil to b.evil path=@gravel")),
        [refused("a"), refused("b")],
    );
}

#[test]
fn a_port_under_a_nested_level_names_that_level_with_its_id_escaped() {
    let members = "  door id=d side=front at=center\n  level y=0 id=outer\n    \
                   level y=1 id=\"in\u{200b}ner\"\n      door id=up side=back at=center\n";
    assert_eq!(
        found(&site(members, "connect a.up to b.d path=@gravel")),
        [(
            DiagnosticCode::UnresolvedPort,
            "port `up` of `def hut` (used by `place a`) is declared under `level id=in\\u{200b}ner`, \
             a `level` inside another, which builds nothing"
                .to_owned(),
            vec![
                "a port is a door or window in the body of `def hut` or directly under one of its \
                 `level`s: move the member out of the inner `level`"
                    .to_owned()
            ],
        )],
    );
}

#[test]
fn a_name_nothing_declares_is_quoted_with_what_would_not_read_as_itself_escaped() {
    let source = "theme t:\n  slot floor -> @oak_planks\n\n\
                  def hut size=5x5:\n  floor mat_slot=\"fl\u{1b}[8moor\"\n\n\
                  struct yard size=9x9\n  floor mat_slot=floor\n  \
                  place use=\"sh\u{202e}ed\" at=1,0,1\n\n\
                  site v:\n  place id=a use=\"sh\u{1b}[31med\" theme=t at=origin\n  \
                  place id=b use=hut theme=\"wi\u{202e}nter\" at=origin\n  \
                  place id=c use=hut theme=t east_of=a gap=2\n";
    let found = found(source);
    let primaries: Vec<(DiagnosticCode, &str)> = found
        .iter()
        .map(|(code, primary, _)| (*code, primary.as_str()))
        .collect();
    assert_eq!(
        primaries,
        [
            (
                DiagnosticCode::UnresolvedSlot,
                "`mat_slot=fl\\u{1b}[8moor` is not declared in theme `t`",
            ),
            (
                DiagnosticCode::UnresolvedPlaceRef,
                "`use=sh\\u{1b}[31med` references an unknown def",
            ),
            (
                DiagnosticCode::UnresolvedThemeRef,
                "`theme=wi\\u{202e}nter` is not a declared theme",
            ),
            (
                DiagnosticCode::UnresolvedPlaceRef,
                "`use=sh\\u{202e}ed` names no def of this file and none of the furniture library",
            ),
        ],
    );
    assert_eq!(
        found[0].2,
        [
            "expected one of: floor",
            "add `slot fl\\u{1b}[8moor -> @...` to theme `t` or correct the slot name",
        ],
    );
}

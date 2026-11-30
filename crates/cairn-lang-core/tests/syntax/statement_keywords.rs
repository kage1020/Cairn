//! A statement keyword's line parses as that statement in each body `StatementKeyword::stands_in`
//! places it in, and a `requires` floor nowhere else.

use cairn_lang_core::ast::{Item, ItemKind, Statement, StatementKeyword};
use cairn_lang_core::parse;

/// A file of one `kind` item whose body holds `line`, at its own level or under a `level`.
fn one_item(kind: ItemKind, line: &str, nested: bool) -> String {
    let header = match kind {
        ItemKind::Theme => "theme t:",
        ItemKind::Def => "def d size=3x3:",
        ItemKind::Site => "site v:",
        ItemKind::Struct => "struct s size=3x3",
    };
    if nested {
        format!("{header}\n  level y=1\n    {line}\n")
    } else {
        format!("{header}\n  {line}\n")
    }
}

/// The statement keyword of the one line the item's body holds, under its `level` when `nested`.
fn statement_of(item: &Item, nested: bool) -> Option<StatementKeyword> {
    let (Item::Struct { body, .. } | Item::Def { body, .. } | Item::Site { body, .. }) = item
    else {
        return None;
    };
    let line = match body.as_slice() {
        [Statement::Generic { children, .. }] if nested => children.first()?,
        [line] if !nested => line,
        _ => return None,
    };
    match line {
        Statement::Logic { .. } => Some(StatementKeyword::Logic),
        Statement::AssertLatency { .. } => Some(StatementKeyword::Assert),
        _ => None,
    }
}

#[test]
fn logic_and_assert_lines_parse_as_statements_wherever_they_stand() {
    for (statement, line) in [
        (StatementKeyword::Logic, "logic sig.b = not sig.a"),
        (
            StatementKeyword::Assert,
            "assert latency(sig.a -> sig.b) <= 4",
        ),
    ] {
        for kind in ItemKind::ALL {
            for nested in [false, true] {
                if !statement.stands_in(kind, nested) {
                    continue;
                }
                let source = one_item(kind, line, nested);
                let module = parse(&source).unwrap_or_else(|err| panic!("{source:?}: {err}"));
                assert_eq!(
                    statement_of(&module.items[0], nested),
                    Some(statement),
                    "for {source:?}"
                );
            }
        }
    }
}

#[test]
fn a_requires_line_is_a_floor_exactly_where_it_stands() {
    let mut floors = Vec::new();
    for kind in ItemKind::ALL {
        for nested in [false, true] {
            let source = one_item(kind, "requires version>=1.21", nested);
            let lifted = parse(&source).is_ok_and(|module| module.items[0].requires().len() == 1);
            floors.push((kind.keyword(), nested, lifted));
            assert_eq!(
                lifted,
                StatementKeyword::Requires.stands_in(kind, nested),
                "for {source:?}"
            );
        }
    }
    assert_eq!(
        floors,
        [
            ("theme", false, true),
            ("theme", true, false),
            ("def", false, true),
            ("def", true, false),
            ("site", false, false),
            ("site", true, false),
            ("struct", false, false),
            ("struct", true, false),
        ]
    );
}

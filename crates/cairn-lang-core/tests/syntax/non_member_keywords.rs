//! A `logic`, `assert` or `requires` line stands exactly where `NonMemberKeyword::stands_in`
//! places it: parsed as its statement, or lifted as the part's floor, and refused anywhere else.

use cairn_lang_core::DiagnosticCode;
use cairn_lang_core::ParseError;
use cairn_lang_core::ast::{BodyLevel, Item, ItemKind, NonMemberKeyword, Statement};
use cairn_lang_core::parse;

use crate::common::diagnose;

/// What became of the one line an item's body holds.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Outcome {
    /// Parsed as the keyword's statement where it stands, and not refused by `check`.
    Stands,
    /// Lifted onto the item as its floor.
    Lifted,
    /// Parsed, but not as the keyword's statement or floor.
    Unread,
    /// Parsed, then refused by `check` with this code.
    Checked(DiagnosticCode),
    /// Refused by the parser, with its message up to the first `: `.
    Refused(String),
}

/// A file of one `kind` item whose body holds `line` at `level`, or `None` where a theme has no
/// such level: its rules hold no lines, and it refuses a guard.
fn one_item(kind: ItemKind, level: BodyLevel, line: &str) -> Option<String> {
    let header = match kind {
        ItemKind::Theme => "theme t:",
        ItemKind::Def => "def d size=3x3:",
        ItemKind::Site => "site v:",
        ItemKind::Struct => "struct s size=3x3",
    };
    match (kind, level) {
        (_, BodyLevel::Own) => Some(format!("{header}\n  {line}\n")),
        (ItemKind::Theme, _) => None,
        (_, BodyLevel::UnderMember) => Some(format!("{header}\n  level y=1\n    {line}\n")),
        (_, BodyLevel::UnderGuard) => Some(format!("{header}\n  @edition java\n    {line}\n")),
    }
}

/// The one line the item's body holds at `level`.
fn line_at(item: &Item, level: BodyLevel) -> Option<&Statement> {
    let (Item::Struct { body, .. } | Item::Def { body, .. } | Item::Site { body, .. }) = item
    else {
        return None;
    };
    match (level, body.as_slice()) {
        (BodyLevel::Own, [line]) => Some(line),
        (BodyLevel::UnderMember, [Statement::Generic { children, .. }])
        | (BodyLevel::UnderGuard, [Statement::EditionGuard { children, .. }]) => children.first(),
        _ => None,
    }
}

/// What the parser and `check` make of `source`, whose line `is_read` recognises.
fn outcome(
    source: &str,
    level: BodyLevel,
    is_read: impl Fn(&Item, Option<&Statement>) -> Option<Outcome>,
) -> Outcome {
    let module = match parse(source) {
        Ok(module) => module,
        Err(ParseError::Syntax { message, .. }) => {
            let head = message.split_once(": ").map_or(&*message, |(head, _)| head);
            return Outcome::Refused(head.to_owned());
        }
        Err(other) => panic!("{source:?}: {other}"),
    };
    let item = &module.items[0];
    let Some(read) = is_read(item, line_at(item, level)) else {
        return Outcome::Unread;
    };
    let guarded = DiagnosticCode::SemanticInEditionGuard;
    if diagnose(source).iter().any(|found| found.code == guarded) {
        return Outcome::Checked(guarded);
    }
    read
}

/// Every cell `one_item` builds, with `keyword`'s outcome there, checked against `stands_in`.
fn table(
    keyword: NonMemberKeyword,
    line: &str,
    stood: &Outcome,
    is_read: impl Fn(&Item, Option<&Statement>) -> Option<Outcome>,
) -> Vec<(&'static str, BodyLevel, Outcome)> {
    let mut cells = Vec::new();
    for kind in ItemKind::ALL {
        for level in BodyLevel::ALL {
            let Some(source) = one_item(kind, level, line) else {
                continue;
            };
            let found = outcome(&source, level, &is_read);
            assert_eq!(
                found == *stood,
                keyword.stands_in(kind, level),
                "for {source:?}: {found:?}"
            );
            cells.push((kind.keyword(), level, found));
        }
    }
    cells
}

/// The table of a `logic` or `assert` line, read as a statement `is_statement` matches.
fn statement_table(
    keyword: NonMemberKeyword,
    line: &str,
    is_statement: fn(&Statement) -> bool,
) -> Vec<(&'static str, BodyLevel, Outcome)> {
    table(keyword, line, &Outcome::Stands, |_, read| {
        read.is_some_and(is_statement).then_some(Outcome::Stands)
    })
}

/// The table of a `logic` or `assert` line, whichever `keyword` it is.
fn statement_cells(keyword: NonMemberKeyword) -> Vec<(&'static str, BodyLevel, Outcome)> {
    let guarded = Outcome::Checked(DiagnosticCode::SemanticInEditionGuard);
    vec![
        (
            "theme",
            BodyLevel::Own,
            Outcome::Refused(format!(
                "expected `slot` or `<keyword>[..]`, got `{}`",
                keyword.keyword()
            )),
        ),
        ("def", BodyLevel::Own, Outcome::Stands),
        ("def", BodyLevel::UnderMember, Outcome::Stands),
        ("def", BodyLevel::UnderGuard, guarded.clone()),
        ("site", BodyLevel::Own, Outcome::Stands),
        ("site", BodyLevel::UnderMember, Outcome::Stands),
        ("site", BodyLevel::UnderGuard, guarded.clone()),
        ("struct", BodyLevel::Own, Outcome::Stands),
        ("struct", BodyLevel::UnderMember, Outcome::Stands),
        ("struct", BodyLevel::UnderGuard, guarded),
    ]
}

#[test]
fn a_logic_line_stands_in_every_body_but_a_theme_and_a_guard() {
    assert_eq!(
        statement_table(NonMemberKeyword::Logic, "logic sig.b = not sig.a", |line| {
            matches!(line, Statement::Logic { .. })
        }),
        statement_cells(NonMemberKeyword::Logic),
    );
}

#[test]
fn an_assert_line_stands_in_every_body_but_a_theme_and_a_guard() {
    assert_eq!(
        statement_table(
            NonMemberKeyword::Assert,
            "assert latency(sig.a -> sig.b) <= 4",
            |line| matches!(line, Statement::AssertLatency { .. }),
        ),
        statement_cells(NonMemberKeyword::Assert),
    );
}

#[test]
fn a_requires_line_is_a_floor_at_a_part_body_own_level_and_refused_elsewhere() {
    let refused = |head: &str| Outcome::Refused(head.to_owned());
    assert_eq!(
        table(
            NonMemberKeyword::Requires,
            "requires version>=1.21",
            &Outcome::Lifted,
            |item, _| (item.requires().len() == 1).then_some(Outcome::Lifted),
        ),
        [
            ("theme", BodyLevel::Own, Outcome::Lifted),
            ("def", BodyLevel::Own, Outcome::Lifted),
            (
                "def",
                BodyLevel::UnderMember,
                refused("a member may not declare `requires version>=X`"),
            ),
            (
                "def",
                BodyLevel::UnderGuard,
                refused("an `@edition` guard may not hold `requires version>=X`"),
            ),
            (
                "site",
                BodyLevel::Own,
                refused("a `struct` or a `site` may not declare `requires version>=X`"),
            ),
            (
                "site",
                BodyLevel::UnderMember,
                refused(
                    "a member may not declare `requires version>=X`, and neither may the \
                     `struct` or `site` it is in",
                ),
            ),
            (
                "site",
                BodyLevel::UnderGuard,
                refused(
                    "an `@edition` guard may not hold `requires version>=X`, and neither may \
                     the `struct` or `site` it is in",
                ),
            ),
            (
                "struct",
                BodyLevel::Own,
                refused("a `struct` or a `site` may not declare `requires version>=X`"),
            ),
            (
                "struct",
                BodyLevel::UnderMember,
                refused(
                    "a member may not declare `requires version>=X`, and neither may the \
                     `struct` or `site` it is in",
                ),
            ),
            (
                "struct",
                BodyLevel::UnderGuard,
                refused(
                    "an `@edition` guard may not hold `requires version>=X`, and neither may \
                     the `struct` or `site` it is in",
                ),
            ),
        ],
    );
}

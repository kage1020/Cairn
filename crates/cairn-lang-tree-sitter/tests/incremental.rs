//! Incremental reparses, against fresh parses of the same text.

use std::fmt::Write as _;

use tree_sitter::{InputEdit, Parser, Point, Tree};

/// Sources with a broken body line under a header, where a reparse reuses the header's subtree.
const MALFORMED: [&str; 2] = [
    "struct s size=3x3\n  room a:\n    floor b=c\n  door x=2\n",
    "struct s size=5x5\n  level y=0\n    room r:\n      window@front[0] y=2\n      floor a=1\n  door x=2\n",
];

/// Each kind of top-level line with no body, then the blank or comment lines after it.
const BODILESS: [&str; 5] = [
    "theme a\n\n",
    "def d size=2x2\n\n",
    "site p\n\n",
    "struct r size=2x2\n# c\n",
    "theme a\n# c\n\n  # d\n",
];

fn new_parser() -> Parser {
    let mut parser = Parser::new();
    parser
        .set_language(&cairn_lang_tree_sitter::LANGUAGE.into())
        .expect("load cairn language");
    parser
}

/// Every node of `tree` with its byte range, depth first, a `MISSING` node marked.
fn nodes(tree: &Tree) -> String {
    let mut out = String::new();
    let mut pending = vec![(tree.root_node(), 0)];
    while let Some((node, depth)) = pending.pop() {
        let missing = if node.is_missing() { " MISSING" } else { "" };
        writeln!(
            out,
            "{:depth$}{} {}..{}{missing}",
            "",
            node.kind(),
            node.start_byte(),
            node.end_byte(),
        )
        .expect("writing to a String");
        let mut cursor = node.walk();
        let children: Vec<_> = node.children(&mut cursor).collect();
        pending.extend(children.into_iter().rev().map(|child| (child, depth + 1)));
    }
    out
}

/// Where `byte` of `source` is, as the runtime counts rows, by `\n` alone.
fn point_at(source: &str, byte: usize) -> Point {
    let before = &source[..byte];
    let row_start = before.rfind('\n').map_or(0, |at| at + 1);
    Point {
        row: before.matches('\n').count(),
        column: byte - row_start,
    }
}

/// `edited` reparsed from `old`'s tree once `old[start..old_end]` became `edited[start..new_end]`,
/// when it differs from a fresh parse of `edited`.
fn mismatch(
    parser: &mut Parser,
    (old, old_tree): (&str, &Tree),
    edited: &str,
    (start, old_end, new_end): (usize, usize, usize),
) -> Option<String> {
    let mut reused = old_tree.clone();
    reused.edit(&InputEdit {
        start_byte: start,
        old_end_byte: old_end,
        new_end_byte: new_end,
        start_position: point_at(old, start),
        old_end_position: point_at(old, old_end),
        new_end_position: point_at(edited, new_end),
    });
    let reparsed = parser
        .parse(edited, Some(&reused))
        .expect("reparse produced no tree");
    let fresh = parser.parse(edited, None).expect("parse produced no tree");
    (nodes(&reparsed) != nodes(&fresh)).then(|| edited.to_owned())
}

/// `source` after each edit that inserts one character of `characters`, or deletes one, at or past
/// byte `from`, where a reparse differs from a fresh parse.
fn mismatches(parser: &mut Parser, source: &str, from: usize, characters: &[char]) -> Vec<String> {
    let tree = parser.parse(source, None).expect("parse produced no tree");
    let mut found = Vec::new();
    for at in from..=source.len() {
        for character in characters {
            let mut edited = source.to_owned();
            edited.insert(at, *character);
            let edit = (at, at, at + 1);
            found.extend(mismatch(parser, (source, &tree), &edited, edit));
        }
        if at < source.len() {
            let mut edited = source.to_owned();
            edited.remove(at);
            let edit = (at, at + 1, at);
            found.extend(mismatch(parser, (source, &tree), &edited, edit));
        }
    }
    found
}

#[test]
fn a_reparse_after_any_one_character_edit_matches_a_fresh_parse() {
    let mut characters: Vec<char> = (b' '..=b'~').map(char::from).collect();
    characters.extend(['\n', '\r', '\t']);
    let mut parser = new_parser();
    let mut found = Vec::new();
    for source in MALFORMED {
        let tree = parser.parse(source, None).expect("parse produced no tree");
        assert!(
            tree.root_node().has_error(),
            "the fixture is supposed to be malformed; it no longer is: {source:?}",
        );
        found.extend(mismatches(&mut parser, source, 0, &characters));
    }
    assert_eq!(found, Vec::<String>::new());
}

#[test]
fn a_reparse_around_a_declaration_without_a_body_matches_a_fresh_parse() {
    let below = BODILESS.map(|head| {
        let source = format!("{head}struct s size=3x3\n  floor a=1\n");
        (source, "  floor")
    });
    let above = (
        "struct s size=3x3\n  floor a=1\ntheme a\n# c\n".to_owned(),
        "struct",
    );
    let mut parser = new_parser();
    let mut found = Vec::new();
    for (source, first_edited) in below.into_iter().chain([above]) {
        for line_break in ["\n", "\r\n"] {
            let source = source.replace('\n', line_break);
            let tree = parser.parse(&source, None).expect("parse produced no tree");
            assert!(!tree.root_node().has_error(), "{source:?}");
            let from = source.rfind(first_edited).expect("in the fixture");
            let characters = ['a', '2', ' ', '\n', '#'];
            found.extend(mismatches(&mut parser, &source, from, &characters));
        }
    }
    assert_eq!(found, Vec::<String>::new());
}

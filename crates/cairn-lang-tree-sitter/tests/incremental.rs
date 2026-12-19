//! Incremental reparses, against fresh parses of the same text.

use std::fmt::Write as _;

use tree_sitter::{InputEdit, Parser, Point, Tree};

/// Sources with a broken body line under a header, where a reparse reuses the header's subtree.
const FIXTURES: [&str; 2] = [
    "struct s size=3x3\n  room a:\n    floor b=c\n  door x=2\n",
    "struct s size=5x5\n  level y=0\n    room r:\n      window@front[0] y=2\n      floor a=1\n  door x=2\n",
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

#[test]
fn a_reparse_after_any_one_character_edit_matches_a_fresh_parse() {
    let mut characters: Vec<char> = (b' '..=b'~').map(char::from).collect();
    characters.extend(['\n', '\r', '\t']);
    let mut parser = new_parser();
    let mut mismatches = Vec::new();
    for source in FIXTURES {
        let tree = parser.parse(source, None).expect("parse produced no tree");
        assert!(
            tree.root_node().has_error(),
            "the fixture is supposed to be malformed; it no longer is: {source:?}",
        );
        for at in 0..=source.len() {
            for character in &characters {
                let mut edited = source.to_owned();
                edited.insert(at, *character);
                let edit = (at, at, at + 1);
                mismatches.extend(mismatch(&mut parser, (source, &tree), &edited, edit));
            }
            if at < source.len() {
                let mut edited = source.to_owned();
                edited.remove(at);
                let edit = (at, at + 1, at);
                mismatches.extend(mismatch(&mut parser, (source, &tree), &edited, edit));
            }
        }
    }
    assert_eq!(mismatches, Vec::<String>::new());
}

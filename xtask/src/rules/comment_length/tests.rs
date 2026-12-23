use super::*;

#[test]
fn a_block_at_its_budget_passes_and_one_line_more_does_not() {
    let source = "// a\n// b\n// c\nfn f() {}\n// a\n// b\n// c\n// d\n";
    assert_eq!(problems(source), [(5, Problem::OverBudget(Kind::Line, 4))]);
}

#[test]
fn blank_lines_and_headings_are_not_prose() {
    let source = "/// a\n///\n/// # Errors\n///\n/// b\n/// c\n/// d\nfn f() {}\n";
    assert_eq!(problems(source), []);
}

#[test]
fn a_change_of_marker_starts_a_new_block() {
    let source = "//! a\n//! b\n/// a\n/// b\n/// c\n/// d\n// a\n// b\n// c\n";
    assert_eq!(problems(source), []);
}

#[test]
fn a_doc_runs_on_over_what_rustdoc_joins_it_across() {
    for between in [
        "",
        "#[inline]",
        "// why",
        "#[expect(\n    dead_code,\n    reason = \"a\"\n)]",
    ] {
        let source = format!("/// a\n/// b\n/// c\n{between}\n/// d\n/// e\nfn f() {{}}\n");
        assert_eq!(
            problems(&source),
            [(1, Problem::OverBudget(Kind::Item, 5))],
            "{between}"
        );
    }
    let header = format!("{}\n{}", "//! a\n".repeat(6), "//! b\n".repeat(5));
    assert_eq!(
        problems(&header),
        [(1, Problem::OverBudget(Kind::Module, 11))]
    );
}

#[test]
fn the_docs_of_two_items_and_two_plain_comments_are_counted_apart() {
    let docs = "/// a\n/// b\n/// c\n#[inline]\nfn f() {}\n\n/// a\n/// b\nfn g() {}\n";
    assert_eq!(problems(docs), []);
    let one_line = "/// a\n/// b\n/// c\n#[test] fn f() {}\n/// a\n/// b\nfn g() {}\n";
    assert_eq!(problems(one_line), []);
    assert_eq!(problems("// a\n// b\n\n// c\n// d\n"), []);
}

#[test]
fn four_slashes_are_a_plain_comment() {
    let source = "//// a\n//// b\n//// c\n//// d\n";
    assert_eq!(problems(source), [(1, Problem::OverBudget(Kind::Line, 4))]);
}

#[test]
fn a_trailing_comment_is_not_a_block() {
    let source = "let a = 1; // a\nlet b = 2; // b\nlet c = 3; // c\nlet d = 4; // d\n";
    assert_eq!(problems(source), []);
}

#[test]
fn a_block_comment_is_refused_however_short() {
    let source = "/**\n * One.\n */\nfn f() {}\n    /*! a */\n/* a */\n";
    assert_eq!(
        problems(source),
        [
            (1, Problem::Block(Kind::Item)),
            (5, Problem::Block(Kind::Module)),
            (6, Problem::Block(Kind::Line)),
        ]
    );
}

#[test]
fn three_stars_and_an_empty_block_are_plain_comments() {
    let source = "/*** a */\n/**/\n";
    assert_eq!(
        problems(source),
        [
            (1, Problem::Block(Kind::Line)),
            (2, Problem::Block(Kind::Line))
        ]
    );
}

#[test]
fn a_block_comment_ends_the_line_comments_above_it() {
    let source = "// a\n// b\n// c\n// d\n/* e */\n// f\n";
    assert_eq!(
        problems(source),
        [
            (1, Problem::OverBudget(Kind::Line, 4)),
            (5, Problem::Block(Kind::Line)),
        ]
    );
}

#[test]
fn a_block_comment_names_the_lines_to_write_it_as() {
    assert_eq!(
        Problem::Block(Kind::Item).message(),
        "this `/**` comment escapes the budgets, which count lines; write it as `///` lines, \
         within their budget of 4"
    );
}

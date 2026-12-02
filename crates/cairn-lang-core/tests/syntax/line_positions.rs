//! Every layer that names a `line:column` names the same one: the lexer and [`LineStarts`] agree,
//! and a `Newline` token sits on the line it ends.

use cairn_lang_core::check::LineStarts;
use cairn_lang_core::lex::{TokenKind, lex};
use cairn_lang_core::parse::parse;

use crate::pos;

/// `lf_source` with each line ending Cairn accepts.
fn renderings(lf_source: &str) -> [(&'static str, String); 3] {
    [
        ("LF", lf_source.to_owned()),
        ("CRLF", lf_source.replace('\n', "\r\n")),
        ("CR", lf_source.replace('\n', "\r")),
    ]
}

/// A header, a nested body, a dedent, comments and a blank line: the shapes that make the lexer
/// emit synthetic tokens.
const SAMPLE: &str = "\
struct keep size=9x7
  # a comment, 日本語
  level y=0 # é
    floor mat_slot=stone

  walls mat_slot=stone
struct hut size=3x3
";

// -- the `Newline` token --------------------------------------------------

#[test]
fn a_newline_token_spans_its_terminator() {
    for (source, expected) in [("a\nb\n", 1..2), ("a\r\nb\r\n", 1..3), ("a\rb\r", 1..2)] {
        let tokens = lex(source).expect("lex");
        let newline = tokens
            .iter()
            .find(|t| t.kind == TokenKind::Newline)
            .expect("a newline token");
        assert_eq!(newline.span, expected, "{source:?}");
    }
}

#[test]
fn a_newline_token_sits_at_the_end_of_the_line_it_ends() {
    for source in ["a\nb\n", "a\r\nb\r\n", "a\rb\r"] {
        let tokens = lex(source).expect("lex");
        let newline = tokens
            .iter()
            .find(|t| t.kind == TokenKind::Newline)
            .expect("a newline token");
        assert_eq!(
            (newline.position.line.get(), newline.position.col.get()),
            (1, 2),
            "{source:?}: the newline ends line 1, so it is at line 1",
        );
    }
}

#[test]
fn an_unterminated_last_line_still_ends_where_its_text_ends() {
    let tokens = lex("a\nbc").expect("lex");
    let last = tokens.last().expect("tokens");
    assert_eq!(last.kind, TokenKind::Newline);
    assert_eq!((last.position.line.get(), last.position.col.get()), (2, 3));
    assert_eq!(last.span, 4..4);
}

#[test]
fn a_newline_token_after_a_comment_counts_the_comment_in_characters() {
    for (source, col) in [
        ("floor # abc\n", 12),
        ("floor # é\n", 10),
        ("floor # 日本語\n", 12),
    ] {
        let tokens: Vec<_> = lex(source)
            .expect("lex")
            .into_iter()
            .map(|t| (t.kind, t.position))
            .collect();
        assert_eq!(
            tokens,
            [
                (TokenKind::Ident("floor".into()), pos(1, 1)),
                (TokenKind::Newline, pos(1, col)),
            ],
            "{source:?}",
        );
    }
}

#[test]
fn a_dedent_after_a_last_comment_line_counts_the_comment_in_characters() {
    let last = lex("struct s\n  floor x=1\n  # 日本語")
        .expect("lex")
        .pop()
        .expect("tokens");
    assert_eq!((last.kind, last.position), (TokenKind::Dedent, pos(3, 8)));
}

// -- the two layers agree -------------------------------------------------

/// `Indent` and `Dedent` span the leading whitespace, and `Newline` its terminator.
#[test]
fn every_token_position_is_the_position_of_its_span() {
    for (label, source) in renderings(SAMPLE) {
        let lines = LineStarts::new(&source);
        for token in lex(&source).expect("lex") {
            assert_eq!(
                token.position,
                lines.position(&source, token.span.start),
                "{label}: {:?} at byte {}",
                token.kind,
                token.span.start,
            );
        }
    }
}

/// A `\n`-only line counter gets this case wrong while looking right on every other input.
#[test]
fn a_lone_carriage_return_starts_a_line_in_both_layers() {
    let source = "ab\rcd $\n";
    let dollar = source.find('$').expect("fixture holds a `$`");
    let resolved = LineStarts::new(source).position(source, dollar);
    let lexed = lex(source).expect_err("`$` is not a token").position();
    assert_eq!(resolved, lexed);
    assert_eq!((resolved.line.get(), resolved.col.get()), (2, 4));
}

// -- what the author reads ------------------------------------------------

#[test]
fn a_trailing_newline_does_not_move_an_end_of_line_error() {
    let terminated = parse("def foo bar=\n").expect_err("`bar=` needs a value");
    let bare = parse("def foo bar=").expect_err("`bar=` needs a value");
    assert_eq!(terminated.position(), bare.position());
    let position = terminated.position();
    assert_eq!((position.line.get(), position.col.get()), (1, 13));
}

#[test]
fn an_end_of_line_error_after_a_comment_counts_the_comment_in_characters() {
    let error = parse("struct s size=3x3\n  window size= # 日本語日本語\n")
        .expect_err("`size=` needs a value");
    assert_eq!(
        error.to_string(),
        "2:24: unexpected end of line in value position"
    );
}

/// `lines::starts` counts the empty line after a final terminator; `lines::split` drops it.
#[test]
fn an_end_of_line_error_names_a_line_with_text_on_it() {
    for source in [
        "def foo bar=\n",
        "site s:\n  walls height=\n",
        "site s:\n  walls mat=[a, b\n",
    ] {
        let error = parse(source).expect_err("each source is incomplete");
        let reported = error.position().line.get() as usize;
        let lines = cairn_lang_core::lines::split(source).count();
        assert!(
            reported <= lines,
            "{source:?} has {lines} lines with text, error reported at line {reported}",
        );
        let offending = cairn_lang_core::lines::split(source)
            .nth(reported - 1)
            .expect("the reported line exists");
        assert_eq!(
            error.position().col.get() as usize,
            offending.chars().count() + 1,
            "{source:?} should point one past the end of {offending:?}",
        );
    }
}

#[test]
fn an_end_of_line_error_reports_the_same_place_for_every_line_ending() {
    let mut reported = Vec::new();
    for (label, source) in renderings("site s:\n  walls height=\n") {
        let error = parse(&source).expect_err("`height` needs a value");
        reported.push((label, error.position()));
    }
    let [(_, first), rest @ ..] = &reported[..] else {
        unreachable!("three renderings")
    };
    for (label, position) in rest {
        assert_eq!(position, first, "{label} disagrees with LF");
    }
    assert_eq!((first.line.get(), first.col.get()), (2, 16));
}

mod byte_order_mark {
    //! A byte-order mark shifts every layer's columns alike.

    use cairn_lang_core::check::LineStarts;
    use cairn_lang_core::lex::lex;

    const WITHOUT_BOM: &str = "struct s size=3x3 $\n";

    fn with_bom() -> String {
        format!("\u{feff}{WITHOUT_BOM}")
    }

    /// The lexer's own column for the stray character.
    fn lexer_column(source: &str) -> u32 {
        lex(source)
            .expect_err("the `$` is not a token")
            .position()
            .col
            .get()
    }

    /// The same character's column, resolved from a byte offset as a check diagnostic resolves one.
    fn span_column(source: &str) -> u32 {
        let offset = source.find('$').expect("fixture holds a `$`");
        LineStarts::new(source).position(source, offset).col.get()
    }

    #[test]
    fn the_lexer_and_span_positions_agree_about_a_byte_order_mark() {
        let bom = with_bom();
        assert_eq!(
            lexer_column(&bom),
            span_column(&bom),
            "a lexer error and a check diagnostic disagree about the same character",
        );
        assert_eq!(
            lexer_column(WITHOUT_BOM),
            span_column(WITHOUT_BOM),
            "they should already agree without a mark",
        );
    }

    #[test]
    fn a_byte_order_mark_costs_one_column_in_both() {
        let bom = with_bom();
        assert_eq!(lexer_column(&bom), lexer_column(WITHOUT_BOM) + 1);
        assert_eq!(span_column(&bom), span_column(WITHOUT_BOM) + 1);
    }
}

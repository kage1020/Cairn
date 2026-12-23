//! `@cairn`, `@requires` and a part's `requires` take raw text to end of line; anywhere else the
//! same text is refused with the error [`lex`] reports.

use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use cairn_lang_core::ast::{Header, Item, Module};
use cairn_lang_core::check::DiagnosticCode;
use cairn_lang_core::error::ParseError;
use cairn_lang_core::lex::lex;
use cairn_lang_core::{check, lower, parse};

use crate::common::{diagnose, positioned, primaries};
use crate::pos;

/// The body under every header fixture, so the header is the only variable.
const BODY: &str = "\ntheme t:\n  slot wall -> @stone\n";

/// The codes `check` reports for a source that has to parse.
fn codes(source: &str) -> Vec<DiagnosticCode> {
    let module = parse(source)
        .unwrap_or_else(|err| panic!("{source:?} should parse, got: {}", err.user_message()));
    let ir = lower(&module);
    check(&module, &ir, None)
        .into_iter()
        .map(|d| d.code)
        .collect()
}

/// Assert `parse` refuses `source` with exactly the error `lex` reports.
fn refused_as_lex_refuses(source: &str) {
    let lexed = lex(source).expect_err("the fixture holds something no token starts with");
    let parsed = parse(source).expect_err("the stretch is not in a raw value");
    assert!(
        matches!(parsed, ParseError::Lex(_)),
        "{source:?}: expected the lex error, got {parsed:?}",
    );
    assert_eq!(
        (parsed.position(), parsed.user_message()),
        (lexed.position(), lexed.user_message()),
        "{source:?}",
    );
}

#[test]
fn an_unlexable_cairn_value_is_a_warning_rather_than_a_refused_build() {
    for header in [
        "@cairn 2026.6+build\n",
        "@cairn 2026/06\n",
        "@cairn 2026.6 draft!\n",
        "@cairn 2026.6 \"draft\n",
        "@cairn 2x2y\n",
    ] {
        let source = format!("{header}{BODY}");
        assert!(lex(&source).is_err(), "{header:?} should still fail `lex`");
        assert_eq!(
            codes(&source),
            [DiagnosticCode::InvalidCairnVersion],
            "{header:?}",
        );
    }
}

#[test]
fn an_unlexable_requires_value_is_a_floor_that_declares_nothing() {
    for source in [
        format!("@requires version~=1.21\n{BODY}"),
        format!("@requires version>=1.21+x\n{BODY}"),
        "theme t:\n  requires version~=1.21\n  slot wall -> @stone\n".to_owned(),
        "def d size=2x2:\n  requires version~=1.21\n".to_owned(),
    ] {
        assert!(lex(&source).is_err(), "{source:?} should still fail `lex`");
        // The unused `def` has its own warning; the floor is the point.
        let found = codes(&source);
        assert_eq!(
            found
                .iter()
                .filter(|&&code| code == DiagnosticCode::InvalidRequires)
                .count(),
            1,
            "{source:?}: {found:?}",
        );
    }
}

#[test]
fn every_unlexable_raw_value_of_a_source_is_taken_whole() {
    let source = "@cairn 2026.6+build\n@requires version~=1.21\ntheme t:\n  requires \
                  version>=1.21+x\n  slot wall -> @stone\n";
    assert_eq!(
        codes(source),
        [
            DiagnosticCode::InvalidCairnVersion,
            DiagnosticCode::InvalidRequires,
            DiagnosticCode::InvalidRequires,
        ]
    );
}

/// A raw value is text, so a `{` after its `=` opens no compound the lexer could refuse.
#[test]
fn a_brace_after_an_equals_sign_in_a_raw_value_is_text() {
    for (header, raw) in [
        ("@requires feature={a:1}\n", "feature={a:1}"),
        ("@requires feature={a\n", "feature={a"),
        ("@requires feature={a:01} >=1.21\n", "feature={a:01} >=1.21"),
    ] {
        let module = parse(&format!("{header}{BODY}")).expect("a raw value takes any text");
        let Header::Requires { requirement, .. } = &module.headers[0] else {
            panic!("expected a `@requires` header, got {:?}", module.headers);
        };
        assert_eq!(requirement.as_str(), raw, "{header:?}");
    }
}

#[test]
fn a_comment_after_the_value_is_still_a_comment() {
    assert_eq!(codes(&format!("@cairn 2026.6 # $ ~\n{BODY}")), []);
}

#[test]
fn a_comment_behind_a_brace_that_never_closes_is_still_a_comment() {
    let floor = "3:3";
    for (source, value, expected) in [
        (
            "@cairn 2026.6 a={ # see\tnotes\nstruct s size=3x3\n  floor\n",
            "`@cairn 2026.6 a={` does not name",
            vec![
                ("W_INVALID_CAIRN_VERSION", "1:1"),
                ("E_MISSING_MATERIAL", floor),
            ],
        ),
        (
            "@cairn 2026.6 a={ # see notes\nstruct s size=3x3\n  floor\n",
            "`@cairn 2026.6 a={` does not name",
            vec![
                ("W_INVALID_CAIRN_VERSION", "1:1"),
                ("E_MISSING_MATERIAL", floor),
            ],
        ),
        (
            "@requires version>=1.21 x={a: # \tnote\nstruct s size=3x3\n  floor\n",
            "`x={a:` follows the version",
            vec![("E_INVALID_REQUIRES", "1:1"), ("E_MISSING_MATERIAL", floor)],
        ),
        (
            "def d size=3x3\n  requires version>=1.21 x={ # \tnote\n",
            "`x={` follows the version",
            vec![("W_UNUSED_DEF", "1:1"), ("E_INVALID_REQUIRES", "2:3")],
        ),
        // A quoted string holds a `#`, a refused escape before its end or not.
        (
            "@requires version>=1.21 x={a:'b\\q # c' # \tnote\nstruct s size=3x3\n",
            "`x={a:'b\\q # c'` follows the version",
            vec![("E_INVALID_REQUIRES", "1:1")],
        ),
    ] {
        let found = diagnose(source);
        assert_eq!(
            positioned(source, &found),
            expected
                .into_iter()
                .map(|(code, at)| (code, at.to_owned()))
                .collect::<Vec<_>>(),
            "{source:?}"
        );
        assert!(
            primaries(&found)
                .iter()
                .any(|primary| primary.contains(value)),
            "{source:?}: {found:?}"
        );
    }
}

/// An unterminated quote runs to end of line.
#[test]
fn a_comment_inside_an_unterminated_quote_is_part_of_the_value() {
    let source = format!("@cairn 2026.6 \"draft # note\n{BODY}");
    let module = parse(&source).expect("the quote is the value's to judge");
    let Header::Cairn { version, .. } = &module.headers[0] else {
        panic!("expected a `@cairn` header, got {:?}", module.headers);
    };
    assert_eq!(version.as_str(), "2026.6 \"draft # note");
    assert_eq!(codes(&source), [DiagnosticCode::InvalidCairnVersion]);
}

/// A closed quote is a token, as is a compound with the quoted strings it holds, so what they
/// hold is never stray.
#[test]
fn a_tab_inside_a_quote_is_part_of_the_value() {
    let source = format!("@cairn 2026.6 \"dr\taft\"\n{BODY}");
    let module = parse(&source).expect("the quote is the value's to judge");
    let Header::Cairn { version, .. } = &module.headers[0] else {
        panic!("expected a `@cairn` header, got {:?}", module.headers);
    };
    assert_eq!(version.as_str(), "2026.6 \"dr\taft\"");
    assert_eq!(codes(&source), [DiagnosticCode::InvalidCairnVersion]);

    for (header, raw) in [
        (
            "@requires version>=1.21 \"a\tb\"\n",
            "version>=1.21 \"a\tb\"",
        ),
        ("@requires feature={a:'\t'}\n", "feature={a:'\t'}"),
    ] {
        let source = format!("{header}{BODY}");
        let module = parse(&source).expect("the quote is the value's to judge");
        let Header::Requires { requirement, .. } = &module.headers[0] else {
            panic!("expected a `@requires` header, got {:?}", module.headers);
        };
        assert_eq!(requirement.as_str(), raw, "{header:?}");
        assert_eq!(
            codes(&source),
            [DiagnosticCode::InvalidRequires],
            "{header:?}"
        );
    }
}

#[test]
fn the_same_stretch_anywhere_else_is_refused() {
    for source in [
        // Whitespace other than a space.
        "@cairn 2026.6\tdraft\ntheme t:\n  slot wall -> @stone\n",
        "@cairn 2026.6 a\u{a0}b\ntheme t:\n  slot wall -> @stone\n",
        // A tab inside a stretch the lexer refused.
        "@cairn 2026.6 \"dr\taft\ntheme t:\n  slot wall -> @stone\n",
        // And after a closed quote.
        "@cairn 2026.6 \"draft\"\tx\ntheme t:\n  slot wall -> @stone\n",
        // And between closed quotes, which pair left to right.
        "@cairn 2026.6 \"a\"\t\"b\"\ntheme t:\n  slot wall -> @stone\n",
        // Not a raw value at all.
        "theme t:\n  slot wall -> @st$one\n",
        // `@intended_targets` re-reads its value as tokens.
        "@intended_targets [$]\ntheme t:\n  slot wall -> @stone\n",
        // An unknown directive is not judged by any pass.
        "@foo $\ntheme t:\n  slot wall -> @stone\n",
        // A `struct` reads no floors, so this `requires` is an ordinary member line.
        "struct s size=3x3\n  requires version~=1.21\n",
        // A stray ahead of an indentation failure is still the first error.
        "theme t:\n  slot $ -> @stone\n\tslot x -> @y\n",
        // And ahead of a parse error later in the file.
        "theme t:\n  slot $ -> @stone\n  slot x ->\n",
        // And behind one: the lex refusal is still the one reported.
        "theme t:\n  slot x ->\n  slot $ -> @stone\n",
    ] {
        refused_as_lex_refuses(source);
    }
}

#[test]
fn a_stray_after_a_taken_value_is_still_refused() {
    let source = "@cairn 2026.6+build\ntheme t:\n  slot wall -> @st$one\n";
    let err = parse(source).expect_err("`$` is in a material name");
    assert!(matches!(err, ParseError::Lex(_)), "{err:?}");
    assert_eq!(err.user_message(), "unexpected character `$` (U+0024)");
    assert_eq!(
        (err.position().line.get(), err.position().col.get()),
        (3, 19)
    );
}

#[test]
fn an_indentation_failure_after_a_taken_value_is_the_error_reported() {
    let source = "@cairn 2026.6+build\ntheme t:\n\tslot wall -> @stone\n";
    let err = parse(source).expect_err("a tab is not indentation");
    assert!(
        err.user_message().contains("tab character"),
        "{}",
        err.user_message(),
    );
    assert_eq!(err.position().line.get(), 3);
}

/// The parse error, as whether `lex` refused it and its `(line, column, message)`.
fn refusal(source: &str) -> (bool, (u32, u32, String)) {
    let err = parse(source).expect_err("the fixture does not parse");
    let at = err.position();
    (
        matches!(err, ParseError::Lex(_)),
        (at.line.get(), at.col.get(), err.user_message()),
    )
}

#[test]
fn a_parse_error_ahead_of_a_raw_value_is_the_error_reported() {
    for (source, expected) in [
        (
            "def d size=3x3\n  window size=\n  requires version~=1.21\n",
            (2, 15, "unexpected end of line in value position"),
        ),
        (
            "@intended_targets [oak]\n@requires version~=1.21\nstruct s size=3x3\n",
            (
                1,
                20,
                "@intended_targets expects a string such as `\"1.21.4\"`, got `oak`",
            ),
        ),
        (
            "@crain 2026.6\n@cairn 2026.6+build\nstruct s size=3x3\n",
            (1, 1, "unknown directive `@crain`"),
        ),
        (
            "theme t\n  slot a ->\n  requires version>=1.21+x\n",
            (2, 12, "unexpected end of line in value position"),
        ),
        // The `requires` line opens with an `Indent`, then with a `Dedent`.
        (
            "def d size=\n  requires version~=1.21\n",
            (1, 12, "unexpected end of line in value position"),
        ),
        (
            "def d size=3x3:\n  window size=\n    floor\n  requires version~=1.21\n",
            (2, 15, "unexpected end of line in value position"),
        ),
        (
            "def d size=3x3:\n  window size=\n  requires version~=1.21\n  requires \
             version>=1.21+x\n",
            (2, 15, "unexpected end of line in value position"),
        ),
    ] {
        let (line, col, message) = expected;
        assert_eq!(
            refusal(source),
            (false, (line, col, message.to_owned())),
            "{source:?}"
        );
    }
}

#[test]
fn a_stray_behind_a_parse_error_where_no_raw_value_stands_is_refused() {
    for source in [
        // On the line the parse failed on.
        "struct s size=3x3\n  requires version>=1.21+x\n",
        "site p:\n  requires version>=1.21+x\n",
        "struct s size=3x3\n  requires = ~\n",
        "requires version~=1.21\n",
        "theme t:\n  slot a -> @stone\n@cairn 2026.6+build\n",
        // On a later line: a `struct`, `site`, member, guard or top-level `requires`.
        "struct s size=3x3\n  window size=\n  requires version~=1.21\n",
        "site s\n  place x ->\n  requires version~=1.21\n",
        "def d size=2x2:\n  window size=\n  window size=1x1\n    requires version~=1.21\n",
        "def d size=2x2:\n  window size=\n  @edition java\n    requires version~=1.21\n",
        "theme t:\n  slot x ->\nrequires version~=1.21\n",
        // And a header after an item, or indented.
        "theme t:\n  slot x ->\n@cairn 2026.6+x\n",
        "def d size=3x3:\n  window size=\n@cairn 2026.6+build\n",
        "@crain 2026.6\n  @cairn 2026.6+build\n",
    ] {
        refused_as_lex_refuses(source);
    }
}

/// `lex` refuses each raw value's `~` first, so the expected refusal is written out.
#[test]
fn a_stray_past_a_raw_value_behind_a_parse_error_is_refused() {
    for (source, expected) in [
        (
            "theme t:\n  slot x ->\n  requires version~=1.21\n  slot $ -> @stone\n",
            (4, 8, "unexpected character `$` (U+0024)"),
        ),
        (
            "theme t:\n  slot x ->\n  requires version~=1.21\t\n",
            (3, 25, "unexpected character U+0009"),
        ),
        (
            "@crain 2026.6\n@cairn 2026.6~ \"dr\taft\n",
            (2, 16, "unterminated string literal"),
        ),
    ] {
        let (line, col, message) = expected;
        assert_eq!(
            refusal(source),
            (true, (line, col, message.to_owned())),
            "{source:?}"
        );
    }
}

/// How long a parse may run before its test fails.
const DEADLINE: Duration = Duration::from_secs(30);

/// `parse(source)` on a thread of its own, so a parse of `what` that runs past [`DEADLINE`] fails
/// the test.
fn parsed_in_time(what: &str, source: String) -> Result<Module, ParseError> {
    let (tx, rx) = mpsc::channel();
    let parsing = std::thread::spawn(move || {
        let _ = tx.send(parse(&source));
    });
    match rx.recv_timeout(DEADLINE) {
        Ok(parsed) => parsed,
        Err(RecvTimeoutError::Timeout) => panic!("{what} were not parsed within {DEADLINE:?}"),
        Err(RecvTimeoutError::Disconnected) => match parsing.join() {
            Err(payload) => std::panic::resume_unwind(payload),
            Ok(()) => panic!("the parsing thread ended without a result"),
        },
    }
}

/// Lines enough that a debug build's parse taking time quadratic in them runs past [`DEADLINE`]
/// several times over.
const LINES: usize = 400_000;

/// A `def` floor whose value the lexer cannot read.
const FLOOR: &str = "  requires version~=1.21\n";

#[test]
fn many_unlexable_floors_parse_in_less_than_quadratic_time() {
    let floors = FLOOR.repeat(LINES);
    let module =
        parsed_in_time("floors", format!("def d size=3x3:\n{floors}")).expect("each floor is raw");
    let [Item::Def { requires, .. }] = &module.items[..] else {
        panic!("expected one `def`, got {:?}", module.items);
    };
    assert_eq!(requires.len(), LINES);
}

#[test]
fn many_unlexable_headers_parse_in_less_than_quadratic_time() {
    let headers = "@requires version~=1.21\n".repeat(LINES);
    let module = parsed_in_time("headers", format!("{headers}struct s size=3x3\n"))
        .expect("each header is raw");
    assert_eq!(module.headers.len(), LINES);
}

#[test]
fn many_unlexable_floors_past_a_parse_failure_are_refused_in_less_than_quadratic_time() {
    let floors = FLOOR.repeat(LINES);
    let err = parsed_in_time(
        "floors past a parse failure",
        format!("def d size=3x3:\n  window size=\n{floors}"),
    )
    .expect_err("`size=` needs a value");
    assert_eq!(
        (err.position(), err.user_message()),
        (
            pos(2, 15),
            "unexpected end of line in value position".to_owned()
        ),
    );
}

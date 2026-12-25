//! Sources that repeat one line, or one attribute of a line, many times, each parsed within a
//! deadline.

use std::fmt::Write as _;
use std::ops::ControlFlow;
use std::time::{Duration, Instant};

use tree_sitter::{ParseOptions, Parser};

/// How long one parse may run before its test fails.
const DEADLINE: Duration = Duration::from_secs(30);

/// Repeats enough that a parse taking time quadratic in them runs past [`DEADLINE`] several times
/// over.
const COUNT: usize = 100_000;

/// Whether `source` parses without an error, or `None` once the parse runs past [`DEADLINE`].
fn parses_in_time(source: &str) -> Option<bool> {
    let mut parser = Parser::new();
    parser
        .set_language(&cairn_lang_tree_sitter::LANGUAGE.into())
        .expect("load cairn language");
    let started = Instant::now();
    let mut stop_at_the_deadline = |_: &tree_sitter::ParseState| {
        if started.elapsed() > DEADLINE {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    };
    let options = ParseOptions::new().progress_callback(&mut stop_at_the_deadline);
    let read = |at: usize, _| source.as_bytes().get(at..).unwrap_or_default();
    parser
        .parse_with_options(&mut { read }, None, Some(options))
        .map(|tree| !tree.root_node().has_error())
}

#[test]
fn comments_below_a_line_parse_in_less_than_quadratic_time() {
    let comments = "# c\n\n".repeat(COUNT);
    for (line, accepted) in [
        ("floor a=b", true),
        ("assert truth(a.b -> c.d) {", false),
        ("assert truth(a.b -> c.d) { 0 -> 1", false),
    ] {
        let source = format!("struct s size=3x3\n  {line}\n{comments}  door x=1\n");
        assert_eq!(parses_in_time(&source), Some(accepted), "{line}");
    }
}

#[test]
fn comments_inside_a_truth_table_parse_in_less_than_quadratic_time() {
    let source = format!(
        "struct s size=3x3\n  assert truth(a.b -> c.d) {{\n{}    0 -> 1\n  }}\n",
        "# c\n\n".repeat(COUNT)
    );
    assert_eq!(parses_in_time(&source), Some(true));
}

#[test]
fn a_long_line_parses_in_less_than_quadratic_time() {
    let mut line = String::from("struct s size=3x3\n  floor");
    for i in 0..COUNT {
        write!(line, " a{i}=1").expect("writing to a String");
    }
    line.push('\n');
    assert_eq!(parses_in_time(&line), Some(true));
}

#[test]
fn a_lone_cr_file_parses_in_less_than_quadratic_time() {
    let source = format!(
        "struct s size=3x3\r{}",
        "  floor mat_slot=f\r".repeat(COUNT)
    );
    assert_eq!(parses_in_time(&source), Some(true));
}

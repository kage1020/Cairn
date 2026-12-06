use super::*;

fn patterns(increase: &str, decrease: &str) -> (Regex, Regex) {
    (Regex::new(increase).unwrap(), Regex::new(decrease).unwrap())
}

#[test]
fn a_line_is_misjudged_where_the_pattern_and_the_next_lines_indent_disagree() {
    let (increase, decrease) = patterns(r"^\s*(struct|level)\b.*:\s*$", r"^\s*\}");
    let source = "# a comment\nstruct s size=3x3\n  level y=1:\n    # under it\n\n    \
                  floor mat_slot=f\n  walls mat_slot=f\nstruct t size=3x3:\n";
    assert_eq!(
        misjudged(source, &increase, &decrease),
        [(2, Misjudged::NotIndented), (8, Misjudged::Indented)]
    );
}

#[test]
fn a_closing_line_outside_a_truth_table_must_sit_left_of_the_line_above_it() {
    let (increase, decrease) = patterns(r"\{\s*$", r"^\s*\}");
    let source = "struct s size=3x3\n  assert truth(a -> b) {\n    0 -> 1\n  }\n  }\n";
    assert_eq!(
        misjudged(source, &increase, &decrease),
        [(1, Misjudged::NotIndented), (5, Misjudged::Outdented)]
    );
}

#[test]
fn a_comment_line_opens_no_body_however_deep() {
    let (increase, decrease) = patterns(r"^\s*struct\b", r"^\s*\}");
    let source = "struct s size=3x3\n  floor mat_slot=f\n    # deeper\n  walls mat_slot=f\n";
    assert_eq!(misjudged(source, &increase, &decrease), []);
}

#[test]
fn a_truth_tables_rows_and_closing_line_may_sit_at_any_depth() {
    let (increase, decrease) = patterns(r"^\s*struct\b|\{\s*(#.*)?$", r"^\s*\}");
    let source = "struct s size=3x3\n  assert truth(a -> b) {\n  0 -> 1\n  }\n  assert truth(b -> a) { # \
                  shallower\n      0 -> 1\n    1 -> 0\n}\n  walls mat_slot=f\n";
    assert_eq!(misjudged(source, &increase, &decrease), []);
}

#[test]
fn a_closing_first_line_is_outdented_from_nothing() {
    let (increase, decrease) = patterns(r"\{\s*$", r"^\s*\}");
    assert_eq!(
        misjudged("}\n", &increase, &decrease),
        [(1, Misjudged::Outdented)]
    );
}

#[test]
fn a_truth_tables_closing_line_must_match_the_decrease_pattern() {
    let (increase, decrease) = patterns(r"^\s*struct\b|\{\s*$", r"^\s*\]");
    let source =
        "struct s size=3x3\n  assert truth(a -> b) {\n    0 -> 1\n  }\n  walls mat_slot=f\n";
    assert_eq!(
        misjudged(source, &increase, &decrease),
        [(4, Misjudged::NotOutdented)]
    );
}

/// The patterns the extension ships.
const INCREASE: &str =
    r"^\s*(theme|def|site|struct|level|raw_repeat|@edition)\b|^[^#]*\{\s*(#.*)?$";
const DECREASE: &str = r"^\s*\}";

#[test]
fn patterns_that_judge_every_opener_are_configured_right() {
    let (increase, decrease) = patterns(INCREASE, DECREASE);
    assert_eq!(configured(&increase, &decrease), Vec::<String>::new());
}

#[test]
fn a_decrease_pattern_matching_an_empty_line_is_configured_wrong() {
    let (increase, decrease) = patterns(INCREASE, r"^\s*$");
    assert_eq!(
        configured(&increase, &decrease),
        [
            MATCHES_EMPTY,
            "`}` closes a truth table, but `decreaseIndentPattern` does not match it, so VS Code \
             leaves a `}` typed there at the rows' indent: fix the pattern",
        ]
    );
}

#[test]
fn each_opener_the_patterns_misjudge_is_configured_wrong() {
    let (increase, decrease) = patterns(
        r"^\s*(theme|def|site|struct|level|@edition)\b|^[^#]*\{\s*(#.*)?$",
        r"^\s*\]",
    );
    assert_eq!(
        configured(&increase, &decrease),
        [
            "`raw_repeat count=5 step=3,0,0` opens an indented body, but `increaseIndentPattern` \
             does not match it, so VS Code does not indent the line after it: fix the pattern",
            "`}` closes a truth table, but `decreaseIndentPattern` does not match it, so VS Code \
             leaves a `}` typed there at the rows' indent: fix the pattern",
        ]
    );
}

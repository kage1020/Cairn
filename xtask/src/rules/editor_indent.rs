//! VS Code indents the line after an example line exactly when the example indents it: the
//! extension's indentation rules are regexes nothing else runs against Cairn.

use std::path::Path;

use regex::Regex;

use super::{Finding, Rule};
use crate::repo::Repo;

pub const RULE: Rule = Rule {
    name: "editor-indent",
    summary: "VS Code's indentation rules indent after exactly the example lines a deeper line \
              follows, and outdent no line Enter opens",
    check,
};

const CONFIGURATION: &str = "editors/vscode/language-configuration.json";

/// How VS Code would place a line, or the one after it, otherwise than the example does.
#[derive(Debug, PartialEq, Eq)]
enum Misjudged {
    /// The line opens an indented body, and the increase pattern does not match it.
    NotIndented,
    /// The increase pattern matches the line, and the next is not indented under it.
    Indented,
    /// The decrease pattern matches the line, and it does not sit left of the line above.
    Outdented,
}

impl Misjudged {
    fn message(&self) -> &'static str {
        match self {
            Self::NotIndented => {
                "opens an indented body, but `increaseIndentPattern` does not match it, so VS \
                 Code does not indent the line after it"
            }
            Self::Indented => {
                "matches `increaseIndentPattern`, so VS Code indents the line after it, which \
                 the example does not indent"
            }
            Self::Outdented => {
                "matches `decreaseIndentPattern`, so VS Code outdents it, but the example does \
                 not"
            }
        }
    }
}

/// Each line of `source` that holds more than a comment: its 1-based number, its indent, and
/// the line.
fn code_lines(source: &str) -> Vec<(usize, usize, &str)> {
    source
        .lines()
        .enumerate()
        .filter_map(|(index, line)| {
            let trimmed = line.trim_start();
            (!trimmed.is_empty() && !trimmed.starts_with('#')).then_some((
                index + 1,
                line.len() - trimmed.len(),
                line,
            ))
        })
        .collect()
}

/// Each line of `source` the two patterns misjudge, with its number.
fn misjudged(source: &str, increase: &Regex, decrease: &Regex) -> Vec<(usize, Misjudged)> {
    let lines = code_lines(source);
    let mut found = Vec::new();
    for (at, &(number, indent, line)) in lines.iter().enumerate() {
        let opens = lines.get(at + 1).is_some_and(|&(_, next, _)| next > indent);
        match (opens, increase.is_match(line)) {
            (true, false) => found.push((number, Misjudged::NotIndented)),
            (false, true) => found.push((number, Misjudged::Indented)),
            _ => {}
        }
        let above = at.checked_sub(1).map(|above| lines[above].1);
        if decrease.is_match(line) && above.is_none_or(|above| indent >= above) {
            found.push((number, Misjudged::Outdented));
        }
    }
    found
}

/// The pattern `rules` holds under `key`, compiled.
fn pattern(rules: &serde_json::Value, key: &str) -> Result<Regex, String> {
    let text = rules[key]
        .as_str()
        .ok_or_else(|| format!("`indentationRules` has no `{key}` string"))?;
    Regex::new(text).map_err(|error| format!("`{key}` does not compile here: {error}"))
}

fn check(repo: &Repo) -> Vec<Finding> {
    let configuration = Path::new(CONFIGURATION);
    let patterns = repo.read(configuration).and_then(|text| {
        let parsed: serde_json::Value =
            serde_json::from_str(&text).map_err(|error| format!("not JSON: {error}"))?;
        let rules = &parsed["indentationRules"];
        Ok((
            pattern(rules, "increaseIndentPattern")?,
            pattern(rules, "decreaseIndentPattern")?,
        ))
    });
    let (increase, decrease) = match patterns {
        Ok(patterns) => patterns,
        Err(error) => return vec![Finding::new(configuration, None, error)],
    };
    let mut findings = Vec::new();
    if decrease.is_match("") {
        findings.push(Finding::new(
            configuration,
            None,
            "`decreaseIndentPattern` matches an empty line, and VS Code tests the text after the \
             cursor against it on Enter, so it outdents every line Enter opens at the end of \
             another: match only a line that closes something, such as a truth table's `}`",
        ));
    }
    for path in repo.files_in(Path::new("examples"), &["crn"]) {
        match repo.read(path) {
            Ok(source) => {
                for (line, misjudged) in misjudged(&source, &increase, &decrease) {
                    findings.push(Finding::new(
                        path,
                        Some(line),
                        format!(
                            "{}: fix the pattern in {CONFIGURATION}",
                            misjudged.message()
                        ),
                    ));
                }
            }
            Err(error) => findings.push(Finding::new(path, None, error)),
        }
    }
    findings
}

#[cfg(test)]
mod tests {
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
    fn a_closing_line_must_sit_left_of_the_line_above_it() {
        let (increase, decrease) = patterns(r"\{\s*$", r"^\s*\}");
        let source = "struct s size=3x3\n  assert truth(a -> b) {\n    0 -> 1\n  }\n  }\n";
        assert_eq!(
            misjudged(source, &increase, &decrease),
            [(1, Misjudged::NotIndented), (5, Misjudged::Outdented)]
        );
    }
}

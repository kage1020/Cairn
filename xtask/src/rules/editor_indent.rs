//! VS Code indents the line after an example line, or a line of each kind that opens a body,
//! exactly when the source indents it: the extension's indentation rules are regexes nothing else
//! runs against Cairn.

use std::path::Path;

use regex::Regex;

use super::{Finding, Rule};
use crate::repo::Repo;

pub const RULE: Rule = Rule {
    name: "editor-indent",
    summary: "VS Code's indentation rules indent after exactly the lines a deeper line follows, \
              in the examples and a line of each kind that opens a body, outdent a truth table's \
              `}`, and outdent no line Enter opens",
    check,
};

const CONFIGURATION: &str = "editors/vscode/language-configuration.json";

/// A line of each kind that opens an indented body, each with a line under it, and lines that open
/// none, so the patterns are held to every kind whether or not an example writes it.
const OPENERS: &str = "\
theme reef:   # a comment after the colon
  slot floor -> @smooth_stone
def d size=3x3:
  floor mat_slot=floor
site duo:
  place id=west use=cottage theme=medieval at=origin
struct s size=4x4
  level y=2
    floor mat_slot=floor
  raw_repeat count=5 step=3,0,0
    raw_fill mat=minecraft:glass_pane from=0,2,0 to=1,3,0
  @edition java
    raw_block mat=minecraft:light[level=15] at=2,2,2
  assert truth(sig.a, sig.b -> sig.out) {   # a table
    01 -> 1
    11 -> 1
  }
  walls mat_slot=wall
edit window[0] set y=2
";

/// How VS Code would place a line, or the one after it, otherwise than the example does.
#[derive(Debug, PartialEq, Eq)]
enum Misjudged {
    /// The line opens an indented body or a truth table, and the increase pattern does not match
    /// it.
    NotIndented,
    /// The increase pattern matches the line, and the next is not indented under it.
    Indented,
    /// The decrease pattern matches a line outside a truth table that does not sit left of the
    /// line above.
    Outdented,
    /// The line closes a truth table, and the decrease pattern does not match it.
    NotOutdented,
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
            Self::NotOutdented => {
                "closes a truth table, but `decreaseIndentPattern` does not match it, so VS Code \
                 leaves a `}` typed there at the rows' indent"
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
    let mut in_table = false;
    for (at, &(number, indent, line)) in lines.iter().enumerate() {
        // A truth table's rows and its `}` may sit at any depth, so only the `}` is judged.
        if in_table {
            if line.trim_start().starts_with('}') {
                in_table = false;
                if !decrease.is_match(line) {
                    found.push((number, Misjudged::NotOutdented));
                }
            }
            continue;
        }
        in_table = line
            .split('#')
            .next()
            .is_some_and(|code| code.trim_end().ends_with('{'));
        let opens = in_table || lines.get(at + 1).is_some_and(|&(_, next, _)| next > indent);
        match (opens, increase.is_match(line)) {
            (true, false) => found.push((number, Misjudged::NotIndented)),
            (false, true) => found.push((number, Misjudged::Indented)),
            _ => {}
        }
        let left = at
            .checked_sub(1)
            .is_some_and(|above| indent < lines[above].1);
        if decrease.is_match(line) && !left {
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

const MATCHES_EMPTY: &str = "`decreaseIndentPattern` matches an empty line, and VS Code tests the \
                             text after the cursor against it on Enter, so it outdents every line \
                             Enter opens at the end of another: match only a line that closes \
                             something, such as a truth table's `}`";

/// What `increase` and `decrease` get wrong whatever the examples hold: matching an empty line, or
/// misjudging a line of [`OPENERS`].
fn configured(increase: &Regex, decrease: &Regex) -> Vec<String> {
    let mut found = Vec::new();
    if decrease.is_match("") {
        found.push(MATCHES_EMPTY.to_owned());
    }
    let lines: Vec<&str> = OPENERS.lines().collect();
    for (number, misjudged) in misjudged(OPENERS, increase, decrease) {
        found.push(format!(
            "`{}` {}: fix the pattern",
            lines[number - 1].trim(),
            misjudged.message()
        ));
    }
    found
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
    let mut findings: Vec<Finding> = configured(&increase, &decrease)
        .into_iter()
        .map(|message| Finding::new(configuration, None, message))
        .collect();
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
mod tests;

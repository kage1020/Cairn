//! A comment is a few lines of why. One that needs more is defending the code or retelling it.
//! A `/* */` comment carries no marker on each line to count, so the rule refuses it.

use std::path::Path;

use super::{Finding, Rule};
use crate::repo::Repo;

pub const RULE: Rule = Rule {
    name: "comment-length",
    summary: "a comment is written in lines, and a block keeps to its budget: `//` 3 lines, \
              `///` 4, `//!` 10",
    check,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Line,
    Item,
    Module,
}

impl Kind {
    /// The kind of a trimmed comment line and the text after its marker.
    fn of(trimmed: &str) -> Option<(Self, &str)> {
        if let Some(text) = trimmed.strip_prefix("//!") {
            Some((Self::Module, text))
        } else if let Some(text) = trimmed.strip_prefix("///")
            && !text.starts_with('/')
        {
            Some((Self::Item, text))
        } else {
            trimmed.strip_prefix("//").map(|text| (Self::Line, text))
        }
    }

    /// The kind of a trimmed line that opens a `/* */` comment, as rustdoc reads its opening.
    fn of_block(trimmed: &str) -> Option<Self> {
        let rest = trimmed.strip_prefix("/*")?;
        Some(if rest.starts_with('!') {
            Self::Module
        } else if rest.starts_with('*') && !rest.starts_with("**") && !rest.starts_with("*/") {
            Self::Item
        } else {
            Self::Line
        })
    }

    const fn budget(self) -> usize {
        match self {
            Self::Line => 3,
            Self::Item => 4,
            Self::Module => 10,
        }
    }

    const fn marker(self) -> &'static str {
        match self {
            Self::Line => "//",
            Self::Item => "///",
            Self::Module => "//!",
        }
    }

    const fn block_marker(self) -> &'static str {
        match self {
            Self::Line => "/*",
            Self::Item => "/**",
            Self::Module => "/*!",
        }
    }
}

/// What is wrong with a comment.
#[derive(PartialEq, Eq, Debug)]
enum Problem {
    /// A block of one kind's lines, with this many lines of prose.
    OverBudget(Kind, usize),
    /// A `/* */` comment that reads as this kind's lines.
    Block(Kind),
}

impl Problem {
    fn message(&self) -> String {
        match *self {
            Self::OverBudget(kind, prose) => format!(
                "this `{}` comment runs {prose} lines, over its budget of {}; keep the why the \
                 code cannot say and drop the rest",
                kind.marker(),
                kind.budget(),
            ),
            Self::Block(kind) => format!(
                "this `{}` comment escapes the budgets, which count lines; write it as `{}` lines, \
                 within their budget of {}",
                kind.block_marker(),
                kind.marker(),
                kind.budget(),
            ),
        }
    }
}

/// Blank lines and rustdoc's `# Errors` style headings carry no prose.
fn is_prose(kind: Kind, text: &str) -> bool {
    let text = text.trim();
    !text.is_empty() && (kind == Kind::Line || !text.starts_with("# "))
}

/// A comment still being read: where it starts, and how many lines of prose it has so far.
struct Run {
    start: usize,
    kind: Kind,
    prose: usize,
}

impl Run {
    /// Ends the comment in `open`, noting it in `found` when it is over its budget.
    fn close(open: &mut Option<Self>, found: &mut Vec<(usize, Problem)>) {
        if let Some(Self { start, kind, prose }) = open.take()
            && prose > kind.budget()
        {
            found.push((start, Problem::OverBudget(kind, prose)));
        }
    }

    /// Adds a line of `kind` to the comment in `open`, or starts one there.
    fn add(open: &mut Option<Self>, line: usize, kind: Kind, text: &str) {
        let run = open.get_or_insert(Self {
            start: line,
            kind,
            prose: 0,
        });
        run.prose += usize::from(is_prose(kind, text));
    }
}

/// A trimmed line up to the `//` comment after its code.
fn without_comment(trimmed: &str) -> &str {
    trimmed
        .match_indices("//")
        .map(|(at, _)| &trimmed[..at])
        .find(|code| code.matches('"').count().is_multiple_of(2))
        .map_or(trimmed, str::trim_end)
}

/// Each problem with the comments in `source`, at the comment's first line (1-based).
fn problems(source: &str) -> Vec<(usize, Problem)> {
    let mut found = Vec::new();
    let mut plain: Option<Run> = None;
    // rustdoc joins an item's doc lines over the blank lines, attributes and `//` between them.
    let mut doc: Option<Run> = None;
    let mut in_attribute = false;
    for (index, line) in source.lines().enumerate() {
        let trimmed = line.trim();
        let comment = Kind::of(trimmed);
        if let Some((Kind::Line, text)) = comment {
            Run::add(&mut plain, index + 1, Kind::Line, text);
            continue;
        }
        Run::close(&mut plain, &mut found);
        if let Some((kind, text)) = comment {
            if doc.as_ref().is_some_and(|run| run.kind != kind) {
                Run::close(&mut doc, &mut found);
            }
            Run::add(&mut doc, index + 1, kind, text);
        } else if !trimmed.is_empty() {
            if let Some(kind) = Kind::of_block(trimmed) {
                found.push((index + 1, Problem::Block(kind)));
            }
            let code = without_comment(trimmed);
            if in_attribute {
                in_attribute = !(code.starts_with(')') && code.ends_with(']'));
            } else if (code.starts_with("#[") || code.starts_with("#!["))
                && code.ends_with(['(', ']'])
            {
                in_attribute = code.ends_with('(');
            } else {
                Run::close(&mut doc, &mut found);
            }
        }
    }
    Run::close(&mut plain, &mut found);
    Run::close(&mut doc, &mut found);
    found.sort_by_key(|(line, _)| *line);
    found
}

fn check(repo: &Repo) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut scanned = 0;
    for path in repo.files_in(Path::new(""), &["rs"]) {
        scanned += 1;
        let source = match repo.read(path) {
            Ok(source) => source,
            Err(error) => {
                findings.push(Finding::new(path, None, error));
                continue;
            }
        };
        for (line, problem) in problems(&source) {
            findings.push(Finding::new(path, Some(line), problem.message()));
        }
    }
    if scanned == 0 {
        findings.push(Finding::new(".", None, "scanned no Rust files"));
    }
    findings
}

#[cfg(test)]
mod tests;

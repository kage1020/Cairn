//! No milestone, issue or pull-request coordinates outside the files whose purpose they are: code,
//! docs and examples have to read on their own later.

use regex::{Match, Regex};

use super::{Finding, Rule};
use crate::repo::{Repo, line_of};

pub const RULE: Rule = Rule {
    name: "session-refs",
    summary: "no milestone, issue or PR coordinates outside the changelog, roadmap and compatibility",
    check,
};

/// The `[ ]` classes keep this file from matching its own pattern. A match is the group it names,
/// if it names one, and the whole match otherwise.
const PATTERN: &str = concat!(
    r"(?m)\bM[1-6]\b|M[0-9]-PR[0-9]+|pre-M[0-9]|\bPR[0-9]+\b|\blater[ ]PR\b|\bfuture[ ]PR\b",
    r"|\(#[0-9]+\)|(?i:\b(?:PRs?|pull[ ]requests?|issues?|closes|fixes|refs)[ ]?#[0-9]+)",
    r"|\bGH-[0-9]+\b|/(?:pull|issues)/[0-9]+",
    // A `-` after the number makes it a heading's anchor.
    r"|(?<repo>[\w.-]+/[\w.-]+#[0-9]+)(?:$|[^\w-])",
    // One or two digits are an index such as `cell #0`, six a colour, and three before `;` a grey.
    r"|(?:^|[\s(\[])(?<bare>#[0-9]{3,5})(?:$|[^\w;-])",
);

/// Each coordinate in `text`.
fn coordinates<'a>(pattern: &Regex, text: &'a str) -> Vec<Match<'a>> {
    pattern
        .captures_iter(text)
        .filter_map(|found| {
            found
                .name("repo")
                .or_else(|| found.name("bare"))
                .or_else(|| found.get(0))
        })
        .collect()
}

/// Formats that hold no prose, so a file in one need not read as UTF-8.
const BINARY: &[&str] = &[
    "gz",
    "ico",
    "jpeg",
    "jpg",
    "mcstructure",
    "nbt",
    "png",
    "wasm",
    "webp",
    "woff",
    "woff2",
];

fn exempt(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.starts_with("CHANGELOG")
        || path.starts_with("changelog.d/")
        || name.starts_with("CONTRIBUTING")
        || name == "compatibility.md"
        || name == "roadmap.md"
        // The template asks for the issue a PR closes; the tests feed the changelog references.
        || path == ".github/pull_request_template.md"
        || path == ".github/scripts/test_changelog.py"
        // Hashes in lockfiles are not prose.
        || std::path::Path::new(name)
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("lock"))
        || name == "pnpm-lock.yaml"
}

fn check(repo: &Repo) -> Vec<Finding> {
    let pattern = Regex::new(PATTERN).expect("valid regex");
    let mut findings = Vec::new();
    let mut scanned = 0;
    for path in repo.files() {
        let Some(name) = path.to_str() else {
            findings.push(Finding::new(path, None, "the path is not UTF-8"));
            continue;
        };
        let binary = path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| BINARY.contains(&extension.to_ascii_lowercase().as_str()));
        if exempt(name) || binary {
            continue;
        }
        scanned += 1;
        let text = match repo.read(path) {
            Ok(text) => text,
            Err(error) => {
                findings.push(Finding::new(path, None, error));
                continue;
            }
        };
        for found in coordinates(&pattern, &text) {
            findings.push(Finding::new(
                path,
                Some(line_of(&text, found.start())),
                format!(
                    "`{}` is a session-local coordinate; write the fact it stands for",
                    found.as_str()
                ),
            ));
        }
    }
    if scanned == 0 {
        findings.push(Finding::new(".", None, "scanned no files"));
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coordinates_match_and_ordinary_words_do_not() {
        let pattern = Regex::new(PATTERN).unwrap();
        // Assembled at run time so this file does not match its own rule.
        let hits = [
            format!("M{}", 3),
            format!("M{}-PR{}", 3, 4),
            format!("pre-M{}", 2),
            format!("PR{}", 12),
            format!("a later {}", "PR"),
            format!("a future {}", "PR"),
            format!("fixed (#{})", 475),
            format!("PR #{}", 12),
            format!("PR#{}", 12),
            format!("PRs #{}", 12),
            format!("the pull request #{}", 12),
            format!("splits issues #{}", 12),
            format!("closes #{}", 3),
            format!("GH-{}", 12),
            format!("/pull/{}", 455),
            format!("/issues/{}", 12),
        ];
        for hit in hits {
            assert_ne!(coordinates(&pattern, &hit), [], "{hit}");
        }
        for miss in [
            "M7",
            "M10",
            "PROMPT",
            "cell #0",
            "spare PR",
            "(#[0-9]+)",
            "[Headers](/spec/syntax/#53-headers)",
            "[a page](docs/development.md#12-workspace)",
            "[a heading](#100-blocks)",
            "it&#8217;s",
            "color: #333;",
            "color: #773631",
            "note=#100x",
        ] {
            assert_eq!(coordinates(&pattern, miss), [], "{miss}");
        }
    }

    #[test]
    fn a_reference_with_no_word_before_it_is_reported_without_what_surrounds_it() {
        let pattern = Regex::new(PATTERN).unwrap();
        let number = format!("#{}", 712);
        let texts = [
            format!("{number} asked for this"),
            format!("until {number}."),
            format!("both ({number}, and more)"),
            format!("line one\n{number}\n"),
        ];
        for text in texts {
            let found: Vec<&str> = coordinates(&pattern, &text)
                .iter()
                .map(Match::as_str)
                .collect();
            assert_eq!(found, [&number], "{text}");
        }
        let repo = format!("owner/repo#{}", 7);
        let text = format!("see {repo}.");
        assert_eq!(coordinates(&pattern, &text)[0].as_str(), repo);
    }

    #[test]
    fn the_changelog_and_roadmap_are_exempt() {
        assert!(exempt("CHANGELOG.md"));
        assert!(exempt("changelog.d/x.fixed.md"));
        assert!(exempt("website/src/content/docs/ja/roadmap.md"));
        assert!(exempt(".github/pull_request_template.md"));
        assert!(!exempt("crates/cairn-lang-core/src/lib.rs"));
    }
}

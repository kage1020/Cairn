//! The rules `cargo xtask lint` runs, and the finding each one reports.

mod authoring_lists;
mod bedrock_conductors;
mod circuit_advice;
mod comment_length;
mod diagnostic_catalog;
mod editor_indent;
mod editor_keywords;
mod furniture_library;
mod grammar_fields;
mod internal_tier;
mod keyword_reference;
mod logic_highlights;
mod manifest;
mod member_table;
mod module_cycles;
mod parity_fixtures;
mod readme;
mod session_refs;
mod site_parity;
mod spec_citations;
mod state_keys;
mod subject_to_change;
mod tier_1_tokens;
mod unsafe_code;
mod versions;

use std::path::PathBuf;

use crate::repo::Repo;

pub struct Rule {
    pub name: &'static str,
    pub summary: &'static str,
    pub check: fn(&Repo) -> Vec<Finding>,
}

pub const RULES: &[Rule] = &[
    manifest::RULE,
    unsafe_code::RULE,
    versions::RULE,
    spec_citations::RULE,
    subject_to_change::RULE,
    site_parity::RULE,
    session_refs::RULE,
    readme::MODULES,
    readme::PUBLIC_API,
    readme::SUBCOMMANDS,
    readme::SYNTH_STAGES,
    internal_tier::RULE,
    diagnostic_catalog::RULE,
    tier_1_tokens::RULE,
    keyword_reference::RULE,
    member_table::RULE,
    authoring_lists::RULE,
    grammar_fields::RULE,
    editor_keywords::RULE,
    editor_indent::RULE,
    logic_highlights::RULE,
    comment_length::RULE,
    module_cycles::RULE,
    circuit_advice::RULE,
    state_keys::RULE,
    bedrock_conductors::RULE,
    furniture_library::RULE,
    parity_fixtures::RULE,
];

/// A fault a rule found, at a file and, when it has one, a line.
#[derive(Debug)]
pub struct Finding {
    path: PathBuf,
    line: Option<usize>,
    message: String,
}

impl Finding {
    pub fn new(path: impl Into<PathBuf>, line: Option<usize>, message: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            line,
            message: message.into(),
        }
    }

    /// The finding as `rule` reports it, as a line of text.
    pub fn render(&self, rule: &str) -> String {
        let line = self.line.map(|line| format!(":{line}")).unwrap_or_default();
        format!("{}{line}: {rule}: {}", self.path.display(), self.message)
    }

    /// The finding as a GitHub Actions workflow command, which annotates the file in the PR.
    pub fn annotation(&self, rule: &str) -> String {
        let line = self
            .line
            .map(|line| format!(",line={line}"))
            .unwrap_or_default();
        let message = self
            .message
            .replace('%', "%25")
            .replace('\r', "%0D")
            .replace('\n', "%0A");
        format!(
            "::error file={}{line},title={rule}::{message}",
            self.path.display(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rule_names_are_unique() {
        let mut names: Vec<_> = RULES.iter().map(|rule| rule.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), RULES.len());
    }

    #[test]
    fn an_annotation_keeps_a_multi_line_message_on_one_line() {
        let finding = Finding::new("a/b.rs", Some(3), "one\ntwo 100%");
        assert_eq!(
            finding.annotation("rule"),
            "::error file=a/b.rs,line=3,title=rule::one%0Atwo 100%25"
        );
        assert_eq!(finding.render("rule"), "a/b.rs:3: rule: one\ntwo 100%");
    }
}

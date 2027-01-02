//! The authoring page's member table gives each keyword the keys `spec/syntax`'s keyword reference
//! does, in each language: a reader of that page alone has no other list of them.

use std::collections::{BTreeMap, BTreeSet};

use cairn_lang_docs::{Page, lines};

use super::keyword_reference::entries;
use super::{Finding, Rule};
use crate::repo::Repo;

pub const RULE: Rule = Rule {
    name: "member-table",
    summary: "the authoring page's member table gives each keyword the keys spec/syntax's keyword \
              reference does, in each language",
    check,
};

/// The page in each language, with the file it is built from.
const PAGES: [(&str, &str); 2] = [
    ("authoring", "website/src/content/docs/authoring.md"),
    ("ja/authoring", "website/src/content/docs/ja/authoring.md"),
];

const REFERENCE: &str = "spec/syntax";

/// The keyword the table opens with.
const OPENS: &str = "floor ";

/// The keys every member accepts, which a row names only where its line has to write one.
const UNIVERSAL: &[&str] = &["id", "class", "mat_slot"];

/// The keywords the table leaves to the reference: those that hold members, and those of lines a
/// house does without.
const ELSEWHERE: &[&str] = &[
    "struct",
    "def",
    "theme",
    "site",
    "edit",
    "connect",
    "observer",
    "piston",
    "dispenser",
    "note_block",
    "armor_stand",
    "villager",
    "trade",
    "text_display",
    "block_display",
    "item_display",
    "hologram",
    "spawn",
    "repeater",
    "comparator",
    "redstone_torch",
    "redstone_dust",
    "raw_block",
    "raw_fill",
    "raw_repeat",
];

/// Each keyword with its keys.
type Members<'a> = BTreeMap<&'a str, BTreeSet<&'a str>>;

fn check(_repo: &Repo) -> Vec<Finding> {
    let Some(reference) = cairn_lang_docs::page(REFERENCE) else {
        return vec![Finding::new(
            "website/src/content/docs/spec/syntax.md",
            None,
            format!("embeds no page `{REFERENCE}`"),
        )];
    };
    let reference = referenced(reference);
    let mut findings = Vec::new();
    for (path, file) in PAGES {
        match cairn_lang_docs::page(path).map(|page| table(page.markdown())) {
            Some(Some(table)) => findings.extend(compare(file, &table, &reference)),
            Some(None) => findings.push(Finding::new(
                file,
                None,
                format!("has no ```text block opening with `{OPENS}`; the member table is one"),
            )),
            None => findings.push(Finding::new(file, None, format!("embeds no page `{path}`"))),
        }
    }
    findings
}

/// Every keyword the reference has an entry for, with the keys nested under it.
fn referenced(page: &'static Page) -> Members<'static> {
    let mut members = Members::new();
    for &(owner, name) in entries(page).keys() {
        let name = name.trim_matches('`');
        match (owner, name.strip_suffix('=')) {
            (Some(owner), Some(key)) => {
                members
                    .entry(owner.trim_matches('`'))
                    .or_default()
                    .insert(key);
            }
            (None, None) => {
                members.entry(name).or_default();
            }
            _ => {}
        }
    }
    members
}

/// The keywords of the member table in `markdown` with the keys of all their rows, a line that
/// starts with a space going on with the one above it.
fn table(markdown: &str) -> Option<Members<'_>> {
    let lines: Vec<&str> = lines(markdown).map(|line| line.text).collect();
    let opens = lines
        .windows(2)
        .position(|pair| pair[0] == "```text" && pair[1].starts_with(OPENS))?;
    let rows = lines[opens + 1..].iter().take_while(|line| **line != "```");
    let mut members = Members::new();
    let mut keyword = None;
    for line in rows {
        let (head, keys) = match line.split_once(' ') {
            Some(("", keys)) => (keyword?, keys),
            Some(row) => row,
            None => (*line, ""),
        };
        keyword = Some(head);
        members.entry(head).or_default().extend(written(keys));
    }
    Some(members)
}

/// The key of each `key=` of a row, one a `(…)` of its words writes left out.
fn written(keys: &str) -> impl Iterator<Item = &str> {
    let mut depth = 0_usize;
    keys.split_whitespace().filter_map(move |word| {
        let outside = depth == 0;
        depth = (depth + word.matches('(').count()).saturating_sub(word.matches(')').count());
        let (key, _) = word.split_once('=').filter(|_| outside)?;
        Some(key.trim_end_matches('!'))
    })
}

/// What the table at `file` and the reference give differently.
fn compare(file: &str, table: &Members<'_>, reference: &Members<'_>) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut report = |message: String| findings.push(Finding::new(file, None, message));
    for (keyword, listed) in table {
        let Some(keys) = reference.get(keyword) else {
            report(format!(
                "the member table has a row `{keyword}`, which the keyword reference has no entry \
                 for; correct the keyword or drop the row"
            ));
            continue;
        };
        for key in keys.difference(listed) {
            report(format!(
                "the member table gives `{keyword}` no `{key}=`, which the keyword reference lists \
                 under it; add it to a `{keyword}` row"
            ));
        }
        for key in listed
            .difference(keys)
            .filter(|key| !UNIVERSAL.contains(key))
        {
            report(format!(
                "the member table gives `{keyword}` the key `{key}=`, which the keyword reference \
                 does not list under it; correct the key or drop it"
            ));
        }
    }
    for keyword in reference.keys() {
        match (table.contains_key(keyword), ELSEWHERE.contains(keyword)) {
            (false, false) => report(format!(
                "the member table has no row `{keyword}`, which the keyword reference has an entry \
                 for; add one, or name it in the rule's `ELSEWHERE` if a house does without it"
            )),
            (true, true) => report(format!(
                "the member table has a row `{keyword}`, which the rule's `ELSEWHERE` says it \
                 leaves out; take it out of that list"
            )),
            _ => {}
        }
    }
    findings
}

#[cfg(test)]
mod tests;

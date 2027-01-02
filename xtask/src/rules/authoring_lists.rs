//! The authoring page lists the furniture library's defs with their sizes, and the tokens that name
//! a purpose with the block each builds, in each language: nothing else ties it to either source.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use super::furniture_library::LIBRARY;
use super::{Finding, Rule};
use crate::markdown::{body_rows, code_spans, first_cell_spans, section};
use crate::repo::Repo;

pub const RULE: Rule = Rule {
    name: "authoring-lists",
    summary: "the authoring page lists the furniture library's defs with their sizes, and the \
              tokens that name a purpose with the block each builds, in each language",
    check,
};

/// The page in each language, with the titles of its two lists' sections.
const PAGES: [(&str, &str, &str); 2] = [
    (
        "website/src/content/docs/authoring.md",
        "The furniture library",
        "Materials by what they are for",
    ),
    (
        "website/src/content/docs/ja/authoring.md",
        "家具ライブラリ",
        "用途で選ぶマテリアル",
    ),
];

/// Each edition's built-in catalog.
const CATALOGS: [&str; 2] = [
    "crates/cairn-lang-formats/registry-data/java/materials.json",
    "crates/cairn-lang-formats/registry-data/bedrock/materials.json",
];

/// How a token that names a purpose opens.
const PURPOSES: [&str; 4] = ["floor.", "wall.", "wood.", "roof."];

/// Each name of a list, with what the list gives it.
type List = BTreeMap<String, String>;

fn check(repo: &Repo) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut read = |path: &str, of: &dyn Fn(&str) -> Result<List, String>| {
        let list = repo.read(Path::new(path)).and_then(|text| of(&text));
        list.map_err(|error| findings.push(Finding::new(path, None, error)))
            .ok()
    };
    let library = read(LIBRARY, &|text| Ok(defs(text)));
    let catalogs = CATALOGS.map(|path| (path, read(path, &purposes)));
    for (path, furniture, materials) in PAGES {
        let text = match repo.read(Path::new(path)) {
            Ok(text) => text,
            Err(error) => {
                findings.push(Finding::new(path, None, error));
                continue;
            }
        };
        let sources = library.iter().map(|list| (furniture, LIBRARY, list));
        let catalogs = catalogs.iter();
        let catalogs = catalogs.filter_map(|(path, list)| Some((materials, *path, list.as_ref()?)));
        for (title, source, list) in sources.chain(catalogs) {
            findings.extend(compare(path, &text, title, source, list));
        }
    }
    findings
}

/// Each def of a library source, with its `size=`.
fn defs(library: &str) -> List {
    let headers = library.lines().filter_map(|line| line.strip_prefix("def "));
    headers
        .filter_map(|header| header.trim_end_matches(':').split_once(" size="))
        .map(|(name, size)| (name.to_owned(), size.to_owned()))
        .collect()
}

/// Each token of a `materials.json` that names a purpose, `@` before it, with its canonical block.
fn purposes(catalog: &str) -> Result<List, String> {
    let catalog: Value =
        serde_json::from_str(catalog).map_err(|error| format!("is not valid JSON: {error}"))?;
    let entries = catalog["entries"]
        .as_array()
        .ok_or("has no `entries` array")?;
    let mut list = List::new();
    for entry in entries {
        let token = entry["token"]
            .as_str()
            .ok_or_else(|| format!("has an entry with no `token` string: {entry}"))?;
        if PURPOSES.iter().any(|purpose| token.starts_with(purpose)) {
            let block = entry["canonical"].as_str().or(entry["block"].as_str());
            let block = block.ok_or_else(|| format!("has no `block` string for `{token}`"))?;
            list.insert(format!("@{token}"), block.to_owned());
        }
    }
    Ok(list)
}

/// What the table of the `## {title}` section of `text` and the list `source` holds give
/// differently.
fn compare(path: &str, text: &str, title: &str, source: &str, list: &List) -> Vec<Finding> {
    let rows = body_rows(&section(text, 2, |heading| heading == title).unwrap_or_default());
    let mut findings = Vec::new();
    let mut listed = Vec::new();
    for (line, row) in rows {
        let names = match first_cell_spans(row) {
            Ok(names) => names,
            Err(error) => {
                findings.push(Finding::new(path, Some(line), error));
                continue;
            }
        };
        let given = row
            .split('|')
            .nth(2)
            .and_then(|cell| code_spans(cell).next());
        for name in names {
            listed.push(name);
            let message = match list.get(name) {
                None => format!("`## {title}` lists `{name}`, which {source} does not have"),
                Some(held) if given != Some(held) => {
                    format!("`## {title}` gives `{name}` no `{held}`, as {source} has it")
                }
                Some(_) => continue,
            };
            findings.push(Finding::new(path, Some(line), message));
        }
    }
    let left_out = list
        .iter()
        .filter(|(name, _)| !listed.contains(&name.as_str()));
    findings.extend(left_out.map(|(name, held)| {
        let message =
            format!("`## {title}` has no row for `{name}`, which {source} has as `{held}`");
        Finding::new(path, None, message)
    }));
    findings
}

#[cfg(test)]
mod tests;

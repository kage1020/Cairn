//! Every copy of the release version agrees with `[workspace.package] version`, and with `--tag`.

use std::path::Path;

use regex::Regex;
use toml::Value;

use super::{Finding, Rule};
use crate::repo::Repo;

pub const RULE: Rule = Rule {
    name: "versions",
    summary: "every copy of the version, and --tag if given, matches [workspace.package]",
    check,
};

/// JSON files that carry the version, with the pointer to it.
const JSON_COPIES: &[(&str, &str)] = &[
    ("crates/cairn-lang-tree-sitter/package.json", "/version"),
    (
        "crates/cairn-lang-tree-sitter/tree-sitter.json",
        "/metadata/version",
    ),
    ("editors/vscode/package.json", "/version"),
];

/// Pages that name the release, with the pattern whose group is its number: the READMEs in the line
/// of a `cairn info` sample that says what wrote the lock, the install pages everywhere.
const PROSE_COPIES: &[(&str, &str)] = &[
    ("README.md", README_SAMPLE),
    ("README.ja.md", README_SAMPLE),
    ("website/src/content/docs/install.md", ANY_RELEASE),
    ("website/src/content/docs/ja/install.md", ANY_RELEASE),
];

const README_SAMPLE: &str = r"written by Cairn (\S+)";
const ANY_RELEASE: &str = r"\b(20[0-9]{2}\.[0-9]+\.[0-9]+)\b";

const DEPENDENCY_TABLES: &[&str] = &["dependencies", "dev-dependencies", "build-dependencies"];

fn check(repo: &Repo) -> Vec<Finding> {
    let root = Path::new("Cargo.toml");
    let manifest = match repo.manifest(root) {
        Ok(manifest) => manifest,
        Err(error) => return vec![Finding::new(root, None, error)],
    };
    let Some(version) = manifest
        .get("workspace")
        .and_then(|workspace| workspace.get("package"))
        .and_then(|package| package.get("version"))
        .and_then(Value::as_str)
    else {
        return vec![Finding::new(root, None, "no `[workspace.package] version`")];
    };
    let calver = Regex::new(r"^[0-9]{4}\.(0|[1-9][0-9]*)(\.[0-9]+)?$").expect("valid regex");
    if !calver.is_match(version) {
        return vec![Finding::new(
            root,
            None,
            format!("`[workspace.package] version` is {version:?}, which is not YYYY.M[.PATCH]"),
        )];
    }

    let mut findings: Vec<Finding> = PROSE_COPIES
        .iter()
        .map(|&(file, names)| (Path::new(file), names))
        .flat_map(|(path, names)| match repo.read(path) {
            Ok(text) => prose_findings(path, &text, names, version),
            Err(error) => vec![Finding::new(path, None, error)],
        })
        .collect();
    let mut compare = |path: &Path, what: &str, found: Option<&str>| {
        if found != Some(version) {
            findings.push(Finding::new(
                path,
                None,
                format!("{what} is {found:?}, but the workspace version is {version:?}"),
            ));
        }
    };

    if let Some(tag) = &repo.tag {
        compare(root, "--tag", tag.strip_prefix('v'));
    }

    for (file, pointer) in JSON_COPIES {
        let path = Path::new(file);
        let found = repo
            .read(path)
            .ok()
            .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok());
        compare(
            path,
            &format!("`{pointer}`"),
            found
                .as_ref()
                .and_then(|json| json.pointer(pointer)?.as_str()),
        );
    }

    let workspace_dependencies = manifest
        .get("workspace")
        .and_then(|workspace| workspace.get("dependencies"))
        .and_then(Value::as_table);
    for (name, dependency) in workspace_dependencies.into_iter().flatten() {
        if dependency.get("path").is_some() {
            compare(
                root,
                &format!("`[workspace.dependencies] {name}` version"),
                dependency.get("version").and_then(Value::as_str),
            );
        }
    }

    match repo.members() {
        Ok(members) => {
            for member in members {
                let path = member.dir.join("Cargo.toml");
                let Ok(crate_manifest) = repo.manifest(&path) else {
                    continue;
                };
                for table in DEPENDENCY_TABLES {
                    let dependencies = crate_manifest.get(*table).and_then(Value::as_table);
                    for (name, dependency) in dependencies.into_iter().flatten() {
                        if dependency.get("path").is_some()
                            && let Some(declared) = dependency.get("version")
                        {
                            compare(
                                &path,
                                &format!("`[{table}] {name}` version"),
                                declared.as_str(),
                            );
                        }
                    }
                }
            }
        }
        Err(error) => findings.push(Finding::new(root, None, error)),
    }
    findings
}

/// Each place the page `text` matches the pattern `names` on a release other than `version`, or one
/// finding when it matches nowhere.
fn prose_findings(path: &Path, text: &str, names: &str, version: &str) -> Vec<Finding> {
    let names = Regex::new(names).expect("valid regex");
    let mut matched = false;
    let mut findings = Vec::new();
    for (index, line) in text.lines().enumerate() {
        for found in names.captures_iter(line) {
            matched = true;
            if &found[1] != version {
                findings.push(Finding::new(
                    path,
                    Some(index + 1),
                    format!(
                        "this names Cairn {}, but the workspace version is {version:?}",
                        &found[1],
                    ),
                ));
            }
        }
    }
    if !matched {
        findings.push(Finding::new(
            path,
            None,
            format!(
                "nothing here matches `{names}`, which names the release; restore it, or drop the \
                 file from `PROSE_COPIES` and from the loops in `.github/workflows/release.yml`"
            ),
        ));
    }
    findings
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{ANY_RELEASE, README_SAMPLE, prose_findings};

    fn found(text: &str, names: &str) -> Vec<String> {
        prose_findings(Path::new("page.md"), text, names, "2026.12.0")
            .iter()
            .map(|finding| finding.render("versions"))
            .collect()
    }

    #[test]
    fn a_page_naming_the_workspace_version_passes() {
        assert_eq!(
            found("a\nunchanged, written by Cairn 2026.12.0\n", README_SAMPLE),
            [""; 0],
        );
        assert_eq!(
            found("download/v2026.12.0/cairn-2026.12.0-x86_64\n", ANY_RELEASE),
            [""; 0],
        );
    }

    #[test]
    fn each_mention_of_another_release_is_found_at_its_line() {
        assert_eq!(
            found("a\nunchanged, written by Cairn 2026.11.0\n", README_SAMPLE),
            [
                "page.md:2: versions: this names Cairn 2026.11.0, but the workspace version is \
                 \"2026.12.0\"",
            ],
        );
        assert_eq!(
            found("v2026.12.0/cairn-2026.11.0-x86_64\n", ANY_RELEASE),
            [
                "page.md:1: versions: this names Cairn 2026.11.0, but the workspace version is \
                 \"2026.12.0\"",
            ],
        );
    }

    #[test]
    fn a_page_that_names_no_release_is_found() {
        assert_eq!(
            found("a\n", README_SAMPLE),
            [
                "page.md: versions: nothing here matches `written by Cairn (\\S+)`, which names the \
                 release; restore it, or drop the file from `PROSE_COPIES` and from the loops in \
                 `.github/workflows/release.yml`",
            ],
        );
    }
}

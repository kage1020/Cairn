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

/// READMEs whose `cairn info` sample prints the release that wrote its lock.
const SAMPLE_COPIES: &[&str] = &["README.md", "README.ja.md"];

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

    let mut findings: Vec<Finding> = SAMPLE_COPIES
        .iter()
        .map(Path::new)
        .flat_map(|path| match repo.read(path) {
            Ok(text) => sample_findings(path, &text, version),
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

/// Each line of the README `text` whose sample names a release other than `version`, or one finding
/// when no line names any.
fn sample_findings(path: &Path, text: &str, version: &str) -> Vec<Finding> {
    let sample = Regex::new(r"written by Cairn (\S+)").expect("valid regex");
    let mut named = false;
    let mut findings = Vec::new();
    for (index, line) in text.lines().enumerate() {
        for found in sample.captures_iter(line) {
            named = true;
            if &found[1] != version {
                findings.push(Finding::new(
                    path,
                    Some(index + 1),
                    format!(
                        "the `cairn info` sample is written by Cairn {}, but the workspace \
                         version is {version:?}",
                        &found[1],
                    ),
                ));
            }
        }
    }
    if !named {
        findings.push(Finding::new(
            path,
            None,
            "no `cairn info` sample prints `written by Cairn <version>`; restore the line, or drop \
             the file from `SAMPLE_COPIES` and from the README loop in \
             `.github/workflows/release.yml`",
        ));
    }
    findings
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::sample_findings;

    fn found(text: &str) -> Vec<String> {
        sample_findings(Path::new("README.md"), text, "2026.12.0")
            .iter()
            .map(|finding| finding.render("versions"))
            .collect()
    }

    #[test]
    fn a_sample_naming_the_workspace_version_passes() {
        assert_eq!(found("a\nunchanged, written by Cairn 2026.12.0\n"), [""; 0]);
    }

    #[test]
    fn a_sample_naming_another_release_is_found_at_its_line() {
        assert_eq!(
            found("a\nunchanged, written by Cairn 2026.11.0\n"),
            [
                "README.md:2: versions: the `cairn info` sample is written by Cairn 2026.11.0, but \
                 the workspace version is \"2026.12.0\"",
            ],
        );
    }

    #[test]
    fn a_readme_with_no_sample_is_found() {
        assert_eq!(
            found("a\n"),
            [
                "README.md: versions: no `cairn info` sample prints `written by Cairn <version>`; \
                 restore the line, or drop the file from `SAMPLE_COPIES` and from the README loop \
                 in `.github/workflows/release.yml`",
            ],
        );
    }
}

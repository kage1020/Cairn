use super::*;

const DIAGNOSTIC_SOURCE: &str = r#"
pub enum DiagnosticCode { Parse, Unknown, Shared, Overlap, Unused, Cap, Floor }
impl Severity { pub fn as_str(self) -> &'static str { "error" } }
impl DiagnosticCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Parse => "E_PARSE",
            Self::Unknown => { "E_UNKNOWN" }
            Self::Shared => "E_SHARED",
            Self::Overlap => "E_OVERLAP",
            Self::Unused => "W_UNUSED",
            Self::Cap => "E_CAP",
            Self::Floor => "E_FLOOR",
        }
    }
    pub fn severity(self) -> Severity {
        match self {
            Self::Parse
            | Self::Unknown
            | Self::Shared
            | Self::Overlap
            | Self::Cap
            | Self::Floor => Severity::Error,
            Self::Unused => Severity::Warning,
        }
    }
}
"#;

const RAISED_BY_SOURCE: &str = "
pub fn check() {}
#[cfg(test)]
mod tests {
    fn raised_by(code: DiagnosticCode) -> RaisedBy {
        match code {
            C::Parse => RaisedBy::Parser,
            C::Unknown | C::Unused => RaisedBy::Resolver,
            C::Shared => RaisedBy::ResolverAndLowering,
            C::Overlap => RaisedBy::LoweringOnly,
            C::Cap => RaisedBy::NeedsVersionTable,
            C::Floor => RaisedBy::NeedsTarget,
        }
    }
}
";

const PARITY_SOURCE: &str = r#"
const PROLOGUE: &str = "@cairn 2026.06\n";
const PARSER_FIXTURES: &[(&str, Source)] = &[("E_PARSE", Source::Whole("struct ["))];
const SYNTACTIC_FIXTURES: &[(&str, Source)] = &[];
const INTENDED_TARGET_FIXTURES: &[(&str, Source)] = &[(
    // A comment inside a row.
    "E_CAP",
    Source::Whole("@intended_targets"),
)];
const RESOLVER_FIXTURES: &[(&str, Source)] = &[
    ("E_UNKNOWN", Source::WithPrologue("a")),
    ("E_UNKNOWN", Source::WithPrologue("b")),
    ("E_SHARED", Source::WithPrologue("c")),
];
pub(crate) const LOWERING_FIXTURES: &[(&str, Pin, Source)] =
    &[("E_OVERLAP", UNPINNED, Source::WithPrologue("site"))];
"#;

fn parse(source: &str) -> syn::File {
    syn::parse_file(source).unwrap()
}

fn sample_codes() -> Vec<Code> {
    codes(&parse(DIAGNOSTIC_SOURCE), &parse(RAISED_BY_SOURCE)).unwrap()
}

fn findings(parity: &str) -> Vec<String> {
    render(&compare(&sample_codes(), &tables(&parse(parity))))
}

fn render(findings: &[Finding]) -> Vec<String> {
    findings
        .iter()
        .map(|finding| finding.render(RULE.name))
        .collect()
}

fn summary(codes: &[Code]) -> Vec<(&str, bool, &str)> {
    codes
        .iter()
        .map(|code| (code.spelling.as_str(), code.is_error, code.pass.as_str()))
        .collect()
}

#[test]
fn each_variant_joins_its_spelling_severity_and_pass() {
    assert_eq!(
        summary(&sample_codes()),
        [
            ("E_CAP", true, "NeedsVersionTable"),
            ("E_FLOOR", true, "NeedsTarget"),
            ("E_OVERLAP", true, "LoweringOnly"),
            ("E_PARSE", true, "Parser"),
            ("E_SHARED", true, "ResolverAndLowering"),
            ("E_UNKNOWN", true, "Resolver"),
            ("W_UNUSED", false, "Resolver"),
        ]
    );
}

/// A table's name and line, with each row's code and line, and each unread row's line.
type TableLines<'a> = (&'a str, usize, Vec<(&'a str, usize)>, Vec<usize>);

#[test]
fn rows_are_read_from_each_fixtures_const_with_their_lines() {
    let tables = tables(&parse(PARITY_SOURCE));
    let rows: Vec<TableLines> = tables
        .iter()
        .map(|(name, table)| {
            let rows = table
                .rows
                .as_ref()
                .expect("an array")
                .iter()
                .map(|row| (row.code.as_str(), row.line))
                .collect();
            (name.as_str(), table.line, rows, table.unread.clone())
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("INTENDED_TARGET_FIXTURES", 5, vec![("E_CAP", 7)], vec![]),
            ("LOWERING_FIXTURES", 15, vec![("E_OVERLAP", 16)], vec![]),
            ("PARSER_FIXTURES", 3, vec![("E_PARSE", 3)], vec![]),
            (
                "RESOLVER_FIXTURES",
                10,
                vec![("E_UNKNOWN", 11), ("E_UNKNOWN", 12), ("E_SHARED", 13)],
                vec![],
            ),
            ("SYNTACTIC_FIXTURES", 4, vec![], vec![]),
        ]
    );
}

#[test]
fn every_error_with_a_row_in_its_pass_table_is_clean() {
    assert_eq!(findings(PARITY_SOURCE), Vec::<String>::new());
}

#[test]
fn an_error_with_no_row_in_its_pass_table_is_a_finding() {
    let parity = PARITY_SOURCE.replace(
        r#"("E_OVERLAP", UNPINNED, Source::WithPrologue("site"))"#,
        "",
    );
    assert_eq!(
        findings(&parity),
        [format!(
            "{PARITY}:15: parity-fixtures: `E_OVERLAP` has no row in `LOWERING_FIXTURES`; add a \
             fixture `check` refuses with it alone"
        )]
    );
}

#[test]
fn a_row_must_name_an_error_of_its_table_pass() {
    let parity = PARITY_SOURCE.replace(
        "const SYNTACTIC_FIXTURES: &[(&str, Source)] = &[];",
        r#"const SYNTACTIC_FIXTURES: &[(&str, Source)] = &[
    ("E_OVERLAP", Source::Whole("a")),
    ("W_UNUSED", Source::Whole("b")),
    ("E_FLOOR", Source::Whole("c")),
    ("E_NOWHERE", Source::Whole("d")),
];"#,
    );
    assert_eq!(
        findings(&parity),
        [
            format!(
                "{PARITY}:5: parity-fixtures: `E_OVERLAP` in `SYNTACTIC_FIXTURES` is raised by \
                 `RaisedBy::LoweringOnly`; move the row to `LOWERING_FIXTURES`"
            ),
            format!(
                "{PARITY}:6: parity-fixtures: `W_UNUSED` in `SYNTACTIC_FIXTURES` is a warning, \
                 which refuses nothing; drop the row"
            ),
            format!(
                "{PARITY}:7: parity-fixtures: `E_FLOOR` in `SYNTACTIC_FIXTURES` is raised by \
                 `RaisedBy::NeedsTarget`, which `check` never runs; drop the row"
            ),
            format!(
                "{PARITY}:8: parity-fixtures: `E_NOWHERE` in `SYNTACTIC_FIXTURES` is no \
                 `DiagnosticCode`"
            ),
        ]
    );
}

#[test]
fn a_table_no_pass_names_and_a_missing_table_are_findings() {
    let parity = PARITY_SOURCE.replace("const SYNTACTIC_FIXTURES", "const SYNTAX_FIXTURES");
    assert_eq!(
        findings(&parity),
        [
            format!(
                "{PARITY}:4: parity-fixtures: `SYNTAX_FIXTURES` is no pass's table; name the pass \
                 it holds in this rule's `TABLES`"
            ),
            format!(
                "{PARITY}: parity-fixtures: found no `const SYNTACTIC_FIXTURES` table of fixtures"
            ),
        ]
    );
    let parity = PARITY_SOURCE.replace(
        "const SYNTACTIC_FIXTURES: &[(&str, Source)] = &[];",
        "const SYNTACTIC_FIXTURES: &[(&str, Source)] = &[];\n\
         const EXTRA_FIXTURES: &[(&str, Source)] = &[(\"E_PARSE\", Source::Whole(\"\"))];",
    );
    assert_eq!(
        findings(&parity),
        [format!(
            "{PARITY}:5: parity-fixtures: `EXTRA_FIXTURES` is no pass's table; name the pass it \
             holds in this rule's `TABLES`"
        )]
    );
}

#[test]
fn a_pass_the_rule_does_not_know_is_a_finding() {
    let raised_by = RAISED_BY_SOURCE.replace("RaisedBy::LoweringOnly", "RaisedBy::Elsewhere");
    let codes = codes(&parse(DIAGNOSTIC_SOURCE), &parse(&raised_by)).unwrap();
    assert_eq!(
        render(&compare(&codes, &tables(&parse(PARITY_SOURCE)))),
        [format!(
            "{RAISED_BY}: parity-fixtures: `raised_by` gives `E_OVERLAP` the pass \
             `RaisedBy::Elsewhere`, which names no parity table; add the pass to this rule's \
             `TABLES`"
        )]
    );
}

#[test]
fn a_variant_raised_by_misses_or_a_missing_match_is_a_finding() {
    let raised_by =
        RAISED_BY_SOURCE.replace("            C::Floor => RaisedBy::NeedsTarget,\n", "");
    let error = codes(&parse(DIAGNOSTIC_SOURCE), &parse(&raised_by)).unwrap_err();
    assert_eq!(
        error.render(RULE.name),
        format!("{RAISED_BY}: parity-fixtures: `raised_by` has no arm for `DiagnosticCode::Floor`")
    );
    let error = codes(&parse(DIAGNOSTIC_SOURCE), &parse("pub fn check() {}")).unwrap_err();
    assert_eq!(
        error.render(RULE.name),
        format!(
            "{RAISED_BY}: parity-fixtures: found no `fn raised_by` over `match code` here or in \
             a module inline here; if it moved, point this rule's `RAISED_BY` at its file"
        )
    );
    let diagnostic = DIAGNOSTIC_SOURCE.replace("fn severity", "fn level");
    let error = codes(&parse(&diagnostic), &parse(RAISED_BY_SOURCE)).unwrap_err();
    assert_eq!(
        error.render(RULE.name),
        format!(
            "{DIAGNOSTIC}: parity-fixtures: found no `impl DiagnosticCode {{ fn severity }}` \
             over `match self`"
        )
    );
}

#[test]
fn a_code_both_resolver_and_lowering_raise_is_held_to_the_resolver_table() {
    let moved = PARITY_SOURCE
        .replace("    (\"E_SHARED\", Source::WithPrologue(\"c\")),\n", "")
        .replace(
            r#"&[("E_OVERLAP", UNPINNED, Source::WithPrologue("site"))]"#,
            r#"&[("E_OVERLAP", UNPINNED, Source::WithPrologue("site")), ("E_SHARED", UNPINNED, Source::WithPrologue("c"))]"#,
        );
    assert_eq!(
        findings(&moved),
        [
            format!(
                "{PARITY}:15: parity-fixtures: `E_SHARED` in `LOWERING_FIXTURES` is raised by \
                 `RaisedBy::ResolverAndLowering`; move the row to `RESOLVER_FIXTURES`"
            ),
            format!(
                "{PARITY}:10: parity-fixtures: `E_SHARED` has no row in `RESOLVER_FIXTURES`; add \
                 a fixture `check` refuses with it alone"
            ),
        ]
    );
}

#[test]
fn a_row_or_a_table_the_rule_cannot_read_is_a_finding_at_its_line() {
    let rows = PARITY_SOURCE
        .replace(
            r#"("E_UNKNOWN", Source::WithPrologue("a"))"#,
            r#"(UNKNOWN, Source::WithPrologue("a"))"#,
        )
        .replace(
            r#"("E_UNKNOWN", Source::WithPrologue("b"))"#,
            r#"row!("E_UNKNOWN")"#,
        );
    assert_eq!(
        findings(&rows),
        [11, 12].map(|line| format!(
            "{PARITY}:{line}: parity-fixtures: a row of `RESOLVER_FIXTURES` names its code with no \
             string literal, which this rule cannot read; make the row a tuple that starts with \
             the code's string"
        ))
    );
    let table = PARITY_SOURCE.replace(
        r#"&[("E_OVERLAP", UNPINNED, Source::WithPrologue("site"))]"#,
        "LOWERING",
    );
    assert_eq!(
        findings(&table),
        [format!(
            "{PARITY}:15: parity-fixtures: `LOWERING_FIXTURES` is no `&[…]` array of rows, which \
             this rule cannot read; write it as `&[(\"E_…\", …), …]`"
        )]
    );
}

#[test]
fn a_pattern_or_an_arm_value_the_rule_cannot_read_is_a_finding_at_its_line() {
    let pattern = RAISED_BY_SOURCE.replace("C::Floor => ", "_ => ");
    let error = codes(&parse(DIAGNOSTIC_SOURCE), &parse(&pattern)).unwrap_err();
    assert_eq!(
        error.render(RULE.name),
        format!(
            "{RAISED_BY}:12: parity-fixtures: an arm of `raised_by` matches a pattern other than \
             a variant's path, which this rule cannot read; name each variant, joined by `|`"
        )
    );
    let value = RAISED_BY_SOURCE.replace("RaisedBy::NeedsVersionTable", "pass()");
    let error = codes(&parse(DIAGNOSTIC_SOURCE), &parse(&value)).unwrap_err();
    assert_eq!(
        error.render(RULE.name),
        format!(
            "{RAISED_BY}:11: parity-fixtures: `raised_by`'s arm for `DiagnosticCode::Cap` gives \
             no path, which this rule cannot read; make the arm's value the variant it gives"
        )
    );
}

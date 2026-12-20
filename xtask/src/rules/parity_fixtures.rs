//! Every `Error` code a pass of `check` raises has a row in that pass's table in the CLI's parity
//! tests, and every row names such a code: each refusal a user can meet is pinned to read the
//! same from `check` and from the commands that build on it. Core's `raised_by` says which pass
//! raises a code, and its `DiagnosticCode` gives the code's spelling and severity.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use syn::spanned::Spanned;

use super::{Finding, Rule};
use crate::repo::Repo;

pub const RULE: Rule = Rule {
    name: "parity-fixtures",
    summary: "every Error code core's raised_by gives a pass of `check` has a row in that pass's \
              table in the CLI's parity tests, and every row names one",
    check,
};

const DIAGNOSTIC: &str = "crates/cairn-lang-core/src/diagnostic.rs";
const RAISED_BY: &str = "crates/cairn-lang-core/src/check/mod.rs";
const PARITY: &str = "crates/cairn-lang-cli/tests/cli/check/parity.rs";

/// The suffix of a parity table's name.
const TABLE_SUFFIX: &str = "_FIXTURES";

/// Where a pass's codes are pinned.
#[derive(Clone, Copy)]
enum Parity {
    /// In the parity table of this name.
    Table(&'static str),
    /// Nowhere, since `check` never runs the pass.
    NotRun,
}

/// Each pass `raised_by` names, with where its codes are pinned.
const TABLES: &[(&str, Parity)] = &[
    ("Parser", Parity::Table("PARSER_FIXTURES")),
    ("Syntactic", Parity::Table("SYNTACTIC_FIXTURES")),
    ("Resolver", Parity::Table("RESOLVER_FIXTURES")),
    ("ResolverAndLowering", Parity::Table("RESOLVER_FIXTURES")),
    ("LoweringOnly", Parity::Table("LOWERING_FIXTURES")),
    (
        "NeedsVersionTable",
        Parity::Table("INTENDED_TARGET_FIXTURES"),
    ),
    ("NeedsTarget", Parity::NotRun),
];

/// A diagnostic code, with what core says of it.
#[derive(Debug)]
struct Code {
    spelling: String,
    is_error: bool,
    pass: String,
}

/// A parity table: the line of its `const`, and its rows.
#[derive(Debug)]
struct Table {
    line: usize,
    /// Its rows, `None` when its value is no `&[…]` array.
    rows: Option<Vec<Row>>,
    /// The line of each row that names its code with no string literal.
    unread: Vec<usize>,
}

/// Why the arms of a function's `match` could not be read.
#[derive(Debug, PartialEq, Eq)]
enum Unread {
    /// The function is missing, or its body does not end with a `match`.
    NoMatch,
    /// An arm's pattern, at this line, is no variant's path.
    Pattern(usize),
}

/// A parity table's row: the code it names, at its line.
#[derive(Debug)]
struct Row {
    code: String,
    line: usize,
}

fn check(repo: &Repo) -> Vec<Finding> {
    let read = |path: &str| {
        let source = repo
            .read(Path::new(path))
            .map_err(|error| Finding::new(path, None, error))?;
        syn::parse_file(&source)
            .map_err(|error| Finding::new(path, Some(error.span().start().line), error.to_string()))
    };
    let parsed = read(DIAGNOSTIC).and_then(|diagnostic| {
        let raised_by = read(RAISED_BY)?;
        let parity = read(PARITY)?;
        let codes = codes(&diagnostic, &raised_by)?;
        Ok((codes, tables(&parity)))
    });
    match parsed {
        Ok((codes, tables)) => compare(&codes, &tables),
        Err(finding) => vec![finding],
    }
}

/// Every variant of `DiagnosticCode`, from `diagnostic`'s `as_str` and `severity` and
/// `raised_by`'s `raised_by`.
///
/// # Errors
///
/// When a match is missing or unreadable, or misses a variant another one has.
fn codes(diagnostic: &syn::File, raised_by: &syn::File) -> Result<Vec<Code>, Finding> {
    let refusal = |path: &str, function: &str, error: Unread, missing: String| match error {
        Unread::NoMatch => Finding::new(path, None, missing),
        Unread::Pattern(line) => Finding::new(
            path,
            Some(line),
            format!(
                "an arm of `{function}` matches a pattern other than a variant's path, which this \
                 rule cannot read; name each variant, joined by `|`"
            ),
        ),
    };
    let in_diagnostic = |name| {
        arms(method(&diagnostic.items, "DiagnosticCode", name).map(|function| &function.block))
            .map_err(|error| {
                refusal(
                    DIAGNOSTIC,
                    name,
                    error,
                    format!("found no `impl DiagnosticCode {{ fn {name} }}` over `match self`"),
                )
            })
    };
    let spellings = in_diagnostic("as_str")?;
    let severities = in_diagnostic("severity")?;
    let passes = arms(function(&raised_by.items, "raised_by").map(|function| &*function.block))
        .map_err(|error| {
            refusal(
                RAISED_BY,
                "raised_by",
                error,
                "found no `fn raised_by` over `match code` here or in a module inline here; if it \
                 moved, point this rule's `RAISED_BY` at its file"
                    .to_owned(),
            )
        })?;
    spellings
        .into_iter()
        .map(|(variant, spelling)| {
            let spelling = literal(spelling).ok_or_else(|| {
                Finding::new(
                    DIAGNOSTIC,
                    Some(spelling.span().start().line),
                    format!("`as_str` spells `{variant}` with no string literal"),
                )
            })?;
            let severity = arm_path(&severities, DIAGNOSTIC, "severity", &variant)?;
            let pass = arm_path(&passes, RAISED_BY, "raised_by", &variant)?;
            Ok(Code {
                spelling,
                is_error: severity == "Error",
                pass,
            })
        })
        .collect()
}

/// The last segment of the path `function`'s arm for `variant` gives, in the file at `path`.
///
/// # Errors
///
/// When `function` has no arm for `variant`, or the arm gives no path.
fn arm_path(
    arms: &BTreeMap<String, &syn::Expr>,
    path: &str,
    function: &str,
    variant: &str,
) -> Result<String, Finding> {
    let Some(body) = arms.get(variant) else {
        return Err(Finding::new(
            path,
            None,
            format!("`{function}` has no arm for `DiagnosticCode::{variant}`"),
        ));
    };
    last_ident(body).ok_or_else(|| {
        Finding::new(
            path,
            Some(body.span().start().line),
            format!(
                "`{function}`'s arm for `DiagnosticCode::{variant}` gives no path, which this \
                 rule cannot read; make the arm's value the variant it gives"
            ),
        )
    })
}

/// Each `const …_FIXTURES` array, by its name.
fn tables(parity: &syn::File) -> BTreeMap<String, Table> {
    parity
        .items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Const(item) if item.ident.to_string().ends_with(TABLE_SUFFIX) => {
                let (rows, unread) = match rows(&item.expr) {
                    Some((rows, unread)) => (Some(rows), unread),
                    None => (None, Vec::new()),
                };
                let table = Table {
                    line: item.ident.span().start().line,
                    rows,
                    unread,
                };
                Some((item.ident.to_string(), table))
            }
            _ => None,
        })
        .collect()
}

/// The first string literal of each tuple in a `&[…]` array, with the line of each element that
/// is no tuple led by one; `None` for an expression that is no such array.
fn rows(expr: &syn::Expr) -> Option<(Vec<Row>, Vec<usize>)> {
    let syn::Expr::Reference(reference) = expr else {
        return None;
    };
    let syn::Expr::Array(array) = &*reference.expr else {
        return None;
    };
    let (mut rows, mut unread) = (Vec::new(), Vec::new());
    for row in &array.elems {
        match row {
            syn::Expr::Tuple(tuple) => match tuple.elems.first() {
                Some(syn::Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(code),
                    ..
                })) => rows.push(Row {
                    code: code.value(),
                    line: code.span().start().line,
                }),
                _ => unread.push(row.span().start().line),
            },
            _ => unread.push(row.span().start().line),
        }
    }
    Some((rows, unread))
}

/// The findings of holding `tables` to `codes`.
fn compare(codes: &[Code], tables: &BTreeMap<String, Table>) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut wanted: BTreeMap<&str, BTreeSet<&str>> = TABLES
        .iter()
        .filter_map(|(_, parity)| match parity {
            Parity::Table(table) => Some((*table, BTreeSet::new())),
            Parity::NotRun => None,
        })
        .collect();
    for code in codes {
        match table_of(&code.pass) {
            Some(Parity::Table(table)) if code.is_error => {
                wanted.entry(table).or_default().insert(&code.spelling);
            }
            Some(_) => {}
            None => findings.push(Finding::new(
                RAISED_BY,
                None,
                format!(
                    "`raised_by` gives `{}` the pass `RaisedBy::{}`, which names no parity \
                     table; add the pass to this rule's `TABLES`",
                    code.spelling, code.pass
                ),
            )),
        }
    }
    for (name, table) in tables {
        if !wanted.contains_key(name.as_str()) {
            findings.push(Finding::new(
                PARITY,
                Some(table.line),
                format!(
                    "`{name}` is no pass's table; name the pass it holds in this rule's `TABLES`"
                ),
            ));
        }
    }
    for (name, wanted) in &wanted {
        let Some(table) = tables.get(*name) else {
            findings.push(Finding::new(
                PARITY,
                None,
                format!("found no `const {name}` table of fixtures"),
            ));
            continue;
        };
        let Some(rows) = &table.rows else {
            findings.push(Finding::new(
                PARITY,
                Some(table.line),
                format!(
                    "`{name}` is no `&[…]` array of rows, which this rule cannot read; write it as \
                     `&[(\"E_…\", …), …]`"
                ),
            ));
            continue;
        };
        for &line in &table.unread {
            findings.push(Finding::new(
                PARITY,
                Some(line),
                format!(
                    "a row of `{name}` names its code with no string literal, which this rule \
                     cannot read; make the row a tuple that starts with the code's string"
                ),
            ));
        }
        for row in rows {
            if !wanted.contains(row.code.as_str())
                && let Some(message) = misplaced(&row.code, name, codes)
            {
                findings.push(Finding::new(PARITY, Some(row.line), message));
            }
        }
        // An unread row may be the one a code lacks.
        if !table.unread.is_empty() {
            continue;
        }
        let named: BTreeSet<&str> = rows.iter().map(|row| row.code.as_str()).collect();
        for code in wanted.difference(&named) {
            findings.push(Finding::new(
                PARITY,
                Some(table.line),
                format!(
                    "`{code}` has no row in `{name}`; add a fixture `check` refuses with it alone"
                ),
            ));
        }
    }
    findings
}

/// Why `row` does not belong in `table`, and where it would; `None` when the code's pass is one
/// [`TABLES`] does not know, which is a finding of its own.
fn misplaced(row: &str, table: &str, codes: &[Code]) -> Option<String> {
    let Some(code) = codes.iter().find(|code| code.spelling == row) else {
        return Some(format!("`{row}` in `{table}` is no `DiagnosticCode`"));
    };
    if !code.is_error {
        return Some(format!(
            "`{row}` in `{table}` is a warning, which refuses nothing; drop the row"
        ));
    }
    Some(match table_of(&code.pass)? {
        Parity::Table(home) => format!(
            "`{row}` in `{table}` is raised by `RaisedBy::{}`; move the row to `{home}`",
            code.pass
        ),
        Parity::NotRun => format!(
            "`{row}` in `{table}` is raised by `RaisedBy::{}`, which `check` never runs; drop the \
             row",
            code.pass
        ),
    })
}

/// Where `pass`'s codes are pinned, or `None` for a pass [`TABLES`] does not know.
fn table_of(pass: &str) -> Option<Parity> {
    TABLES
        .iter()
        .find(|(known, _)| *known == pass)
        .map(|(_, parity)| *parity)
}

/// The inherent `impl` method `name` of the type `self_ty` among `items`.
fn method<'a>(items: &'a [syn::Item], self_ty: &str, name: &str) -> Option<&'a syn::ImplItemFn> {
    items.iter().find_map(|item| match item {
        syn::Item::Impl(item)
            if item.trait_.is_none()
                && matches!(&*item.self_ty, syn::Type::Path(path)
                    if path.path.is_ident(self_ty)) =>
        {
            item.items.iter().find_map(|item| match item {
                syn::ImplItem::Fn(function) if function.sig.ident == name => Some(function),
                _ => None,
            })
        }
        _ => None,
    })
}

/// The free function `name` among `items` or the inline modules they hold.
fn function<'a>(items: &'a [syn::Item], name: &str) -> Option<&'a syn::ItemFn> {
    items.iter().find_map(|item| match item {
        syn::Item::Fn(function) if function.sig.ident == name => Some(function),
        syn::Item::Mod(module) => module
            .content
            .as_ref()
            .and_then(|(_, items)| function(items, name)),
        _ => None,
    })
}

/// The arms of the `match` that `block` ends with, as each variant a pattern names with the arm's
/// body.
///
/// # Errors
///
/// When there is no `block` or it ends with no `match`, or a pattern is no variant's path.
fn arms(block: Option<&syn::Block>) -> Result<BTreeMap<String, &syn::Expr>, Unread> {
    let Some(syn::Stmt::Expr(syn::Expr::Match(matched), None)) =
        block.and_then(|block| block.stmts.last())
    else {
        return Err(Unread::NoMatch);
    };
    let mut arms = BTreeMap::new();
    for arm in &matched.arms {
        let cases = match &arm.pat {
            syn::Pat::Or(or) => or.cases.iter().collect(),
            pat => vec![pat],
        };
        for case in cases {
            let variant = match case {
                syn::Pat::Path(path) => path.path.segments.last(),
                _ => None,
            };
            let Some(variant) = variant else {
                return Err(Unread::Pattern(case.span().start().line));
            };
            arms.insert(variant.ident.to_string(), &*arm.body);
        }
    }
    Ok(arms)
}

/// A string literal's value, through a block holding only it.
fn literal(expr: &syn::Expr) -> Option<String> {
    match unblock(expr) {
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(literal),
            ..
        }) => Some(literal.value()),
        _ => None,
    }
}

/// The last segment of a path expression, through a block holding only it.
fn last_ident(expr: &syn::Expr) -> Option<String> {
    match unblock(expr) {
        syn::Expr::Path(path) => Some(path.path.segments.last()?.ident.to_string()),
        _ => None,
    }
}

fn unblock(expr: &syn::Expr) -> &syn::Expr {
    match expr {
        syn::Expr::Block(block) => match block.block.stmts.as_slice() {
            [syn::Stmt::Expr(inner, None)] => unblock(inner),
            _ => expr,
        },
        _ => expr,
    }
}

#[cfg(test)]
mod tests;

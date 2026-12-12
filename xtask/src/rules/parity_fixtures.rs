//! Every `Error` code a pass of `check` raises has a row in that pass's table in the CLI's parity
//! tests, and every row names such a code: each refusal a user can meet is pinned to read the
//! same from `check` and from the commands that build on it. Core's `raised_by` says which pass
//! raises a code, and its `DiagnosticCode` gives the code's spelling and severity.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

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
    rows: Vec<Row>,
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
/// When a match is missing, or misses a variant another one has.
fn codes(diagnostic: &syn::File, raised_by: &syn::File) -> Result<Vec<Code>, Finding> {
    let in_diagnostic = |name| {
        method(&diagnostic.items, "DiagnosticCode", name)
            .and_then(|function| arms(&function.block))
            .ok_or_else(|| {
                Finding::new(
                    DIAGNOSTIC,
                    None,
                    format!("found no `impl DiagnosticCode {{ fn {name} }}` over `match self`"),
                )
            })
    };
    let spellings = in_diagnostic("as_str")?;
    let severities = in_diagnostic("severity")?;
    let passes = function(&raised_by.items, "raised_by")
        .and_then(|function| arms(&function.block))
        .ok_or_else(|| {
            Finding::new(
                RAISED_BY,
                None,
                "found no `fn raised_by` over `match code`, in `mod tests`",
            )
        })?;
    spellings
        .into_iter()
        .map(|(variant, spelling)| {
            let missing = |path: &str, function: &str| {
                Finding::new(
                    path,
                    None,
                    format!("`{function}` has no arm for `DiagnosticCode::{variant}`"),
                )
            };
            let spelling = literal(spelling).ok_or_else(|| {
                Finding::new(
                    DIAGNOSTIC,
                    None,
                    format!("`as_str` spells `{variant}` with no string literal"),
                )
            })?;
            let severity = severities
                .get(&variant)
                .and_then(|severity| last_ident(severity))
                .ok_or_else(|| missing(DIAGNOSTIC, "severity"))?;
            let pass = passes
                .get(&variant)
                .and_then(|pass| last_ident(pass))
                .ok_or_else(|| missing(RAISED_BY, "raised_by"))?;
            Ok(Code {
                spelling,
                is_error: severity == "Error",
                pass,
            })
        })
        .collect()
}

/// Each `const …_FIXTURES` array, by its name.
fn tables(parity: &syn::File) -> BTreeMap<String, Table> {
    parity
        .items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Const(item) if item.ident.to_string().ends_with(TABLE_SUFFIX) => {
                let table = Table {
                    line: item.ident.span().start().line,
                    rows: rows(&item.expr),
                };
                Some((item.ident.to_string(), table))
            }
            _ => None,
        })
        .collect()
}

/// The first string literal of each tuple in a `&[…]` array.
fn rows(expr: &syn::Expr) -> Vec<Row> {
    let syn::Expr::Reference(reference) = expr else {
        return Vec::new();
    };
    let syn::Expr::Array(array) = &*reference.expr else {
        return Vec::new();
    };
    array
        .elems
        .iter()
        .filter_map(|row| match row {
            syn::Expr::Tuple(tuple) => match tuple.elems.first() {
                Some(syn::Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(code),
                    ..
                })) => Some(Row {
                    code: code.value(),
                    line: code.span().start().line,
                }),
                _ => None,
            },
            _ => None,
        })
        .collect()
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
    for (table, wanted) in &wanted {
        let Some(Table { rows, .. }) = tables.get(*table) else {
            findings.push(Finding::new(
                PARITY,
                None,
                format!("found no `const {table}` table of fixtures"),
            ));
            continue;
        };
        for row in rows {
            if !wanted.contains(row.code.as_str())
                && let Some(message) = misplaced(&row.code, table, codes)
            {
                findings.push(Finding::new(PARITY, Some(row.line), message));
            }
        }
        let named: BTreeSet<&str> = rows.iter().map(|row| row.code.as_str()).collect();
        for code in wanted.difference(&named) {
            findings.push(Finding::new(
                PARITY,
                None,
                format!(
                    "`{code}` has no row in `{table}`; add a fixture `check` refuses with it \
                     alone"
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

/// The arms of the `match` a function body ends with, as each variant a pattern names with the
/// arm's body.
fn arms(block: &syn::Block) -> Option<BTreeMap<String, &syn::Expr>> {
    let Some(syn::Stmt::Expr(syn::Expr::Match(matched), None)) = block.stmts.last() else {
        return None;
    };
    let mut arms = BTreeMap::new();
    for arm in &matched.arms {
        let cases = match &arm.pat {
            syn::Pat::Or(or) => or.cases.iter().collect(),
            pat => vec![pat],
        };
        for case in cases {
            let syn::Pat::Path(path) = case else {
                return None;
            };
            arms.insert(path.path.segments.last()?.ident.to_string(), &*arm.body);
        }
    }
    Some(arms)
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

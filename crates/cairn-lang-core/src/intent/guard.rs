//! The lines an `@edition` guard holds that a build reads
//! (`spec/versioning-editions` "An `@edition` guard holds the escape hatch").

use std::collections::HashMap;

use crate::ast::{Arg, Item, Statement, ValueKind};
use crate::edition::Edition;
use crate::error::Span;

use super::{MemberRole, role_of};

/// Whether a line of `role` writing `args` is of the escape-hatch layer: a raw member, a
/// `raw_repeat`, a `spawn`, a Tier 0 part, or a line whose role reads the `nbt={...}` compound it
/// writes.
fn is_escape_hatch_line(role: &MemberRole, args: &[Arg]) -> bool {
    role.is_escape_hatch()
        || (role.reads_nbt()
            && args
                .iter()
                .any(|arg| arg.key == "nbt" && matches!(arg.value.kind, ValueKind::Nbt(_))))
}

/// Whether `line`, standing directly under an `@edition` guard, is one the guard may not hold, so
/// that no build reads it or anything indented under it, and no check but the guard's own, beyond
/// matching against it an edit that selects nothing.
pub(crate) fn refused_under_guard(line: &Statement) -> bool {
    match line {
        Statement::Generic { keyword, args, .. } => {
            let role = role_of(keyword);
            !is_escape_hatch_line(&role, args) && !matches!(role, MemberRole::Other(_))
        }
        Statement::Logic { .. }
        | Statement::UnboundLogic { .. }
        | Statement::AssertTruth { .. }
        | Statement::AssertAlways { .. }
        | Statement::AssertLatency { .. } => true,
        // The parser refuses a guard directly under a guard.
        Statement::EditionGuard { .. } => false,
    }
}

/// Each line of `body` a build may read, with a guard's lines in the guard's place, paired with the
/// edition of the guard it stands under.
pub(crate) fn guarded_lines(
    body: &[Statement],
) -> impl Iterator<Item = (Option<Edition>, &Statement)> {
    body.iter().flat_map(|statement| {
        let (edition, lines) = match statement {
            Statement::EditionGuard {
                edition, children, ..
            } => (Some(*edition), children.as_slice()),
            line => (None, std::slice::from_ref(line)),
        };
        lines
            .iter()
            .filter(move |line| edition.is_none() || !refused_under_guard(line))
            .map(move |line| (edition, line))
    })
}

/// A line an `@edition` guard may not hold, with the guard it stands under.
pub(crate) struct RefusedLine<'a> {
    /// The refused line, which takes along whatever is indented under it.
    pub(crate) line: &'a Statement,
    /// The edition the guard names.
    pub(crate) edition: Edition,
    /// The guard's line.
    pub(crate) guard: &'a Span,
}

/// Each line of `body` that an `@edition` guard refuses, wherever the guard stands, in source
/// order.
pub(crate) fn refused_lines(body: &[Statement]) -> Vec<RefusedLine<'_>> {
    let mut out = Vec::new();
    find_guards(body, &mut out);
    out
}

/// Add to `out` the lines refused by each guard in `body`, or indented under a line of it.
fn find_guards<'a>(body: &'a [Statement], out: &mut Vec<RefusedLine<'a>>) {
    for statement in body {
        match statement {
            Statement::EditionGuard {
                edition,
                children,
                span,
            } => {
                for line in children {
                    guarded(line, *edition, span, out);
                }
            }
            Statement::Generic { children, .. } => find_guards(children, out),
            Statement::Logic { .. }
            | Statement::UnboundLogic { .. }
            | Statement::AssertTruth { .. }
            | Statement::AssertAlways { .. }
            | Statement::AssertLatency { .. } => {}
        }
    }
}

/// Add `line`, standing under the `edition` guard at `guard`, to `out` when the guard refuses it,
/// and else the lines refused under it.
fn guarded<'a>(
    line: &'a Statement,
    edition: Edition,
    guard: &'a Span,
    out: &mut Vec<RefusedLine<'a>>,
) {
    if refused_under_guard(line) {
        out.push(RefusedLine {
            line,
            edition,
            guard,
        });
        return;
    }
    let Statement::Generic {
        keyword,
        args,
        children,
        ..
    } = line
    else {
        return;
    };
    let escape_hatch = is_escape_hatch_line(&role_of(keyword), args);
    for child in children {
        match child {
            // A member under the line is judged elsewhere, and a guard under either judges its own.
            Statement::Generic { .. } | Statement::EditionGuard { .. } => {
                find_guards(std::slice::from_ref(child), out);
            }
            logic_or_assert if escape_hatch => guarded(logic_or_assert, edition, guard, out),
            Statement::Logic { .. }
            | Statement::UnboundLogic { .. }
            | Statement::AssertTruth { .. }
            | Statement::AssertAlways { .. }
            | Statement::AssertLatency { .. } => {}
        }
    }
}

/// The line start of each member line of a `struct` or `def` body that a refused line takes
/// along, its own among them, mapped to the refused line's span.
pub(super) fn refused_member_lines(items: &[Item]) -> HashMap<usize, Span> {
    fn take_along(line: &Statement, refusal: &Span, out: &mut HashMap<usize, Span>) {
        match line {
            Statement::Generic { children, span, .. } => {
                out.insert(span.start, refusal.clone());
                for child in children {
                    take_along(child, refusal, out);
                }
            }
            Statement::EditionGuard { children, .. } => {
                for child in children {
                    take_along(child, refusal, out);
                }
            }
            Statement::Logic { .. }
            | Statement::UnboundLogic { .. }
            | Statement::AssertTruth { .. }
            | Statement::AssertAlways { .. }
            | Statement::AssertLatency { .. } => {}
        }
    }
    let mut out = HashMap::new();
    for item in items {
        if let Item::Struct { body, .. } | Item::Def { body, .. } = item {
            for refused in refused_lines(body) {
                take_along(refused.line, refused.line.span(), &mut out);
            }
        }
    }
    out
}

/// The `struct` and `def` items of `items` that hold a line a guard refuses, with the lines of
/// every `@edition` guard written where the guard stands.
pub(super) fn without_guards(items: &[Item]) -> Vec<Item> {
    fn unguarded(body: &[Statement]) -> Vec<Statement> {
        body.iter()
            .flat_map(|line| match line {
                Statement::EditionGuard { children, .. } => unguarded(children),
                Statement::Generic { .. } => {
                    let mut line = line.clone();
                    if let Statement::Generic { children, .. } = &mut line {
                        *children = unguarded(children);
                    }
                    vec![line]
                }
                Statement::Logic { .. }
                | Statement::UnboundLogic { .. }
                | Statement::AssertTruth { .. }
                | Statement::AssertAlways { .. }
                | Statement::AssertLatency { .. } => vec![line.clone()],
            })
            .collect()
    }
    items
        .iter()
        .filter_map(|item| {
            let (Item::Struct { body, .. } | Item::Def { body, .. }) = item else {
                return None;
            };
            if refused_lines(body).is_empty() {
                return None;
            }
            let mut item = item.clone();
            if let Item::Struct { body, .. } | Item::Def { body, .. } = &mut item {
                *body = unguarded(body);
            }
            Some(item)
        })
        .collect()
}

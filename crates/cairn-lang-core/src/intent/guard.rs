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
pub(crate) fn is_escape_hatch_line(role: &MemberRole, args: &[Arg]) -> bool {
    role.is_escape_hatch()
        || (role.reads_nbt()
            && args
                .iter()
                .any(|arg| arg.key == "nbt" && matches!(arg.value.kind, ValueKind::Nbt(_))))
}

/// Whether `line`, standing directly under an `@edition` guard, is one the guard may not hold, so
/// that no build or other check reads it or anything indented under it.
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

/// The line start of each member line a refused guarded line takes along, its own among them,
/// mapped to the refused line's span.
pub(super) fn refused_member_lines(items: &[Item]) -> HashMap<usize, Span> {
    fn visit(line: &Statement, refusal: Option<&Span>, out: &mut HashMap<usize, Span>) {
        match line {
            Statement::Generic { children, span, .. } => {
                if let Some(refusal) = refusal {
                    out.insert(span.start, refusal.clone());
                }
                for child in children {
                    visit(child, refusal, out);
                }
            }
            Statement::EditionGuard { children, .. } => {
                for child in children {
                    let own = refused_under_guard(child).then(|| child.span());
                    visit(child, refusal.or(own), out);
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
        if let Item::Struct { body, .. } | Item::Def { body, .. } | Item::Site { body, .. } = item {
            for line in body {
                visit(line, None, &mut out);
            }
        }
    }
    out
}

/// `items` with the lines of every `@edition` guard written where the guard stands, those it
/// refuses among them.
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
        .map(|item| {
            let mut item = item.clone();
            if let Item::Struct { body, .. } | Item::Def { body, .. } | Item::Site { body, .. } =
                &mut item
            {
                *body = unguarded(body);
            }
            item
        })
        .collect()
}

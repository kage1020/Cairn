//! `connect` ends whose port stands on a line an `@edition` guard refuses
//! (`spec/components-editing-sites` "Ports and `connect`").

use std::collections::HashMap;

use crate::ast::{Value, ValueKind};
use crate::error::Span;

use super::{DefIr, IntentModule, Member, MemberRole};

/// A `connect` end naming an `id=` that, in the def it reaches, a door or window refused under an
/// `@edition` guard carries and no member a build reads does.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RefusedPort {
    /// The end, `PLACE.PORT` as the row writes it.
    pub(crate) end: Span,
    /// The refused line, which is the door or window or takes it along.
    pub(crate) line: Span,
    /// What the end would name.
    pub(crate) unguarded: UnguardedPort,
}

/// What a [`RefusedPort`]'s end would name, were every guard's lines written outside it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UnguardedPort {
    /// One port.
    One,
    /// This many ports, so none in particular.
    Ambiguous(usize),
    /// A door or window where no port stands, such as under a `level` inside another.
    NoPort,
}

/// The refused ports of `module`'s `connect` rows, `unguarded` and `refusals` as
/// [`super::edit::select_refused`] reads them.
pub(super) fn refused_ports(
    module: &IntentModule,
    unguarded: &IntentModule,
    refusals: &HashMap<usize, Span>,
) -> Vec<RefusedPort> {
    let mut out = Vec::new();
    for site in &module.sites {
        for (row, connect) in site.placements.iter().enumerate() {
            if !matches!(connect.role, MemberRole::Connect) {
                continue;
            }
            for end in &connect.positional {
                let Some((def, port)) = placed_def(end, &site.placements[..row], &module.defs)
                else {
                    continue;
                };
                // By span, since a def repeating another's name may be the only one with a guard.
                let Some(unguarded) = unguarded.defs.iter().find(|d| d.span == def.span) else {
                    continue;
                };
                let read = at_any_depth(&def.members);
                if read.iter().any(|member| member.id.as_deref() == Some(port)) {
                    continue;
                }
                let refusal = |member: &Member| {
                    let carrying = member.id.as_deref() == Some(port) && member.role.is_opening();
                    carrying.then(|| refusals.get(&member.span.start)).flatten()
                };
                let ports: Vec<&Span> = unguarded
                    .port_candidates()
                    .filter_map(|(_, member)| refusal(member))
                    .collect();
                let (mut lines, unguarded) = match ports.len() {
                    0 => {
                        let members = at_any_depth(&unguarded.members);
                        let lines = members.into_iter().filter_map(refusal).collect();
                        (lines, UnguardedPort::NoPort)
                    }
                    1 => (ports, UnguardedPort::One),
                    n => (ports, UnguardedPort::Ambiguous(n)),
                };
                // One refused `level` may take along several.
                lines.dedup();
                out.extend(lines.into_iter().map(|line| RefusedPort {
                    end: end.span.clone(),
                    line: line.clone(),
                    unguarded,
                }));
            }
        }
    }
    out
}

/// The def the place of the `<place>.<port>` value `end` uses, with the port's id, `above` being
/// the rows above the `connect`.
fn placed_def<'a>(
    end: &'a Value,
    above: &[Member],
    defs: &'a [DefIr],
) -> Option<(&'a DefIr, &'a str)> {
    let ValueKind::DotRef(dot) = &end.kind else {
        return None;
    };
    let [port] = dot.tail() else {
        return None;
    };
    let place = above.iter().find(|row| {
        matches!(row.role, MemberRole::Place) && row.id.as_deref() == Some(dot.head())
    })?;
    let name = place.arguments.get("use")?.value.as_label_str()?;
    let def = defs.iter().find(|def| def.name == name)?;
    Some((def, port.as_str()))
}

/// Each of `members` and of those indented under them, in source order.
fn at_any_depth(members: &[Member]) -> Vec<&Member> {
    members
        .iter()
        .flat_map(|member| std::iter::once(member).chain(at_any_depth(&member.children.members)))
        .collect()
}

//! `connect` ends whose port stands on a line an `@edition` guard refuses
//! (`spec/components-editing-sites` "Ports and `connect`").

use std::collections::HashMap;

use crate::ast::{Value, ValueKind};
use crate::error::Span;

use super::{DefIr, IntentModule, Member, MemberRole};

/// A `connect` end naming an `id=` that, in the def it reaches, only a door or window refused under
/// an `@edition` guard carries.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RefusedPort {
    /// The end, `PLACE.PORT` as the row writes it.
    pub(crate) end: Span,
    /// The refused line, which is the door or window or takes it along.
    pub(crate) line: Span,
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
                if carries(&def.members, port) {
                    continue;
                }
                for (_, member) in unguarded.port_candidates() {
                    if member.id.as_deref() == Some(port)
                        && let Some(line) = refusals.get(&member.span.start)
                    {
                        out.push(RefusedPort {
                            end: end.span.clone(),
                            line: line.clone(),
                        });
                    }
                }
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

/// Whether a member of `members`, at any depth, carries `id`.
fn carries(members: &[Member], id: &str) -> bool {
    members
        .iter()
        .any(|member| member.id.as_deref() == Some(id) || carries(&member.children.members, id))
}

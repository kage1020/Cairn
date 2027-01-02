//! The `nesting` pass: an indented body that never reaches the build. Only a `level` directly in a
//! `struct` or `def` body, and the `raw_block` and `raw_fill` lines under a `raw_repeat`, have a
//! reader; every other body is dropped before any block lands. A `level` inside a `level` whose
//! body holds nothing is reported too, since it groups nothing either way.

use crate::diagnostic::{Diagnostic, DiagnosticCode, DiagnosticNote};
use crate::error::Span;
use crate::intent::{Actuator, BodyKind, IntentModule, Member, MemberRole};
use crate::prose::or_list;

use super::DiagnosticSink;

/// Why an indented body will not reach the build.
#[derive(Debug, Clone, Copy)]
enum Loss {
    NotAGroupingConstruct,
    LevelInsideLevel,
    LevelWithoutOffset,
    NotRepeatable,
}

pub(super) fn run(ir: &IntentModule, sink: &mut DiagnosticSink) {
    for body in ir.bodies() {
        walk(body.members, body.kind, false, sink);
    }
}

fn walk(members: &[Member], scope: BodyKind, inside_level: bool, sink: &mut DiagnosticSink) {
    for member in members {
        // `keyword_allowlist` and `member_scope` own these rows.
        if matches!(member.role, MemberRole::Other(_)) || !member.role.is_read_in(scope) {
            continue;
        }
        let (Some(first), Some(last)) = (
            member.children.members.first(),
            member.children.members.last(),
        ) else {
            // A `logic` or `assert` line under it still reaches synthesis.
            if inside_level
                && matches!(member.role, MemberRole::Level)
                && member.children.is_empty()
            {
                report_empty_level(member, sink);
            }
            continue;
        };
        if matches!(member.role, MemberRole::RawRepeat) {
            for child in &member.children.members {
                if child.role.is_repeatable() {
                    walk(std::slice::from_ref(child), scope, true, sink);
                } else if !matches!(child.role, MemberRole::Other(_))
                    && child.role.is_read_in(scope)
                {
                    report(member, child, child, Loss::NotRepeatable, scope, sink);
                }
            }
            continue;
        }
        match loss(member, inside_level) {
            Some(loss) => report(member, first, last, loss, scope, sink),
            None => walk(&member.children.members, scope, true, sink),
        }
    }
}

/// Whether this member's indented body reaches the build, for a role its body reads.
pub(super) fn body_reaches_the_build(member: &Member, inside_level: bool) -> bool {
    loss(member, inside_level).is_none()
}

/// Whether `child`, indented under `member` in a body that reaches the build, reaches it too.
pub(super) fn child_reaches_the_build(member: &Member, child: &Member) -> bool {
    !matches!(member.role, MemberRole::RawRepeat) || child.role.is_repeatable()
}

fn loss(member: &Member, inside_level: bool) -> Option<Loss> {
    if matches!(member.role, MemberRole::RawRepeat) {
        return None;
    }
    if !matches!(member.role, MemberRole::Level) {
        return Some(Loss::NotAGroupingConstruct);
    }
    if inside_level {
        return Some(Loss::LevelInsideLevel);
    }
    if member.level_row().is_none() {
        return Some(Loss::LevelWithoutOffset);
    }
    None
}

fn report(
    member: &Member,
    first: &Member,
    last: &Member,
    loss: Loss,
    scope: BodyKind,
    sink: &mut DiagnosticSink,
) {
    let keyword = member.role.keyword();
    let count = member.children.members.len();
    let subject = if count == 1 { "member" } else { "members" };
    let span = Span {
        start: first.span.start,
        end: subtree_end(last),
    };
    let (primary, advice) = match (loss, scope) {
        (Loss::NotAGroupingConstruct, BodyKind::Site) => (
            format!(
                "`{keyword}` does not group members: the {count} {subject} indented under it {} not part of the site",
                if count == 1 { "is" } else { "are" },
            ),
            "a `site` body is a flat list of `place` and `connect` rows — dedent these to the site's own indentation".to_owned(),
        ),
        (Loss::NotAGroupingConstruct, BodyKind::Geometry) => (
            geometry_primary(&format!("`{keyword}` does not group members"), count, subject),
            "only a `level` groups members inside a `struct` or `def` body — move these out to the enclosing body, or into a `level`".to_owned(),
        ),
        (Loss::NotRepeatable, _) => (
            geometry_primary(
                &format!(
                    "`{keyword}` writes again only the `raw_block` and `raw_fill` lines under it, \
                     not a `{}`",
                    first.role.keyword(),
                ),
                1,
                "member",
            ),
            format!(
                "move the `{}` out of the `{keyword}`, to the body that holds the `{keyword}`",
                first.role.keyword(),
            ),
        ),
        (Loss::LevelInsideLevel, _) => (
            geometry_primary("a `level` inside another `level` does not group members", count, subject),
            "flatten the two levels into one, or give this level's members their own `level y=N` in the enclosing body".to_owned(),
        ),
        (Loss::LevelWithoutOffset, _) => match (member.written("at"), member.written("y")) {
            (Some(raw), _) => (
                geometry_primary(
                    &format!("the `level`'s `at=` is {}, not a cell to place its children at", raw.value.describe()),
                    count,
                    subject,
                ),
                "write `at=x,y,z`, the low corner of the footprint its `size=` gives and the row it stands on".to_owned(),
            ),
            (None, Some(raw)) => (
                geometry_primary(
                    &format!("the `level`'s `y=` is {}, not a row to place its children at", raw.value.describe()),
                    count,
                    subject,
                ),
                "write `y=N`, where N is a non-negative integer height above the body's floor".to_owned(),
            ),
            (None, None) => (
                geometry_primary("`level` has no `y=` or `at=` to place its children at", count, subject),
                "add `y=N`, where N is a non-negative integer height above the body's floor, or `at=x,y,z size=WxH` to stand them on a footprint of their own".to_owned(),
            ),
        },
    };
    let mut notes = vec![
        DiagnosticNote {
            span: Some(member.span.clone()),
            message: format!("`{keyword}` declared here"),
        },
        DiagnosticNote {
            span: None,
            message: advice,
        },
    ];
    if scope == BodyKind::Geometry {
        notes.push(DiagnosticNote {
            span: None,
            message: format!(
                "these members are not gone: they still take a theme binding, and any `-> sig.NAME` \
                 tail, `logic` line, or binding under {} still reaches redstone synthesis. What \
                 they do not produce is blocks",
                or_list(
                    &Actuator::ALL
                        .iter()
                        .map(|actuator| format!("`{}=`", actuator.key()))
                        .collect::<Vec<_>>()
                )
                .unwrap_or_default(),
            ),
        });
    }
    sink.push(Diagnostic {
        code: DiagnosticCode::UnsupportedNesting,
        span,
        primary,
        notes,
        data: None,
    });
}

/// Reports a `level` inside a `level` whose body holds nothing, at its own line.
fn report_empty_level(level: &Member, sink: &mut DiagnosticSink) {
    sink.push(Diagnostic {
        code: DiagnosticCode::UnsupportedNesting,
        span: level.span.clone(),
        primary: "a `level` inside another `level` does not group members: the line produces no \
                  blocks"
            .to_owned(),
        notes: vec![DiagnosticNote {
            span: None,
            message: "delete the line, or move it out to the enclosing body as a `level y=N` \
                      with the members it should raise indented under it"
                .to_owned(),
        }],
        data: None,
    });
}

fn geometry_primary(reason: &str, count: usize, subject: &str) -> String {
    format!(
        "{reason}: the {count} {subject} indented under it {} no blocks",
        if count == 1 { "produces" } else { "produce" },
    )
}

/// Last byte of `member`'s subtree; [`Member::span`] covers its own line only.
fn subtree_end(member: &Member) -> usize {
    member
        .children
        .members
        .last()
        .map_or(member.span.end, |last| {
            subtree_end(last).max(member.span.end)
        })
}

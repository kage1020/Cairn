//! The `edition_guard` pass: a known member outside the escape-hatch layer, or a `logic` or
//! `assert` line, under an `@edition` guard, since the semantic layer is edition-neutral, and an
//! `nbt={...}` compound no guard holds, since it is edition-specific
//! (`spec/versioning-editions` "An `@edition` guard holds the escape hatch").

use crate::ast::{Item, Module, Statement, ValueKind};
use crate::diagnostic::{Diagnostic, DiagnosticCode, DiagnosticNote};
use crate::intent::{
    BodyKind, IntentModule, Member, MemberRole, RefusedLine, UnguardedPort, refused_lines,
};

use super::DiagnosticSink;

pub(super) fn run(module: &Module, ir: &IntentModule, sink: &mut DiagnosticSink) {
    for item in &module.items {
        match item {
            Item::Struct { body, .. } | Item::Def { body, .. } | Item::Site { body, .. } => {
                for refused in refused_lines(body) {
                    sink.push(refusal(&refused, ir));
                }
            }
            Item::Theme { .. } => {}
        }
    }
    for body in ir.bodies() {
        unguarded_nbt(body.members, body.kind, false, sink);
    }
}

/// One `E_NBT_OUTSIDE_EDITION_GUARD` per `nbt={...}` compound a member of a role that reads one
/// writes outside every guard; a role that reads none gets `E_UNKNOWN_ARGUMENT` instead.
fn unguarded_nbt(
    members: &[Member],
    body: BodyKind,
    inside_level: bool,
    sink: &mut DiagnosticSink,
) {
    for member in members {
        // `member_scope::walk`'s gates: such a row is already reported, subtree and all.
        if member.edition_guard.is_some()
            || matches!(member.role, MemberRole::Other(_))
            || !member.role.is_read_in(body)
        {
            continue;
        }
        if member.role.reads_nbt()
            && let Some(nbt) = member.written("nbt")
            && matches!(nbt.value.kind, ValueKind::Nbt(_))
        {
            let keyword = member.role.keyword();
            sink.push(Diagnostic {
                code: DiagnosticCode::NbtOutsideEditionGuard,
                span: nbt.span.clone(),
                primary: format!(
                    "`{keyword}` writes an `nbt={{...}}` compound outside an `@edition` guard: the \
                     compound spells one edition's field names, and the semantic layer is \
                     edition-neutral"
                ),
                notes: vec![DiagnosticNote {
                    span: None,
                    message: "indent the line under `@edition java` or `@edition bedrock`, the \
                              edition whose field names the compound spells, or drop `nbt=`"
                        .into(),
                }],
                data: None,
            });
        }
        if super::nesting::body_reaches_the_build(member, inside_level) {
            for child in &member.children.members {
                if super::nesting::child_reaches_the_build(member, child) {
                    unguarded_nbt(std::slice::from_ref(child), body, true, sink);
                }
            }
        }
    }
}

/// The note, on a refused line, at a `connect` end whose `id=` the line, or one indented under it,
/// carries.
fn refused_port_message(unguarded: UnguardedPort) -> String {
    match unguarded {
        UnguardedPort::One => "this end of the `connect` would name this line, or one indented \
                               under it, were every guard's lines written outside it, so it names \
                               no port while the line stands under the guard"
            .into(),
        UnguardedPort::Ambiguous(n) => format!(
            "this end of the `connect` would name {n} doors or windows, this line or one indented \
             under it among them, were every guard's lines written outside it: rename all but one, \
             so that each port is uniquely addressable"
        ),
        UnguardedPort::NoPort => {
            "this end of the `connect` names the `id=` of this line, or of one indented under it, \
             which would be no port even were every guard's lines written outside it: a port is a \
             door or window in the body of the `def` or directly under one of its `level`s, so move \
             it there too"
                .into()
        }
    }
}

/// The finding on `refused`, noting each edit that selects no member and would the line, or one
/// indented under it, were every guard's lines written outside it, and each `connect` end naming an
/// `id=` that only such a line carries.
fn refusal(refused: &RefusedLine<'_>, ir: &IntentModule) -> Diagnostic {
    let what = match refused.line {
        Statement::Generic { keyword, .. } => format!("a `{keyword}`"),
        Statement::Logic { .. } | Statement::UnboundLogic { .. } => "a `logic` line".to_owned(),
        Statement::AssertTruth { .. }
        | Statement::AssertAlways { .. }
        | Statement::AssertLatency { .. } => "an `assert` line".to_owned(),
        Statement::EditionGuard { .. } => unreachable!("a guard never stands directly in a guard"),
    };
    let mut notes = vec![
        DiagnosticNote {
            span: Some(refused.guard.clone()),
            message: "the guard opens here".into(),
        },
        DiagnosticNote {
            span: None,
            message: "dedent the line out of the guard so that every edition builds it, and \
                      bind what differs per edition from a `theme NAME_java` and a `theme \
                      NAME_bedrock`; the guard is for `raw_block`, `raw_fill`, `raw_repeat`, \
                      `spawn`, the Tier 0 parts `repeater`, `comparator`, `redstone_torch` and \
                      `redstone_dust`, and an entity's line that writes `nbt={...}`"
                .into(),
        },
    ];
    notes.extend(
        ir.edits
            .iter()
            .filter(|edit| edit.refused_lines.contains(refused.line.span()))
            .map(|edit| DiagnosticNote {
                span: Some(edit.span.clone()),
                message: "this edit would select this line, or one indented under it, were every \
                          guard's lines written outside it, so it changes nothing while the line \
                          stands under the guard"
                    .into(),
            }),
    );
    notes.extend(
        ir.refused_ports
            .iter()
            .filter(|port| port.line == *refused.line.span())
            .map(|port| DiagnosticNote {
                span: Some(port.end.clone()),
                message: refused_port_message(port.unguarded),
            }),
    );
    Diagnostic {
        code: DiagnosticCode::SemanticInEditionGuard,
        span: refused.line.span().clone(),
        primary: format!(
            "{what} stands under an `@edition {}` guard, which holds only the escape-hatch \
             layer: the semantic layer is edition-neutral",
            refused.edition
        ),
        notes,
        data: None,
    }
}

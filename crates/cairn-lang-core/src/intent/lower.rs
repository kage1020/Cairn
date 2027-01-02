//! AST → Intent IR lowering, which is total: validation belongs to `crate::check`.

use indexmap::IndexMap;

use crate::ast::{Arg, Item, Module, Statement, ThemeRule, ValueKind};

use super::addressing::assign_addresses;
use super::edit::{apply_edits, select_refused};
use super::guard::{refused_member_lines, without_guards};
use super::member::{Destination, LabelKey, args_to_map, destination};
use super::refused_port::refused_ports;
use super::{
    Arguments, AssertIr, DefIr, IntentModule, IntentState, LogicBinding, Member, MemberBody,
    SelectorRule, SemanticLevel, SiteIr, Size, StructIr, ThemeIr, ValueWithSpan,
    refused_under_guard, role_of,
};

/// Lower a parsed [`Module`] into its [`IntentModule`] form, at [`SemanticLevel::Grouped`], with
/// its `edit` lines applied.
#[must_use]
pub fn lower(module: &Module) -> IntentModule {
    let mut intent = lower_items(module);
    apply_edits(&mut intent, &module.edits);
    let refusals = refused_member_lines(&module.items);
    if !refusals.is_empty() {
        let unguarded = lower_items(&Module {
            headers: Vec::new(),
            items: without_guards(&module.items),
            edits: Vec::new(),
        });
        select_refused(&mut intent, &unguarded, &refusals);
        intent.refused_ports = refused_ports(&intent, &unguarded, &refusals);
    }
    intent
}

/// `module`'s items in their [`IntentModule`] form, with none of its `edit` lines applied.
fn lower_items(module: &Module) -> IntentModule {
    let mut themes = Vec::new();
    let mut defs = Vec::new();
    let mut sites = Vec::new();
    let mut structs = Vec::new();

    for item in &module.items {
        match item {
            Item::Theme {
                name, body, span, ..
            } => themes.push(lower_theme(name, body, span.clone())),
            Item::Def {
                name,
                args,
                body,
                span,
                ..
            } => defs.push(lower_def(name, args, body, span.clone())),
            Item::Site {
                name, body, span, ..
            } => sites.push(lower_site(name, body, span.clone())),
            Item::Struct {
                name,
                args,
                body,
                span,
                ..
            } => structs.push(lower_struct(name, args, body, span.clone())),
        }
    }

    IntentModule {
        semantic_level: SemanticLevel::Grouped,
        headers: module.headers.clone(),
        themes,
        defs,
        sites,
        structs,
        edits: Vec::new(),
        refused_ports: Vec::new(),
        as_written: None,
    }
}

fn lower_theme(name: &str, body: &[ThemeRule], span: crate::error::Span) -> ThemeIr {
    let mut slots: IndexMap<String, ValueWithSpan> = IndexMap::new();
    let mut slot_arguments: IndexMap<String, IndexMap<String, ValueWithSpan>> = IndexMap::new();
    let mut selectors = Vec::new();

    for rule in body {
        match rule {
            ThemeRule::Slot {
                slot,
                value,
                arguments,
                ..
            } => {
                slots.insert(slot.clone(), ValueWithSpan::from_value(value.clone()));
                if arguments.is_empty() {
                    slot_arguments.shift_remove(slot);
                } else {
                    slot_arguments.insert(slot.clone(), args_to_map(arguments));
                }
            }
            ThemeRule::Selector {
                keyword,
                attrs,
                bindings,
                span: rule_span,
                ..
            } => {
                selectors.push(SelectorRule {
                    keyword: keyword.clone(),
                    attrs: args_to_map(attrs),
                    written_attrs: attrs.clone(),
                    bindings: args_to_map(bindings),
                    span: rule_span.clone(),
                });
            }
        }
    }

    ThemeIr {
        name: name.to_owned(),
        slots,
        slot_arguments,
        selectors,
        span,
    }
}

fn lower_struct(
    name: &str,
    header_args: &[Arg],
    body: &[Statement],
    span: crate::error::Span,
) -> StructIr {
    let HeaderBreakdown { size, args } = split_size(header_args);
    let MemberBody {
        mut members,
        logic,
        asserts,
    } = lower_body(body);
    let footprint = size.as_ref().map(|size| (size.w.get(), size.h.get()));
    assign_addresses(&mut members, footprint, None);
    StructIr {
        name: name.to_owned(),
        size,
        args,
        members,
        logic,
        asserts,
        span,
    }
}

fn lower_def(
    name: &str,
    header_args: &[Arg],
    body: &[Statement],
    span: crate::error::Span,
) -> DefIr {
    let HeaderBreakdown { size, args } = split_size(header_args);
    let MemberBody {
        mut members,
        logic,
        asserts,
    } = lower_body(body);
    let footprint = size.as_ref().map(|size| (size.w.get(), size.h.get()));
    assign_addresses(&mut members, footprint, None);
    DefIr {
        name: name.to_owned(),
        size,
        args,
        members,
        logic,
        asserts,
        span,
    }
}

fn lower_site(name: &str, body: &[Statement], span: crate::error::Span) -> SiteIr {
    let MemberBody {
        members,
        logic,
        asserts,
    } = lower_body(body);
    SiteIr {
        name: name.to_owned(),
        placements: members,
        logic,
        asserts,
        span,
    }
}

struct HeaderBreakdown {
    size: Option<Size>,
    args: IndexMap<String, ValueWithSpan>,
}

fn split_size(header_args: &[Arg]) -> HeaderBreakdown {
    let mut size = None;
    let mut args: IndexMap<String, ValueWithSpan> = IndexMap::new();
    for arg in header_args {
        // A repeated `size=WxH` is dropped here; `check::duplicate` reports it from the AST.
        if arg.key == "size"
            && let ValueKind::Size { w, h } = &arg.value.kind
        {
            if size.is_none() {
                size = Some(Size {
                    w: *w,
                    h: *h,
                    span: arg.value.span.clone(),
                });
            }
            continue;
        }
        args.insert(
            arg.key.clone(),
            ValueWithSpan::from_value(arg.value.clone()),
        );
    }
    HeaderBreakdown { size, args }
}

fn lower_body(body: &[Statement]) -> MemberBody {
    let mut out = MemberBody::default();
    for stmt in body {
        push_statement(stmt, &mut out);
    }
    out
}

/// Append one body statement to a [`MemberBody`], grouped by flavour.
fn push_statement(stmt: &Statement, out: &mut MemberBody) {
    match stmt {
        Statement::Generic { .. } => out.members.push(lower_member(stmt)),
        Statement::Logic { lhs, rhs, span } => out.logic.push(LogicBinding {
            lhs: lhs.clone(),
            rhs: rhs.clone(),
            span: span.clone(),
        }),
        Statement::UnboundLogic { .. } => {}
        Statement::AssertTruth {
            inputs,
            output,
            rows,
            span,
            ..
        } => out.asserts.push(AssertIr::Truth {
            inputs: inputs.clone(),
            output: output.clone(),
            rows: rows.clone(),
            span: span.clone(),
        }),
        Statement::AssertAlways {
            antecedent,
            consequent,
            within,
            span,
            ..
        } => out.asserts.push(AssertIr::Always {
            antecedent: antecedent.clone(),
            consequent: consequent.clone(),
            within: *within,
            span: span.clone(),
        }),
        Statement::AssertLatency {
            from,
            to,
            bound,
            span,
            ..
        } => out.asserts.push(AssertIr::Latency {
            from: from.clone(),
            to: to.clone(),
            bound: *bound,
            span: span.clone(),
        }),
        // The guard's lines join the body it stands in, except a refused one, which no build reads.
        Statement::EditionGuard {
            edition, children, ..
        } => {
            let first = out.members.len();
            for child in children.iter().filter(|child| !refused_under_guard(child)) {
                push_statement(child, out);
            }
            // The parser refuses a guard directly under a guard, so none of these has one yet.
            for member in &mut out.members[first..] {
                member.edition_guard = Some(*edition);
                drop_logic(&mut member.children);
            }
        }
    }
}

/// Clear the `logic` and `assert` lines of `body` and of every body under it, which `check`
/// refuses under a guarded member.
fn drop_logic(body: &mut MemberBody) {
    body.logic.clear();
    body.asserts.clear();
    for member in &mut body.members {
        drop_logic(&mut member.children);
    }
}

fn lower_member(stmt: &Statement) -> Member {
    let Statement::Generic {
        keyword,
        selector,
        positional,
        args,
        binding,
        children,
        span,
    } = stmt
    else {
        // `push_statement` never sends one here; lowering stays total all the same.
        let mut body = MemberBody::default();
        push_statement(stmt, &mut body);
        return placeholder_member_carrying(body, stmt.span().clone());
    };

    let role = role_of(keyword);
    let mut id = None;
    let mut class = None;
    let mut mat_slot = None;
    let mut arguments = Arguments::new();
    let mut intent_state = IntentState::new();

    for arg in args {
        let value = ValueWithSpan::from_value(arg.value.clone());
        match destination(&role, &arg.key, &value) {
            Destination::Label(key, label) => {
                let field = match key {
                    LabelKey::Id => &mut id,
                    LabelKey::Class => &mut class,
                    LabelKey::MatSlot => &mut mat_slot,
                };
                // The first label wins; a repeat stays an argument, for `E_DUPLICATE_ARG`.
                if field.is_none() {
                    *field = Some(label);
                } else {
                    arguments.insert(arg.key.clone(), value);
                }
            }
            Destination::State => intent_state.insert(arg.key.clone(), value),
            Destination::Argument => arguments.insert(arg.key.clone(), value),
        }
    }

    let lowered_selector = selector.as_ref().map(|attrs| args_to_map(attrs));
    let lowered_children = lower_body(children);

    Member {
        id: id.map(|label| label.name),
        class: class.map(|label| label.name),
        address: None,
        role,
        mat_slot,
        selector: lowered_selector,
        positional: positional.clone(),
        binding: binding.clone(),
        arguments,
        intent_state,
        children: lowered_children,
        edition_guard: None,
        span: span.clone(),
    }
}

/// A synthetic `Other` member holding `body`, for a statement that is not a member line.
fn placeholder_member_carrying(body: MemberBody, span: crate::error::Span) -> Member {
    Member {
        id: None,
        class: None,
        address: None,
        role: super::MemberRole::Other(String::new()),
        mat_slot: None,
        selector: None,
        positional: Vec::new(),
        binding: None,
        arguments: Arguments::new(),
        intent_state: IntentState::new(),
        children: body,
        edition_guard: None,
        span,
    }
}

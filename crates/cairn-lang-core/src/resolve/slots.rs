//! Theme slot findings: a `mat_slot=` the bound theme does not declare, a
//! slot or selector binding value that is not a material token, and a
//! selector that matched nothing.

use std::collections::HashSet;

use indexmap::IndexMap;

use crate::ast::{Value, ValueKind};
use crate::diagnostic::{Diagnostic, DiagnosticCode, DiagnosticNote};
use crate::intent::{Member, MemberRole, ValueWithSpan, role_of};
use crate::prose::{and_list, selector_text};
use crate::suggest::{
    TokenVocabulary, did_you_mean, did_you_mean_note, named_token, nearest_match, nearest_token,
};

use super::binding::{
    MEMBER_FORMS, ThemeBinding, TokenKind, classify_token, form_word, member_form,
};
use super::theme_reference::Softening;

/// The `E_UNRESOLVED_SLOT` for `slot`, listing every slot resolution accepts: the bound variant's,
/// then the sibling variants' that an unpinned build also takes.
pub(super) fn unresolved_slot_diag(
    slot: &str,
    theme_name: &str,
    member: &Member,
    available_slots: &IndexMap<String, ValueWithSpan>,
    softening: Option<&Softening>,
) -> Diagnostic {
    let mut from_siblings: Vec<&str> = softening
        .into_iter()
        .flat_map(|softening| &softening.slots)
        .map(String::as_str)
        .filter(|name| !available_slots.contains_key(*name))
        .collect();
    from_siblings.sort_unstable();
    let declared: Vec<&str> = available_slots
        .keys()
        .map(String::as_str)
        .chain(from_siblings)
        .collect();
    // Each edition's build binds its own variant, so a slot none declares is missing from each.
    let (theme, add_to) = match softening {
        Some(Softening {
            logical, variants, ..
        }) => {
            let listed: Vec<String> = variants.keys().map(|name| format!("`{name}`")).collect();
            (
                format!("any variant of theme `{logical}`"),
                format!("themes {}", and_list(&listed).unwrap_or_default()),
            )
        }
        None => (
            format!("theme `{theme_name}`"),
            format!("theme `{theme_name}`"),
        ),
    };
    let mut notes = Vec::with_capacity(3);
    notes.extend(suggested_slot(slot, &declared, softening));
    notes.push(DiagnosticNote {
        span: None,
        message: match (declared.is_empty(), softening) {
            (true, Some(Softening { logical, .. })) => {
                format!("no variant of theme `{logical}` declares a slot")
            }
            (true, None) => format!("theme `{theme_name}` declares no slots"),
            (false, _) => format!("expected one of: {}", declared.join(", ")),
        },
    });
    notes.push(DiagnosticNote {
        span: None,
        message: if declared.is_empty() {
            format!("add `slot {slot} -> @...` to {add_to}")
        } else {
            format!("add `slot {slot} -> @...` to {add_to} or correct the slot name")
        },
    });
    // A slot an edit wrote is reported at the edit's value, once however many members it reaches.
    let span = member
        .mat_slot
        .as_ref()
        .map(|written| &written.span)
        .filter(|value| value.start < member.span.start || member.span.end < value.end)
        .unwrap_or(&member.span);
    Diagnostic {
        code: DiagnosticCode::UnresolvedSlot,
        span: span.clone(),
        primary: format!("`mat_slot={slot}` is not declared in {theme}"),
        notes,
        data: None,
    }
}

/// The did-you-mean note on `slot`: the nearest of `declared`, a slot every edition's variant
/// declares first on a tie, else with the variants that declare it and those that lack it.
fn suggested_slot(
    slot: &str,
    declared: &[&str],
    softening: Option<&Softening>,
) -> Option<DiagnosticNote> {
    let Some(Softening { variants, .. }) = softening else {
        return nearest_match(slot, declared.iter().copied()).map(did_you_mean_note);
    };
    let declaring = |name: &str| {
        variants
            .values()
            .filter(|slots| slots.contains(name))
            .count()
    };
    // A slot no edition's variant declares is refused by each edition's build, so none is offered.
    let (shared, partial): (Vec<&str>, Vec<&str>) = declared
        .iter()
        .copied()
        .filter(|name| declaring(name) > 0)
        .partition(|name| declaring(name) == variants.len());
    // `nearest_match` keeps the first of equally near candidates, so a shared slot wins a tie.
    let name = nearest_match(slot, shared.iter().chain(&partial).copied())?;
    if shared.contains(&name) {
        return Some(did_you_mean_note(name));
    }
    let named = |held: bool| -> Vec<String> {
        variants
            .iter()
            .filter(|(_, slots)| slots.contains(name) == held)
            .map(|(variant, _)| format!("`{variant}`"))
            .collect()
    };
    Some(DiagnosticNote {
        span: None,
        message: format!(
            "{} ({} declares it, so add it to {} too)",
            did_you_mean(name),
            and_list(&named(true)).unwrap_or_default(),
            and_list(&named(false)).unwrap_or_default(),
        ),
    })
}

/// Slot values that are neither material tokens nor member forms, selector binding values that are
/// not material tokens, and member form arguments the form does not take, in every declared theme,
/// shadowed ones included; a key its keyword does not bind is `check::arguments`' to report.
pub(super) fn check_slot_targets(
    themes: &[ThemeBinding],
    vocabulary: Option<&dyn TokenVocabulary>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for theme in themes {
        for (slot_name, v) in &theme.slots {
            if let Some(keys) = member_form(&v.value) {
                let arguments = theme.slot_arguments.get(slot_name);
                for (key, value) in arguments.into_iter().flatten() {
                    if !keys.contains(&key.as_str()) {
                        diagnostics.push(unknown_form_argument(key, value, &v.value, keys));
                    }
                }
                continue;
            }
            if classify_token(&v.value) == TokenKind::NotAToken {
                diagnostics.push(not_a_material_token(
                    format!(
                        "slot `{slot_name}` in theme `{}` does not bind to a canonical or abstract material token",
                        theme.name,
                    ),
                    v,
                    meant_value(
                        &v.value,
                        MEMBER_FORMS.iter().map(|(form, _)| *form),
                        vocabulary,
                    )
                    .as_deref(),
                    format!(
                        "expected a `@canonical_block` or `@abstract.material` value, or the \
                         member form {}, which a `hologram` is built as",
                        MEMBER_FORMS
                            .iter()
                            .map(|(form, _)| format!("`{form}`"))
                            .collect::<Vec<_>>()
                            .join(" or ")
                    ),
                ));
            }
        }
        for sel in &theme.selectors {
            let role = role_of(&sel.keyword);
            for (key, v) in &sel.bindings {
                if role.binding_key(key).is_some()
                    && classify_token(&v.value) == TokenKind::NotAToken
                {
                    diagnostics.push(not_a_material_token(
                        format!(
                            "`{key}=` on `{selector}` in theme `{theme}` does not bind to a canonical or abstract material token",
                            selector = selector_text(&sel.keyword, &sel.written_attrs),
                            theme = theme.name,
                        ),
                        v,
                        meant_value(&v.value, [], vocabulary).as_deref(),
                        "expected a `@canonical_block` or `@abstract.material` value".to_owned(),
                    ));
                }
            }
        }
    }
}

/// What a bare word or dotted name written where a material token belongs most likely meant: the
/// token `vocabulary` names it as, else the nearest of `forms`, the member forms that value may
/// take, else the nearest token of `vocabulary`; `None` for a value of another kind.
fn meant_value<'a>(
    value: &Value,
    forms: impl IntoIterator<Item = &'a str>,
    vocabulary: Option<&dyn TokenVocabulary>,
) -> Option<String> {
    let word = match &value.kind {
        ValueKind::Ident(word) => word.clone(),
        ValueKind::DotRef(dotted) => dotted.to_string(),
        _ => return None,
    };
    if let Some(token) = vocabulary.and_then(|vocabulary| named_token(&word, vocabulary)) {
        return Some(token);
    }
    nearest_match(&word, forms)
        .map(str::to_owned)
        .or_else(|| nearest_token(&word, vocabulary?))
}

/// The `E_UNKNOWN_SLOT_TARGET` on `value`, which `primary` says binds no material token, `meant`
/// names the value it most likely meant, and `expected` says what would be valid.
fn not_a_material_token(
    primary: String,
    value: &ValueWithSpan,
    meant: Option<&str>,
    expected: String,
) -> Diagnostic {
    let mut notes: Vec<DiagnosticNote> = meant.map(did_you_mean_note).into_iter().collect();
    notes.push(DiagnosticNote {
        span: None,
        message: expected,
    });
    Diagnostic {
        code: DiagnosticCode::UnknownSlotTarget,
        span: value.span.clone(),
        primary,
        notes,
        data: None,
    }
}

/// The `E_UNKNOWN_ARGUMENT` for `key=`, which the member form `form` does not take.
fn unknown_form_argument(
    key: &str,
    value: &ValueWithSpan,
    form: &crate::ast::Value,
    keys: &[&str],
) -> Diagnostic {
    let form = form_word(form);
    let mut notes: Vec<DiagnosticNote> = nearest_match(key, keys.iter().copied())
        .map(did_you_mean_note)
        .into_iter()
        .collect();
    notes.push(DiagnosticNote {
        span: None,
        message: format!(
            "the member form `{form}` takes {}; the `hologram` line places it and writes its text",
            keys.iter()
                .map(|key| format!("`{key}=`"))
                .collect::<Vec<_>>()
                .join(" and ")
        ),
    });
    Diagnostic {
        code: DiagnosticCode::UnknownArgument,
        span: value.span.clone(),
        primary: format!("member form `{form}` takes no `{key}=`"),
        notes,
        data: None,
    }
}

/// Selectors that matched no member, in bound themes only: a shadowed body never took part.
pub(super) fn check_unmatched_selectors(
    themes: &IndexMap<String, ThemeBinding>,
    applied_themes: &HashSet<String>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for theme in themes.values() {
        // A theme no scope applies matched nothing vacuously.
        if !applied_themes.contains(&theme.name) {
            continue;
        }
        for sel in &theme.selectors {
            // `E_UNKNOWN_KEYWORD` already covers this span.
            if matches!(role_of(&sel.keyword), MemberRole::Other(_)) {
                continue;
            }
            if sel.matched_member_spans.is_empty() {
                diagnostics.push(Diagnostic {
                    code: DiagnosticCode::ThemeSelectorUnmatched,
                    span: sel.source_span.clone(),
                    primary: format!(
                        "theme selector `{selector}` in `{theme}` does not match any member",
                        selector = selector_text(&sel.keyword, &sel.written_attrs),
                        theme = theme.name,
                    ),
                    notes: vec![DiagnosticNote {
                        span: None,
                        message: "remove the selector or relax its attribute filters".to_owned(),
                    }],
                    data: None,
                });
            }
        }
    }
}

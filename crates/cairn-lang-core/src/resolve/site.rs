//! A `site` body: each `place` resolved against its `def` and `theme=`, and unplaced `def`s.

use std::collections::HashSet;

use indexmap::IndexMap;

use crate::ast::ValueKind;
use crate::diagnostic::{Diagnostic, DiagnosticCode, DiagnosticData, DiagnosticNote};
use crate::edition::Edition;
use crate::error::Span;
use crate::furniture;
use crate::ids::{FORBIDDEN_IDENT_PUNCTUATION, IdError, PlaceId, shown_char, shown_text};
use crate::intent::{DefIr, IntentModule, Member, MemberRole, SiteIr};
use crate::prose::{and_list, windows_device_name_note};

use super::connect::{PlaceIds, resolve_connect_row};
use super::resolution::{ScopeResolution, ValidatedConnect, place_scope_key};
use super::scope::{ResolveCtx, record_slot_readers, resolve_struct_or_def};
use super::theme_reference::bind_place_theme;
use super::theme_variant::strip_edition_suffix;
use super::unresolved_ref::unresolved_ref_diag;

pub(super) fn resolve_site_placements(
    site: &SiteIr,
    ir: &IntentModule,
    edition: Option<Edition>,
    scopes: &mut IndexMap<String, ScopeResolution>,
    used_defs: &mut HashSet<String>,
    connects: &mut Vec<ValidatedConnect>,
    ctx: &mut ResolveCtx<'_>,
) {
    let defs = ir.defs.as_slice();
    // Filled in source order, so `east_of=` and `north_of=` can name only a prior place.
    let mut seen_place_ids: IndexMap<String, Span> = IndexMap::new();
    // Ids refused with `E_INVALID_PLACE_ID`, each with its first row.
    let mut refused_place_ids: IndexMap<String, Span> = IndexMap::new();
    // `place_id` → `use=` def name, for a `connect` row's port lookup.
    let mut place_def: IndexMap<String, String> = IndexMap::new();

    let def_names: Vec<&str> = defs.iter().map(|d| d.name.as_str()).collect();
    let theme_names: Vec<String> = ctx.themes.keys().cloned().collect();
    let declared = declared_rows(site);

    for member in &site.placements {
        if matches!(member.role, MemberRole::Connect) {
            resolve_connect_row(
                member,
                &site.name,
                ir,
                PlaceIds {
                    seen: &seen_place_ids,
                    refused: &refused_place_ids,
                    declared: &declared,
                },
                &place_def,
                connects,
                ctx.diagnostics,
            );
            continue;
        }
        if !matches!(member.role, MemberRole::Place) {
            // `check::member_scope` reports this as `E_MISPLACED_MEMBER`.
            continue;
        }

        // Recorded before any refusal of the row, so its `def` does not also earn `W_UNUSED_DEF`.
        let use_target = member
            .arguments
            .get("use")
            .and_then(|written| Some((written.value.as_label_str()?, &written.span)));
        let use_def = use_target.and_then(|(name, _)| defs.iter().find(|d| d.name == name));
        if let Some(def) = use_def {
            used_defs.insert(def.name.clone());
        }

        let Some(place_id) = usable_place_id(
            member,
            &site.name,
            &declared,
            &seen_place_ids,
            &mut refused_place_ids,
            ctx.diagnostics,
        ) else {
            continue;
        };
        seen_place_ids.insert(place_id.to_owned(), member.span.clone());

        // Before any cross-scope lookup, so the structural problem is reported first.
        if !validate_place_origin(
            member,
            &site.name,
            Some(place_id),
            &declared,
            &seen_place_ids,
            &refused_place_ids,
            ctx.diagnostics,
        ) {
            continue;
        }

        let theme_target = member
            .written("theme")
            .and_then(|written| Some((written.value.as_label_str()?, &written.span)));

        // A missing or mistyped `use=` is `incomplete_place_diag`'s or `check::type_mismatch`'s to
        // report.
        if let (Some((use_name, use_span)), None) = (use_target, use_def) {
            ctx.diagnostics
                .push(unknown_def_diag(use_span.clone(), use_name, &def_names));
        }

        // No default: the module's single theme stands in only for struct and def scopes.
        let Some((theme_name, theme_span)) = theme_target else {
            continue;
        };
        let bound = bind_place_theme(
            theme_name,
            theme_span,
            edition,
            ctx.themes,
            &theme_names,
            ctx.reported_missing,
            ctx.diagnostics,
        );
        let Some(def) = use_def else {
            continue;
        };
        // Whether or not a variant binds, so the theme's rows are judged by what the def reads.
        let logical = strip_edition_suffix(theme_name).0;
        record_slot_readers(&def.members, defs, logical, true, ctx.readers);
        let Some(bound) = bound else {
            continue;
        };
        ctx.diagnostics.extend(bound.rebound);

        let resolution = resolve_struct_or_def(
            &def.members,
            Some(bound.name.as_str()),
            bound.softened.as_ref(),
            ctx,
        );
        scopes
            .entry(place_scope_key(&site.name, place_id))
            .or_insert(resolution);
        place_def.insert(place_id.to_owned(), def.name.clone());
    }
}

/// The `E_UNRESOLVED_PLACE_REF` at `span`, the `use=` value of a `site`'s `place` row, which names
/// none of `def_names`, the file's defs.
fn unknown_def_diag(span: Span, use_name: &str, def_names: &[&str]) -> Diagnostic {
    let library = furniture::def(use_name).is_some();
    let primary = if library {
        format!("`use={use_name}` names no def of this file")
    } else {
        format!("`use={}` references an unknown def", shown_text(use_name))
    };
    let mut diagnostic = unresolved_ref_diag(
        DiagnosticCode::UnresolvedPlaceRef,
        &primary,
        span,
        use_name,
        def_names.iter().copied(),
    );
    if library {
        diagnostic.notes.insert(
            0,
            DiagnosticNote {
                span: None,
                message: format!(
                    "`{use_name}` is a def of the furniture library, which only a body's `place` \
                     builds: a `site`'s `use=` names the file's defs alone, so declare a \
                     `def {use_name}` in this file to place one here"
                ),
            },
        );
    }
    diagnostic
}

/// Each `id=` the `place` rows of a site write, with the first row to write it.
type DeclaredRows<'a> = IndexMap<&'a str, &'a Member>;

/// The [`DeclaredRows`] of `site`.
fn declared_rows(site: &SiteIr) -> DeclaredRows<'_> {
    let mut declared = DeclaredRows::new();
    for member in &site.placements {
        if let (MemberRole::Place, Some(id)) = (&member.role, member.id.as_deref()) {
            declared.entry(id).or_insert(member);
        }
    }
    declared
}

/// The row further down the site that declares the `target` `member` names, unless following each
/// row's `east_of=` / `north_of=` from it comes back to `member`, a cycle no order of rows places.
fn declared_below<'a>(
    declared: &DeclaredRows<'a>,
    member: &Member,
    target: &str,
) -> Option<&'a Member> {
    let row = *declared.get(target)?;
    let mut step = row;
    // A chain that has not come back within as many steps as there are rows loops elsewhere.
    for _ in 0..declared.len() {
        if step.span == member.span {
            return None;
        }
        let Some(&next) = placed_beside(step).and_then(|id| declared.get(id)) else {
            break;
        };
        step = next;
    }
    Some(row)
}

/// The id a row's `east_of=` or `north_of=` names.
fn placed_beside(member: &Member) -> Option<&str> {
    member
        .arguments
        .get("east_of")
        .or_else(|| member.arguments.get("north_of"))
        .and_then(|written| written.value.as_label_str())
}

/// Whether the row's origin selector is usable; on `false` at least one finding was pushed.
fn validate_place_origin(
    member: &Member,
    site_name: &str,
    place_id: Option<&str>,
    declared: &DeclaredRows<'_>,
    seen_place_ids: &IndexMap<String, Span>,
    refused_place_ids: &IndexMap<String, Span>,
    diagnostics: &mut Vec<Diagnostic>,
) -> bool {
    let at = member.arguments.get("at");
    let east_of = member.arguments.get("east_of");
    let north_of = member.arguments.get("north_of");
    let selector_count = usize::from(at.is_some())
        + usize::from(east_of.is_some())
        + usize::from(north_of.is_some());

    if selector_count == 0 {
        diagnostics.push(invalid_place_origin_diag(
            place_id,
            member.span.clone(),
            "`place` is missing an origin selector; add `at=origin`, `east_of=ID`, or `north_of=ID`",
        ));
        return false;
    }
    if selector_count > 1 {
        diagnostics.push(invalid_place_origin_diag(
            place_id,
            member.span.clone(),
            "`place` carries more than one origin selector; keep exactly one of `at`, `east_of`, `north_of`",
        ));
        return false;
    }
    if let Some(value) = at
        && !matches!(&value.value.kind, ValueKind::Ident(s) if s == "origin")
    {
        diagnostics.push(invalid_place_origin_diag(
            place_id,
            value.span.clone(),
            "`at=` only accepts `origin`; use `east_of=ID` or `north_of=ID` for relative placement",
        ));
        return false;
    }

    // The target must come earlier in source order, so cycles cannot form.
    let mut origin_is_usable = true;
    for (key, value) in [("east_of", east_of), ("north_of", north_of)] {
        let Some(value) = value else {
            continue;
        };
        let Some(target) = value.value.as_label_str() else {
            diagnostics.push(invalid_place_origin_diag(
                place_id,
                value.span.clone(),
                &format!("`{key}=` expects a place id label"),
            ));
            origin_is_usable = false;
            continue;
        };
        if let Some(refused) = refused_place_ids.get(target) {
            diagnostics.push(deferred_place_diag(
                key,
                target,
                site_name,
                value.span.clone(),
                refused,
            ));
            origin_is_usable = false;
            continue;
        }
        if !seen_place_ids.contains_key(target) || Some(target) == place_id {
            let prior: Vec<&str> = seen_place_ids
                .keys()
                .filter(|id| Some(id.as_str()) != place_id)
                .map(String::as_str)
                .collect();
            let mut diag = unresolved_ref_diag(
                DiagnosticCode::UnresolvedPlaceRef,
                &format!(
                    "`{key}={}` in site `{site_name}` does not name a prior place id",
                    shown_text(target),
                ),
                value.span.clone(),
                target,
                prior.iter().copied(),
            );
            // Replaces the nearest-match note: the id is spelled as that row writes it, so no
            // prior id is meant.
            if let Some(row) = declared_below(declared, member, target) {
                diag.notes = vec![declared_below_note(key, target, &row.span)];
            }
            diagnostics.push(diag);
            origin_is_usable = false;
        }
    }
    origin_is_usable
}

pub(super) fn check_unused_defs(
    defs: &[DefIr],
    used: &HashSet<String>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for def in defs {
        if used.contains(&def.name) {
            continue;
        }
        diagnostics.push(Diagnostic {
            code: DiagnosticCode::UnusedDef,
            span: def.span.clone(),
            primary: format!(
                "def `{name}` is never referenced by a `place use={name}`",
                name = def.name,
            ),
            notes: vec![DiagnosticNote {
                span: None,
                message: "remove the def, or place an instance via `site ... place use=...`, \
                          or build one inside a body with `place use=...` there"
                    .to_owned(),
            }],
            data: None,
        });
    }
}

/// The note at `row`, the row further down the site that declares the `target` a `key=` names.
fn declared_below_note(key: &str, target: &str, row: &Span) -> DiagnosticNote {
    let target = shown_text(target);
    DiagnosticNote {
        span: Some(row.clone()),
        message: format!(
            "`{target}` is declared here, below the row with `{key}={target}`: a row is placed \
             only beside one above it, so move this row above that one"
        ),
    }
}

/// The id the rest of the loop keys on, or `None` once the row's faults are all reported.
///
/// The origin is checked on both paths out, so adding a missing `id=` surfaces no new error.
fn usable_place_id<'a>(
    member: &'a Member,
    site_name: &str,
    declared: &DeclaredRows<'_>,
    seen_place_ids: &IndexMap<String, Span>,
    refused_place_ids: &mut IndexMap<String, Span>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<&'a str> {
    if let Some(diagnostic) = incomplete_place_diag(member, site_name) {
        diagnostics.push(diagnostic);
    }

    let Some(place_id) = member.id.as_deref() else {
        validate_place_origin(
            member,
            site_name,
            None,
            declared,
            seen_place_ids,
            refused_place_ids,
            diagnostics,
        );
        return None;
    };

    // Before the id joins a `::` scope key and becomes a file stem, which `:` or `/` would break.
    if let Err(err) = PlaceId::new(place_id) {
        diagnostics.push(invalid_place_id_diag(
            place_id,
            site_name,
            member.span.clone(),
            &err,
        ));
        if let Some(first) = refused_place_ids.get(place_id) {
            diagnostics.push(duplicate_place_id_diag(
                site_name,
                place_id,
                first,
                &member.span,
            ));
        } else {
            refused_place_ids.insert(place_id.to_owned(), member.span.clone());
        }
        return None;
    }
    if let Some(first) = seen_place_ids.get(place_id) {
        diagnostics.push(duplicate_place_id_diag(
            site_name,
            place_id,
            first,
            &member.span,
        ));
        return None;
    }
    Some(place_id)
}

/// Keys a `place` row must declare, with what each is for, in the message's order.
const REQUIRED_PLACE_KEYS: &[(&str, &str)] = &[
    (
        "id",
        "`id=` is the name every `east_of=` and `connect` refers to, and the name this placement's `.nbt` is written under — the compiler has no name to invent for it",
    ),
    (
        "use",
        "`use=DEF` names the `def` this placement instantiates",
    ),
    (
        "theme",
        "`theme=NAME` names the theme this placement's `mat_slot=` members resolve against",
    ),
];

/// Whether the row carries `key=` at all; a hoisted `id=` lives on [`Member::id`].
fn member_declares(member: &Member, key: &str) -> bool {
    member.arguments.contains_key(key) || (key == "id" && member.id.is_some())
}

/// The finding for a `place` row missing a required key, or `None` when it declares all three.
///
/// `id=` names the placement's output (`spec/components-editing-sites` "Output naming").
fn incomplete_place_diag(member: &Member, site_name: &str) -> Option<Diagnostic> {
    let missing: Vec<&(&str, &str)> = REQUIRED_PLACE_KEYS
        .iter()
        .filter(|(key, _)| !member_declares(member, key))
        .collect();
    let quoted: Vec<String> = missing.iter().map(|(key, _)| format!("`{key}=`")).collect();
    // `and_list`'s `None` is the "nothing missing" exit.
    let listed = and_list(&quoted)?;
    let subject = member.id.as_deref().map_or_else(
        || "`place`".to_owned(),
        |id| format!("`place id={}`", shown_text(id)),
    );
    Some(Diagnostic {
        code: DiagnosticCode::IncompletePlace,
        span: member.span.clone(),
        primary: format!(
            "{subject} in site `{site_name}` is missing {listed}, so no placement is built for it",
        ),
        notes: missing
            .iter()
            .map(|(_, purpose)| DiagnosticNote {
                span: None,
                message: (*purpose).to_owned(),
            })
            .collect(),
        // For a quick-fix (`spec/lint` "Machine-readable payload").
        data: Some(DiagnosticData::IncompletePlace {
            missing: missing.iter().map(|(key, _)| (*key).to_owned()).collect(),
        }),
    })
}

fn duplicate_place_id_diag(
    site_name: &str,
    place_id: &str,
    first: &Span,
    second: &Span,
) -> Diagnostic {
    Diagnostic {
        code: DiagnosticCode::DuplicatePlaceId,
        span: second.clone(),
        primary: format!(
            "duplicate `id={}` in site `{site_name}`",
            shown_text(place_id)
        ),
        notes: vec![DiagnosticNote {
            span: Some(first.clone()),
            message: "first declared here".to_owned(),
        }],
        data: None,
    }
}

fn invalid_place_id_diag(place_id: &str, site_name: &str, span: Span, err: &IdError) -> Diagnostic {
    let (reason, advice) = match err {
        IdError::Empty => ("it is empty".to_owned(), forbidden_char_advice()),
        IdError::ForbiddenChar { ch, .. } => (
            format!("it contains `{}`", shown_char(*ch)),
            forbidden_char_advice(),
        ),
        IdError::ReservedDeviceName { .. } => (
            "it is a device name Windows reserves".to_owned(),
            windows_device_name_note("a place id", "id", place_id),
        ),
        IdError::Boolean { .. } => ("it is a boolean".to_owned(), forbidden_char_advice()),
    };
    Diagnostic {
        code: DiagnosticCode::InvalidPlaceId,
        span,
        primary: format!(
            "`place id={}` in site `{site_name}` is not a usable id: {reason}",
            shown_text(place_id),
        ),
        notes: vec![DiagnosticNote {
            span: None,
            message: advice,
        }],
        data: None,
    }
}

fn forbidden_char_advice() -> String {
    let marks: Vec<String> = FORBIDDEN_IDENT_PUNCTUATION
        .iter()
        .map(|mark| format!("`{mark}`"))
        .collect();
    format!(
        "a place id becomes part of the `site::<site>::<place>` scope key and the stem of the \
         artifact file written into `--out`, so it must be non-empty and free of {marks}, \
         whitespace, control characters, and format characters; rename it with letters, digits, \
         and `_` (`home1`, `north_tower`)",
        marks = marks.join(", "),
    )
}

/// `W_DEFERRED_PLACE`: `key=target` names a row refused for its id.
fn deferred_place_diag(
    key: &str,
    target: &str,
    site_name: &str,
    span: Span,
    refused: &Span,
) -> Diagnostic {
    Diagnostic {
        code: DiagnosticCode::DeferredPlace,
        span,
        primary: format!(
            "`{key}={}` in site `{site_name}` names a `place` row refused for its id, so this \
             row is not placed",
            shown_text(target),
        ),
        notes: vec![DiagnosticNote {
            span: Some(refused.clone()),
            message: "that row carries its own diagnostic saying what is wrong with its id; \
                      renaming it, and this reference with it, places this row too"
                .to_owned(),
        }],
        data: None,
    }
}

fn invalid_place_origin_diag(place_id: Option<&str>, span: Span, message: &str) -> Diagnostic {
    let subject = place_id.map_or_else(
        || "`place`".to_owned(),
        |place_id| format!("`place id={}`", shown_text(place_id)),
    );
    Diagnostic {
        code: DiagnosticCode::InvalidPlaceOrigin,
        span,
        primary: format!("invalid origin selector on {subject}: {message}"),
        notes: vec![],
        data: None,
    }
}

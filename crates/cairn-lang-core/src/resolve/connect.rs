//! `connect` rows, recorded as [`ValidatedConnect`]s when they join two different ports and their
//! `path=` material resolves.

use indexmap::IndexMap;

use crate::ast::{Value, ValueKind};
use crate::diagnostic::{Diagnostic, DiagnosticCode, DiagnosticNote};
use crate::error::Span;
use crate::ids::{PlaceId, PortId, SiteName, shown_text};
use crate::intent::{ConnectEnd, DefIr, IntentModule, Member, MemberRole};
use crate::prose::or_list;
use crate::suggest::{did_you_mean_note, nearest_match};

use super::resolution::{PortRef, ValidatedConnect};
use super::unresolved_ref::unresolved_ref_diag;

/// The place ids a `connect` row's endpoints are looked up in, each with its first row.
#[derive(Clone, Copy)]
pub(super) struct PlaceIds<'a> {
    /// Ids above the `connect` that passed the id rule.
    pub(super) seen: &'a IndexMap<String, Span>,
    /// Ids above the `connect` refused with `E_INVALID_PLACE_ID`.
    pub(super) refused: &'a IndexMap<String, Span>,
    /// Each `id=` the site's `place` rows write, with the first row to write it, those below the
    /// `connect` included.
    pub(super) declared: &'a IndexMap<&'a str, &'a Member>,
}

/// Records a [`ValidatedConnect`] for `member` when it joins two different ports and its `path=`
/// material resolves.
pub(super) fn resolve_connect_row(
    member: &Member,
    site_name: &str,
    ir: &IntentModule,
    place_ids: PlaceIds<'_>,
    place_def: &IndexMap<String, String>,
    connects: &mut Vec<ValidatedConnect>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    // INVARIANT(upstream-diagnosed): `check::connect_arity` reports exactly the rows skipped here.
    let [from_value, separator, to_value] = member.positional.as_slice() else {
        return;
    };
    if !matches!(&separator.kind, ValueKind::Ident(keyword) if keyword == "to") {
        return;
    }
    // Both ends before short-circuiting, so two broken halves earn two findings.
    let from = port_ref_from_value(from_value, ConnectEnd::From, place_ids, diagnostics);
    let to = port_ref_from_value(to_value, ConnectEnd::To, place_ids, diagnostics);
    let (Some(from), Some(to)) = (from, to) else {
        return;
    };

    let from_member = validate_port(&from, ir, place_def, diagnostics);
    let to_member = validate_port(&to, ir, place_def, diagnostics);
    let mut joins_two_ports = from_member.is_some() && to_member.is_some();
    if let Some((def, _)) = from_member
        && from.place == to.place
        && from.port == to.port
    {
        diagnostics.push(diag_self_connect(
            &from,
            def,
            site_name,
            member.span.clone(),
        ));
        joins_two_ports = false;
    }

    let path = member.arguments.get("path").cloned();
    let Some(path) = path else {
        diagnostics.push(Diagnostic {
            code: DiagnosticCode::MissingPathMaterial,
            span: member.span.clone(),
            primary: "`connect` requires a `path=` material to lay the walkway".to_owned(),
            notes: vec![DiagnosticNote {
                span: None,
                message:
                    "add `path=@gravel` (or another `@token`) to the end of the `connect` line"
                        .to_owned(),
            }],
            data: None,
        });
        return;
    };
    // No other pass sees `path=`, yet `resolve_block_state` assumes a non-token was reported.
    if !matches!(path.value.kind, ValueKind::Token(_)) {
        diagnostics.push(Diagnostic {
            code: DiagnosticCode::MissingPathMaterial,
            span: path.span.clone(),
            primary: format!(
                "`connect path=` must be a material token like `@gravel`, got {}",
                path.value.kind_name(),
            ),
            notes: vec![DiagnosticNote {
                span: None,
                message: "use `@TOKEN` (e.g. `path=@gravel`); bare labels and string literals are not material references"
                    .to_owned(),
            }],
            data: None,
        });
        return;
    }
    if !joins_two_ports {
        return;
    }

    connects.push(ValidatedConnect {
        site: SiteName::new(site_name).expect("surface lexer enforces SiteName invariants"),
        from,
        to,
        path,
        span: member.span.clone(),
    });
}

/// The [`PortRef`] a `<place>.<port>` value names; `None` for any other shape, an unknown place
/// or one refused for its id.
fn port_ref_from_value(
    raw: &Value,
    end: ConnectEnd,
    place_ids: PlaceIds<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<PortRef> {
    // INVARIANT(upstream-diagnosed): `check::connect_arity` reports every non-`<place>.<port>` end.
    let ValueKind::DotRef(dot) = &raw.kind else {
        return None;
    };
    let [port] = dot.tail() else {
        return None;
    };
    let place_str = dot.head();
    let port_str = port.as_str();
    if let Some(refused) = place_ids.refused.get(place_str) {
        diagnostics.push(deferred_connect_to_refused_id_diag(
            &format!("{place_str}.{port_str}"),
            raw.span.clone(),
            refused,
        ));
        return None;
    }
    if !place_ids.seen.contains_key(place_str) {
        let prior: Vec<&str> = place_ids.seen.keys().map(String::as_str).collect();
        let mut diag = unresolved_ref_diag(
            DiagnosticCode::UnresolvedPlaceRef,
            &format!(
                "the `{end}` endpoint `{place_str}.{port_str}` does not name a prior place in this site",
                end = end.label(),
            ),
            raw.span.clone(),
            place_str,
            prior.iter().copied(),
        );
        // Replaces the nearest-match note: the id is spelled as that row writes it. Every row
        // above left its id in `seen` or `refused`, so a row declaring it is below.
        if let Some(row) = place_ids.declared.get(place_str) {
            diag.notes = vec![DiagnosticNote {
                span: Some(row.span.clone()),
                message: format!(
                    "`{place_str}` is declared here, below the `connect` row that names it: a \
                     `connect` joins only places declared above it, so move the `connect` row \
                     below this one"
                ),
            }];
        }
        diagnostics.push(diag);
        return None;
    }
    // INVARIANT(structural): `seen` holds only ids `PlaceId::new` accepted.
    let place = PlaceId::new(place_str).expect("a seen place id is a valid PlaceId");
    // INVARIANT(upstream-diagnosed): every lexer `Ident` is a valid port id.
    let port = PortId::new(port_str).expect("surface lexer enforces PortId invariants");
    Some(PortRef {
        place,
        port,
        span: raw.span.clone(),
    })
}

/// `W_DEFERRED_CONNECT`: an endpoint names a row refused for its id, which `refused` spans.
fn deferred_connect_to_refused_id_diag(endpoint: &str, span: Span, refused: &Span) -> Diagnostic {
    Diagnostic {
        code: DiagnosticCode::DeferredConnect,
        span,
        primary: format!(
            "`connect` target `{endpoint}` names a `place` row refused for its id; no walkway laid"
        ),
        notes: vec![DiagnosticNote {
            span: Some(refused.clone()),
            message: "that row carries its own diagnostic saying what is wrong with its id; \
                      this walkway waits on that row, so rename this endpoint along with it"
                .to_owned(),
        }],
        data: None,
    }
}

/// The def `port.place` places and its member that carries `port.port`, when exactly one door or
/// window of its body, or of a `level` directly in it, does; if not, pushes why.
fn validate_port<'d>(
    port: &PortRef,
    ir: &'d IntentModule,
    place_def: &IndexMap<String, String>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<(&'d DefIr, &'d Member)> {
    let Some(def_name) = place_def.get(port.place.as_str()) else {
        // The `place` row reports its own fault; this names the walkway lost with it.
        diagnostics.push(Diagnostic {
            code: DiagnosticCode::DeferredConnect,
            span: port.span.clone(),
            primary: format!(
                "`connect` target `{place_id}.{port_id}` names a `place` row that did not \
                 resolve; no walkway laid",
                place_id = port.place,
                port_id = port.port,
            ),
            notes: vec![DiagnosticNote {
                span: None,
                message: "that row carries its own diagnostic saying what is wrong with it; \
                          fixing it is what lays this walkway"
                    .to_owned(),
            }],
            data: None,
        });
        return None;
    };
    let Some(def) = ir.defs.iter().find(|d| d.name == *def_name) else {
        // INVARIANT(structural): `resolve_site_placements` fills `place_def` only from `defs`.
        debug_assert!(
            false,
            "validate_port: def `{def_name}` (used by `place {place_id}`) is in `place_def` but \
             absent from `defs` — `resolve_site_placements` was supposed to gate `place_def` \
             insertion on def presence",
            def_name = def_name,
            place_id = port.place,
        );
        return None;
    };

    let carrying: Vec<&Member> = port_candidates(def)
        .filter(|m| m.id.as_deref() == Some(port.port.as_str()))
        .collect();
    match carrying.as_slice() {
        // INVARIANT(upstream-diagnosed): `check::edition_guard` notes the end on the refused line.
        [] if ir
            .refused_ports
            .iter()
            .any(|refused| refused.end == port.span) =>
        {
            None
        }
        [] => {
            let nested = def
                .members
                .iter()
                .filter(|m| matches!(m.role, MemberRole::Level))
                .find_map(|level| level_holding(&level.children.members, port.port.as_str()));
            let refusal = match (nested, no_opening(&def.members, port.port.as_str())) {
                (Some(scoped), _) => diag_nested_level_port(port, def, scoped),
                (None, Some(member)) => diag_no_opening_port(port, def, member),
                (None, None) => diag_undeclared_port(port, def),
            };
            diagnostics.push(refusal);
            None
        }
        [member] => Some((def, member)),
        carrying => {
            let n = carrying.len();
            diagnostics.push(Diagnostic {
                code: DiagnosticCode::AmbiguousPort,
                span: port.span.clone(),
                primary: format!(
                    "port `{port_id}` matches {n} doors or windows of `def {def_name}`; the reference is ambiguous",
                    port_id = port.port,
                    def_name = def_name,
                ),
                notes: vec![DiagnosticNote {
                    span: None,
                    message: "rename the duplicate `id=` so each port is uniquely addressable"
                        .to_owned(),
                }],
                data: None,
            });
            None
        }
    }
}

/// The members a port can name, as [`DefIr::port_candidates`] gives them.
fn port_candidates(def: &DefIr) -> impl Iterator<Item = &Member> {
    def.port_candidates().map(|(_, member)| member)
}

/// How many of a def's other ports an `E_SELF_CONNECT` names before it counts the rest.
const PORT_SAMPLE: usize = 3;

/// `E_SELF_CONNECT`: the row at `span` names `port`, a port of `def`, at both ends.
fn diag_self_connect(port: &PortRef, def: &DefIr, site_name: &str, span: Span) -> Diagnostic {
    let ids: Vec<&str> = port_candidates(def)
        .filter_map(|m| m.id.as_deref())
        .collect();
    // An id two doors or windows carry is `E_AMBIGUOUS_PORT` at either end, so it is no fix.
    let others: Vec<String> = port_candidates(def)
        .filter_map(|m| m.id.as_deref())
        .filter(|&id| {
            id != port.port.as_str() && ids.iter().filter(|&&other| other == id).count() == 1
        })
        .map(|id| format!("`{}.{}`", port.place, shown_text(id)))
        .collect();
    let shown = &others[..others.len().min(PORT_SAMPLE)];
    let listed = match others.len() - shown.len() {
        0 => or_list(shown),
        more => Some(format!("{}, or {more} more", shown.join(", "))),
    };
    let used_by = format!("`def {}` (used by `place {}`)", def.name, port.place);
    let fix = match listed {
        Some(others) => format!(
            "write another port of {used_by} at one end, such as {others}, or a port of another \
             `place` of site `{site_name}`"
        ),
        None => format!(
            "write a port of another `place` of site `{site_name}` at one end, or give {used_by} \
             another `door` or `window` with an `id=`"
        ),
    };
    Diagnostic {
        code: DiagnosticCode::SelfConnect,
        span,
        primary: format!("`connect {port} to {port}` joins port `{port}` to itself"),
        notes: vec![DiagnosticNote {
            span: None,
            message: format!("a walkway runs between two different ports: {fix}"),
        }],
        data: None,
    }
}

fn diag_undeclared_port(port: &PortRef, def: &DefIr) -> Diagnostic {
    let pool: Vec<&str> = port_candidates(def)
        .filter_map(|m| m.id.as_deref())
        .collect();
    let mut notes = Vec::with_capacity(2);
    notes.extend(
        nearest_match(port.port.as_str(), pool.iter().copied()).map(|suggested| {
            did_you_mean_note(&format!("{}.{}", port.place, shown_text(suggested)))
        }),
    );
    notes.push(DiagnosticNote {
        span: None,
        message: format!(
            "add `id={port_id}` to a `door` or `window` of `def {def_name}` (e.g. `door id={port_id} \
             ...`)",
            port_id = port.port,
            def_name = def.name,
        ),
    });
    Diagnostic {
        code: DiagnosticCode::UnresolvedPort,
        span: port.span.clone(),
        primary: format!(
            "port `{port_id}` is not declared by `def {def_name}` (used by `place {place_id}`)",
            port_id = port.port,
            def_name = def.name,
            place_id = port.place,
        ),
        notes,
        data: None,
    }
}

/// The member of `members`, or under a `level` in them at any depth, that carries `port_id` but is
/// no door or window.
fn no_opening<'m>(members: &'m [Member], port_id: &str) -> Option<&'m Member> {
    members.iter().find_map(|member| {
        if member.id.as_deref() == Some(port_id) && !member.role.is_opening() {
            Some(member)
        } else if matches!(member.role, MemberRole::Level) {
            no_opening(&member.children.members, port_id)
        } else {
            None
        }
    })
}

/// `E_UNRESOLVED_PORT` for a port whose `id=` only `member`, which is no door or window, carries.
fn diag_no_opening_port(port: &PortRef, def: &DefIr, member: &Member) -> Diagnostic {
    Diagnostic {
        code: DiagnosticCode::UnresolvedPort,
        span: port.span.clone(),
        primary: format!(
            "port `{port_id}` of `def {def_name}` (used by `place {place_id}`) names a `{role}`, \
             and only a door or window is a port",
            port_id = port.port,
            def_name = def.name,
            place_id = port.place,
            role = member.role.keyword(),
        ),
        notes: vec![DiagnosticNote {
            span: Some(member.span.clone()),
            message: format!(
                "a walkway enters through a wall the source opened: put `id={port_id}` on a \
                 `door` or `window` of `def {def_name}` instead",
                port_id = port.port,
                def_name = def.name,
            ),
        }],
        data: None,
    }
}

/// A port's member indented under a `level` inside a `level`.
#[derive(Clone, Copy)]
struct LevelScoped<'m> {
    /// The `level` the member sits directly under.
    level: &'m Member,
    /// The member that carries the port's `id=`.
    member: &'m Member,
}

fn diag_nested_level_port(port: &PortRef, def: &DefIr, scoped: LevelScoped<'_>) -> Diagnostic {
    let level_label = scoped.level.id.as_deref().map_or_else(
        || "a `level`".to_owned(),
        |id| format!("`level id={}`", shown_text(id)),
    );
    Diagnostic {
        code: DiagnosticCode::UnresolvedPort,
        span: port.span.clone(),
        primary: format!(
            "port `{port_id}` of `def {def_name}` (used by `place {place_id}`) is declared under \
             {level_label}, a `level` inside another, which builds nothing",
            port_id = port.port,
            def_name = def.name,
            place_id = port.place,
        ),
        notes: vec![DiagnosticNote {
            span: Some(scoped.member.span.clone()),
            message: format!(
                "a port is a door or window in the body of `def {def_name}` or directly under \
                 one of its `level`s: move the member out of the inner `level`",
                def_name = def.name,
            ),
        }],
        data: None,
    }
}

/// A door or window carrying `id=port_id` under a `level` in `members`, with the innermost such
/// `level`, the one `E_UNSUPPORTED_NESTING` also points at.
fn level_holding<'m>(members: &'m [Member], port_id: &str) -> Option<LevelScoped<'m>> {
    members
        .iter()
        .filter(|m| matches!(m.role, MemberRole::Level))
        .find_map(|level| {
            level_holding(&level.children.members, port_id).or_else(|| {
                level
                    .children
                    .members
                    .iter()
                    .find(|m| m.id.as_deref() == Some(port_id) && m.role.is_opening())
                    .map(|member| LevelScoped { level, member })
            })
        })
}

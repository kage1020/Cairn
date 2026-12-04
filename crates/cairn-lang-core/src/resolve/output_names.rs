//! `E_OUTPUT_NAME_COLLISION` and `E_OUTPUT_NAME_TOO_LONG`: the names a build would write its
//! artifacts under.

use std::collections::HashSet;

use indexmap::IndexMap;

use crate::diagnostic::{Diagnostic, DiagnosticCode, DiagnosticNote};
use crate::error::Span;
use crate::ids::{
    MAX_ARTIFACT_STEM_BYTES, WalkwayEndpoint, WalkwayScopeKey, artifact_stem, caseless_name_key,
    decomposed, walkway_artifact_stem,
};
use crate::intent::{IntentModule, MemberRole};

use super::resolution::{PortRef, ScopeResolution, ValidatedConnect, place_scope_key, struct_key};

/// Each name a build would write too long for a file name, and two scopes it would write to one
/// file, compared by their artifact stems' caseless keys so `Hut` and `hut` collide on every host.
/// A scope key seen twice is another code's finding.
pub(super) fn check_output_names(
    ir: &IntentModule,
    scopes: &IndexMap<String, ScopeResolution>,
    connects: &[ValidatedConnect],
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut seen_sites: HashSet<&str> = HashSet::new();
    for site in &ir.sites {
        if !seen_sites.insert(&site.name) {
            continue;
        }
        let label = format!("`site {}` under `--structure-format litematic`", site.name);
        if let Some(found) = too_long(&label, &site.name, &site.span, "the site's name") {
            diagnostics.push(found);
        }
    }
    let mut seen_keys: HashSet<String> = HashSet::new();
    let mut seen: IndexMap<String, (String, OutputArtifact)> = IndexMap::new();
    for artifact in output_artifacts(ir, scopes, connects) {
        if !seen_keys.insert(artifact.key.clone()) {
            continue;
        }
        let stem = artifact.stem.clone();
        diagnostics.extend(too_long(
            &artifact.label,
            &stem,
            &artifact.span,
            artifact.shorten,
        ));
        let folded = caseless_name_key(&stem);
        let Some((first_stem, first)) = seen.get(&folded) else {
            seen.insert(folded, (stem, artifact));
            continue;
        };
        let why = if *first_stem == stem {
            format!(
                "both would be written to `{stem}` in the output directory, with the edition's \
                 extension, and if both are built, a build can keep only one; rename one of them"
            )
        } else if decomposed(first_stem) == decomposed(&stem) {
            format!(
                "`{first_stem}` and `{stem}` are one name in two Unicode spellings, `{}` and `{}`, \
                 which makes them one file on the file systems macOS uses by default; rename one, \
                 or spell both alike",
                code_points(first_stem),
                code_points(&stem),
            )
        } else if first_stem.eq_ignore_ascii_case(&stem) {
            format!(
                "`{first_stem}` and `{stem}` differ only in case, which makes them one file on \
                 the case-insensitive file systems macOS and Windows use by default; rename one \
                 so the names differ by more than case"
            )
        } else {
            format!(
                "`{first_stem}` and `{stem}`, `{}` and `{}`, are one name once Unicode case \
                 folding and normalization are applied, which a file system that ignores case \
                 may take for one file; rename one so they differ by more",
                code_points(first_stem),
                code_points(&stem),
            )
        };
        diagnostics.push(Diagnostic {
            code: DiagnosticCode::OutputNameCollision,
            span: artifact.span,
            primary: format!(
                "{} would be written to the same file as {}",
                artifact.label, first.label
            ),
            notes: vec![
                DiagnosticNote {
                    span: Some(first.span.clone()),
                    message: format!("{} is declared here", first.label),
                },
                DiagnosticNote {
                    span: None,
                    message: why,
                },
            ],
            data: None,
        });
    }
}

/// `label`'s finding when its file name would be `stem`, and `stem` leaves no room for the
/// extension and scratch suffix a build adds; `shorten` names what to shorten.
fn too_long(label: &str, stem: &str, span: &Span, shorten: &str) -> Option<Diagnostic> {
    let len = stem.len();
    (len > MAX_ARTIFACT_STEM_BYTES).then(|| Diagnostic {
        code: DiagnosticCode::OutputNameTooLong,
        span: span.clone(),
        primary: format!(
            "{label} would be written under a name {len} bytes long in UTF-8, past the \
             {MAX_ARTIFACT_STEM_BYTES} a build can write"
        ),
        notes: vec![DiagnosticNote {
            span: None,
            message: format!(
                "a file name holds at most 255 bytes, and a build writes the name with an \
                 extension and then the `.tmp` or `.bak` of the scratch file it goes through, up \
                 to 16 bytes in `.mcstructure.tmp`; shorten {shorten} to \
                 {MAX_ARTIFACT_STEM_BYTES} bytes or fewer"
            ),
        }],
        data: None,
    })
}

/// `name` with each character past ASCII as its code point, so two spellings that print alike
/// read apart.
fn code_points(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii() {
                c.to_string()
            } else {
                c.escape_unicode().to_string()
            }
        })
        .collect()
}

struct OutputArtifact {
    key: String,
    stem: String,
    span: Span,
    label: String,
    /// What to shorten when `stem` is too long, as a note names it.
    shorten: &'static str,
}

fn output_artifacts(
    ir: &IntentModule,
    scopes: &IndexMap<String, ScopeResolution>,
    connects: &[ValidatedConnect],
) -> Vec<OutputArtifact> {
    let structs = ir.structs.iter().filter(|s| s.size.is_some()).map(|s| {
        let key = struct_key(s);
        OutputArtifact {
            stem: artifact_stem(&key),
            key,
            span: s.span.clone(),
            label: format!("`struct {}`", s.name),
            shorten: "the struct's name",
        }
    });
    let places: Vec<OutputArtifact> = ir
        .sites
        .iter()
        .flat_map(|site| {
            site.placements
                .iter()
                .filter(|m| matches!(m.role, MemberRole::Place))
                .filter_map(move |m| {
                    let id = m.id.as_deref()?;
                    let key = place_scope_key(&site.name, id);
                    // The lookup lowering makes before it skips the placement with `W_DEF_NO_SIZE`.
                    let sized = m
                        .used_def()
                        .and_then(|name| ir.defs.iter().find(|d| d.name == name))
                        .is_some_and(|d| d.size.is_some());
                    (sized && scopes.contains_key(&key)).then(|| OutputArtifact {
                        stem: artifact_stem(&key),
                        key,
                        span: m.span.clone(),
                        label: format!("`place id={id}` in site `{}`", site.name),
                        shorten: "the `id=`",
                    })
                })
        })
        .collect();
    let counted_places: HashSet<String> = places.iter().map(|p| p.key.clone()).collect();
    let mut seen_pairs = HashSet::new();
    let walkways = connects.iter().filter_map(|c| {
        let lowers = |end: &PortRef| {
            counted_places.contains(&place_scope_key(c.site.as_str(), end.place.as_str()))
        };
        if !lowers(&c.from) || !lowers(&c.to) {
            return None;
        }
        let endpoint = |end: &PortRef| WalkwayEndpoint {
            place: end.place.clone(),
            port: end.port.clone(),
        };
        let (from, to) = (endpoint(&c.from), endpoint(&c.to));
        let Ok(key) = WalkwayScopeKey::from_parts(&c.site, &from, &to) else {
            // Lowering refuses this key with `W_INVALID_WALKWAY_IDENT` and writes no file.
            return None;
        };
        // Recorded only here, as lowering records a pair only once it lays it.
        seen_pairs.insert(c.walkway_pair()).then(|| OutputArtifact {
            key: key.as_str().to_owned(),
            stem: walkway_artifact_stem(&c.site, &from, &to),
            span: c.span.clone(),
            label: format!("the walkway `{} ↔ {}` in site `{}`", c.from, c.to, c.site),
            shorten: "the site's name, the place ids or the port ids the walkway's name joins",
        })
    });

    structs.chain(places).chain(walkways).collect()
}

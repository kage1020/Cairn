//! Lowering with no target pinned, for a check that reports only the findings every target that
//! reads their line raises (`spec/lint` "Error vs warning").

use std::collections::HashSet;

use crate::diagnostic::{Diagnostic, DiagnosticCode, EditionFindings, agreed};
use crate::edition::Edition;
use crate::error::Span;
use crate::intent::IntentModule;
use crate::resolve::{Resolution, resolve_suggesting, resolver_findings};
use crate::suggest::NoTokens;

use crate::block_array::PALETTE_CAPACITY;
use crate::block_array::material::{EditionTables, NoTarget};
use crate::intent::{Member, MemberRole};

use super::lower_to_block_array_within;

/// The findings every target that reads their line raises on `intent`, under `edition`'s theme
/// variants or each edition's when it is `None` (`spec/lint` "Error vs warning"), as `tables`
/// says each edition's versions answer: lowering's, and with `edition` `None` the slot refusals
/// of each edition's variants that resolution with none pinned does not report.
#[must_use]
pub fn findings_without_target(
    intent: &IntentModule,
    edition: Option<Edition>,
    tables: &dyn EditionTables,
) -> Vec<Diagnostic> {
    let editions = edition.map_or_else(|| vec![Edition::Java, Edition::Bedrock], |e| vec![e]);
    // An edition answers a painting, a display or a spawned entity from its own tables, as it reads
    // its own guards.
    let apart = intent.has_edition_guards() || intent.any_member(&reads_entity_tables);
    let mut shared: Vec<(Vec<Edition>, Resolution)> = Vec::new();
    for edition in editions {
        let resolution = resolve_suggesting(intent, Some(edition), tables);
        match shared
            .iter_mut()
            .find(|(_, seen)| lowers_alike(seen, &resolution, apart))
        {
            Some((editions, _)) => editions.push(edition),
            None => shared.push((vec![edition], resolution)),
        }
    }
    let unpinned = edition
        .is_none()
        .then(|| slot_refusal_spans(resolver_findings(intent, None, &NoTokens)));
    let lowerings: Vec<(Resolution, Vec<Diagnostic>)> = shared
        .into_iter()
        .map(|(editions, resolution)| {
            let registry = NoTarget {
                editions: &editions,
                tables,
            };
            let mut found =
                lower_to_block_array_within(intent, &resolution, Some(&registry), PALETTE_CAPACITY)
                    .diagnostics;
            // Lowering leaves a slot a variant refuses to the slot's own finding, which the check's
            // resolution with no variant pinned does not raise.
            if let Some(reported) = &unpinned {
                let unreported = |d: &&Diagnostic| refuses_a_slot(d) && !reported.contains(&d.span);
                found.extend(resolution.diagnostics.iter().filter(unreported).cloned());
            }
            (resolution, found)
        })
        .collect();
    agreed_lowerings(intent, lowerings)
}

/// Whether `finding` refuses a member's `mat_slot=`, as a theme that declares no such slot or
/// binds it to no material token does.
fn refuses_a_slot(finding: &Diagnostic) -> bool {
    matches!(
        finding.code,
        DiagnosticCode::UnresolvedSlot | DiagnosticCode::UnknownSlotTarget
    )
}

/// The spans of the slot refusals among `findings`.
fn slot_refusal_spans(findings: Vec<Diagnostic>) -> HashSet<Span> {
    findings
        .into_iter()
        .filter(refuses_a_slot)
        .map(|finding| finding.span)
        .collect()
}

/// Whether `member` places a painting, a display or a spawned entity, which each edition's tables
/// answer apart.
fn reads_entity_tables(member: &Member) -> bool {
    matches!(
        member.role,
        MemberRole::Painting
            | MemberRole::TextDisplay
            | MemberRole::BlockDisplay
            | MemberRole::ItemDisplay
            | MemberRole::Hologram
            | MemberRole::Spawn
    )
}

/// Whether lowering reads the same input from both: the scopes, the connects and, when `apart`
/// says a line reads what only its edition answers, the edition.
fn lowers_alike(a: &Resolution, b: &Resolution, apart: bool) -> bool {
    a.scopes == b.scopes && a.connects == b.connects && (!apart || a.edition == b.edition)
}

/// The findings [`agreed`] keeps of `lowerings`, where a theme only one lowering binds is that
/// lowering's own, like the lines only its edition's build reads.
fn agreed_lowerings(
    intent: &IntentModule,
    lowerings: Vec<(Resolution, Vec<Diagnostic>)>,
) -> Vec<Diagnostic> {
    let (resolutions, found): (Vec<Resolution>, Vec<Vec<Diagnostic>>) =
        lowerings.into_iter().unzip();
    let bound: Vec<HashSet<&str>> = resolutions.iter().map(bound_themes).collect();
    let only_bound_by = |i: usize, name: &str| {
        bound[i].contains(name)
            && bound
                .iter()
                .enumerate()
                .all(|(j, other)| i == j || !other.contains(name))
    };
    let editions = found
        .into_iter()
        .enumerate()
        .map(|(i, found)| EditionFindings {
            found,
            own_lines: resolutions[i]
                .edition
                .map(|edition| intent.lines_read_only_by(edition))
                .unwrap_or_default(),
            themes: intent
                .themes
                .iter()
                .filter(|theme| only_bound_by(i, &theme.name))
                .map(|theme| &theme.span)
                .collect(),
        })
        .collect();
    agreed(editions)
}

/// The findings each edition's lowering raises on the lines a lowering that pins no edition leaves
/// out, those under `@edition` guards and what goes with them; `tables` is
/// [`findings_without_target`]'s.
#[must_use]
pub fn findings_under_guards(intent: &IntentModule, tables: &dyn EditionTables) -> Vec<Diagnostic> {
    let left_out: Vec<&Span> = intent.lines_left_out_unpinned();
    if left_out.is_empty() {
        return Vec::new();
    }
    findings_without_target(intent, None, tables)
        .into_iter()
        .filter(|finding| finding.touches(&left_out))
        .collect()
}

/// The themes `resolution` binds to some scope, each by its own name.
fn bound_themes(resolution: &Resolution) -> HashSet<&str> {
    resolution
        .scopes
        .values()
        .filter_map(|scope| scope.bound_theme.as_deref())
        .collect()
}

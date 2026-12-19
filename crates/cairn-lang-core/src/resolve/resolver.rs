//! [`resolve`]: with one logical theme every scope picks it; with several, a `struct` or `def`
//! picks none and waits for a `place ... theme=X`.

use std::collections::{HashMap, HashSet};

use indexmap::IndexMap;

use crate::diagnostic::{Diagnostic, EditionFindings, agreed};
use crate::edition::Edition;
use crate::intent::{DefIr, IntentModule, ThemeIr};
use crate::suggest::{NoTokens, TokenVocabulary};

use super::binding::{SelectorMatch, ThemeBinding};
use super::body_place::resolve_body_places;
use super::output_names::check_output_names;
use super::resolution::{Resolution, ScopeResolution, ValidatedConnect, struct_key};
use super::scope::{ResolveCtx, record_slot_readers, resolve_struct_or_def};
use super::site::{check_unused_defs, resolve_site_placements};
use super::slots::{SlotReaders, check_slot_targets, check_unmatched_selectors, join_readers};
use super::theme_reference::{
    any_member_reads_a_slot, pick_variant, single_logical_theme, softening,
    theme_variant_missing_diag,
};

/// The theme bindings, placements and `connect` rows of `ir` under `edition`'s theme variants,
/// reading the members of `edition`'s `@edition` guards and none of another's, as lowering does.
///
/// INVARIANT(`FIRST_BINDING_WINS`): of two declarations with one binding key, the first binds.
/// INVARIANT(upstream-diagnosed): `check::duplicate` reports the others.
#[must_use]
pub fn resolve(ir: &IntentModule, edition: Option<Edition>) -> Resolution {
    resolve_suggesting(ir, edition, &NoTokens)
}

/// [`resolve`], a word bound where a material token belongs answered from `vocabulary` as well as
/// from the member forms and abstract tokens it may misspell.
#[must_use]
pub fn resolve_suggesting(
    ir: &IntentModule,
    edition: Option<Edition>,
    vocabulary: &dyn TokenVocabulary,
) -> Resolution {
    let mut branch = resolve_branch(ir.branch_for(edition).as_ref(), edition);
    let readers = std::mem::take(&mut branch.readers);
    branch.finish(&readers, vocabulary)
}

/// The resolver's findings on `ir` under `edition`, or with none pinned and some line under an
/// `@edition` guard, those [`agreed`] keeps of each edition's branch resolved with no variant pinned
/// (`spec/lint` "Error vs warning"), a word bound where a token belongs answered from `vocabulary`.
pub(crate) fn resolver_findings(
    ir: &IntentModule,
    edition: Option<Edition>,
    vocabulary: &dyn TokenVocabulary,
) -> Vec<Diagnostic> {
    if edition.is_some() || !ir.has_edition_guards() {
        return resolve_suggesting(ir, edition, vocabulary).diagnostics;
    }
    let editions = [Edition::Java, Edition::Bedrock];
    let branches =
        editions.map(|edition| resolve_branch(ir.branch_for(Some(edition)).as_ref(), None));
    // A row is judged by every line that reads it, so each edition answers it alike.
    let mut readers = SlotReaders::new();
    for branch in &branches {
        join_readers(&mut readers, &branch.readers);
    }
    agreed(
        editions
            .into_iter()
            .zip(branches)
            .map(|(edition, branch)| EditionFindings {
                found: branch.finish(&readers, vocabulary).diagnostics,
                own_lines: ir.lines_read_only_by(edition),
                themes: Vec::new(),
            })
            .collect(),
    )
}

/// One branch resolved up to the checks of the themes' own rows, with what those rows need.
struct Branch {
    resolution: Resolution,
    /// Every declared theme, shadowed ones too, so a shadowed theme's bad slot value is reported.
    declared: Vec<ThemeBinding>,
    applied_themes: HashSet<String>,
    /// The lines of this branch that read each slot.
    readers: SlotReaders,
}

impl Branch {
    /// The resolution with the themes' rows checked, each slot judged by `readers` and a word
    /// answered from `vocabulary`.
    fn finish(mut self, readers: &SlotReaders, vocabulary: &dyn TokenVocabulary) -> Resolution {
        let diagnostics = &mut self.resolution.diagnostics;
        check_slot_targets(&self.declared, readers, vocabulary, diagnostics);
        check_unmatched_selectors(&self.resolution.themes, &self.applied_themes, diagnostics);
        self.resolution
    }
}

/// [`resolve`] of a module already branched, with `edition` picking only the theme variants, short
/// of the checks [`Branch::finish`] runs.
fn resolve_branch(ir: &IntentModule, edition: Option<Edition>) -> Branch {
    let mut diagnostics: Vec<Diagnostic> = Vec::new();
    let mut themes: IndexMap<String, ThemeBinding> = IndexMap::new();
    let mut declared: Vec<ThemeBinding> = Vec::with_capacity(ir.themes.len());
    for theme in &ir.themes {
        let binding = build_theme_binding(theme);
        declared.push(binding.clone());
        themes.entry(binding.name.clone()).or_insert(binding);
    }

    let single_logical = single_logical_theme(&themes);
    let mut scopes: IndexMap<String, ScopeResolution> = IndexMap::new();
    let mut applied_themes: HashSet<String> = HashSet::new();
    let mut reported_missing: HashSet<String> = HashSet::new();
    let mut diagnosed = HashMap::new();
    let mut readers = SlotReaders::new();

    let (auto_picked, auto_softening) = match single_logical.as_deref() {
        Some(logical) => {
            let picked = pick_variant(&themes, logical, edition).map(str::to_owned);
            // Only when some member reads a slot, since otherwise the pin costs nothing.
            if picked.is_none()
                && let Some(pinned) = edition
                && let Some(first) = themes.values().next()
                && any_member_reads_a_slot(ir)
            {
                reported_missing.insert(logical.to_owned());
                diagnostics.push(theme_variant_missing_diag(
                    logical,
                    pinned,
                    &themes,
                    first.span.clone(),
                ));
            }
            let softened = match (&picked, edition) {
                // Only unpinned: a pinned build's findings ignore other variants' slots.
                (Some(name), None) => softening(&themes, logical, name),
                _ => None,
            };
            (picked, softened)
        }
        None => (None, None),
    };

    let mut ctx = ResolveCtx {
        defs: &ir.defs,
        themes: &mut themes,
        applied_themes: &mut applied_themes,
        diagnostics: &mut diagnostics,
        reported_missing: &mut reported_missing,
        diagnosed: &mut diagnosed,
        readers: &mut readers,
    };

    for s in &ir.structs {
        if let Some(logical) = single_logical.as_deref() {
            record_slot_readers(&s.members, &ir.defs, logical, true, ctx.readers);
        }
        let resolution = resolve_struct_or_def(
            &s.members,
            auto_picked.as_deref(),
            auto_softening.as_ref(),
            &mut ctx,
        );
        scopes.entry(struct_key(s)).or_insert(resolution);
    }
    // Each `place` walks its def again, but a file with no `site` is still worth checking;
    // `diagnosed` drops the repeats.
    for d in &ir.defs {
        if let Some(logical) = single_logical.as_deref() {
            record_slot_readers(&d.members, &ir.defs, logical, true, ctx.readers);
        }
        let resolution = resolve_struct_or_def(
            &d.members,
            auto_picked.as_deref(),
            auto_softening.as_ref(),
            &mut ctx,
        );
        scopes.entry(def_key(d)).or_insert(resolution);
    }
    let mut used_defs: HashSet<String> = HashSet::new();
    let mut connects: Vec<ValidatedConnect> = Vec::new();
    for site in &ir.sites {
        resolve_site_placements(
            site,
            &ir.defs,
            edition,
            &mut scopes,
            &mut used_defs,
            &mut connects,
            &mut ctx,
        );
    }
    resolve_body_places(ir, &mut used_defs, &mut diagnostics);
    check_unused_defs(&ir.defs, &used_defs, &mut diagnostics);
    check_output_names(ir, &scopes, &connects, &mut diagnostics);

    Branch {
        resolution: Resolution {
            themes,
            scopes,
            connects,
            diagnostics,
            edition,
        },
        declared,
        applied_themes,
        readers,
    }
}

fn build_theme_binding(theme: &ThemeIr) -> ThemeBinding {
    let selectors = theme
        .selectors
        .iter()
        .map(|s| SelectorMatch {
            keyword: s.keyword.clone(),
            attrs: s.attrs.clone(),
            written_attrs: s.written_attrs.clone(),
            bindings: s.bindings.clone(),
            matched_member_spans: Vec::new(),
            source_span: s.span.clone(),
        })
        .collect();
    ThemeBinding {
        name: theme.name.clone(),
        slots: theme.slots.clone(),
        slot_arguments: theme.slot_arguments.clone(),
        selectors,
        span: theme.span.clone(),
    }
}

fn def_key(d: &DefIr) -> String {
    format!("def::{}", d.name)
}

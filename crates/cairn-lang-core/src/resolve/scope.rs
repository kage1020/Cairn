//! The per-scope walk behind [`resolve`](super::resolve()), one struct, def or place at a time.

use std::collections::HashSet;
use std::collections::hash_map::{Entry, HashMap};

use indexmap::IndexMap;

use crate::diagnostic::Diagnostic;
use crate::furniture::{self, Placed};
use crate::intent::{DefIr, Member, MemberBody, MemberRole, ValueWithSpan, levels_under};

use super::binding::{ThemeBinding, TokenKind, classify_token, member_form};
use super::resolution::{LibraryRow, ResolvedMemberBinding, ScopeResolution};
use super::selector::selector_matches;
use super::slots::{SlotReaders, record_reader, unresolved_slot_diag};
use super::theme_reference::Softening;

/// The state every scope resolution reads from and adds to.
pub(super) struct ResolveCtx<'a> {
    /// The file's own defs, which a body's `place` names ahead of the furniture library's.
    pub(super) defs: &'a [DefIr],
    /// Theme bindings by name; selector matching records its members here.
    pub(super) themes: &'a mut IndexMap<String, ThemeBinding>,
    /// Theme names some scope applied.
    pub(super) applied_themes: &'a mut HashSet<String>,
    /// Everything the resolution found, in the order it found it.
    pub(super) diagnostics: &'a mut Vec<Diagnostic>,
    /// Logical themes already reported as unbindable under the pin, so each is said once.
    pub(super) reported_missing: &'a mut HashSet<String>,
    /// `(member position, slot, theme)` triples already reported as `E_UNRESOLVED_SLOT`, each with
    /// where its finding is; another walk of the same body may judge the slot differently.
    pub(super) diagnosed: &'a mut HashMap<(usize, String, String), Said>,
    /// The lines that read each slot, under the logical theme of the scope they stand in.
    pub(super) readers: &'a mut SlotReaders,
}

/// Where in [`ResolveCtx::diagnostics`] an `E_UNRESOLVED_SLOT` is, and whether softening shaped it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Said {
    at: usize,
    softened: bool,
}

/// One struct, def or place scope resolved under `picked_theme_name`, a variant's own name.
pub(super) fn resolve_struct_or_def(
    members: &[Member],
    picked_theme_name: Option<&str>,
    softening: Option<&Softening>,
    ctx: &mut ResolveCtx<'_>,
) -> ScopeResolution {
    // INVARIANT(structural): every name reaching here came from `themes.keys()`.
    let bound = if let Some(name) = picked_theme_name {
        if let Some(t) = ctx.themes.get(name) {
            Some((name.to_owned(), t.slots.clone()))
        } else {
            debug_assert!(
                false,
                "resolve_struct_or_def: picked theme `{name}` is not in the themes map; \
                 pick_variant should only surface names it read from themes.keys()",
            );
            None
        }
    } else {
        None
    };

    if let Some((name, _)) = &bound {
        ctx.applied_themes.insert(name.clone());
    }

    let mut resolution = ScopeResolution {
        bound_theme: bound.as_ref().map(|(name, _)| name.clone()),
        members: IndexMap::new(),
        placed: IndexMap::new(),
    };
    let bound = bound.as_ref().map(|(name, slots)| (name.as_str(), slots));
    resolve_members(members, &[], bound, softening, &mut resolution, ctx);
    let mut read = HashSet::new();
    slots_the_file_reads(members, ctx.defs, true, &mut read);
    resolve_placed_defs(members, bound, &read, softening, &mut resolution, ctx);
    resolution
}

/// Add each slot a line among `members` reads to `read`, with, when `placed` holds, the slots of
/// each def of the file a `place` among them builds.
fn slots_the_file_reads<'a>(
    members: &'a [Member],
    defs: &'a [DefIr],
    placed: bool,
    read: &mut HashSet<&'a str>,
) {
    for member in members {
        read.extend(member.read_slot());
        if placed
            && matches!(member.role, MemberRole::Place)
            && let Some(Placed::File(def)) = member
                .used_def()
                .and_then(|name| furniture::placed(name, defs))
        {
            slots_the_file_reads(&def.members, defs, false, read);
        }
        slots_the_file_reads(&member.children.members, defs, placed, read);
    }
}

/// Record in `readers`, under the logical theme `logical`, each line among `members` that reads a
/// slot, with, when `placed` holds, the lines of each def a `place` among them builds.
pub(super) fn record_slot_readers(
    members: &[Member],
    defs: &[DefIr],
    logical: &str,
    placed: bool,
    readers: &mut SlotReaders,
) {
    for member in members {
        if let Some(slot) = member.read_slot() {
            record_reader(readers, logical, slot, member);
        }
        if placed
            && matches!(member.role, MemberRole::Place)
            && let Some(def) = member
                .used_def()
                .and_then(|name| furniture::placed(name, defs))
        {
            let members = match def {
                Placed::File(def) | Placed::Library(def) => &def.members,
            };
            record_slot_readers(members, defs, logical, false, readers);
        }
        record_slot_readers(&member.children.members, defs, logical, placed, readers);
    }
}

/// The name a library def's members are resolved under, which no theme of a file can have.
const LIBRARY_THEME: &str = "the furniture library's theme";

/// Resolve the `def` each `place` among `members` builds, under the scope's theme, into
/// `out.placed`; a library def falls back on the library's theme for a slot that one leaves
/// unbound (`spec/components-editing-sites` "A `def` placed in a body").
fn resolve_placed_defs(
    members: &[Member],
    bound: Option<(&str, &IndexMap<String, ValueWithSpan>)>,
    read: &HashSet<&str>,
    softening: Option<&Softening>,
    out: &mut ScopeResolution,
    ctx: &mut ResolveCtx<'_>,
) {
    for member in members {
        resolve_placed_defs(&member.children.members, bound, read, softening, out, ctx);
        if !matches!(member.role, MemberRole::Place) {
            continue;
        }
        let Some(def) = member
            .used_def()
            .and_then(|name| furniture::placed(name, ctx.defs))
        else {
            continue;
        };
        let mut placed = ScopeResolution {
            bound_theme: out.bound_theme.clone(),
            members: IndexMap::new(),
            placed: IndexMap::new(),
        };
        match def {
            Placed::File(def) => {
                resolve_members(&def.members, &[], bound, softening, &mut placed, ctx);
            }
            Placed::Library(def) => {
                let theme = bound.map(|(_, slots)| slots);
                let slots = library_slots(member, theme);
                resolve_members(
                    &def.members,
                    &[],
                    Some((LIBRARY_THEME, &slots)),
                    None,
                    &mut placed,
                    ctx,
                );
                for line in &def.members {
                    let (Some(slot), Some(binding)) =
                        (line.read_slot(), placed.members.get_mut(&line.span.start))
                    else {
                        continue;
                    };
                    binding.library_row = Some(if !theme.is_some_and(|t| t.contains_key(slot)) {
                        LibraryRow::Absent
                    } else if read.contains(slot) {
                        LibraryRow::Shared
                    } else {
                        LibraryRow::Own
                    });
                }
            }
        }
        out.placed.insert(member.span.start, placed);
    }
}

/// The library theme's slots, each one `theme` binds replaced by its binding, and each other
/// spanned at the `place` line that reads it.
fn library_slots(
    place: &Member,
    theme: Option<&IndexMap<String, ValueWithSpan>>,
) -> IndexMap<String, ValueWithSpan> {
    furniture::theme()
        .slots
        .iter()
        .map(|(slot, value)| {
            let bound = theme.and_then(|theme| theme.get(slot)).cloned();
            let value = bound.unwrap_or_else(|| {
                let mut at_the_line = value.clone();
                at_the_line.span.clone_from(&place.span);
                at_the_line.value.span.clone_from(&place.span);
                at_the_line
            });
            (slot.clone(), value)
        })
        .collect()
}

/// Resolve `members`, which stand under the `level`s whose ids are `levels`.
fn resolve_members(
    members: &[Member],
    levels: &[&str],
    bound: Option<(&str, &IndexMap<String, ValueWithSpan>)>,
    softening: Option<&Softening>,
    out: &mut ScopeResolution,
    ctx: &mut ResolveCtx<'_>,
) {
    for member in members {
        let mut binding = ResolvedMemberBinding::default();

        // INVARIANT(upstream-diagnosed): `check::arguments` reports a `mat_slot=` its role ignores.
        if let Some(slot_name) = member.read_slot()
            && let Some((tname, slots)) = bound
        {
            match slots.get(slot_name) {
                Some(v) => {
                    binding.refused = classify_token(&v.value) == TokenKind::NotAToken
                        && member_form(&v.value).is_none();
                    binding.slot_value = Some(v.clone());
                    if let Some(arguments) = ctx
                        .themes
                        .get(tname)
                        .and_then(|theme| theme.slot_arguments.get(slot_name))
                    {
                        binding.slot_arguments.clone_from(arguments);
                    }
                }
                None if softening.is_some_and(|softening| softening.slots.contains(slot_name)) => {}
                None => {
                    binding.refused = true;
                    let triple = (member.span.start, slot_name.to_owned(), tname.to_owned());
                    let finding =
                        || unresolved_slot_diag(slot_name, tname, member, slots, softening);
                    match ctx.diagnosed.entry(triple) {
                        Entry::Vacant(entry) => {
                            entry.insert(Said {
                                at: ctx.diagnostics.len(),
                                softened: softening.is_some(),
                            });
                            ctx.diagnostics.push(finding());
                        }
                        // The softened fix names each edition's variant, the strict one's too.
                        Entry::Occupied(mut entry)
                            if softening.is_some() && !entry.get().softened =>
                        {
                            let said = entry.get_mut();
                            ctx.diagnostics[said.at] = finding();
                            said.softened = true;
                        }
                        Entry::Occupied(_) => {}
                    }
                }
            }
        }

        if let Some((tname, _)) = bound
            && let Some(theme_binding) = ctx.themes.get_mut(tname)
        {
            for sel in &mut theme_binding.selectors {
                if selector_matches(sel, member, levels) {
                    sel.matched_member_spans.push(member.span.clone());
                    for (k, v) in &sel.bindings {
                        binding.selector_extras.insert(k.clone(), v.clone());
                    }
                }
            }
        }

        out.members.insert(member.span.start, binding);

        let MemberBody {
            members: children, ..
        } = &member.children;
        if !children.is_empty() {
            let under = levels_under(levels, member);
            resolve_members(children, &under, bound, softening, out, ctx);
        }
    }
}

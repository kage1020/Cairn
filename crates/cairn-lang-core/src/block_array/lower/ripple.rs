//! `W_EDIT_RIPPLE`: a member no `edit` selected whose `resolved_state` the edits change
//! (`spec/lint` "Semantic categories", edit stability).

use std::collections::{BTreeMap, HashSet};

use indexmap::IndexMap;

use crate::diagnostic::{Diagnostic, DiagnosticCode, DiagnosticNote};
use crate::error::Span;
use crate::furniture::{self, Placed};
use crate::intent::{DefIr, EditIr, IntentModule, Member, MemberRole};

use super::super::material::is_stand_in;
use super::super::{AtCell, BlockArrayIr, BlockState, ResolvedMember};
use super::canvas::PlacedLines;

/// A cell, `(x, y, z)`, in the edited build's coordinates.
type Cell = (i64, i64, i64);

/// One finding per structure for each member no edit selected whose cells resolve differently in
/// `edited` than in `written`, `as_written` built without its edits, naming the first such cell
/// in block-array order as an `at=` writes it. Each build comes with the cells each line of a def
/// a body's `place` built holds, per structure key.
pub(super) fn edit_ripples(
    edits: &[EditIr],
    as_written: &IntentModule,
    (edited, edited_lines): (&BlockArrayIr, &IndexMap<String, PlacedLines>),
    (written, written_lines): (&BlockArrayIr, &IndexMap<String, PlacedLines>),
) -> Vec<Diagnostic> {
    let bodies = body_lines(as_written);
    let selected = selected_lines(edits, as_written);
    let mut out = Vec::new();
    for (key, after) in &edited.members {
        let (Some(before), Some(after_array), Some(before_array)) = (
            written.members.get(key),
            edited.structures.get(key),
            written.structures.get(key),
        ) else {
            continue;
        };
        // An `overhang=` an edit changes widens the box on each side alike.
        let shift = (
            (i64::from(after_array.dims.x) - i64::from(before_array.dims.x)) / 2,
            (i64::from(after_array.dims.z) - i64::from(before_array.dims.z)) / 2,
        );
        let after_cells = cells_by_member(after, (0, 0));
        let before_cells = cells_by_member(before, shift);
        // A cell an edited member holds in either build is the edit's own doing, and so is one a
        // line of a placed def an edit selected built.
        let placed_cells = |lines: Option<&PlacedLines>, (dx, dz): (i64, i64)| {
            lines
                .into_iter()
                .flatten()
                .filter(|(line, _)| selected.contains(line))
                .flat_map(|(_, cells)| cells)
                .map(move |&(x, y, z)| (i64::from(x) + dx, i64::from(y), i64::from(z) + dz))
                .collect::<Vec<Cell>>()
        };
        let edited_cells: HashSet<Cell> = after_cells
            .iter()
            .chain(&before_cells)
            .filter(|(line, _)| selected.contains(&line.start))
            .flat_map(|(_, held)| held.keys().copied())
            .chain(placed_cells(edited_lines.get(key), (0, 0)))
            .chain(placed_cells(written_lines.get(key), shift))
            .collect();
        let body = after.iter().chain(before).find_map(|record| {
            bodies
                .iter()
                .find(|body| body.own.contains(&record.span.start))
        });
        let touching: Vec<Touching<'_>> = edits
            .iter()
            .filter_map(|edit| {
                let body = body?;
                let sets = |lines: &HashSet<usize>| {
                    edit.set_on.iter().any(|span| lines.contains(&span.start))
                };
                if sets(&body.own) {
                    Some(Touching::Body(edit))
                } else {
                    sets(&body.reached).then_some(Touching::PlacedDef(edit))
                }
            })
            .collect();
        let empty = BTreeMap::new();
        let mut judged = HashSet::new();
        for record in after.iter().chain(before) {
            if selected.contains(&record.span.start) || !judged.insert(record.span.start) {
                continue;
            }
            let was = before_cells.get(&record.span).unwrap_or(&empty);
            let is = after_cells.get(&record.span).unwrap_or(&empty);
            let mut cells: Vec<Cell> = was.keys().chain(is.keys()).copied().collect();
            cells.sort_unstable_by_key(|&(x, y, z)| (y, z, x));
            cells.dedup();
            let changed: Vec<(Cell, Option<&BlockState>, Option<&BlockState>)> = cells
                .into_iter()
                .filter(|cell| !edited_cells.contains(cell))
                .map(|cell| (cell, was.get(&cell).copied(), is.get(&cell).copied()))
                .filter(|(_, was, is)| differs(*was, *is))
                .collect();
            if let Some(first) = changed.first() {
                let first = Changed {
                    at: AtCell::from_origin(first.0, after_array.at_origin),
                    was: first.1,
                    is: first.2,
                };
                out.push(ripple(record, key, changed.len(), &first, &touching));
            }
        }
    }
    out
}

/// The lines of one `struct` or `def` body, by their starts.
struct BodyLines {
    /// The body's own members, at any depth.
    own: HashSet<usize>,
    /// [`Self::own`] and the members of each def of the file a `place` of the body builds in it.
    reached: HashSet<usize>,
}

/// The lines of each `struct` and `def` body of `module`.
fn body_lines(module: &IntentModule) -> Vec<BodyLines> {
    module
        .structs
        .iter()
        .map(|s| &s.members)
        .chain(module.defs.iter().map(|d| &d.members))
        .map(|members| {
            let mut own = HashSet::new();
            mark(members, &|_| true, false, &mut own);
            let mut reached = own.clone();
            for def in placed_defs(members, &module.defs) {
                mark(&def.members, &|_| true, false, &mut reached);
            }
            BodyLines { own, reached }
        })
        .collect()
}

/// Each def of `defs` a `place` among `members`, at any depth, builds in their body.
fn placed_defs<'a>(members: &'a [Member], defs: &'a [DefIr]) -> Vec<&'a DefIr> {
    let mut out = Vec::new();
    for member in members {
        if member.role == MemberRole::Place
            && let Some(Placed::File(def)) = member
                .used_def()
                .and_then(|name| furniture::placed(name, defs))
        {
            out.push(def);
        }
        out.extend(placed_defs(&member.children.members, defs));
    }
    out
}

/// The line starts of the members an edit selected and of every member under one, which moves
/// with it.
fn selected_lines(edits: &[EditIr], module: &IntentModule) -> HashSet<usize> {
    let picked: HashSet<usize> = edits
        .iter()
        .flat_map(|edit| &edit.selected)
        .map(|span| span.start)
        .collect();
    let mut out = HashSet::new();
    for members in module
        .structs
        .iter()
        .map(|s| &s.members)
        .chain(module.defs.iter().map(|d| &d.members))
    {
        mark(members, &|line| picked.contains(&line), false, &mut out);
    }
    out
}

/// Add the line start of each of `members`, at any depth, that `pick` takes or that stands under
/// one it takes; `under` takes them all.
fn mark(members: &[Member], pick: &dyn Fn(usize) -> bool, under: bool, out: &mut HashSet<usize>) {
    for member in members {
        let taken = under || pick(member.span.start);
        if taken {
            out.insert(member.span.start);
        }
        mark(&member.children.members, pick, taken, out);
    }
}

/// Whether a cell holds another state with the edits than without them; a stand-in's block is
/// only a target's pack's to name, and every stand-in shares one state with no target.
fn differs(was: Option<&BlockState>, is: Option<&BlockState>) -> bool {
    match (was, is) {
        (Some(was), Some(is)) => was != is && !is_stand_in(was) && !is_stand_in(is),
        (was, is) => was.is_some() != is.is_some(),
    }
}

/// Each member's cells and the state each holds, keyed by its line, shifted by `(dx, dz)`.
fn cells_by_member(
    records: &[ResolvedMember],
    (dx, dz): (i64, i64),
) -> IndexMap<Span, BTreeMap<Cell, &BlockState>> {
    let mut out: IndexMap<Span, BTreeMap<Cell, &BlockState>> = IndexMap::new();
    for record in records {
        let held = out.entry(record.span.clone()).or_default();
        for block in &record.resolved_state {
            for (x, y, z) in block.cells() {
                held.insert(
                    (i64::from(x) + dx, i64::from(y), i64::from(z) + dz),
                    &block.state,
                );
            }
        }
    }
    out
}

fn state_text(state: Option<&BlockState>) -> String {
    match state {
        None => "none of its blocks".to_owned(),
        Some(state) if state.properties.is_empty() => format!("`{}`", state.id),
        Some(state) => format!("`{}[{}]`", state.id, state.properties_text()),
    }
}

/// An edit that sets a key of a member a structure's body builds.
enum Touching<'a> {
    /// A member of the body itself.
    Body(&'a EditIr),
    /// A member of a def a `place` of the body builds in it.
    PlacedDef(&'a EditIr),
}

/// The first cell a ripple changed, as an `at=` names it, and what it holds in either build.
struct Changed<'a> {
    at: AtCell,
    was: Option<&'a BlockState>,
    is: Option<&'a BlockState>,
}

fn ripple(
    record: &ResolvedMember,
    key: &str,
    count: usize,
    first: &Changed<'_>,
    touching: &[Touching<'_>],
) -> Diagnostic {
    let name = record
        .address
        .as_ref()
        .map_or_else(|| record.role.clone(), ToString::to_string);
    let cells = if count == 1 { "cell" } else { "cells" };
    let mut notes = vec![DiagnosticNote {
        span: None,
        message: format!(
            "first at {} of `{key}`, which holds {} as written and {} with the edits",
            first.at,
            state_text(first.was),
            state_text(first.is),
        ),
    }];
    notes.extend(touching.iter().map(|touching| {
        match touching {
            Touching::Body(edit) => DiagnosticNote {
                span: Some(edit.span.clone()),
                message: "this edit sets a key of a member of the same body".to_owned(),
            },
            Touching::PlacedDef(edit) => DiagnosticNote {
                span: Some(edit.span.clone()),
                message:
                    "this edit sets a key of a member of a def a `place` of the same body builds"
                        .to_owned(),
            },
        }
    }));
    notes.push(DiagnosticNote {
        span: None,
        message: format!(
            "a member's resolved state follows the members around it, as a roof sits on its \
             walls and a chest pairs with the chest beside it: if the change is meant, the build \
             can stand as it is; if not, change the edit so it leaves what `{name}` follows as it \
             was, or write the state `{name}` should keep on its own line, where its keyword \
             takes it"
        ),
    });
    Diagnostic {
        code: DiagnosticCode::EditRipple,
        span: record.span.clone(),
        primary: format!(
            "no edit selects `{name}`, and the edits change its resolved state at {count} {cells}"
        ),
        notes,
        data: None,
    }
}

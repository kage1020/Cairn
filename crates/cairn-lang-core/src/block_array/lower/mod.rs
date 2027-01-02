//! Intent IR → block-array IR lowering, total: what cannot lower is a warning, not a failure.
//!
//! Members paint in `spec/compilation` "Phase evaluation" order, after [`flatten_members`] folds
//! `level` blocks into one list.
//!
//! [`flatten_members`]: members::flatten_members

mod anchor;
mod arch;
mod beam;
mod bed;
mod body;
mod canvas;
mod cell_box;
mod chest;
mod circuit;
mod column;
mod component;
mod connect;
mod connections;
mod constraints;
mod defaults;
mod diag;
mod display;
mod door;
mod entity;
mod fill;
mod fixture;
mod frame;
mod geometry_material;
mod hanging;
mod id_path;
mod members;
mod note_block;
mod opening;
mod overlap;
mod overlong;
mod paint;
mod part;
mod phase;
mod place;
mod plate;
mod raw;
mod repeat;
mod ripple;
mod roof_fill;
mod roof_kind;
mod rows;
mod sign;
mod site_floor;
mod sizing;
mod softened;
mod stair;
mod stand;
mod standing;
mod strip;
mod token_diag;
mod trapdoor;
mod turn;
mod walls;
mod waterlogged;
mod window;
mod without_target;
mod written;

use std::collections::HashSet;

use indexmap::IndexMap;

use crate::diagnostic::{Diagnostic, note_edits, sort_by_position};
use crate::ids::{PlaceId, SiteName, WalkwayScopeKey};
use crate::intent::{DefIr, IntentModule, MemberRole, SiteIr, StructIr};
use crate::resolve::{Resolution, ScopeResolution, place_scope_key, resolve};

use super::args::diag_deferred_member_noted;
use super::material::TargetRegistry;
use super::roof::{FLAT_BASE_ID, STAIR_BASE_ID};
use super::{
    BlockArray, BlockArrayIr, BlockState, Footprint, PALETTE_CAPACITY, Placement, ResolvedMember,
    Walkway,
};

use anchor::{GapOutcome, prior_not_lowered, report_unread_gap, resolve_place_anchor};
use body::{BodyDescriptor, BodyInputs, LoweredBody, lower_body_to_block_array};
use canvas::PlacedLines;
use connect::{ConnectInputs, lower_connects};
use diag::{VoxelSource, diag_def_no_size, diag_struct_no_size};
use overlap::report_placement_overlaps;
use site_floor::PlacedBody;
use strip::{sites_in_error, strip_findings};

pub use without_target::{findings_under_guards, findings_without_target};

/// Block ids lowering can put in a palette that no pack can redirect.
///
/// Each must exist on every supported target; a pack-side test holds them to that.
pub const BUILTIN_BLOCK_IDS: &[&str] = &[
    BlockState::AIR_ID,
    BlockState::STRUCTURE_VOID_ID,
    STAIR_BASE_ID,
    FLAT_BASE_ID,
];

/// Lower `intent`'s structs, placements and walkways into block arrays, keeping the members of the
/// `@edition` guards for `resolution`'s edition and none without one.
///
/// Without a `registry`, an abstract token is a `W_ABSTRACT_TOKEN_DEFERRED` warning. A line `check`
/// refuses is `check`'s alone to report: this builds nothing for it and adds no finding.
#[must_use]
pub fn lower_to_block_array(
    intent: &IntentModule,
    resolution: &Resolution,
    registry: Option<&dyn TargetRegistry>,
) -> BlockArrayIr {
    lower_to_block_array_within(intent, resolution, registry, PALETTE_CAPACITY)
}

/// [`lower_to_block_array`] with each body's palette capped at `palette_capacity` entries.
fn lower_to_block_array_within(
    intent: &IntentModule,
    resolution: &Resolution,
    registry: Option<&dyn TargetRegistry>,
    palette_capacity: usize,
) -> BlockArrayIr {
    lower_with_placed_lines(intent, resolution, registry, palette_capacity).ir
}

/// A module lowered to block arrays.
struct Lowered {
    ir: BlockArrayIr,
    /// Each body's [`PlacedLines`], under its structure key.
    placed_lines: IndexMap<String, PlacedLines>,
}

/// [`lower_to_block_array_within`], with each body's [`PlacedLines`].
fn lower_with_placed_lines(
    intent: &IntentModule,
    resolution: &Resolution,
    registry: Option<&dyn TargetRegistry>,
    palette_capacity: usize,
) -> Lowered {
    let branch = intent.branch_for(resolution.edition);
    let intent = branch.as_ref();
    let mut built = BuiltBodies::default();
    let mut diagnostics: Vec<Diagnostic> = Vec::new();
    let bodies = BodyInputs {
        registry,
        edition: resolution.edition,
        defs: &intent.defs,
        palette_capacity,
    };

    for s in &intent.structs {
        let scope = resolution.scopes.get(&format!("struct::{}", s.name));
        // A `None` is diagnosed, unless its palette is one only a target's pack can size.
        if let Some(lowered) = lower_struct(s, scope, bodies, &mut diagnostics) {
            // First write wins on a duplicate name, as `resolution.scopes` bound the first body.
            built.keep_first(lowered.array, lowered.members, lowered.placed_lines);
        }
    }

    let mut placed: IndexMap<String, PlacedBody> = IndexMap::new();
    let mut walkways: IndexMap<WalkwayScopeKey, Walkway> = IndexMap::new();
    for site in &intent.sites {
        lower_site(
            site,
            &intent.defs,
            resolution,
            bodies,
            &mut built,
            &mut placed,
            &mut diagnostics,
        );
    }
    // Placement leaves these faults to lowering, so a body lowering skips is read here too; a
    // lowered one repeats its own finding, which the dedup below drops.
    let in_structs = intent.structs.iter().flat_map(|s| &s.members);
    let in_defs = intent.defs.iter().flat_map(|d| &d.members);
    for line in in_structs.chain(in_defs) {
        if line.role == MemberRole::Circuit {
            circuit::recognize_circuit_region(line, &mut diagnostics);
        }
    }
    let (mut structures, mut members) = (IndexMap::new(), IndexMap::new());
    let mut placed_lines = IndexMap::new();
    for (key, body) in built.0 {
        structures.insert(key.clone(), body.array);
        members.insert(key.clone(), body.members);
        placed_lines.insert(key, body.placed_lines);
    }
    report_placement_overlaps(&placed, &mut diagnostics);
    lower_connects(
        &ConnectInputs {
            resolution,
            defs: &intent.defs,
            registry,
            placed: &placed,
        },
        &mut structures,
        &mut walkways,
        &mut diagnostics,
    );
    if let Some(registry) = registry {
        let raised = resolution.diagnostics.iter().chain(&diagnostics);
        let in_error = sites_in_error(&intent.sites, &resolution.scopes, raised);
        let strips = strip_findings(&walkways, &placed, &structures, &in_error, registry);
        diagnostics.extend(strips);
    }

    // Report in source order; the sort is stable, so findings on one span keep pass order.
    sort_by_position(&mut diagnostics);
    // A `def` body lowers once per `place`, so its findings repeat byte-for-byte; keep the first.
    // Findings that are not repeats must differ in their text, as `geometry_material_id`'s do.
    let mut said: HashSet<Diagnostic> = HashSet::new();
    diagnostics.retain(|d| said.insert(d.clone()));
    note_edits(&mut diagnostics, &intent.edited_members());

    let mut lowered = Lowered {
        ir: BlockArrayIr {
            structures,
            placements: placed
                .into_iter()
                .map(|(key, body)| (key, body.placement))
                .collect(),
            walkways,
            members,
            diagnostics,
        },
        placed_lines,
    };
    if let Some(as_written) = intent.as_written.as_deref()
        && intent.edits.iter().any(|edit| !edit.selected.is_empty())
    {
        let written = lower_with_placed_lines(
            as_written,
            &resolve(as_written, resolution.edition),
            registry,
            palette_capacity,
        );
        let ripples = ripple::edit_ripples(&intent.edits, as_written, &lowered, &written);
        lowered.ir.diagnostics.extend(ripples);
        sort_by_position(&mut lowered.ir.diagnostics);
    }
    lowered
}

fn lower_struct<'a>(
    s: &StructIr,
    scope: Option<&'a ScopeResolution>,
    bodies: BodyInputs<'a>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<LoweredBody> {
    let Some(size) = s.size.as_ref() else {
        diagnostics.push(diag_struct_no_size(s));
        return None;
    };
    lower_body_to_block_array(
        BodyDescriptor {
            kind: VoxelSource::Struct,
            scope_label: &s.name,
            size,
            members: &s.members,
            header_span: &s.span,
            source_scope: format!("struct::{}", s.name),
        },
        scope,
        bodies,
        diagnostics,
    )
}

/// Lower every `place` in `site` into a [`BlockArray`] and a [`Placement`], keyed
/// `site::SITE::PLACE_ID`.
fn lower_site<'a>(
    site: &SiteIr,
    defs: &[DefIr],
    resolution: &'a Resolution,
    bodies: BodyInputs<'a>,
    built: &mut BuiltBodies,
    placed: &mut IndexMap<String, PlacedBody>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for member in &site.placements {
        if !matches!(member.role, MemberRole::Place) {
            continue;
        }
        let Some(place_id) = member.id.as_deref() else {
            continue;
        };
        // Only the resolver's `E_INVALID_PLACE_ID` constrains `id=`, and it has reported this one.
        let Ok(placement_id) = PlaceId::new(place_id) else {
            continue;
        };
        let Ok(placement_site) = SiteName::new(site.name.as_str()) else {
            debug_assert!(
                false,
                "site name `{}` is not a valid SiteName; the lexer is supposed to guarantee it",
                site.name,
            );
            continue;
        };

        let key = place_scope_key(&site.name, place_id);
        let Some(scope) = resolution.scopes.get(&key) else {
            // `resolve_site_placements` built no scope for this row and has already said why.
            continue;
        };

        let use_name = member.used_def();
        let theme_name = member
            .arguments
            .get("theme")
            .and_then(|v| v.value.as_label_str());
        let (Some(use_name), Some(theme_name)) = (use_name, theme_name) else {
            continue;
        };
        let Some(def) = defs.iter().find(|d| d.name == use_name) else {
            continue;
        };
        let Some(def_size) = def.size.as_ref() else {
            diagnostics.push(diag_def_no_size(def));
            continue;
        };

        // Resolved before this place is inserted: the anchor looks only at prior places.
        let prior = |key: &str| placed.get(key).map(|b| &b.placement);
        let (anchor, gap_unread) = resolve_place_anchor(member, prior, &site.name);

        // Lowered even without an anchor: the body's findings stand wherever the row lands.
        let body = lower_body_to_block_array(
            BodyDescriptor {
                kind: VoxelSource::Place,
                scope_label: place_id,
                size: def_size,
                members: &def.members,
                header_span: &member.span,
                source_scope: key,
            },
            Some(scope),
            bodies,
            diagnostics,
        );
        let Some(anchor) = anchor else {
            diagnostics.push(prior_not_lowered(member, site));
            report_unread_gap(gap_unread, GapOutcome::NotPlaced, diagnostics);
            continue;
        };
        let Some(lowered) = body else {
            // Refused for its extent or palette: diagnosed unless only a pack can size the palette.
            report_unread_gap(gap_unread, GapOutcome::NotPlaced, diagnostics);
            continue;
        };
        let dims = lowered.array.dims;
        // `north_of` needs this body's own depth.
        let origin = match anchor.origin(dims) {
            Ok(origin) => origin,
            Err(refusal) => {
                let (primary, repair) = refusal.deferral();
                diagnostics.push(diag_deferred_member_noted(member, &primary, repair));
                report_unread_gap(gap_unread, GapOutcome::NotPlaced, diagnostics);
                continue;
            }
        };
        report_unread_gap(gap_unread, GapOutcome::Placed, diagnostics);
        // First write wins, as above; `placed` and `built` must agree on the winner.
        placed
            .entry(lowered.array.source_scope.clone())
            .or_insert(PlacedBody {
                row: member.span.clone(),
                anchor,
                walls: lowered.walls,
                cut: lowered.cut,
                entity_boxes: lowered.entity_boxes,
                footprint: Footprint::of_size(def_size),
                judged: lowered.judged,
                placement: Placement {
                    site: placement_site,
                    place_id: placement_id,
                    source_def: use_name.to_owned(),
                    // The theme that governed the build, which an `--edition` pin can rebind.
                    theme: scope
                        .bound_theme
                        .clone()
                        .unwrap_or_else(|| theme_name.to_owned()),
                    origin,
                    dims,
                },
            });
        built.keep_first(lowered.array, lowered.members, lowered.placed_lines);
    }
}

/// A struct or place body as lowering keeps it: its array and the members that built it.
struct BuiltBody {
    array: BlockArray,
    members: Vec<ResolvedMember>,
    placed_lines: PlacedLines,
}

/// The struct and place bodies lowered, each under its scope key.
#[derive(Default)]
struct BuiltBodies(IndexMap<String, BuiltBody>);

impl BuiltBodies {
    /// Keep `array` under its scope key, unless an earlier body holds the key.
    fn keep_first(
        &mut self,
        array: BlockArray,
        members: Vec<ResolvedMember>,
        placed_lines: PlacedLines,
    ) {
        self.0
            .entry(array.source_scope.clone())
            .or_insert(BuiltBody {
                array,
                members,
                placed_lines,
            });
    }
}

#[cfg(test)]
mod tests;

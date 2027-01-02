//! Lowering one `struct` or `place` body: sizing its volume, then painting
//! its members phase by phase.

use std::cell::RefCell;
use std::collections::HashSet;

use indexmap::IndexMap;

use crate::diagnostic::{Diagnostic, DiagnosticCode, DiagnosticNote, Severity};
use crate::edition::Edition;
use crate::error::Span;
use crate::intent::{DefIr, Member, MemberRole, Size, patched_actuator, role_of};
use crate::prose::and_list;
use crate::resolve::ScopeResolution;

use crate::block_array::geometry::{Declared, Tract};
use crate::block_array::material::{IdReading, TargetRegistry, resolve_block_state};
use crate::block_array::wall_column::{SectionWalls, WallColumn};
use crate::block_array::{
    Bbox, BlockArray, Dims, Entity, MAX_STRUCTURE_VOLUME, Palette, PaletteFull, PaletteIndex,
    ResolvedBlock, ResolvedMember,
};

use super::bed::split_beds;
use super::canvas::{Canvas, Overflow, PlacedLines, Pruned, ScopePalette, prune_unreferenced};
use super::circuit::{recognize_actuator_patch, recognize_circuit_region, refused_sensor_selector};
use super::connections::derive_connections;
use super::constraints::{Built, PlacedEntity, constraint_findings, entity_findings};
use super::diag::{VoxelSource, diag_no_theme_bound_generic};
use super::door::{doors_holding, hang_doors};
use super::fill::pour_fluids;
use super::frame::lay_frames;
use super::hanging::refuse_taken_frame_cells;
use super::hull::{Hulls, Parts};
use super::members::{
    Contexts, MemberDisposition, StructCtx, material_refused, member_disposition,
    member_will_paint, resolve_member_state,
};
use super::opened_wall::Masonry;
use super::overlong::{KeptByMember, overlong_strings};
use super::paint::{Openings, paint_member};
use super::paint_set::{PaintSet, Section};
use super::phase::Phase;
use super::place::reads_a_slot;
use super::repeat::is_imported;
use super::roof_cells::RoofSeat;
use super::rows::{Ground, Reach, highest_reach};
use super::sizing::{Materials, Volume, extent, painting_walls, walls_rise_to_roof};
use super::storey::{Storey, storeys_of};
use super::token_diag::{NamedBy, diag_derived_state_domain, diag_state_unmapped};
use super::written::{OwnRows, Written, joined, written_members};

/// What every body of one run is lowered against.
#[derive(Clone, Copy)]
pub(super) struct BodyInputs<'a> {
    /// The compile target's registry view.
    pub(super) registry: Option<&'a dyn TargetRegistry>,
    /// The edition this lowering builds for, or `None` for the edition-neutral lowering.
    pub(super) edition: Option<Edition>,
    /// The file's defs, which a body's `place` builds ahead of the furniture library's.
    pub(super) defs: &'a [DefIr],
    /// The entries each body's palette may hold, air included.
    pub(super) palette_capacity: usize,
}

/// Inputs shared by the struct and place lowering paths.
pub(super) struct BodyDescriptor<'a> {
    pub(super) kind: VoxelSource,
    /// Display name for diagnostics (`cottage`, `home1`).
    pub(super) scope_label: &'a str,
    pub(super) size: &'a Size,
    pub(super) members: &'a [Member],
    /// Span the `W_NO_THEME_BOUND` warning anchors at.
    pub(super) header_span: &'a Span,
    /// IR key written into the resulting [`BlockArray::source_scope`].
    pub(super) source_scope: String,
}

/// What lowering one body produced: the voxels, who built them, and the wall columns they were
/// painted against.
pub(super) struct LoweredBody {
    pub(super) array: BlockArray,
    pub(super) members: Vec<ResolvedMember>,
    pub(super) placed_lines: PlacedLines,
    pub(super) walls: SectionWalls,
    /// What its sections take up, in the block array.
    pub(super) tracts: Vec<Tract>,
    /// The spans of the `door` and `window` members that painted at least one cell.
    pub(super) cut: HashSet<Span>,
    /// Whether the constraint checks judged the body.
    pub(super) judged: bool,
}

/// Lower one struct or place body into voxels, or `None` after the diagnostic refusing it.
pub(super) fn lower_body_to_block_array<'a>(
    body: BodyDescriptor<'a>,
    scope: Option<&'a ScopeResolution>,
    bodies: BodyInputs<'a>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<LoweredBody> {
    let BodyInputs {
        registry,
        defs,
        palette_capacity,
        ..
    } = bodies;
    let size = (body.size.w.get(), body.size.h.get());
    let raised = diagnostics.len();

    let theme_missing = scope.is_none_or(|sc| sc.bound_theme.is_none());

    // Flattened once: sizing and the phase buckets must read the same paint set.
    let paint_set = PaintSet::of(body.members, size, diagnostics);
    let flattened = &paint_set.members;
    // A scope that reads no `mat_slot=` loses nothing to a missing theme (`spec/lint` "Materials
    // and targets"), so it is not reported.
    if theme_missing && flattened.iter().any(|(_, m)| reads_a_slot(m, defs)) {
        diagnostics.push(diag_no_theme_bound_generic(
            body.kind,
            body.scope_label,
            body.header_span,
        ));
    }
    let storeys = storeys_of(body.members, size);
    let by_section = paint_set.by_section();
    let materials = (scope, registry, theme_missing);
    let volumes: Vec<Volume<'_>> = by_section
        .iter()
        .zip(&paint_set.sections)
        .map(|(members, section)| {
            let ground = Ground::of(section, &paint_set.repeats, defs, &storeys);
            Volume::of(members, (section, ground), materials, diagnostics)
        })
        .collect();
    let (dims, ring) = extent(&volumes, size);
    if !dims.fits_volume_budget() {
        diagnostics.push(diag_structure_too_large(&body, &volumes));
        return None;
    }
    let mut palette = ScopePalette::with_capacity(palette_capacity);

    // Unflattened: a roof a `level` drops is still written.
    let written_members = written_members(body.members, size);
    let (buckets, patched) = bucket_members(flattened, &written_members.concat(), diagnostics);
    let hulls = hulls_of(&by_section, &volumes, ring, materials);
    let shared = Shared {
        bodies,
        scope,
        size,
        dims,
        ring,
        paint_set: &paint_set,
        storeys: &storeys,
        patched: &patched,
        hulls: &hulls,
        defaulted: &RefCell::default(),
    };
    let contexts = shared.contexts(&by_section, &volumes, &written_members);
    let (mut canvas, split_doors, derived) =
        paint_phases(buckets, &contexts, &mut palette, diagnostics);
    let tracts = tracts(&contexts, &volumes, dims.y);
    canvas.leave_ground(&tracts, &mut palette);
    let stand_in = palette.stand_in();
    // Before anything reads the grid: a voxel painted after the palette filled holds air.
    let mut palette = filled_palette(palette, &body, registry, diagnostics)?;

    report_phase_conflicts(flattened, &canvas, stand_in, &split_doors, diagnostics);
    let cut = cut_openings(flattened, &canvas.wrote);
    let pruned = prune_unreferenced(&mut palette, &canvas);
    debug_assert!(
        pruned.never_painted.is_empty(),
        "palette slots {:?} of `{}` were claimed but no voxel was ever painted with one; a \
         generator is interning a material for geometry it does not emit",
        pruned.never_painted,
        body.scope_label,
    );

    let mut array = finished_array(dims, palette, pruned, body.source_scope, ring, derived);
    let placed = keep_entities(&canvas, flattened, &mut array, bodies, raised, diagnostics);
    let members = resolved_members(flattened, &canvas, &array, &placed);
    let built = Built {
        members: &members,
        array: &array,
    };
    let judged = target_findings(
        &built,
        flattened,
        &placed,
        contexts.body(),
        raised,
        diagnostics,
    );

    Some(LoweredBody {
        array,
        members,
        placed_lines: canvas.placed_lines(),
        walls: SectionWalls::of(
            contexts
                .sections
                .into_iter()
                .map(|ctx| (ctx.level, ctx.wall_column)),
        ),
        tracts,
        cut,
        judged,
    })
}

/// What the [`StructCtx`]s of one body's sections are built from.
struct Shared<'a> {
    bodies: BodyInputs<'a>,
    scope: Option<&'a ScopeResolution>,
    /// The body's `size=`.
    size: (u32, u32),
    dims: Dims,
    /// How many cells of `dims` lie past that `size=` on each side.
    ring: u32,
    paint_set: &'a PaintSet<'a>,
    storeys: &'a [Storey<'a>],
    patched: &'a HashSet<usize>,
    hulls: &'a Hulls,
    defaulted: &'a RefCell<HashSet<usize>>,
}

impl<'a> Shared<'a> {
    /// The context of each section, whose members `by_section` holds, sized as `volumes` and
    /// written as `written`.
    fn contexts(
        &self,
        by_section: &[Vec<(u32, &Member)>],
        volumes: &[Volume<'_>],
        written: &[Vec<(Option<u32>, &Member)>],
    ) -> Contexts<'a> {
        let written = self
            .paint_set
            .sections
            .iter()
            .zip(by_section)
            .zip(written)
            .map(|((section, members), written)| self.written(section, members, written))
            .collect();
        let sections = self
            .paint_set
            .sections
            .iter()
            .zip(by_section)
            .zip(volumes)
            .zip(joined(written, self.dims))
            .enumerate()
            .map(|(index, (((section, members), volume), written))| {
                self.section(index, section, members, volume, written)
            })
            .collect();
        Contexts {
            sections,
            section_of: &self.paint_set.section_of,
        }
    }

    /// The section as `members` write it, those of `flattened` naming rows of their own whether or
    /// not they paint.
    fn written(
        &self,
        section: &Section<'_>,
        flattened: &[(u32, &Member)],
        members: &[(Option<u32>, &Member)],
    ) -> Written {
        let ground = Ground::of(
            section,
            &self.paint_set.repeats,
            self.bodies.defs,
            self.storeys,
        );
        let reach = |counts: fn(&Member) -> bool| {
            highest_reach(flattened, ground, counts).map(Reach::extent)
        };
        let own = OwnRows {
            extent: reach(|_| true).unwrap_or(0),
            columns: reach(|member| matches!(member.role, MemberRole::Column))
                .map(|extent| extent - 1),
        };
        Written::of(members, section, self.size, own)
    }

    /// The context of `section`, the one at `index`, whose `members` build `volume`.
    fn section(
        &self,
        index: usize,
        section: &Section<'a>,
        members: &[(u32, &Member)],
        volume: &Volume<'_>,
        written: Written,
    ) -> StructCtx<'a> {
        let (scope, registry) = (self.scope, self.bodies.registry);
        let theme_missing = scope.is_none_or(|sc| sc.bound_theme.is_none());
        // One walk over the walls, read twice, so the volume and the carve see one list.
        let painting_walls: Vec<(u32, u32)> =
            painting_walls(members, scope, registry, theme_missing).collect();
        StructCtx {
            scope,
            registry,
            defs: self.bodies.defs,
            theme_missing,
            dims: self.dims,
            at_origin: (self.ring, 0, self.ring),
            footprint: section.footprint.moved(self.ring),
            level: section.level,
            base: section.base,
            overhang: volume.raisers.overhang(),
            seat: volume.seat_row(),
            rise: volume.raisers.rise(),
            own_rows: volume.raisers.own_rows(),
            wall_column: WallColumn::from_walls(painting_walls.iter().copied()),
            painting_walls,
            hulls: self.hulls,
            index,
            written,
            patched: self.patched,
            repeats: &self.paint_set.repeats,
            storeys: self.storeys,
            paint_set: &self.paint_set.members,
            own_members: (0u32..)
                .zip(&self.paint_set.section_of)
                .filter(|&(_, &of)| of == index)
                .map(|(member, _)| member)
                .collect(),
            defaulted: self.defaulted,
        }
    }
}

/// The hulls of a body's sections, each of `by_section` building its one of `volumes` in a block
/// array that reaches `ring` cells past the body on each side.
fn hulls_of(
    by_section: &[Vec<(u32, &Member)>],
    volumes: &[Volume<'_>],
    ring: u32,
    materials: Materials<'_>,
) -> Hulls {
    let sections = by_section.iter().zip(volumes);
    Hulls::of(
        sections
            .map(|(members, volume)| hull_parts(members, volume, ring, materials))
            .collect(),
    )
}

/// The walls, floors and roofs that `members` build in the section of `volume`.
fn hull_parts<'a>(
    members: &[(u32, &'a Member)],
    volume: &Volume<'_>,
    ring: u32,
    (scope, registry, theme_missing): (Option<&ScopeResolution>, Option<&dyn TargetRegistry>, bool),
) -> Parts<'a> {
    let row = volume.seat_row();
    let masonry = volume
        .seat
        .map(|seat| seat.member)
        .filter(|member| matches!(member.role, MemberRole::Walls));
    Parts {
        name: volume.named(),
        base: volume.base,
        seat: RoofSeat {
            footprint: volume.footprint.moved(ring),
            overhang: volume.raisers.overhang(),
            row,
        },
        courses: WallColumn::from_walls(painting_walls(members, scope, registry, theme_missing)),
        rises: walls_rise_to_roof(members, scope, registry, theme_missing, row),
        floors: members
            .iter()
            .filter(|(_, member)| matches!(member.role, MemberRole::Floor))
            .filter(|(_, member)| member_will_paint(member, scope, registry, theme_missing))
            .map(|&(y_offset, _)| y_offset)
            .collect(),
        masonry: masonry.and_then(|member| {
            let mut ignored_diagnostics = Vec::new();
            resolve_member_state(
                member,
                scope,
                registry,
                &mut ignored_diagnostics,
                theme_missing,
            )
            .bound()
        }),
        roofs: members
            .iter()
            .map(|&(_, member)| member)
            .filter(|member| matches!(member.role, MemberRole::Roof))
            .filter(|member| !material_refused(member, scope, registry, theme_missing))
            .collect(),
    }
}

/// What each section of `contexts`, which derives its one of `volumes`, takes up in a block array
/// of `height` rows: all of them for the one section of a body, and for the body's own beside
/// others, those from its lowest `floor` or `walls` up, none with neither.
fn tracts(contexts: &Contexts<'_>, volumes: &[Volume<'_>], height: u32) -> Vec<Tract> {
    let sections = contexts.sections.iter().zip(volumes);
    sections
        .filter_map(|(ctx, volume)| {
            let lowest = || {
                let members = ctx.section().map(|(_, member)| member);
                members
                    .filter(|(_, member)| {
                        matches!(member.role, MemberRole::Floor | MemberRole::Walls)
                    })
                    .map(|(y_offset, _)| y_offset)
                    .min()
            };
            let rows = match ctx.level {
                Some(_) => ctx.base..volume.rows(),
                None if volumes.len() == 1 => 0..height,
                None => lowest()?..volume.rows(),
            };
            Some(Tract {
                footprint: ctx.footprint,
                rows,
            })
        })
        .collect()
}

/// The palette `body` was painted from, or `None` after the finding that refuses one past its
/// capacity.
fn filled_palette(
    palette: ScopePalette,
    body: &BodyDescriptor<'_>,
    registry: Option<&dyn TargetRegistry>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<Palette> {
    match palette.into_palette() {
        Ok(palette) => Some(palette),
        Err(Overflow::Full(full)) => {
            let checked = registry.is_some_and(|registry| registry.block_ids().is_some());
            diagnostics.push(diag_palette_too_large(body, full, checked));
            None
        }
        Err(Overflow::StandIn) => None,
    }
}

/// Give `array` the block entities and entities `canvas` placed, less the item frames a Bedrock
/// build of `bodies` refuses in their cells, where the body's findings start at `raised`. Returns
/// the entities, each after the index of its member in `flattened`.
fn keep_entities(
    canvas: &Canvas,
    flattened: &[(u32, &Member)],
    array: &mut BlockArray,
    bodies: BodyInputs<'_>,
    raised: usize,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<(u32, Entity)> {
    let mut placed = canvas.entities();
    if bodies.edition == Some(Edition::Bedrock) {
        refuse_taken_frame_cells(flattened, canvas, array, &mut placed, raised, diagnostics);
    }
    let block_entities = canvas.block_entities();
    if let Some(registry) = bodies.registry {
        diagnostics.extend(overlong_strings(
            flattened,
            KeptByMember {
                block_entities: &block_entities,
                entities: &placed,
                trades: canvas.trades(),
            },
            array,
            registry,
        ));
    }
    array.block_entities = block_entities
        .into_iter()
        .map(|(_, entity)| entity)
        .collect();
    array.entities = placed.iter().map(|(_, entity)| entity.clone()).collect();
    placed
}

/// The findings the pinned target of `ctx` gives on `built` and on the entities `placed` of the
/// members `flattened`, none with no target: the constraint checks only when the scope of `ctx`
/// refuses none of those members and nothing raised since `raised` is an error. Returns whether
/// they ran.
fn target_findings(
    built: &Built<'_>,
    flattened: &[(u32, &Member)],
    placed: &[(u32, Entity)],
    ctx: &StructCtx<'_>,
    raised: usize,
    diagnostics: &mut Vec<Diagnostic>,
) -> bool {
    let Some(registry) = ctx.registry else {
        return false;
    };
    let defaulted = ctx.defaulted.borrow();
    diagnostics.extend(state_findings(
        built.members,
        ctx.scope,
        &defaulted,
        registry,
    ));
    let refused = flattened.iter().any(|(_, member)| {
        ctx.scope
            .is_some_and(|scope| scope.refuses(member.span.start))
    });
    // A member an error refuses may paint nothing, and no block of the body is judged against the
    // air it leaves.
    let judged = !refused
        && diagnostics[raised..]
            .iter()
            .all(|d| d.severity() != Severity::Error);
    if judged {
        diagnostics.extend(constraint_findings(built, registry));
        let entities = placed_entities(flattened, placed);
        diagnostics.extend(entity_findings(built, &entities, registry));
    }
    judged
}

/// Each of `placed` with the keyword and line of the member of `flattened` that placed it.
fn placed_entities<'a>(
    flattened: &[(u32, &'a Member)],
    placed: &'a [(u32, Entity)],
) -> Vec<PlacedEntity<'a>> {
    placed
        .iter()
        .map(|(index, entity)| {
            let (_, member) = flattened[*index as usize];
            PlacedEntity {
                role: member.role.keyword(),
                span: &member.span,
                entity,
            }
        })
        .collect()
}

/// The `W_PHASE_CONFLICT`s on `canvas`: each pair of members, and of frames, of one phase where
/// the later took cells from the earlier, unless the pack decides whether `stand_in` differs from
/// the block it met, and each of `split_doors` a later phase other than `raw` split.
fn report_phase_conflicts(
    flattened: &[(u32, &Member)],
    canvas: &Canvas,
    stand_in: Option<PaletteIndex>,
    split_doors: &SplitDoors,
    diagnostics: &mut Vec<Diagnostic>,
) {
    // A stand-in differs from air at every target, but from another block only as the pack says.
    let pack_decides = |&(before, after): &(PaletteIndex, PaletteIndex)| {
        (Some(before) == stand_in && after != PaletteIndex::AIR)
            || (Some(after) == stand_in && before != PaletteIndex::AIR)
    };
    let split_beds = split_beds(flattened, canvas);
    for ((overridden, overriding), contested) in &canvas.conflicts {
        if contested.keys().any(pack_decides) {
            continue;
        }
        diagnostics.push(diag_phase_conflict(
            flattened[*overridden as usize].1,
            flattened[*overriding as usize].1,
            Contested {
                voxels: contested.values().sum(),
                blocks_differ: contested.keys().any(|(before, after)| before != after),
                split: split_doors.all.contains(overridden) || split_beds.contains(overridden),
            },
        ));
    }
    for ((overridden, overriding), contested) in &canvas.frame_conflicts {
        if contested.keys().any(pack_decides) {
            continue;
        }
        diagnostics.push(diag_frame_conflict(
            flattened[*overridden as usize].1,
            flattened[*overriding as usize].1,
            contested.values().sum(),
        ));
    }
    for &door in &split_doors.later {
        if let Some(across) = split_across_phases(door, canvas) {
            diagnostics.push(diag_split_across_phases(
                flattened[door as usize].1,
                flattened[across.taker as usize].1,
                across,
            ));
        }
    }
}

/// The `door` members a body's phases left holding one of their two cells.
struct SplitDoors {
    /// Every one of them.
    all: Vec<u32>,
    /// Those that still held both cells as the `openings` phase ended.
    later: Vec<u32>,
}

/// How a member of a later phase split a door.
#[derive(Debug, Clone, Copy)]
struct SplitAcross {
    /// The taker's index in the flattened paint list.
    taker: u32,
    /// The door's phase.
    built: Phase,
    /// The taker's phase.
    took: Phase,
}

/// How a member of a later phase split the door `split` on `canvas`: the last to write the cell
/// of its two it no longer holds, or `None` where that is a `raw` member.
fn split_across_phases(split: u32, canvas: &Canvas) -> Option<SplitAcross> {
    let bbox = canvas.declared(split)?.bbox;
    let taker = [bbox.min(), bbox.max()]
        .into_iter()
        .find_map(|cell| canvas.owner_at(cell).filter(|&owner| owner != split))?;
    let (built, took) = (canvas.phase_of(split)?, canvas.phase_of(taker)?);
    (took != Phase::Raw).then_some(SplitAcross { taker, built, took })
}

/// The body's array over the `pruned` grid, its palette put in canonical order, with the keys
/// `derived` per slot before the prune and `at=0,0,0` naming the footprint corner `ring` cells in
/// along x and z.
fn finished_array(
    dims: Dims,
    palette: Palette,
    pruned: Pruned,
    source_scope: String,
    ring: u32,
    derived: Vec<Vec<String>>,
) -> BlockArray {
    let mut kept_derived = vec![Vec::new(); palette.entries.len()];
    for (slot, keys) in derived.into_iter().enumerate() {
        if let Some(Some(kept)) = pruned.kept.get(slot) {
            kept_derived[usize::from(kept.0)] = keys;
        }
    }
    let mut array = BlockArray {
        dims,
        palette,
        voxels: pruned.voxels,
        block_entities: Vec::new(),
        entities: Vec::new(),
        source_scope,
        at_origin: (ring, 0, ring),
        derived: kept_derived,
    };
    // After the prune, so dropped entries are not sorted and the grid is renumbered once.
    array.canonicalize_palette();
    array
}

/// The spans of the doors and windows of `flattened` that `wrote` says cut their opening.
fn cut_openings(flattened: &[(u32, &Member)], wrote: &[bool]) -> HashSet<Span> {
    flattened
        .iter()
        .zip(wrote)
        .filter(|((_, m), wrote)| {
            **wrote && matches!(m.role, MemberRole::Door | MemberRole::Window)
        })
        .map(|((_, m), _)| m.span.clone())
        .collect()
}

/// The findings on each state a member resolved to that `registry` cannot carry: a derived pair
/// outside the block's states, or a state its state map has no form for.
fn state_findings<'a>(
    members: &'a [ResolvedMember],
    scope: Option<&'a ScopeResolution>,
    defaulted: &'a HashSet<usize>,
    registry: &'a dyn TargetRegistry,
) -> impl Iterator<Item = Diagnostic> + 'a {
    members.iter().flat_map(move |member| {
        let token_id = scope
            .filter(|_| !defaulted.contains(&member.span.start))
            .and_then(|scope| scope.members.get(&member.span.start))
            .and_then(|binding| binding.slot_value.as_ref())
            .filter(|binding| IdReading::of(&binding.value) == IdReading::Token)
            .and_then(|binding| resolve_block_state(binding, Some(registry)).ok())
            .map(|state| state.id);
        let named_by = match role_of(&member.role) {
            MemberRole::RawBlock | MemberRole::RawFill => NamedBy::RawMat,
            _ => NamedBy::Binding,
        };
        member.resolved_state.iter().flat_map(move |block| {
            // A member also lays blocks its binding does not name, such as a hanging sign's wall
            // sign.
            let reading = if token_id.as_ref() == Some(&block.state.id) {
                IdReading::Token
            } else {
                IdReading::Entry
            };
            let outside = diag_derived_state_domain(&member.span, &block.state, registry, reading);
            let unmapped =
                diag_state_unmapped(member.span.clone(), &block.state, registry, named_by);
            outside.into_iter().chain(unmapped)
        })
    })
}

/// Each member of `flattened` that owns a cell of `array`, with the states its cells hold and its
/// geometry, in the order of the first cell each owns, then each that placed an entity, in the
/// order of the entities.
fn resolved_members(
    flattened: &[(u32, &Member)],
    canvas: &Canvas,
    array: &BlockArray,
    placed: &[(u32, Entity)],
) -> Vec<ResolvedMember> {
    let owners = canvas.owners();
    debug_assert_eq!(
        owners.len(),
        array.voxels.len(),
        "the canvas and the array lay out one grid",
    );
    // Keyed by first cell, not source line: `resolved_ir_hash` reads this order, and
    // `spec/compilation` "Within-phase conflicts and the palette" keeps it free of line order.
    let mut built: IndexMap<u32, (Bbox, IndexMap<PaletteIndex, ResolvedBlock>)> = IndexMap::new();
    for (index, (&owner, &state)) in owners.iter().zip(&array.voxels).enumerate() {
        let Some(member) = owner.checked_sub(1) else {
            continue;
        };
        let cell = array
            .dims
            .position(index)
            .expect("a voxel's index lies in the dims it was laid out by");
        let (held, blocks) = built
            .entry(member)
            .or_insert_with(|| (Bbox::cell(cell), IndexMap::new()));
        *held = held.including(cell);
        blocks
            .entry(state)
            .or_insert_with(|| ResolvedBlock {
                state: array.palette.entries[usize::from(state.0)].clone(),
                runs: Vec::new(),
            })
            .push(cell);
    }
    let placed = placed.iter().filter_map(|&(index, _)| {
        let (_, member) = flattened[index as usize];
        let declared = canvas.declared(index)?;
        Some(ResolvedMember {
            role: member.role.keyword().to_owned(),
            id: member.id.clone(),
            address: member.address.clone(),
            resolved_state: Vec::new(),
            geometry: declared.holding(declared.bbox),
            span: member.span.clone(),
        })
    });
    built
        .into_iter()
        .map(|(index, (held, blocks))| {
            let (_, member) = flattened[index as usize];
            let declared = canvas.declared(index).unwrap_or_else(|| {
                debug_assert!(
                    false,
                    "`{}` painted cells without declaring its geometry; its painter must call \
                     `MemberCanvas::declare`",
                    member.role.keyword(),
                );
                Declared::boxed(held, None)
            });
            ResolvedMember {
                role: member.role.keyword().to_owned(),
                id: member.id.clone(),
                address: member.address.clone(),
                resolved_state: blocks.into_values().collect(),
                geometry: declared.holding(held),
                span: member.span.clone(),
            }
        })
        .chain(placed)
        .collect()
}

/// Paint one body's members onto a fresh canvas, phase by phase in `spec/compilation` "Phase
/// evaluation" order, then set the connection states the painted blocks derive and dry what no
/// water reaches; with the `door` members left holding one of their two cells, and per palette
/// slot the keys derived at every cell that holds it.
fn paint_phases(
    buckets: PhaseBuckets<'_>,
    contexts: &Contexts<'_>,
    palette: &mut ScopePalette,
    diagnostics: &mut Vec<Diagnostic>,
) -> (Canvas, SplitDoors, Vec<Vec<String>>) {
    let PhaseBuckets {
        by_phase,
        phases,
        keeps_state,
    } = buckets;
    let masonry = Masonry::of(&by_phase[Phase::Massing.index()]);
    let mut canvas = Canvas::new(contexts.body().dims, phases);
    let mut openings = Openings::default();
    let mut whole = Vec::new();
    for (phase, bucket) in Phase::ALL.into_iter().zip(by_phase) {
        match phase {
            Phase::Massing | Phase::Envelope | Phase::Fixtures | Phase::Raw => {
                run_phase(
                    bucket,
                    contexts,
                    palette,
                    &mut canvas,
                    &mut openings,
                    diagnostics,
                );
            }
            Phase::Openings => {
                run_phase(
                    bucket,
                    contexts,
                    palette,
                    &mut canvas,
                    &mut openings,
                    diagnostics,
                );
                // A door's hinge reads the wall beside it, which a later opening may cut.
                hang_doors(&openings.hung, &masonry, palette, &mut canvas);
                // After every cut and hinge, so no frame closes an opening or turns a hinge.
                let frames = std::mem::take(&mut openings.frames);
                lay_frames(frames, &masonry, contexts, palette, &mut canvas);
                // A door split before this is its own phase's finding.
                whole = doors_holding(&openings.hung, 2, &canvas);
            }
            Phase::Fluids => pour_fluids(bucket, contexts, palette, &mut canvas, diagnostics),
        }
    }
    let derived = contexts.body().registry.map_or_else(Vec::new, |registry| {
        derive_connections(&mut canvas, palette, registry, &keeps_state)
    });
    let all = doors_holding(&openings.hung, 1, &canvas);
    let later = all
        .iter()
        .copied()
        .filter(|door| whole.contains(door))
        .collect();
    (canvas, SplitDoors { all, later }, derived)
}

/// The paint set filed by phase, each entry keeping its index in the flattened list.
struct PhaseBuckets<'a> {
    /// Indexed by [`Phase::index`]: `(index in the flattened list, y_offset, member)` per phase.
    by_phase: [Vec<(u32, u32, &'a Member)>; Phase::COUNT],
    /// The phase that evaluates each member of the flattened list, in order, or `None`.
    phases: Vec<Option<Phase>>,
    /// Per member of the flattened list, whether the blocks it places keep their state as written:
    /// a raw member's, unless `origin=imported` marks it.
    keeps_state: Vec<bool>,
}

/// File every member of the paint set under its phase, reporting the ones no phase reads and the
/// sensor selector lines, which place nothing; with the span starts of the members a well-formed
/// actuator patch binds a signal to.
///
/// An actuator patch picks its actuator among `written`, every member the body writes.
fn bucket_members<'a>(
    flattened: &[(u32, &'a Member)],
    written: &[(Option<u32>, &Member)],
    diagnostics: &mut Vec<Diagnostic>,
) -> (PhaseBuckets<'a>, HashSet<usize>) {
    let mut buckets = PhaseBuckets {
        by_phase: Default::default(),
        phases: Vec::with_capacity(flattened.len()),
        keeps_state: Vec::with_capacity(flattened.len()),
    };
    let mut patched = HashSet::new();
    for (index, &(y_offset, member)) in flattened.iter().enumerate() {
        let index = u32::try_from(index).expect("the paint set is far shorter than u32::MAX");
        buckets
            .keeps_state
            .push(member.role.is_repeatable() && !is_imported(member));
        // An actuator patch binds a component declared elsewhere; only its shape is checked here
        // (`spec/redstone` "Signal binding").
        if let Some(patch) = patched_actuator(member) {
            if let Some(target) = recognize_actuator_patch(member, patch, written, diagnostics) {
                patched.insert(target.span.start);
            }
            buckets.phases.push(None);
            continue;
        }
        if let Some(refusal) = refused_sensor_selector(member) {
            diagnostics.push(refusal);
            buckets.phases.push(None);
            continue;
        }
        let disposition = member_disposition(member);
        buckets.phases.push(match disposition {
            MemberDisposition::Paints(phase) => Some(phase),
            MemberDisposition::Reserves | MemberDisposition::Refused => None,
        });
        match disposition {
            MemberDisposition::Paints(phase) => {
                buckets.by_phase[phase.index()].push((index, y_offset, member));
            }
            // A `circuit` region is left for `spec/redstone` "Place-and-route".
            MemberDisposition::Reserves => recognize_circuit_region(member, diagnostics),
            MemberDisposition::Refused => {}
        }
    }
    (buckets, patched)
}

/// Paint one phase's bucket, each member through its own [`MemberCanvas`] so its writes are
/// filed under it; each door that stands and each frame left to lay is added to `openings`.
///
/// [`MemberCanvas`]: super::canvas::MemberCanvas
pub(super) fn run_phase(
    bucket: Vec<(u32, u32, &Member)>,
    contexts: &Contexts<'_>,
    palette: &mut ScopePalette,
    canvas: &mut Canvas,
    openings: &mut Openings,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for (index, ..) in bucket {
        let mut member_canvas = canvas.for_member(index);
        paint_member(
            index,
            contexts,
            palette,
            &mut member_canvas,
            openings,
            diagnostics,
        );
    }
}

/// What one member of a phase took from another.
#[derive(Debug, Clone, Copy)]
struct Contested {
    /// How many voxels it took.
    voxels: u32,
    /// Whether any of them now holds another block, not only another block entity.
    blocks_differ: bool,
    /// Whether the overwritten member, a door or a bed, is left with one of its two blocks.
    split: bool,
}

/// Two members of one phase wrote the same cell to different blocks, or to one block with
/// different block entities (`spec/compilation` "Phase evaluation"); anchored at the later.
fn diag_phase_conflict(
    overridden: &Member,
    overriding: &Member,
    contested: Contested,
) -> Diagnostic {
    let Contested {
        voxels,
        blocks_differ,
        split,
    } = contested;
    let cell = if voxels == 1 { "voxel" } else { "voxels" };
    let kept = if blocks_differ {
        "block"
    } else {
        "block entity"
    };
    let mut notes = vec![DiagnosticNote {
        span: Some(overridden.span.clone()),
        message: "overwritten member declared here".to_owned(),
    }];
    if split {
        let keyword = MemberRole::keyword(&overridden.role);
        notes.push(DiagnosticNote {
            span: None,
            message: format!(
                "the `{keyword}` is left with one of its two blocks, and the game removes a \
                 {keyword} block whose other half is missing"
            ),
        });
    }
    notes.extend([
        DiagnosticNote {
            span: None,
            message: "If the override is deliberate this is the local-override rule of \
                      spec/compilation \"Phase evaluation\" and the later line wins as \
                      written. If it is not, move one of the two so their footprints do \
                      not meet."
                .to_owned(),
        },
        DiagnosticNote {
            span: None,
            message: "Members in different phases may overlap — a `door` cut through a \
                      `walls` is the evaluation model working — so this overwrite is \
                      reported because the same phase evaluates both members."
                .to_owned(),
        },
    ]);
    Diagnostic {
        code: DiagnosticCode::PhaseConflict,
        span: overriding.span.clone(),
        primary: format!(
            "`{}` overwrites {voxels} {cell} that `{}` painted in the same phase, so which \
             {kept} the build keeps is decided by the order the two lines are written in",
            MemberRole::keyword(&overriding.role),
            MemberRole::keyword(&overridden.role),
        ),
        notes,
        data: None,
    }
}

/// A member of a later phase took one of the two cells of the door `split`, which the game then
/// removes (`spec/compilation` "Within-phase conflicts and the palette"); anchored at the taker.
fn diag_split_across_phases(split: &Member, taker: &Member, across: SplitAcross) -> Diagnostic {
    let split_keyword = MemberRole::keyword(&split.role);
    let taker_keyword = MemberRole::keyword(&taker.role);
    let (built, took) = (across.built.name(), across.took.name());
    Diagnostic {
        code: DiagnosticCode::PhaseConflict,
        span: taker.span.clone(),
        primary: format!(
            "`{taker_keyword}` takes one of the two cells of a `{split_keyword}` the `{built}` \
             phase built, which leaves the `{split_keyword}` with one of its two blocks"
        ),
        notes: vec![
            DiagnosticNote {
                span: Some(split.span.clone()),
                message: "overwritten member declared here".to_owned(),
            },
            DiagnosticNote {
                span: None,
                message: format!(
                    "the game removes a {split_keyword} block whose other half is missing"
                ),
            },
            DiagnosticNote {
                span: None,
                message: format!(
                    "the `{took}` phase runs after the `{built}` phase whichever line comes \
                     first, so move one of the two members until the `{taker_keyword}` takes \
                     neither of the `{split_keyword}`'s cells"
                ),
            },
        ],
        data: None,
    }
}

/// The frames of two openings met on cells they laid in different blocks (`spec/materials-themes`
/// "Selector bindings"); anchored at the later.
fn diag_frame_conflict(overridden: &Member, overriding: &Member, voxels: u32) -> Diagnostic {
    let cell = if voxels == 1 { "voxel" } else { "voxels" };
    Diagnostic {
        code: DiagnosticCode::PhaseConflict,
        span: overriding.span.clone(),
        primary: format!(
            "the `frame=` of this `{}` overwrites {voxels} {cell} of the `frame=` of a `{}`, so \
             which block the build keeps is decided by the order the two lines are written in",
            MemberRole::keyword(&overriding.role),
            MemberRole::keyword(&overridden.role),
        ),
        notes: vec![
            DiagnosticNote {
                span: Some(overridden.span.clone()),
                message: "overwritten frame's member declared here".to_owned(),
            },
            DiagnosticNote {
                span: None,
                message: "if the later frame is not meant to win, bind both `frame=` to one \
                          block, or move one opening so the frames do not meet"
                    .to_owned(),
            },
        ],
        data: None,
    }
}

/// A body painted more distinct block states than its palette holds; `checked` when a pinned
/// target checked its block ids.
fn diag_palette_too_large(
    body: &BodyDescriptor<'_>,
    full: PaletteFull,
    checked: bool,
) -> Diagnostic {
    let fix = if checked {
        "the pinned target declares each block id, so split the members across more than one \
         `struct`, each painting fewer"
    } else {
        "a vanilla registry has far fewer, so check the block ids and state literals by pinning \
         a shipped version with `--edition` and `--target`"
    };
    Diagnostic {
        code: DiagnosticCode::PaletteTooLarge,
        span: body.header_span.clone(),
        primary: format!(
            "`{}` paints more than {} distinct non-air block states, past what one palette \
             can index; block-array lowering skipped it",
            body.scope_label,
            full.capacity.saturating_sub(1),
        ),
        notes: vec![DiagnosticNote {
            span: None,
            message: format!(
                "every state a member writes counts, including one a later member covers; {fix}"
            ),
        }],
        data: None,
    }
}

/// The finding that the scope derives more voxels than [`MAX_STRUCTURE_VOLUME`] allows, naming
/// what sets each axis it gives.
fn diag_structure_too_large(body: &BodyDescriptor<'_>, volumes: &[Volume<'_>]) -> Diagnostic {
    let past_the_maximum = |voxels: Option<u128>| {
        voxels
            .and_then(|voxels| usize::try_from(voxels).ok())
            .is_none_or(|voxels| voxels > MAX_STRUCTURE_VOLUME)
    };
    let size = format!("`size={}x{}`", body.size.w, body.size.h);
    let footprint = (body.size.w.get(), body.size.h.get());
    let widest = volumes
        .iter()
        .filter_map(|volume| Some((volume.raisers.widest?, volume.ring(footprint))))
        .filter(|&(_, ring)| ring > 0)
        .reduce(|widest, next| if next.1 > widest.1 { next } else { widest });
    let widened = |side: u32| u128::from(side) + 2 * u128::from(widest.map_or(0, |(_, ring)| ring));
    let (x, z) = (widened(footprint.0), widened(footprint.1));
    let mut notes = vec![match widest {
        Some(((roof, overhang), ring)) => DiagnosticNote {
            span: Some(roof.span.clone()),
            message: if ring == overhang {
                format!("X and Z are {size} and twice this roof's `overhang={overhang}`")
            } else {
                format!(
                    "X and Z are {size} and twice the {ring} columns this roof's \
                     `overhang={overhang}` reaches past it"
                )
            },
        },
        None => DiagnosticNote {
            span: None,
            message: format!("X and Z are {size}"),
        },
    }];
    let (extent, fix) = if past_the_maximum(x.checked_mul(z)) {
        let fix = if widest.is_some() {
            "shrink `size=` or the roof's `overhang=`"
        } else {
            "shrink `size=`"
        };
        (
            format!("a footprint of {x}x{z} voxels, whose base row alone is"),
            fix,
        )
    } else {
        let (y, raised_by) = volumes
            .iter()
            .map(height_of)
            .reduce(|highest, next| if next.0 > highest.0 { next } else { highest })
            .unwrap_or((1, Vec::new()));
        notes.extend(raised_by);
        (
            format!("an extent of {x}x{y}x{z} voxels,"),
            "reduce whichever of these is out of scale",
        )
    };
    notes.push(DiagnosticNote {
        span: None,
        message: fix.to_owned(),
    });
    Diagnostic {
        code: DiagnosticCode::StructureTooLarge,
        span: body.header_span.clone(),
        primary: format!(
            "`{}` derives {extent} past the {MAX_STRUCTURE_VOLUME}-voxel maximum; block-array \
             lowering skipped it",
            body.scope_label,
        ),
        notes,
        data: None,
    }
}

/// The exact `y` extent `volume` gives, with a note at each member that sets it, none when only the
/// base row does.
fn height_of(volume: &Volume<'_>) -> (u128, Vec<DiagnosticNote>) {
    let (raisers, seat, base) = (&volume.raisers, volume.seat, u128::from(volume.base));
    let at = |member: &Member, message: String| DiagnosticNote {
        span: Some(member.span.clone()),
        message,
    };
    let rows = |count: u128| match count {
        1 => "1 row".to_owned(),
        _ => format!("{count} rows"),
    };
    let rise = raisers.tallest.map(|(roof, rise)| (roof, u128::from(rise)));
    let built = match (seat, rise) {
        (None, None) => 1,
        _ => 1 + seat.map_or(base, |seat| seat.top) + rise.map_or(0, |(_, rise)| rise),
    };
    if let Some(highest) = raisers.highest.filter(|highest| highest.rows > built) {
        let level = match highest.y_offset {
            0 => String::new(),
            y => format!(", counting {}", volume.level_named(y)),
        };
        let message = format!("Y is {}, as {}{level}", highest.rows, reached(highest));
        return (highest.rows, vec![at(highest.member, message)]);
    }
    let notes = match (seat, rise) {
        (Some(seat), rise) => {
            let keyword = seat.member.role.keyword();
            let under = match seat.member.role {
                MemberRole::Walls => "the walls".to_owned(),
                _ => format!("this {keyword}"),
            };
            let mut parts = vec!["the base row".to_owned()];
            if matches!(seat.member.role, MemberRole::Walls) {
                if seat.y_offset > 0 {
                    parts.push(volume.level_named(seat.y_offset));
                }
                parts.push(format!(
                    "these walls' `height={}`",
                    seat.top - u128::from(seat.y_offset),
                ));
            } else {
                parts.push(format!("the {} up to this {keyword}'s top", rows(seat.top)));
            }
            if let Some((_, rise)) = rise {
                parts.push(format!("the {} the roof over them rises", rows(rise)));
            }
            let parts = and_list(&parts).expect("the base row and the seat are listed");
            let mut notes = vec![at(seat.member, format!("Y is {built}: {parts}"))];
            if let Some((roof, rise)) = rise {
                notes.push(at(
                    roof,
                    format!("this roof rises {} over {under}", rows(rise)),
                ));
            }
            notes
        }
        (None, Some((roof, rise))) => {
            let mut parts = vec!["the base row".to_owned()];
            if base > 0 {
                parts.push(format!("the {} its `level` stands over it", rows(base)));
            }
            parts.push(format!("the {} this roof rises", rows(rise)));
            let parts = and_list(&parts).expect("the base row is listed");
            vec![at(roof, format!("Y is {built}: {parts}"))]
        }
        (None, None) => Vec::new(),
    };
    (built, notes)
}

/// How a note names the row `highest` reaches: "this fill reaches row 9".
fn reached(highest: Reach<'_>) -> String {
    let keyword = highest.member.role.keyword();
    let row = highest.rows - 1;
    if highest.repeat.reach().1 > 0 {
        let copies = highest.repeat.copies();
        format!("the last of this {keyword}'s {copies} reaches row {row}")
    } else {
        format!("this {keyword} reaches row {row}")
    }
}

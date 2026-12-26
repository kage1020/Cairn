//! A block the pinned target's constraint catalog says the game drops or lets fall, and water
//! that flows out of the build, are reported at the member or `connect` row that built them
//! (`spec/lint` "Constraint checks").

use cairn_lang_core::block_array::{
    BlockArrayIr, BlockIdSet, BlockState, Constraint, Contents, Face, StateDomain, Support,
    TargetRegistry, Vertical, lower_to_block_array,
};
use cairn_lang_core::resolve::resolve;
use cairn_lang_core::{DiagnosticCode, Edition, lower, parse};

use crate::common::{bin, findings, lowered_with};

/// A target whose catalog constrains levers, torches, lanterns and sand, and whose cobblestone,
/// stone and roof faces are whole, a glass pane a post, a bottom slab whole below and a bottom
/// stair facing north whole below and behind; it builds a `sea_pickle` that leaves `waterlogged`
/// out waterlogged, and cannot say what `mystery` is.
pub(crate) struct Catalog;

impl Catalog {
    fn whole(state: &BlockState, face: Face) -> Option<bool> {
        let value = |key: &str| state.properties.get(key).map(String::as_str);
        Some(match state.id.strip_prefix("minecraft:")? {
            "cobblestone" | "stone" => true,
            "oak_slab" => face == Face::Down && value("type") == Some("bottom"),
            "oak_stairs" => matches!(face, Face::Down | Face::North),
            "mystery" => return None,
            _ => false,
        })
    }
}

/// A target that checks states but has no constraint catalog.
struct Bare;

impl TargetRegistry for Bare {
    fn lookup(&self, _token: &str) -> Option<BlockState> {
        None
    }

    fn known_tokens(&self) -> Vec<String> {
        Vec::new()
    }

    fn block_ids(&self) -> Option<BlockIdSet<'_>> {
        None
    }

    fn state_domain(&self, _state: &BlockState) -> StateDomain {
        StateDomain::Checked(Vec::new())
    }
}

impl TargetRegistry for Catalog {
    fn lookup(&self, _token: &str) -> Option<BlockState> {
        None
    }

    fn known_tokens(&self) -> Vec<String> {
        Vec::new()
    }

    fn block_ids(&self) -> Option<BlockIdSet<'_>> {
        None
    }

    fn state_domain(&self, _state: &BlockState) -> StateDomain {
        StateDomain::Checked(Vec::new())
    }

    fn constraint(&self, state: &BlockState) -> Option<Constraint> {
        let value = |key: &str| state.properties.get(key).map(String::as_str);
        let centre = |host| Constraint::Rests {
            host,
            needs: Support::Center,
        };
        Some(match state.id.strip_prefix("minecraft:")? {
            "lever" => Constraint::Hangs {
                host: Face::from_name(value("facing")?)?.opposite(),
            },
            "lantern" if value("hanging") == Some("true") => centre(Vertical::Above),
            "torch" | "lantern" => centre(Vertical::Below),
            "repeater" => Constraint::Rests {
                host: Vertical::Below,
                needs: Support::Sturdy,
            },
            "sand" => Constraint::Falls,
            _ => return None,
        })
    }

    fn holds(&self, state: &BlockState, host: &BlockState) -> Option<bool> {
        let (toward, needs) = match self.constraint(state)? {
            Constraint::Hangs { host } => (host, Support::Sturdy),
            Constraint::Rests { host, needs } => (host.face(), needs),
            Constraint::Falls => return None,
        };
        let face = toward.opposite();
        let post = host.id == "minecraft:glass_pane" && matches!(face, Face::Down | Face::Up);
        Some(Self::whole(host, face)? || (needs == Support::Center && post))
    }

    fn keeps_water(&self, state: &BlockState, face: Face) -> Option<bool> {
        Self::whole(state, face)
    }

    fn waterlogged_by_default(&self, state: &BlockState) -> Option<bool> {
        Some(state.id == "minecraft:sea_pickle" && !state.properties.contains_key("waterlogged"))
    }
}

const HANG_VALID: &str = "it hangs only on a whole face: a full block's side, or the face of a \
                          slab or stair that covers its cell; a glass pane, fence, wall or air \
                          gives none";
const HANG_FIX: &str = "put a full block where it hangs, or move the member so it hangs on one";
const CENTRE_BELOW: &str = "it needs the centre of the face of the block below it: a full block, \
                            a slab or stair whose face covers its cell, or the post of a fence, \
                            wall, pane or chain";
const CENTRE_BELOW_FIX: &str =
    "put a block that gives it that face below it, or move the member onto one";
const CENTRE_ABOVE: &str = "it needs the centre of the face of the block above it: a full block, \
                            a slab or stair whose face covers its cell, or the post of a fence, \
                            wall, pane or chain";
const CENTRE_ABOVE_FIX: &str =
    "put a block that gives it that face above it, or move the member onto one";
const WHOLE_BELOW: &str = "it needs the whole face of the block below it: a full block, or a \
                           slab or stair whose face covers its cell";
const FALLS_VALID: &str = "it stays only on a block, and falls through air or a fluid";
const FALLS_FIX: &str = "put a block under it, or build it of a block that does not fall";
const SPILL_VALID: &str = "water stays where each face it flows through, down and sideways, \
                           meets a block; a waterlogged block keeps it in only through a whole \
                           face";
const SPILL_FIX: &str = "wall the water in, fill the air it flows into, or write \
                         `waterlogged=false` on a block that should hold none";

/// [`bin`] with a stone floor under its interior, then `members`.
fn floored(members: &str) -> String {
    bin(&format!(
        "fill mat_slot=stone from=1,0,1 to=3,0,2\n  {members}"
    ))
}

#[test]
fn a_lever_on_a_glass_pane_is_dropped_and_one_on_a_wall_is_kept() {
    let source = floored(
        "raw_block mat=minecraft:glass_pane at=2,1,1\n  \
         raw_block mat=minecraft:lever[face=wall, facing=south] at=2,1,2\n  \
         raw_block mat=minecraft:lever[face=wall, facing=east] at=1,1,2",
    );
    let out = lowered_with(&source, &Catalog);
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::NoAttachmentFace,
            "raw_block mat=minecraft:lever[face=wall, facing=south] at=2,1,2",
            "`raw_block` builds a block the game drops for want of a whole face to hang on: \
             `minecraft:lever[face=wall,facing=south]` at 2,1,2 hangs on the south face of \
             `minecraft:glass_pane`",
            vec![HANG_VALID, HANG_FIX],
        )],
    );
}

#[test]
fn a_block_hung_on_air_names_the_air() {
    let source = floored("raw_block mat=minecraft:lever[face=wall, facing=north] at=2,1,1");
    let out = lowered_with(&source, &Catalog);
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::NoAttachmentFace,
            "raw_block mat=minecraft:lever[face=wall, facing=north] at=2,1,1",
            "`raw_block` builds a block the game drops for want of a whole face to hang on: \
             `minecraft:lever[face=wall,facing=north]` at 2,1,1 hangs on air",
            vec![HANG_VALID, HANG_FIX],
        )],
    );
}

#[test]
fn a_torch_needs_a_centre_below_and_a_hanging_lantern_one_above() {
    let source = floored(
        "raw_block mat=minecraft:oak_slab[type=bottom] at=1,1,1\n  \
         raw_block mat=minecraft:torch at=1,2,1\n  \
         raw_block mat=minecraft:lantern[hanging=true] at=3,0,2\n  \
         raw_block mat=minecraft:glass_pane at=3,1,1\n  \
         raw_block mat=minecraft:torch at=3,2,1\n  \
         raw_block mat=minecraft:lantern[hanging=true] at=2,2,1\n  \
         raw_block mat=minecraft:lantern at=2,1,2",
    );
    let out = lowered_with(&source, &Catalog);
    assert_eq!(
        findings(&source, &out),
        [
            (
                DiagnosticCode::UnsupportedBlock,
                "raw_block mat=minecraft:torch at=1,2,1",
                "`raw_block` builds a block the game drops for want of support: \
                 `minecraft:torch` at 1,2,1 stands on the up face of \
                 `minecraft:oak_slab[type=bottom]`",
                vec![CENTRE_BELOW, CENTRE_BELOW_FIX],
            ),
            (
                DiagnosticCode::UnsupportedBlock,
                "raw_block mat=minecraft:lantern[hanging=true] at=3,0,2",
                "`raw_block` builds a block the game drops for want of support: \
                 `minecraft:lantern[hanging=true]` at 3,0,2 hangs from air",
                vec![CENTRE_ABOVE, CENTRE_ABOVE_FIX],
            ),
        ],
        "a torch on a pane's post, a lantern under the roof and one on the floor are kept",
    );
}

#[test]
fn a_block_that_needs_a_whole_face_is_not_held_by_a_post() {
    let source = floored(
        "raw_block mat=minecraft:glass_pane at=2,1,1\n  \
         raw_block mat=minecraft:repeater at=2,2,1",
    );
    let out = lowered_with(&source, &Catalog);
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::UnsupportedBlock,
            "raw_block mat=minecraft:repeater at=2,2,1",
            "`raw_block` builds a block the game drops for want of support: \
             `minecraft:repeater` at 2,2,1 stands on the up face of `minecraft:glass_pane`",
            vec![WHOLE_BELOW, CENTRE_BELOW_FIX],
        )],
    );
}

#[test]
fn sand_over_air_or_water_falls_and_sand_on_the_floor_stays() {
    let source = bin("raw_fill mat=minecraft:sand from=1,1,1 to=3,1,1\n  \
         raw_block mat=minecraft:sand at=1,1,2\n  \
         raw_block mat=minecraft:stone at=2,0,2\n  \
         raw_block mat=minecraft:sand at=2,1,2\n  \
         raw_block mat=minecraft:sand at=3,0,2");
    let out = lowered_with(&source, &Catalog);
    assert_eq!(
        findings(&source, &out),
        [
            (
                DiagnosticCode::UnsupportedBlock,
                "raw_fill mat=minecraft:sand from=1,1,1 to=3,1,1",
                "`raw_fill` builds 3 blocks that fall: the first, `minecraft:sand` at 1,1,1, \
                 stands on air",
                vec![FALLS_VALID, FALLS_FIX],
            ),
            (
                DiagnosticCode::UnsupportedBlock,
                "raw_block mat=minecraft:sand at=1,1,2",
                "`raw_block` builds a block that falls: `minecraft:sand` at 1,1,2 stands on air",
                vec![FALLS_VALID, FALLS_FIX],
            ),
        ],
        "sand on stone, and sand in the bottom row with nothing of the build below it, stay",
    );
    let over_water = floored(
        "raw_block mat=minecraft:stone at=2,1,1\n  \
         raw_block mat=minecraft:stone at=1,1,2\n  \
         fill fluid=water from=1,1,1 to=1,1,1\n  \
         raw_block mat=minecraft:sand at=1,2,1",
    );
    let out = lowered_with(&over_water, &Catalog);
    assert_eq!(
        findings(&over_water, &out),
        [(
            DiagnosticCode::UnsupportedBlock,
            "raw_block mat=minecraft:sand at=1,2,1",
            "`raw_block` builds a block that falls: `minecraft:sand` at 1,2,1 stands on \
             `minecraft:water[level=0]`",
            vec![FALLS_VALID, FALLS_FIX],
        )],
        "the water is walled in, so only the sand is reported",
    );
}

#[test]
fn each_canonical_id_holds_what_its_block_is() {
    let ids = [
        "minecraft:air",
        "minecraft:cave_air",
        "minecraft:void_air",
        "minecraft:water",
        "minecraft:lava",
        "minecraft:stone",
    ];
    assert_eq!(
        ids.map(Contents::of_id),
        [
            Contents::Air,
            Contents::Air,
            Contents::Air,
            Contents::Water,
            Contents::Lava,
            Contents::Block,
        ],
    );
}

/// [`Catalog`] at a target whose registry says nothing of air.
struct SilentOnAir;

impl TargetRegistry for SilentOnAir {
    fn lookup(&self, token: &str) -> Option<BlockState> {
        Catalog.lookup(token)
    }

    fn known_tokens(&self) -> Vec<String> {
        Catalog.known_tokens()
    }

    fn block_ids(&self) -> Option<BlockIdSet<'_>> {
        Catalog.block_ids()
    }

    fn state_domain(&self, state: &BlockState) -> StateDomain {
        Catalog.state_domain(state)
    }

    fn constraint(&self, state: &BlockState) -> Option<Constraint> {
        Catalog.constraint(state)
    }

    fn holds(&self, state: &BlockState, host: &BlockState) -> Option<bool> {
        Catalog.holds(state, host)
    }

    fn keeps_water(&self, state: &BlockState, face: Face) -> Option<bool> {
        Catalog.keeps_water(state, face)
    }

    fn contents(&self, state: &BlockState) -> Option<Contents> {
        Catalog
            .contents(state)
            .filter(|&contents| contents != Contents::Air)
    }
}

#[test]
fn air_of_every_kind_reads_as_air_in_every_check() {
    every_air_reads_as_air(&Catalog);
}

#[test]
fn air_of_every_kind_reads_as_air_where_the_registry_says_nothing_of_air() {
    every_air_reads_as_air(&SilentOnAir);
}

/// Asserts that `registry`'s checks read cave air under a torch, void air under sand and cave air
/// beside water as air.
fn every_air_reads_as_air(registry: &dyn TargetRegistry) {
    let source = floored(
        "raw_block mat=minecraft:cave_air at=1,1,1\n  \
         raw_block mat=minecraft:torch at=1,2,1\n  \
         raw_block mat=minecraft:void_air at=2,1,2\n  \
         raw_block mat=minecraft:sand at=2,2,2",
    );
    let out = lowered_with(&source, registry);
    assert_eq!(
        findings(&source, &out),
        [
            (
                DiagnosticCode::UnsupportedBlock,
                "raw_block mat=minecraft:torch at=1,2,1",
                "`raw_block` builds a block the game drops for want of support: \
                 `minecraft:torch` at 1,2,1 stands on air",
                vec![CENTRE_BELOW, CENTRE_BELOW_FIX],
            ),
            (
                DiagnosticCode::UnsupportedBlock,
                "raw_block mat=minecraft:sand at=2,2,2",
                "`raw_block` builds a block that falls: `minecraft:sand` at 2,2,2 stands on air",
                vec![FALLS_VALID, FALLS_FIX],
            ),
        ],
    );
    let spill = floored(
        "raw_block mat=minecraft:stone at=1,1,2\n  \
         raw_block mat=minecraft:cave_air at=2,1,1\n  \
         fill fluid=water from=1,1,1 to=1,1,1",
    );
    let out = lowered_with(&spill, registry);
    assert_eq!(
        findings(&spill, &out),
        [(
            DiagnosticCode::WaterSpill,
            "fill fluid=water from=1,1,1 to=1,1,1",
            "`fill` holds water that flows into the air at 2,1,1 from `minecraft:water[level=0]` \
             at 1,1,1",
            vec![SPILL_VALID, SPILL_FIX],
        )],
    );
}

#[test]
fn water_never_flows_up_and_a_pane_beside_it_keeps_it_out() {
    let source = floored(
        "raw_block mat=minecraft:glass_pane at=2,1,1\n  \
         raw_block mat=minecraft:stone at=1,1,2\n  \
         fill fluid=water from=1,1,1 to=1,1,1",
    );
    assert_eq!(
        findings(&source, &lowered_with(&source, &Catalog)),
        [],
        "the air above the water is not reached, and the pane's cell is not air",
    );
}

#[test]
fn a_waterlogged_block_whose_faces_the_registry_cannot_judge_is_not_judged() {
    let source = floored("raw_block mat=minecraft:mystery[waterlogged=true] at=2,1,1");
    assert_eq!(findings(&source, &lowered_with(&source, &Catalog)), []);
}

#[test]
fn water_over_air_spills_and_water_on_a_floor_between_walls_stays() {
    let source = bin("fill fluid=water from=1,1,1 to=3,1,2");
    let out = lowered_with(&source, &Catalog);
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::WaterSpill,
            "fill fluid=water from=1,1,1 to=3,1,2",
            "`fill` holds water that flows into 6 cells of air: the first, at 1,0,1, from \
             `minecraft:water[level=0]` at 1,1,1",
            vec![SPILL_VALID, SPILL_FIX],
        )],
    );
    let held = floored("fill fluid=water from=1,1,1 to=3,1,2");
    assert_eq!(findings(&held, &lowered_with(&held, &Catalog)), []);
}

#[test]
fn a_waterlogged_block_spills_through_the_faces_that_are_not_whole() {
    let source = floored(
        "raw_block mat=minecraft:oak_stairs[facing=north, half=bottom, waterlogged=true] \
         at=2,1,1",
    );
    let out = lowered_with(&source, &Catalog);
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::WaterSpill,
            "raw_block mat=minecraft:oak_stairs[facing=north, half=bottom, waterlogged=true] \
             at=2,1,1",
            "`raw_block` holds water that flows into 3 cells of air: the first, at 3,1,1, from \
             `minecraft:oak_stairs[facing=north,half=bottom,waterlogged=true]` at 2,1,1",
            vec![SPILL_VALID, SPILL_FIX],
        )],
    );
}

#[test]
fn a_raw_block_built_waterlogged_by_default_spills_unless_it_writes_waterlogged_false() {
    let source = floored("raw_block mat=minecraft:sea_pickle at=2,1,1");
    let out = lowered_with(&source, &Catalog);
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::WaterSpill,
            "raw_block mat=minecraft:sea_pickle at=2,1,1",
            "`raw_block` holds water that flows into 3 cells of air: the first, at 3,1,1, from \
             `minecraft:sea_pickle` at 2,1,1",
            vec![SPILL_VALID, SPILL_FIX],
        )],
    );
    let dry = floored("raw_block mat=minecraft:sea_pickle[waterlogged=false] at=2,1,1");
    assert_eq!(findings(&dry, &lowered_with(&dry, &Catalog)), []);
}

#[test]
fn a_neighbour_the_registry_cannot_judge_or_the_build_does_not_hold_is_not_judged() {
    let source = bin("raw_block mat=minecraft:mystery at=2,1,1\n  \
         raw_block mat=minecraft:lever[face=wall, facing=south] at=2,1,2\n  \
         raw_block mat=minecraft:torch at=3,0,2");
    assert_eq!(findings(&source, &lowered_with(&source, &Catalog)), []);
}

#[test]
fn a_registry_without_a_catalog_runs_no_check() {
    let source = bin(
        "raw_block mat=minecraft:lever[face=wall, facing=north] at=2,1,1\n  \
         raw_block mat=minecraft:sand at=2,1,2\n  \
         fill fluid=water from=3,1,1 to=3,1,2",
    );
    assert_eq!(findings(&source, &lowered_with(&source, &Bare)), []);
}

/// [`Catalog`] at a target that declares only cobblestone, the lever and stone.
struct Refusing(Vec<String>);

impl TargetRegistry for Refusing {
    fn lookup(&self, token: &str) -> Option<BlockState> {
        Catalog.lookup(token)
    }

    fn known_tokens(&self) -> Vec<String> {
        Catalog.known_tokens()
    }

    fn block_ids(&self) -> Option<BlockIdSet<'_>> {
        Some(BlockIdSet::new("java 2.0", &self.0))
    }

    fn state_domain(&self, state: &BlockState) -> StateDomain {
        Catalog.state_domain(state)
    }

    fn constraint(&self, state: &BlockState) -> Option<Constraint> {
        Catalog.constraint(state)
    }

    fn holds(&self, state: &BlockState, host: &BlockState) -> Option<bool> {
        Catalog.holds(state, host)
    }

    fn keeps_water(&self, state: &BlockState, face: Face) -> Option<bool> {
        Catalog.keeps_water(state, face)
    }
}

/// `source` lowered against `registry`, with the resolver's diagnostics ahead of the block-array
/// pass's.
fn judged(source: &str, registry: &dyn TargetRegistry) -> BlockArrayIr {
    judged_pinned(source, None, registry)
}

/// [`judged`], for a build pinned to `edition` when one is given.
fn judged_pinned(
    source: &str,
    edition: Option<Edition>,
    registry: &dyn TargetRegistry,
) -> BlockArrayIr {
    let module = parse(source).expect("the source parses");
    let ir = lower(&module);
    let resolution = resolve(&ir, edition);
    let mut out = lower_to_block_array(&ir, &resolution, Some(registry));
    let mut combined = resolution.diagnostics;
    combined.append(&mut out.diagnostics);
    out.diagnostics = combined;
    out
}

#[test]
fn a_body_with_a_member_an_error_refuses_is_not_judged_and_another_body_is() {
    let refused = floored(
        "raw_block mat=minecraft:bogus at=2,1,1\n  \
         raw_block mat=minecraft:lever[face=wall, facing=south] at=2,1,2",
    );
    let source = format!(
        "{refused}\nstruct t size=5x4\n  \
         walls mat_slot=wall height=2\n  \
         raw_block mat=minecraft:lever[face=wall, facing=north] at=2,1,1\n"
    );
    let target = Refusing(
        ["cobblestone", "lever", "stone"]
            .map(|id| format!("minecraft:{id}"))
            .to_vec(),
    );
    let out = judged(&source, &target);
    let found = findings(&source, &out);
    let codes: Vec<(DiagnosticCode, &str)> = found
        .iter()
        .map(|(code, span, ..)| (*code, *span))
        .collect();
    assert_eq!(
        codes,
        [
            (DiagnosticCode::UnknownId, "minecraft:bogus"),
            (
                DiagnosticCode::NoAttachmentFace,
                "raw_block mat=minecraft:lever[face=wall, facing=north] at=2,1,1",
            ),
        ],
    );
    assert_eq!(
        found[1].2,
        "`raw_block` builds a block the game drops for want of a whole face to hang on: \
         `minecraft:lever[face=wall,facing=north]` at 2,1,1 hangs on air",
    );
}

#[test]
fn a_member_the_resolver_refuses_leaves_its_body_unjudged() {
    let unresolved =
        floored("fill mat_slot=nope from=2,1,1 to=2,1,1\n  raw_block mat=minecraft:torch at=2,2,1");
    let out = judged(&unresolved, &Catalog);
    let codes: Vec<(DiagnosticCode, &str)> = findings(&unresolved, &out)
        .into_iter()
        .map(|(code, span, ..)| (code, span))
        .collect();
    assert_eq!(
        codes,
        [(
            DiagnosticCode::UnresolvedSlot,
            "fill mat_slot=nope from=2,1,1 to=2,1,1"
        )],
    );
    let unbound = "theme t:\n  slot wall -> @cobblestone\n  slot stone -> @stone\n  slot junk -> 5\n\n\
                   struct s size=5x4\n  \
                   walls mat_slot=wall height=2\n  \
                   fill mat_slot=stone from=1,0,1 to=3,0,2\n  \
                   fill mat_slot=junk from=2,1,1 to=2,1,1\n  \
                   raw_block mat=minecraft:torch at=2,2,1\n";
    let out = judged(unbound, &Catalog);
    let codes: Vec<(DiagnosticCode, &str)> = findings(unbound, &out)
        .into_iter()
        .map(|(code, span, ..)| (code, span))
        .collect();
    assert_eq!(codes, [(DiagnosticCode::UnknownSlotTarget, "5")]);
}

#[test]
fn a_line_of_a_placed_def_the_resolver_refuses_leaves_its_body_unjudged() {
    let source = format!(
        "def lump size=1x1:\n  fill mat_slot=nope from=0,0,0 to=0,0,0\n\n{}",
        floored("place use=lump at=2,1,1\n  raw_block mat=minecraft:torch at=2,2,1"),
    );
    let out = judged(&source, &Catalog);
    let codes: Vec<(DiagnosticCode, &str)> = findings(&source, &out)
        .into_iter()
        .map(|(code, span, ..)| (code, span))
        .collect();
    assert_eq!(
        codes,
        [(
            DiagnosticCode::UnresolvedSlot,
            "fill mat_slot=nope from=0,0,0 to=0,0,0"
        )],
    );
}

#[test]
fn a_frame_bedrock_refuses_keeps_the_body_from_the_constraint_checks() {
    let torch = "raw_block mat=minecraft:torch at=1,2,2";
    let bedrock = |source: &str| {
        let ir = lower(&parse(source).expect("parses"));
        let out = lower_to_block_array(&ir, &resolve(&ir, Some(Edition::Bedrock)), Some(&Catalog));
        findings(source, &out)
            .into_iter()
            .map(|(code, line, _, _)| (code, line.to_owned()))
            .collect::<Vec<_>>()
    };
    let framed = floored(&format!(
        "fill mat_slot=stone from=2,1,2 to=2,1,2\n  item_frame at=2,1,2 facing=up\n  {torch}"
    ));
    assert_eq!(
        bedrock(&framed),
        [(
            DiagnosticCode::FrameCellTaken,
            "item_frame at=2,1,2 facing=up".to_owned()
        )],
    );
    assert_eq!(
        bedrock(&floored(torch)),
        [(DiagnosticCode::UnsupportedBlock, torch.to_owned())],
    );
}

/// Two 5x5 `def`s with a door on the ground row and one under `level y=4`, `east` in its right
/// wall and `west` in its left, and `sites` after them.
fn site(sites: &str) -> String {
    format!(
        "theme t:\n  slot wall -> @cobblestone\n\n\
         def east size=5x5:\n  walls mat_slot=wall height=8\n  \
         door id=low side=right at=center\n  level y=4\n    door id=up side=right at=center\n\n\
         def west size=5x5:\n  walls mat_slot=wall height=8\n  \
         door id=low side=left at=center\n  level y=4\n    door id=up side=left at=center\n\n\
         {sites}"
    )
}

#[test]
fn a_strip_above_the_ground_row_falls_over_air_and_one_on_it_stands_on_the_world() {
    let source = site(
        "site s:\n  place id=a use=east theme=t at=origin\n  \
         place id=b use=west theme=t east_of=a gap=4\n  \
         connect a.up to b.up path=@sand\n  \
         connect a.low to b.low path=@sand\n",
    );
    let out = lowered_with(&source, &Catalog);
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::UnsupportedBlock,
            "connect a.up to b.up path=@sand",
            "`connect` builds 4 blocks that fall: the first, `minecraft:sand` at 5,4,2, stands \
             on air",
            vec![FALLS_VALID, FALLS_FIX],
        )],
        "the strip on the ground row stands on the world, which is not judged",
    );
}

#[test]
fn a_bridge_over_a_lower_placement_stands_on_its_blocks_and_falls_over_its_room() {
    let source = site(
        "def shed size=5x5:\n  walls mat_slot=wall height=3\n\n\
         site s:\n  place id=a use=east theme=t at=origin\n  \
         place id=c use=shed theme=t east_of=a gap=0\n  \
         place id=b use=west theme=t east_of=c gap=0\n  \
         connect a.up to b.up path=@sand\n",
    );
    let out = lowered_with(&source, &Catalog);
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::UnsupportedBlock,
            "connect a.up to b.up path=@sand",
            "`connect` builds 3 blocks that fall: the first, `minecraft:sand` at 6,4,2, stands \
             on air",
            vec![FALLS_VALID, FALLS_FIX],
        )],
        "the sand on the shed's two walls stays",
    );
}

#[test]
fn a_strip_of_a_site_with_a_placement_left_unjudged_is_not_judged() {
    let bridge = |site: &str, beside: &str| {
        format!(
            "site {site}:\n  place id={site}a use=east theme=t at=origin\n  \
             place id={site}b use=west theme=t east_of={site}a gap=4\n  \
             place id={site}c use={beside} theme=t north_of={site}a gap=2\n  \
             connect {site}a.up to {site}b.up path=@sand\n"
        )
    };
    let source = site(&format!(
        "def lump size=5x5:\n  walls mat_slot=wall height=8\n  \
         fill mat_slot=nope from=1,0,1 to=1,0,1\n\n\
         def hut size=5x5:\n  walls mat_slot=wall height=8\n\n{}\n{}",
        bridge("s", "lump"),
        bridge("r", "hut"),
    ));
    let out = judged(&source, &Catalog);
    let row = |site: &str| format!("connect {site}a.up to {site}b.up path=@sand");
    assert_eq!(
        underlined(&source, &out),
        [
            (
                DiagnosticCode::UnresolvedSlot,
                "fill mat_slot=nope from=1,0,1 to=1,0,1"
            ),
            (DiagnosticCode::UnsupportedBlock, row("r").as_str()),
        ],
        "a strip of a site with a body the checks refused, off its path, is not judged",
    );
}

/// Each finding of `out` over `source`, as its code and the text it underlines.
fn underlined<'a>(source: &'a str, out: &'a BlockArrayIr) -> Vec<(DiagnosticCode, &'a str)> {
    out.diagnostics
        .iter()
        .map(|d| (d.code, &source[d.span.clone()]))
        .collect()
}

/// `east` and `west` with a window port under `level y=3` below their door under `level y=4`, and
/// `rows` in a site placing `a` and `b` 4 cells apart.
fn stacked(rows: &str) -> String {
    format!(
        "theme t:\n  slot wall -> @cobblestone\n  slot glass -> @glass_pane\n\n\
         def east size=5x5:\n  walls mat_slot=wall height=8\n  \
         level y=3\n    window id=mid side=right offset=2 y=0 size=1x1 mat_slot=glass\n  \
         level y=4\n    door id=up side=right at=center\n\n\
         def west size=5x5:\n  walls mat_slot=wall height=8\n  \
         level y=3\n    window id=mid side=left offset=2 y=0 size=1x1 mat_slot=glass\n  \
         level y=4\n    door id=up side=left at=center\n\n\
         site s:\n  place id=a use=east theme=t at=origin\n  \
         place id=b use=west theme=t east_of=a gap=4\n{rows}"
    )
}

const BRIDGE: &str = "connect a.up to b.up path=@sand";

#[test]
fn a_bridge_stands_on_the_strip_a_later_row_lays_under_it() {
    let alone = stacked(&format!("  {BRIDGE}\n"));
    assert_eq!(
        underlined(&alone, &lowered_with(&alone, &Catalog)),
        [(DiagnosticCode::UnsupportedBlock, BRIDGE)],
    );
    let held = stacked(&format!(
        "  {BRIDGE}\n  connect a.mid to b.mid path=@cobblestone\n"
    ));
    assert_eq!(underlined(&held, &lowered_with(&held, &Catalog)), []);
}

#[test]
fn a_strip_whose_own_row_raises_an_error_is_not_judged() {
    let source = "theme t:\n  slot wall -> @cobblestone\n\n\
         def tower size=3x3:\n  floor mat_slot=wall\n  walls mat_slot=wall height=5\n  \
         level y=3\n    door id=e side=front at=center\n\n\
         def eaved size=3x3:\n  floor mat_slot=wall\n  walls mat_slot=wall height=5\n  \
         roof kind=flat mat_slot=wall overhang=1\n\n\
         site s:\n  place id=a use=tower theme=t at=origin\n  \
         place id=c use=eaved theme=t east_of=a\n  \
         place id=b use=tower theme=t east_of=c\n  \
         connect a.e to b.e path=@sand\n";
    assert_eq!(
        underlined(source, &lowered_with(source, &Catalog)),
        [(
            DiagnosticCode::PlacementOverlap,
            "connect a.e to b.e path=@sand"
        )],
        "the sand under the eaves would fall, but the row that lays it is refused",
    );
}

#[test]
fn a_strip_of_a_site_a_place_row_of_which_raises_an_error_is_not_judged() {
    const SHED: &str = "def shed size=5x5:\n  walls mat_slot=wall height=3\n\n";
    for (def, third, raised) in [
        (
            SHED,
            "place id=c use=shed theme=t east_of=a gap=0",
            vec![(DiagnosticCode::UnsupportedBlock, BRIDGE)],
        ),
        (
            SHED,
            "place id=c use=shed theme=nosuch east_of=a gap=0",
            vec![(DiagnosticCode::UnresolvedThemeRef, "nosuch")],
        ),
        (
            "",
            "place id=c use=nosuch theme=t east_of=a gap=0",
            vec![(DiagnosticCode::UnresolvedPlaceRef, "nosuch")],
        ),
        (
            SHED,
            "place id=c use=shed theme=t east_of=zz gap=0",
            vec![(DiagnosticCode::UnresolvedPlaceRef, "zz")],
        ),
        (
            SHED,
            "place use=shed theme=t east_of=a gap=0",
            vec![(
                DiagnosticCode::IncompletePlace,
                "place use=shed theme=t east_of=a gap=0",
            )],
        ),
        // A warning drops the placement from the build, so the strip is judged without it.
        (
            "def shed:\n  walls mat_slot=wall height=3\n\n",
            "place id=c use=shed theme=t east_of=a gap=0",
            vec![
                (
                    DiagnosticCode::DefNoSize,
                    "def shed:\n  walls mat_slot=wall height=3",
                ),
                (DiagnosticCode::UnsupportedBlock, BRIDGE),
            ],
        ),
    ] {
        let source = site(&format!(
            "{def}site s:\n  place id=a use=east theme=t at=origin\n  \
             place id=b use=west theme=t east_of=a gap=5\n  {third}\n  {BRIDGE}\n"
        ));
        let out = judged(&source, &Catalog);
        assert_eq!(underlined(&source, &out), raised, "{third}");
    }
}

#[test]
fn a_strip_of_a_site_a_place_row_of_which_has_a_fault_told_elsewhere_is_not_judged() {
    let missing = (DiagnosticCode::ThemeVariantMissing, "shop");
    for (elsewhere, third, raised) in [
        // The missing variant is said once, on the first row that asks for it.
        (
            "place id=x use=nosuch theme=shop at=origin",
            "place id=c use=shed theme=shop east_of=a gap=0",
            vec![(DiagnosticCode::UnresolvedPlaceRef, "nosuch"), missing],
        ),
        (
            "place id=x use=shed theme=shop at=origin",
            "place id=c use=shed theme=shop east_of=a gap=0",
            vec![missing],
        ),
        // `check` alone reports a value of the wrong type.
        (
            "place id=x use=shed theme=t at=origin",
            "place id=c use=3 theme=t east_of=a gap=0",
            vec![],
        ),
    ] {
        let source = site(&format!(
            "theme shop_bedrock:\n  slot wall -> @cobblestone\n\n\
             def shed size=5x5:\n  walls mat_slot=wall height=3\n\n\
             site r:\n  {elsewhere}\n\n\
             site s:\n  place id=a use=east theme=t at=origin\n  \
             place id=b use=west theme=t east_of=a gap=5\n  {third}\n  {BRIDGE}\n"
        ));
        let out = judged_pinned(&source, Some(Edition::Java), &Catalog);
        assert_eq!(underlined(&source, &out), raised, "{third}");
    }
}

#[test]
fn a_strip_of_a_site_a_connect_row_of_which_raises_an_error_is_not_judged() {
    let target = Refusing(
        ["cobblestone", "glass_pane", "oak_door", "sand"]
            .map(|id| format!("minecraft:{id}"))
            .to_vec(),
    );
    for (sibling, raised) in [
        (
            "connect a.mid to b.nosuch path=@cobblestone",
            (DiagnosticCode::UnresolvedPort, "b.nosuch"),
        ),
        (
            "connect a.mid to b.mid path=@gravel",
            (DiagnosticCode::UnknownId, "@gravel"),
        ),
    ] {
        let source = stacked(&format!("  {BRIDGE}\n  {sibling}\n"));
        let out = judged(&source, &target);
        assert_eq!(underlined(&source, &out), [raised], "{sibling}");
    }
}

#[test]
fn a_strip_names_its_first_failing_block_by_lowest_z_then_x_as_a_world_cell() {
    let source = site(
        "site s:\n  place id=a use=east theme=t at=origin\n  \
         place id=b use=west theme=t east_of=a gap=4\n  \
         place id=c use=west theme=t north_of=b gap=2\n  \
         connect a.up to c.up path=@sand\n",
    );
    assert_eq!(
        findings(&source, &lowered_with(&source, &Catalog)),
        [(
            DiagnosticCode::UnsupportedBlock,
            "connect a.up to c.up path=@sand",
            "`connect` builds 11 blocks that fall: the first, `minecraft:sand` at 8,4,-5, \
             stands on air",
            vec![FALLS_VALID, FALLS_FIX],
        )],
        "the strip runs east from `a`, then north to `c`",
    );
}

#[test]
fn a_strip_spills_water_into_the_air_beside_it_on_every_row() {
    let source = site(
        "site s:\n  place id=a use=east theme=t at=origin\n  \
         place id=b use=west theme=t east_of=a gap=4\n  \
         connect a.up to b.up path=@oak_slab[type=bottom, waterlogged=true]\n  \
         connect a.low to b.low path=@water\n",
    );
    assert_eq!(
        findings(&source, &lowered_with(&source, &Catalog)),
        [
            (
                DiagnosticCode::WaterSpill,
                "connect a.up to b.up path=@oak_slab[type=bottom, waterlogged=true]",
                "`connect` holds water that flows into 8 cells of air: the first, at 5,4,1, \
                 from `minecraft:oak_slab[type=bottom,waterlogged=true]` at 5,4,2",
                vec![SPILL_VALID, SPILL_FIX],
            ),
            (
                DiagnosticCode::WaterSpill,
                "connect a.low to b.low path=@water",
                "`connect` holds water that flows into 10 cells of air: the first, at 5,0,1, \
                 from `minecraft:water` at 5,0,2",
                vec![SPILL_VALID, SPILL_FIX],
            ),
        ],
        "a strip's water flows sideways on the ground row too, and never into the world below",
    );
}

#[test]
fn a_strip_at_the_edge_of_i32_is_judged_in_world_cells_past_it() {
    let at = |gap: &str, path: &str| {
        format!(
            "theme t:\n  slot floor -> @cobblestone\n  slot wall -> @cobblestone\n\n\
             def pad size=3x3:\n  floor id=floor mat_slot=floor\n\n\
             def floored_hut size=3x3:\n  floor id=floor mat_slot=floor\n  \
             walls id=walls mat_slot=wall height=4\n  level y=1\n    \
             door id=east side=right at=center\n    door id=west side=left  at=center\n\n\
             site s:\n  place id=a use=pad theme=t at=origin\n  \
             place id=b use=floored_hut theme=t east_of=a gap={gap}\n  \
             place id=c use=floored_hut theme=t north_of=b gap=2\n  \
             connect b.east to c.west path={path}\n"
        )
    };
    let detour = at("2147483640", "@sand");
    assert_eq!(
        findings(&detour, &lowered_with(&detour, &Catalog)),
        [(
            DiagnosticCode::UnsupportedBlock,
            "connect b.east to c.west path=@sand",
            "`connect` builds 10 blocks that fall: the first, `minecraft:sand` at \
             2147483642,1,-4, stands on air",
            vec![FALLS_VALID, FALLS_FIX],
        )],
    );
    let slab = "@oak_slab[type=bottom, waterlogged=true]";
    let edge = at("2147483641", slab);
    let row = format!("connect b.east to c.west path={slab}");
    assert_eq!(
        findings(&edge, &lowered_with(&edge, &Catalog)),
        [
            (
                DiagnosticCode::WalkwayBlocked,
                row.as_str(),
                "walkway `b.east ↔ c.west` skipped 3 cells that overlapped an existing structure",
                vec![
                    "the walkway endpoints sit at the edge of the representable coordinate \
                     space; move the site closer to the origin",
                ],
            ),
            (
                DiagnosticCode::WaterSpill,
                row.as_str(),
                "`connect` holds water that flows into 13 cells of air: the first, at \
                 2147483643,1,-5, from `minecraft:oak_slab[type=bottom,waterlogged=true]` at \
                 2147483643,1,-4",
                vec![SPILL_VALID, SPILL_FIX],
            ),
        ],
        "the strip's cell at x=2147483647 spills east into the cell past `i32`",
    );
}

#[test]
fn a_strip_spills_water_into_the_cells_of_its_box_it_does_not_lay() {
    let source = "theme t:\n  slot wall -> @cobblestone\n\n\
         def hut size=3x3:\n  walls mat_slot=wall height=3\n  \
         door id=front side=front at=center\n  door id=left side=left at=center\n\n\
         site s:\n  place id=a use=hut theme=t at=origin\n  \
         place id=b use=hut theme=t east_of=a gap=6\n  \
         place id=c use=hut theme=t north_of=b gap=6\n  \
         connect a.front to c.left path=@water\n";
    assert_eq!(
        findings(source, &lowered_with(source, &Catalog)),
        [(
            DiagnosticCode::WaterSpill,
            "connect a.front to c.left path=@water",
            "`connect` holds water that flows into 39 cells of air: the first, at 8,0,-9, from \
             `minecraft:water` at 8,0,-8",
            vec![SPILL_VALID, SPILL_FIX],
        )],
        "the L's 17 neighbours inside its box are as empty as its 22 outside it",
    );
}

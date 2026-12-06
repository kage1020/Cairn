//! A block the pinned target's constraint catalog says the game drops or lets fall, and water
//! that flows out of the build, are reported at the member or `connect` row that built them
//! (`spec/lint` "Constraint checks").

use cairn_lang_core::block_array::{
    BlockArrayIr, BlockIdSet, BlockState, Constraint, Face, StateDomain, Support, TargetRegistry,
    Vertical, lower_to_block_array,
};
use cairn_lang_core::resolve::resolve;
use cairn_lang_core::{DiagnosticCode, Edition, lower, parse};

use crate::common::{bin, findings, lowered_with};

/// A target whose catalog constrains levers, torches, lanterns and sand, and whose cobblestone,
/// stone and roof faces are whole, a glass pane a post, a bottom slab whole below and a bottom
/// stair facing north whole below and behind; it cannot say what `mystery` is.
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
fn air_of_every_kind_reads_as_air_in_every_check() {
    let source = floored(
        "raw_block mat=minecraft:cave_air at=1,1,1\n  \
         raw_block mat=minecraft:torch at=1,2,1\n  \
         raw_block mat=minecraft:void_air at=2,1,2\n  \
         raw_block mat=minecraft:sand at=2,2,2",
    );
    let out = lowered_with(&source, &Catalog);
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
    let out = lowered_with(&spill, &Catalog);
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
    let module = parse(source).expect("the source parses");
    let ir = lower(&module);
    let resolution = resolve(&ir, None);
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
    let bridge = |site: &str, west: &str| {
        format!(
            "site {site}:\n  place id={site}a use=east theme=t at=origin\n  \
             place id={site}b use={west} theme=t east_of={site}a gap=4\n  \
             connect {site}a.up to {site}b.up path=@sand\n"
        )
    };
    let source = site(&format!(
        "def lump size=5x5:\n  walls mat_slot=wall height=8\n  \
         fill mat_slot=nope from=1,0,1 to=1,0,1\n  \
         level y=4\n    door id=up side=left at=center\n\n{}\n{}",
        bridge("s", "lump"),
        bridge("r", "west"),
    ));
    let out = judged(&source, &Catalog);
    let found: Vec<(DiagnosticCode, usize)> = out
        .diagnostics
        .iter()
        .map(|d| (d.code, d.span.start))
        .collect();
    let row = |site: &str| {
        let at = source.find(&format!("site {site}:")).expect("the site");
        at + source[at..].find("connect").expect("its row")
    };
    assert_eq!(
        found,
        [
            (
                DiagnosticCode::UnresolvedSlot,
                source.find("fill mat_slot=nope").expect("the row"),
            ),
            (DiagnosticCode::UnsupportedBlock, row("r")),
        ],
        "a strip leaning on a body the checks refused is not judged against the air it leaves",
    );
}

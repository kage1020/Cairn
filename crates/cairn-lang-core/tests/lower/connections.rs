//! Panes, fences, walls, fence gates, chests and redstone dust take their connection states from
//! the blocks beside them once every member is painted (`spec/blockstate` "Connections").

use cairn_lang_core::block_array::{
    BlockArray, BlockIdSet, BlockState, Covers, Face, Faces, JoinKind, Joins, StateDomain,
    TargetRegistry,
};
use serde_json::json;

use crate::common::{blocks_where, chests, lowered_with, only_structure, state_at};

/// A target whose connection table holds the blocks these tests build with, read as the game's
/// rules read them, and which pins no version.
pub(crate) struct Rules;

impl TargetRegistry for Rules {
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

    fn joins(&self, state: &BlockState) -> Option<Joins> {
        let value = |key: &str, default: &'static str| {
            state.properties.get(key).map_or(default, String::as_str)
        };
        let kind = |kind| Joins {
            kind: Some(kind),
            ..Joins::default()
        };
        let covers = |post, sides: &[Face]| Covers {
            post,
            sides: sides.iter().copied().collect(),
        };
        let whole = covers(true, &Face::SIDES);
        Some(match state.id.strip_prefix("minecraft:")? {
            "glass_pane" => kind(JoinKind::Pane),
            "cobblestone_wall" => kind(JoinKind::Wall),
            "oak_fence" => kind(JoinKind::Fence { wooden: true }),
            "nether_brick_fence" => kind(JoinKind::Fence { wooden: false }),
            "oak_fence_gate" => kind(JoinKind::FenceGate {
                facing: Face::from_name(value("facing", "north"))?,
                open: value("open", "false") == "true",
            }),
            "chest" | "trapped_chest" => kind(JoinKind::Chest {
                facing: Face::from_name(value("facing", "north"))?,
            }),
            "cobblestone" => Joins {
                sturdy: Faces::ALL,
                covers: whole,
                ..Joins::default()
            },
            "melon" => Joins {
                sturdy: Faces::ALL,
                covers: whole,
                never_joined_by_face: true,
                ..Joins::default()
            },
            "glass" => Joins {
                sturdy: Faces::ALL,
                ..Joins::default()
            },
            "oak_stairs" if value("half", "bottom") == "bottom" => Joins {
                sturdy: Faces::NONE.with(Face::Down),
                covers: whole,
                ..Joins::default()
            },
            "lantern" => Joins {
                covers: covers(true, &[]),
                ..Joins::default()
            },
            // Its frame stands across the way it faces, over the post and the sides it spans.
            "bell" => Joins {
                covers: match value("facing", "north") {
                    "east" | "west" => covers(true, &[Face::North, Face::South]),
                    _ => covers(true, &[Face::East, Face::West]),
                },
                ..Joins::default()
            },
            "oak_sign" => Joins {
                raises_post: true,
                ..Joins::default()
            },
            // Bedrock's, which no Java block becomes, so the table cannot say what it is.
            "border_block" => return None,
            "oak_slab" if value("type", "bottom") == "top" => Joins {
                sturdy: Faces::NONE.with(Face::Up),
                ..Joins::default()
            },
            "redstone_wire" => kind(JoinKind::Dust),
            "repeater" => {
                let facing = Face::from_name(value("facing", "north"))?;
                Joins {
                    sturdy: Faces::NONE.with(Face::Down),
                    dust: Faces::NONE.with(facing).with(facing.opposite()),
                    ..Joins::default()
                }
            }
            "observer" => Joins {
                sturdy: Faces::ALL,
                dust: Faces::NONE.with(Face::from_name(value("facing", "south"))?.opposite()),
                ..Joins::default()
            },
            "lever" => Joins {
                dust: Face::SIDES.into_iter().collect(),
                ..Joins::default()
            },
            _ => Joins::default(),
        })
    }

    fn conducts(&self, state: &BlockState) -> Option<bool> {
        match state.id.strip_prefix("minecraft:")? {
            "cobblestone" => Some(true),
            "mud" => None,
            _ => Some(false),
        }
    }
}

/// A target that cannot say what any block is to the rules.
struct Silent;

impl TargetRegistry for Silent {
    fn lookup(&self, _token: &str) -> Option<BlockState> {
        None
    }

    fn known_tokens(&self) -> Vec<String> {
        Vec::new()
    }

    fn block_ids(&self) -> Option<BlockIdSet<'_>> {
        None
    }
}

/// A 5x3 struct of `walls` built from `wall`, `height` rows tall, with `members` after them; its
/// front wall runs along x at `z=2`.
fn yard(wall: &str, height: u32, members: &str) -> String {
    format!(
        "theme t:\n  slot wall -> {wall}\n  slot glass -> @glass_pane\n  \
         slot black -> @nether_brick_fence\n  slot gate -> @oak_fence_gate\n  \
         slot open_gate -> @oak_fence_gate[facing=east]\n  slot north -> @glass_pane[north=true]\n  \
         slot roof -> @oak_stairs\n\n\
         struct s size=5x3\n  walls mat_slot=wall height={height}\n  {members}\n"
    )
}

/// The block at `(x, y, z)` as `id[properties]`.
fn at(array: &BlockArray, x: u32, y: u32, z: u32) -> String {
    let state = state_at(array, x, y, z);
    format!("{}[{}]", state.id, state.properties_text())
}

/// A 5x3 struct of `walls` built from `wall`, `height` rows tall, with `material` set into its
/// front wall at `(2, y, 2)`; the block that ends up there and the one under it, top first.
fn set_into(wall: &str, height: u32, material: &str, y: u32) -> [String; 2] {
    let src = format!(
        "theme t:\n  slot wall -> {wall}\n  slot set -> {material}\n\n\
         struct s size=5x3\n  walls mat_slot=wall height={height}\n  \
         window side=front offset=2 y={y} size=1x1 mat_slot=set\n"
    );
    let out = lowered_with(&src, &Rules);
    assert_eq!(out.diagnostics, [], "{material}");
    let ba = only_structure(&out);
    [at(ba, 2, y, 2), at(ba, 2, y - 1, 2)]
}

/// The wall in the middle of a straight run, under `above`.
fn wall_under(above: &str) -> String {
    let [_, under] = set_into("@cobblestone_wall", 2, above, 2);
    under
}

/// A `cobblestone_wall` with these side heights and post.
fn wall(east: &str, north: &str, south: &str, up: bool, west: &str) -> String {
    format!(
        "minecraft:cobblestone_wall[east={east},north={north},south={south},up={up},west={west}]"
    )
}

#[test]
fn a_pane_joins_the_whole_faces_and_the_panes_beside_it() {
    let out = lowered_with(
        &yard(
            "@cobblestone",
            1,
            "window side=front offset=1 y=1 size=2x1 mat_slot=glass",
        ),
        &Rules,
    );
    assert_eq!(out.diagnostics, []);
    let ba = only_structure(&out);
    for x in 1..=2 {
        assert_eq!(
            at(ba, x, 1, 2),
            "minecraft:glass_pane[east=true,north=false,south=false,west=true]",
            "x={x}",
        );
    }
    let window = out.members["struct::s"]
        .iter()
        .find(|member| member.role == "window")
        .expect("the window is recorded");
    assert_eq!(
        serde_json::to_value(&window.resolved_state).expect("serialises"),
        json!([{
            "state": {
                "id": "minecraft:glass_pane",
                "properties": {"east": "true", "north": "false", "south": "false", "west": "true"},
            },
            "runs": [{ "from": [1, 1, 2], "len": 2 }],
        }]),
    );
}

#[test]
fn a_pane_never_joins_a_melon_by_its_faces() {
    let out = lowered_with(
        &yard(
            "@melon",
            1,
            "window side=front offset=1 y=1 size=1x1 mat_slot=glass",
        ),
        &Rules,
    );
    assert_eq!(
        at(only_structure(&out), 1, 1, 2),
        "minecraft:glass_pane[east=false,north=false,south=false,west=false]",
    );
}

#[test]
fn a_fence_joins_the_fences_of_its_own_group() {
    let out = lowered_with(
        &yard(
            "@oak_fence",
            1,
            "window side=front offset=2 y=1 size=1x1 mat_slot=black",
        ),
        &Rules,
    );
    let ba = only_structure(&out);
    assert_eq!(
        at(ba, 0, 1, 2),
        "minecraft:oak_fence[east=true,north=true,south=false,west=false]",
    );
    assert_eq!(
        at(ba, 1, 1, 2),
        "minecraft:oak_fence[east=false,north=false,south=false,west=true]",
    );
    assert_eq!(
        at(ba, 2, 1, 2),
        "minecraft:nether_brick_fence[east=false,north=false,south=false,west=false]",
    );
}

#[test]
fn a_wall_stands_tall_under_a_wall_and_raises_its_post_where_it_turns() {
    let out = lowered_with(&yard("@cobblestone_wall", 2, ""), &Rules);
    assert_eq!(out.diagnostics, []);
    let ba = only_structure(&out);
    // The front-left corner turns north and east; the cells between run straight east-west.
    assert_eq!(at(ba, 0, 1, 2), wall("tall", "tall", "none", true, "none"));
    assert_eq!(at(ba, 2, 1, 2), wall("tall", "none", "none", false, "tall"));
    assert_eq!(at(ba, 0, 2, 2), wall("low", "low", "none", true, "none"));
    assert_eq!(at(ba, 2, 2, 2), wall("low", "none", "none", false, "low"));
}

#[test]
fn a_wall_stands_tall_under_a_block_whose_bottom_is_whole() {
    let out = lowered_with(
        &yard("@cobblestone_wall", 1, "roof kind=flat mat_slot=roof"),
        &Rules,
    );
    let ba = only_structure(&out);
    assert_eq!(at(ba, 2, 1, 2), wall("tall", "none", "none", false, "tall"));
}

#[test]
fn a_wall_raises_its_post_under_a_block_whose_bottom_covers_only_the_post() {
    assert_eq!(
        wall_under("@lantern"),
        wall("low", "none", "none", true, "low")
    );
}

#[test]
fn a_wall_stands_tall_on_the_sides_the_block_above_covers() {
    // Covered on both sides, the post stays down; covered across them, only the post rises.
    assert_eq!(
        wall_under("@bell[facing=north]"),
        wall("tall", "none", "none", false, "tall"),
    );
    assert_eq!(
        wall_under("@bell[facing=east]"),
        wall("low", "none", "none", true, "low"),
    );
}

#[test]
fn a_wall_raises_its_post_under_a_block_the_post_override_tag_lists() {
    assert_eq!(
        wall_under("@oak_sign"),
        wall("low", "none", "none", true, "low")
    );
}

#[test]
fn a_wall_reads_a_connecting_block_above_by_the_sides_it_joins() {
    // A gate covers the sides it spans and the post, and an open one covers nothing.
    assert_eq!(
        wall_under("@oak_fence_gate[facing=north]"),
        wall("tall", "none", "none", false, "tall"),
    );
    assert_eq!(
        wall_under("@oak_fence_gate[facing=east]"),
        wall("low", "none", "none", true, "low"),
    );
    assert_eq!(
        wall_under("@oak_fence_gate[facing=east,open=true]"),
        wall("low", "none", "none", false, "low"),
    );
    // A pane, fence or wall above covers its post, and each side it joins.
    for above in [
        "@glass_pane[east=false,west=false]",
        "@oak_fence[east=false,west=false]",
    ] {
        assert_eq!(
            wall_under(above),
            wall("low", "none", "none", true, "low"),
            "{above}"
        );
    }
    assert_eq!(
        wall_under("@glass_pane"),
        wall("tall", "none", "none", false, "tall")
    );
    assert_eq!(
        wall_under("@cobblestone_wall[east=none,west=none,up=false]"),
        wall("low", "none", "none", false, "low"),
    );
    // A chest covers the post, and one that is half of a pair the side its partner stands on too.
    for (above, east, west) in [
        ("@chest", "low", "low"),
        ("@chest[facing=north,type=left]", "tall", "low"),
        ("@chest[facing=north,type=right]", "low", "tall"),
        ("@chest[facing=west,type=left]", "low", "low"),
    ] {
        assert_eq!(
            wall_under(above),
            wall(east, "none", "none", true, west),
            "{above}"
        );
    }
    // A wall above whose post is down still covers the post under it when a side joins.
    assert_eq!(
        wall_under("@cobblestone_wall[north=low,south=low,east=none,west=none,up=false]"),
        wall("low", "none", "none", true, "low"),
    );
}

#[test]
fn a_wall_stands_tall_toward_where_the_halves_of_a_chest_pair_over_it_meet() {
    let src = "theme t:\n  slot wall -> @cobblestone_wall\n  slot chest -> @chest\n\n\
               struct s size=5x3\n  walls mat_slot=wall height=2\n  \
               window side=front offset=1 y=2 size=2x1 mat_slot=chest\n";
    let out = lowered_with(src, &Rules);
    assert_eq!(out.diagnostics, []);
    let ba = only_structure(&out);
    assert_eq!(at(ba, 1, 2, 2), "minecraft:chest[type=left]");
    assert_eq!(at(ba, 2, 2, 2), "minecraft:chest[type=right]");
    assert_eq!(at(ba, 1, 1, 2), wall("tall", "none", "none", true, "low"));
    assert_eq!(at(ba, 2, 1, 2), wall("low", "none", "none", true, "tall"));
}

#[test]
fn a_wall_under_a_wall_whose_post_is_up_raises_its_own() {
    // The sign raises the post of the wall it stands on, and that post the one under it.
    let src = "theme t:\n  slot wall -> @cobblestone_wall\n  slot sign -> @oak_sign\n\n\
               struct s size=5x3\n  walls mat_slot=wall height=3\n  \
               window side=front offset=2 y=3 size=1x1 mat_slot=sign\n";
    let out = lowered_with(src, &Rules);
    let ba = only_structure(&out);
    assert_eq!(at(ba, 2, 2, 2), wall("low", "none", "none", true, "low"));
    assert_eq!(at(ba, 2, 1, 2), wall("tall", "none", "none", true, "tall"));
}

#[test]
fn a_wall_and_a_fence_join_a_sturdy_face_and_a_pane_joins_a_wall() {
    assert_eq!(
        set_into("@cobblestone", 1, "@cobblestone_wall", 1)[0],
        wall("low", "none", "none", false, "low"),
    );
    assert_eq!(
        set_into("@cobblestone", 1, "@oak_fence", 1)[0],
        "minecraft:oak_fence[east=true,north=false,south=false,west=true]",
    );
    let src = yard(
        "@cobblestone_wall",
        1,
        "window side=front offset=2 y=1 size=1x1 mat_slot=glass",
    );
    let ba = lowered_with(&src, &Rules);
    let ba = only_structure(&ba);
    assert_eq!(
        at(ba, 2, 1, 2),
        "minecraft:glass_pane[east=true,north=false,south=false,west=true]",
    );
    assert_eq!(at(ba, 1, 1, 2), wall("low", "none", "none", false, "low"));
}

#[test]
fn a_fence_joins_a_gate_across_it_and_a_gate_between_fences_is_not_in_a_wall() {
    let src = yard(
        "@oak_fence",
        1,
        "window side=front offset=2 y=1 size=1x1 mat_slot=gate",
    );
    let out = lowered_with(&src, &Rules);
    let ba = only_structure(&out);
    assert_eq!(at(ba, 2, 1, 2), "minecraft:oak_fence_gate[in_wall=false]");
    assert_eq!(
        at(ba, 1, 1, 2),
        "minecraft:oak_fence[east=true,north=false,south=false,west=true]",
    );
}

#[test]
fn a_gate_joins_across_the_way_it_faces_and_sits_lower_between_walls() {
    let src = yard(
        "@cobblestone_wall",
        1,
        "window side=front offset=1 y=1 size=1x1 mat_slot=gate\n  \
         window side=front offset=3 y=1 size=1x1 mat_slot=open_gate",
    );
    let out = lowered_with(&src, &Rules);
    let ba = only_structure(&out);
    assert_eq!(at(ba, 1, 1, 2), "minecraft:oak_fence_gate[in_wall=true]",);
    assert_eq!(
        at(ba, 3, 1, 2),
        "minecraft:oak_fence_gate[facing=east,in_wall=false]",
    );
    // The wall between the two joins the gate facing north and not the one facing east.
    assert_eq!(
        at(ba, 2, 1, 2),
        "minecraft:cobblestone_wall[east=none,north=none,south=none,up=true,west=low]",
    );
}

#[test]
fn a_side_or_a_gate_state_the_material_writes_is_kept_however_the_rules_would_set_it() {
    // Under a whole bottom both sides would stand tall, and the post rises over two low sides.
    assert_eq!(
        set_into("@cobblestone", 2, "@cobblestone_wall[east=low,west=low]", 1)[0],
        wall("low", "none", "none", true, "low"),
    );
    assert_eq!(
        set_into("@cobblestone_wall", 1, "@oak_fence_gate[in_wall=false]", 1)[0],
        "minecraft:oak_fence_gate[in_wall=false]",
    );
}

#[test]
fn a_connection_state_the_material_writes_is_kept() {
    let out = lowered_with(
        &yard(
            "@cobblestone",
            1,
            "window side=front offset=1 y=1 size=1x1 mat_slot=north",
        ),
        &Rules,
    );
    assert_eq!(
        at(only_structure(&out), 1, 1, 2),
        "minecraft:glass_pane[east=true,north=true,south=false,west=true]",
    );
}

#[test]
fn a_raw_block_keeps_its_state_and_a_neighbour_still_joins_it() {
    // `spec/materials-themes` "Raw blocks".
    let out = lowered_with(
        &yard(
            "@cobblestone",
            1,
            "window side=front offset=1 y=1 size=1x1 mat_slot=glass\n  \
             raw_block mat=minecraft:glass_pane at=2,1,2\n  \
             raw_block mat=minecraft:glass_pane[west=false] at=4,1,2",
        ),
        &Rules,
    );
    assert_eq!(out.diagnostics, []);
    let ba = only_structure(&out);
    assert_eq!(
        at(ba, 1, 1, 2),
        "minecraft:glass_pane[east=true,north=false,south=false,west=true]",
    );
    assert_eq!(at(ba, 2, 1, 2), "minecraft:glass_pane[]");
    assert_eq!(at(ba, 4, 1, 2), "minecraft:glass_pane[west=false]");
}

#[test]
fn an_imported_raw_block_takes_the_sides_its_state_leaves_out_from_its_neighbours() {
    // `spec/materials-themes` "Raw blocks".
    let out = lowered_with(
        &yard(
            "@cobblestone",
            1,
            "raw_block mat=minecraft:glass_pane at=2,1,2 origin=imported\n  \
             raw_block mat=minecraft:glass_pane[west=false] at=4,1,2 origin=imported",
        ),
        &Rules,
    );
    assert_eq!(out.diagnostics, []);
    let ba = only_structure(&out);
    assert_eq!(
        at(ba, 2, 1, 2),
        "minecraft:glass_pane[east=true,north=false,south=false,west=true]",
    );
    assert_eq!(
        at(ba, 4, 1, 2),
        "minecraft:glass_pane[east=false,north=true,south=false,west=false]",
    );
}

#[test]
fn a_wall_under_a_raw_pane_reads_only_the_sides_the_pane_writes() {
    // `spec/materials-themes` "Raw blocks".
    let raw = lowered_with(
        &yard(
            "@cobblestone_wall",
            2,
            "raw_block mat=minecraft:glass_pane at=2,2,2",
        ),
        &Rules,
    );
    assert_eq!(raw.diagnostics, []);
    let ba = only_structure(&raw);
    assert_eq!(at(ba, 2, 2, 2), "minecraft:glass_pane[]");
    let under = wall("low", "none", "none", true, "low");
    assert_eq!(at(ba, 2, 1, 2), under);
    assert_eq!(
        set_into(
            "@cobblestone_wall",
            2,
            "@glass_pane[east=false,west=false]",
            2
        )[1],
        under,
        "the same as a themed pane that writes those sides",
    );
}

#[test]
fn a_raw_wall_on_a_wall_stands_as_written_and_the_wall_under_reads_its_defaults() {
    let out = lowered_with(
        &yard(
            "@cobblestone_wall",
            2,
            "raw_block mat=minecraft:cobblestone_wall at=2,2,2",
        ),
        &Rules,
    );
    assert_eq!(out.diagnostics, []);
    let ba = only_structure(&out);
    assert_eq!(at(ba, 2, 2, 2), "minecraft:cobblestone_wall[]");
    assert_eq!(at(ba, 2, 1, 2), wall("low", "none", "none", true, "low"));
}

#[test]
fn a_block_beside_that_the_target_cannot_say_anything_of_is_joined_as_nothing() {
    let out = lowered_with(
        &yard(
            "@border_block",
            1,
            "window side=front offset=1 y=1 size=1x1 mat_slot=glass",
        ),
        &Rules,
    );
    assert_eq!(
        at(only_structure(&out), 1, 1, 2),
        "minecraft:glass_pane[east=false,north=false,south=false,west=false]",
    );
}

#[test]
fn a_target_that_cannot_say_leaves_each_block_as_painted() {
    let out = lowered_with(
        &yard(
            "@cobblestone",
            1,
            "window side=front offset=1 y=1 size=1x1 mat_slot=glass",
        ),
        &Silent,
    );
    assert_eq!(at(only_structure(&out), 1, 1, 2), "minecraft:glass_pane[]");
}

/// A 7x5 struct with 3-row walls under a flat roof one voxel past them, `chests` after the roof;
/// the overhang puts its back wall at `z=1`, where `offset=` grows toward the west.
fn storeroom(chests: &str) -> String {
    format!(
        "theme t:\n  slot wall -> @cobblestone\n  slot trap -> @trapped_chest\n\n\
         struct s size=7x5\n  walls mat_slot=wall height=3\n  \
         roof kind=flat mat_slot=wall overhang=1\n  {chests}\n"
    )
}

/// The chests `lines` sets in [`storeroom`], each with its cell, paired as [`Rules`] pairs them.
fn paired(lines: &[&str]) -> Vec<((u32, u32, u32), String)> {
    let out = lowered_with(&storeroom(&lines.join("\n  ")), &Rules);
    assert_eq!(out.diagnostics, [], "{lines:?}");
    chests(only_structure(&out))
}

#[test]
fn chests_side_by_side_pair_two_by_two_from_their_own_left() {
    // Facing into the struct, the chests' own left is the east end of the back wall, `offset=1`.
    let inside = paired(&[
        "chest at=inside.back offset=1 y=1",
        "chest at=inside.back offset=2 y=1",
        "chest at=inside.back offset=3 y=1",
    ]);
    let south = |kind| format!("minecraft:chest[facing=south,type={kind}]");
    assert_eq!(
        inside,
        [
            ((4, 1, 2), south("single")),
            ((5, 1, 2), south("right")),
            ((6, 1, 2), south("left")),
        ],
    );
    // Facing out of it, their own left is the west end.
    let outside = paired(&[
        "chest at=back.outside offset=0 y=1",
        "chest at=back.outside offset=1 y=1",
    ]);
    let north = |kind| format!("minecraft:chest[facing=north,type={kind}]");
    assert_eq!(
        outside,
        [((6, 1, 0), north("left")), ((7, 1, 0), north("right"))],
    );
}

#[test]
fn a_chest_that_writes_its_type_faces_another_way_or_is_another_block_pairs_with_none() {
    let south = |kind| format!("minecraft:chest[facing=south,type={kind}]");
    assert_eq!(
        paired(&[
            "chest at=inside.back offset=1 y=1 size=single",
            "chest at=inside.back offset=2 y=1",
            "chest at=inside.back offset=3 y=1",
        ]),
        [
            ((4, 1, 2), south("right")),
            ((5, 1, 2), south("left")),
            ((6, 1, 2), south("single")),
        ],
    );
    assert_eq!(
        paired(&[
            "chest at=inside.back offset=1 y=1 facing=out",
            "chest at=inside.back offset=2 y=1",
        ]),
        [
            ((5, 1, 2), south("single")),
            (
                (6, 1, 2),
                "minecraft:chest[facing=north,type=single]".to_owned()
            ),
        ],
    );
    assert_eq!(
        paired(&[
            "chest at=inside.back offset=1 y=1 mat_slot=trap",
            "chest at=inside.back offset=2 y=1",
        ]),
        [
            ((5, 1, 2), south("single")),
            (
                (6, 1, 2),
                "minecraft:trapped_chest[facing=south,type=single]".to_owned()
            ),
        ],
    );
}

#[test]
fn a_raw_chest_pairs_with_no_chest_beside_it() {
    assert_eq!(
        paired(&[
            "chest at=inside.back offset=1 y=1",
            "raw_block mat=minecraft:chest[facing=south] at=4,1,1",
        ]),
        [
            ((5, 1, 2), "minecraft:chest[facing=south]".to_owned()),
            (
                (6, 1, 2),
                "minecraft:chest[facing=south,type=single]".to_owned()
            ),
        ],
    );
}

#[test]
fn rows_of_four_and_five_pair_two_by_two_and_leave_the_far_end_of_an_odd_row_single() {
    let south = |kind| format!("minecraft:chest[facing=south,type={kind}]");
    let row = |count: u32| {
        let lines: Vec<String> = (1..=count)
            .map(|offset| format!("chest at=inside.back offset={offset} y=1"))
            .collect();
        paired(&lines.iter().map(String::as_str).collect::<Vec<_>>())
    };
    assert_eq!(
        row(4),
        [
            ((3, 1, 2), south("right")),
            ((4, 1, 2), south("left")),
            ((5, 1, 2), south("right")),
            ((6, 1, 2), south("left")),
        ],
    );
    assert_eq!(
        row(5),
        [
            ((2, 1, 2), south("single")),
            ((3, 1, 2), south("right")),
            ((4, 1, 2), south("left")),
            ((5, 1, 2), south("right")),
            ((6, 1, 2), south("left")),
        ],
    );
}

#[test]
fn a_single_chest_inside_a_row_splits_it_into_rows_that_pair_on_their_own() {
    let south = |kind| format!("minecraft:chest[facing=south,type={kind}]");
    assert_eq!(
        paired(&[
            "chest at=inside.back offset=1 y=1",
            "chest at=inside.back offset=2 y=1 size=single",
            "chest at=inside.back offset=3 y=1",
        ]),
        [
            ((4, 1, 2), south("single")),
            ((5, 1, 2), south("single")),
            ((6, 1, 2), south("single")),
        ],
    );
    assert_eq!(
        paired(&[
            "chest at=inside.back offset=1 y=1",
            "chest at=inside.back offset=2 y=1",
            "chest at=inside.back offset=3 y=1 size=single",
            "chest at=inside.back offset=4 y=1",
            "chest at=inside.back offset=5 y=1",
        ]),
        [
            ((2, 1, 2), south("right")),
            ((3, 1, 2), south("left")),
            ((4, 1, 2), south("single")),
            ((5, 1, 2), south("right")),
            ((6, 1, 2), south("left")),
        ],
    );
}

#[test]
fn chests_turned_along_the_wall_have_no_chest_on_their_left_or_right() {
    let east = "minecraft:chest[facing=east,type=single]".to_owned();
    assert_eq!(
        paired(&[
            "chest at=inside.back offset=1 y=1 facing=left",
            "chest at=inside.back offset=2 y=1 facing=left",
        ]),
        [((5, 1, 2), east.clone()), ((6, 1, 2), east)],
    );
}

#[test]
fn chests_by_a_side_wall_pair_from_their_own_left_inside_and_outside() {
    // Inside the left wall they face east, and their own left is north, toward `offset=0`.
    let east = |kind| format!("minecraft:chest[facing=east,type={kind}]");
    assert_eq!(
        paired(&[
            "chest at=inside.left offset=1 y=1",
            "chest at=inside.left offset=2 y=1",
        ]),
        [((2, 1, 2), east("left")), ((2, 1, 3), east("right"))],
    );
    // Outside the right wall they face east too, and `offset=` grows north, away from their left.
    assert_eq!(
        paired(&[
            "chest at=right.outside offset=1 y=1",
            "chest at=right.outside offset=2 y=1",
        ]),
        [((8, 1, 3), east("left")), ((8, 1, 4), east("right"))],
    );
}

#[test]
fn a_block_the_target_reads_as_no_chest_is_refused_and_one_it_cannot_say_of_goes_by_its_id() {
    let source = "theme t:\n  slot wall -> @cobblestone\n  slot ender -> @ender_chest\n\n\
                  struct s size=7x5\n  walls mat_slot=wall height=3\n  \
                  chest at=inside.back offset=2 y=1 mat_slot=ender\n";
    let out = lowered_with(source, &Rules);
    assert_eq!(
        out.diagnostics
            .iter()
            .map(|d| (d.code, d.primary.as_str()))
            .collect::<Vec<_>>(),
        [(
            cairn_lang_core::DiagnosticCode::IncompatibleMaterial,
            "chest derives `facing` / `type` from the wall it stands by and the chest beside it and \
             `minecraft:ender_chest` is not a chest, so those states have nowhere to go",
        )],
    );
    assert_eq!(
        chests(only_structure(&out)),
        [(
            (4, 1, 1),
            "minecraft:chest[facing=south,type=single]".to_owned()
        )],
    );
    let out = lowered_with(source, &Silent);
    assert_eq!(out.diagnostics, []);
    assert_eq!(
        chests(only_structure(&out)),
        [((4, 1, 1), "minecraft:ender_chest[facing=south]".to_owned())],
    );
}

/// A 7x7 struct of 3-row cobblestone walls, then `members`.
fn bench(members: &[&str]) -> String {
    let mut src =
        "theme t:\n  slot wall -> @cobblestone\n\nstruct s size=7x7\n  walls mat_slot=wall height=3\n"
            .to_owned();
    for member in members {
        src.push_str("  ");
        src.push_str(member);
        src.push('\n');
    }
    src
}

/// Each redstone dust `members` sets in [`bench`], by its cell, as `id[properties]`.
fn wired(members: &[&str]) -> Vec<((u32, u32, u32), String)> {
    let out = lowered_with(&bench(members), &Rules);
    assert_eq!(out.diagnostics, [], "{members:#?}");
    blocks_where(only_structure(&out), |id| id == "minecraft:redstone_wire")
}

/// A dust whose sides toward north, east, south and west are each `none`, `side` or `up`.
fn dust(north: &str, east: &str, south: &str, west: &str) -> String {
    format!("minecraft:redstone_wire[east={east},north={north},south={south},west={west}]")
}

#[test]
fn dust_runs_straight_through_a_line_and_a_lone_dust_is_a_cross() {
    assert_eq!(
        wired(&[
            "redstone_dust at=1,0,1",
            "redstone_dust at=2,0,1",
            "redstone_dust at=3,0,1",
            "redstone_dust at=5,0,5",
        ]),
        [
            ((1, 0, 1), dust("none", "side", "none", "side")),
            ((2, 0, 1), dust("none", "side", "none", "side")),
            ((3, 0, 1), dust("none", "side", "none", "side")),
            ((5, 0, 5), dust("side", "side", "side", "side")),
        ],
    );
}

#[test]
fn dust_turns_a_corner_and_joins_a_signal_source_on_any_side() {
    assert_eq!(
        wired(&[
            "redstone_dust at=1,0,1",
            "redstone_dust at=2,0,1",
            "redstone_dust at=2,0,2",
            "raw_block mat=minecraft:lever at=3,0,2",
        ]),
        [
            ((1, 0, 1), dust("none", "side", "none", "side")),
            ((2, 0, 1), dust("none", "none", "side", "side")),
            ((2, 0, 2), dust("side", "side", "none", "none")),
        ],
    );
}

#[test]
fn dust_joins_a_repeater_along_its_line_and_an_observer_only_at_its_back() {
    assert_eq!(
        wired(&[
            "redstone_dust at=1,0,1",
            "repeater at=2,0,1 facing=east",
            "repeater at=1,0,2 facing=east",
            "redstone_dust at=4,0,4",
            "raw_block mat=minecraft:observer[facing=east] at=5,0,4",
            "raw_block mat=minecraft:observer[facing=north] at=4,0,5",
        ]),
        [
            ((1, 0, 1), dust("none", "side", "none", "side")),
            ((4, 0, 4), dust("none", "side", "none", "side")),
        ],
    );
}

#[test]
fn dust_climbs_a_block_whose_top_is_whole_unless_a_block_over_it_cuts_the_diagonal() {
    let climb = [
        "redstone_dust at=1,0,1",
        "redstone_dust at=1,0,2",
        "raw_block mat=minecraft:cobblestone at=2,0,1",
        "redstone_dust at=2,1,1",
    ];
    assert_eq!(
        wired(&climb),
        [
            ((1, 0, 1), dust("none", "up", "side", "none")),
            ((1, 0, 2), dust("side", "none", "side", "none")),
            ((2, 1, 1), dust("none", "side", "none", "side")),
        ],
    );
    let mut cut = climb.to_vec();
    cut.push("raw_block mat=minecraft:cobblestone at=1,1,1");
    assert_eq!(
        wired(&cut),
        [
            ((1, 0, 1), dust("side", "none", "side", "none")),
            ((1, 0, 2), dust("side", "none", "side", "none")),
            ((2, 1, 1), dust("side", "side", "side", "side")),
        ],
    );
    assert_eq!(
        wired(&[
            "redstone_dust at=1,0,1",
            "raw_block mat=minecraft:oak_slab[type=top] at=2,0,1",
            "redstone_dust at=2,1,1",
        ]),
        [
            ((1, 0, 1), dust("none", "side", "none", "side")),
            ((2, 1, 1), dust("none", "side", "none", "side")),
        ],
    );
    assert_eq!(
        wired(&[
            "redstone_dust at=1,0,1",
            "raw_block mat=minecraft:oak_slab[type=bottom] at=2,0,1",
            "redstone_dust at=2,1,1",
        ]),
        [
            ((1, 0, 1), dust("side", "side", "side", "side")),
            ((2, 1, 1), dust("none", "side", "none", "side")),
        ],
    );
}

#[test]
fn cave_and_void_air_over_a_dust_hold_nothing_and_leave_its_diagonals_open() {
    for air in ["cave_air", "void_air"] {
        let over = format!("raw_block mat=minecraft:{air} at=1,1,1");
        assert_eq!(
            wired(&[
                "redstone_dust at=1,0,1",
                "redstone_dust at=1,0,2",
                "raw_block mat=minecraft:cobblestone at=2,0,1",
                "redstone_dust at=2,1,1",
                &over,
            ]),
            [
                ((1, 0, 1), dust("none", "up", "side", "none")),
                ((1, 0, 2), dust("side", "none", "side", "none")),
                ((2, 1, 1), dust("none", "side", "none", "side")),
            ],
            "{air}",
        );
    }
}

#[test]
fn a_block_that_does_not_conduct_leaves_a_diagonal_open_and_an_unsettled_one_cuts_it() {
    for (over, open) in [("glass", true), ("mud", false), ("cobblestone", false)] {
        let over = format!("raw_block mat=minecraft:{over} at=1,1,1");
        let (lower, upper) = if open {
            (
                dust("none", "up", "none", "side"),
                dust("none", "side", "none", "side"),
            )
        } else {
            let cross = dust("side", "side", "side", "side");
            (cross.clone(), cross)
        };
        assert_eq!(
            wired(&[
                "redstone_dust at=1,0,1",
                "raw_block mat=minecraft:cobblestone at=2,0,1",
                "redstone_dust at=2,1,1",
                &over,
            ]),
            [((1, 0, 1), lower), ((2, 1, 1), upper)],
            "{over}",
        );
    }
}

#[test]
fn dust_written_as_a_dot_or_a_cross_or_placed_raw_keeps_its_sides_and_is_still_joined() {
    assert_eq!(
        wired(&[
            "redstone_dust at=1,0,1 connect=none",
            "redstone_dust at=2,0,1",
            "redstone_dust at=1,0,2 connect=all",
            "raw_block mat=minecraft:redstone_wire at=4,0,4",
            "redstone_dust at=4,0,5",
        ]),
        [
            ((1, 0, 1), dust("none", "none", "none", "none")),
            ((1, 0, 2), dust("side", "side", "side", "side")),
            ((2, 0, 1), dust("none", "side", "none", "side")),
            ((4, 0, 4), "minecraft:redstone_wire".to_owned()),
            ((4, 0, 5), dust("side", "none", "side", "none")),
        ],
    );
}

/// The keys the array records the lowering derived for the block at `(x, y, z)`.
fn derived_at(array: &BlockArray, x: u32, y: u32, z: u32) -> Vec<&str> {
    let i = array.dims.index(x, y, z).expect("a cell of the array");
    let slot = usize::from(array.voxels[i].0);
    array
        .derived
        .get(slot)
        .map_or_else(Vec::new, |keys| keys.iter().map(String::as_str).collect())
}

#[test]
fn a_slot_painted_at_cells_that_derived_different_keys_records_only_the_keys_every_cell_derived() {
    // Three panes in a row, their cells in index order, end up one state: the middle one wrote
    // `north=false`, which the two either side of it derived.
    let src = "theme t:\n  slot wall -> @cobblestone\n  slot glass -> @glass_pane\n  \
               slot shut -> @glass_pane[north=false]\n\n\
               struct s size=5x3\n  walls mat_slot=wall height=2\n  \
               window side=front offset=1 y=1 size=1x1 mat_slot=glass\n  \
               window side=front offset=2 y=1 size=1x1 mat_slot=shut\n  \
               window side=front offset=3 y=1 size=1x1 mat_slot=glass\n";
    let out = lowered_with(src, &Rules);
    assert_eq!(out.diagnostics, []);
    let ba = only_structure(&out);
    let pane = "minecraft:glass_pane[east=true,north=false,south=false,west=true]";
    for x in 1..=3 {
        assert_eq!(
            (at(ba, x, 1, 2), derived_at(ba, x, 1, 2)),
            (pane.to_owned(), vec!["east", "south", "west"]),
            "x={x}"
        );
    }
}

/// [`Rules`], with a glass pane the target builds waterlogged when its state leaves it out.
struct WetPanes;

impl TargetRegistry for WetPanes {
    fn lookup(&self, token: &str) -> Option<BlockState> {
        Rules.lookup(token)
    }

    fn known_tokens(&self) -> Vec<String> {
        Rules.known_tokens()
    }

    fn block_ids(&self) -> Option<BlockIdSet<'_>> {
        None
    }

    fn state_domain(&self, state: &BlockState) -> StateDomain {
        Rules.state_domain(state)
    }

    fn joins(&self, state: &BlockState) -> Option<Joins> {
        Rules.joins(state)
    }

    fn waterlogged_by_default(&self, state: &BlockState) -> Option<bool> {
        Some(state.id == "minecraft:glass_pane")
    }
}

#[test]
fn a_derived_state_the_target_builds_waterlogged_is_dried_unless_a_raw_member_painted_it() {
    let out = lowered_with(
        &yard(
            "@cobblestone",
            1,
            "window side=front offset=1 y=1 size=1x1 mat_slot=glass\n  \
             raw_block mat=minecraft:glass_pane at=3,1,2 origin=imported",
        ),
        &WetPanes,
    );
    assert_eq!(out.diagnostics, []);
    let ba = only_structure(&out);
    assert_eq!(
        [
            (at(ba, 1, 1, 2), derived_at(ba, 1, 1, 2)),
            (at(ba, 3, 1, 2), derived_at(ba, 3, 1, 2)),
        ],
        [
            (
                "minecraft:glass_pane[east=true,north=false,south=false,waterlogged=false,\
                 west=true]"
                    .to_owned(),
                vec!["east", "north", "south", "west"],
            ),
            (
                "minecraft:glass_pane[east=true,north=false,south=false,west=true]".to_owned(),
                vec!["east", "north", "south", "west"],
            ),
        ]
    );
}

#[test]
fn the_array_records_the_connection_states_the_lowering_derived_and_none_a_member_wrote() {
    let out = lowered_with(
        &yard(
            "@cobblestone",
            1,
            "window side=front offset=1 y=1 size=1x1 mat_slot=north\n  \
             window side=front offset=3 y=1 size=1x1 mat_slot=glass\n  \
             raw_block mat=minecraft:glass_pane[west=true] at=2,1,1",
        ),
        &Rules,
    );
    assert_eq!(out.diagnostics, []);
    let ba = only_structure(&out);
    assert_eq!(derived_at(ba, 1, 1, 2), ["east", "south", "west"]);
    assert_eq!(derived_at(ba, 3, 1, 2), ["east", "north", "south", "west"]);
    assert_eq!(derived_at(ba, 2, 1, 1), Vec::<&str>::new());

    let out = lowered_with(
        &bench(&[
            "redstone_dust at=1,0,1",
            "redstone_dust at=2,0,1",
            "redstone_dust at=1,0,4 connect=all",
            "redstone_dust at=4,0,4",
        ]),
        &Rules,
    );
    assert_eq!(out.diagnostics, []);
    let ba = only_structure(&out);
    assert_eq!(derived_at(ba, 1, 0, 1), ["east", "north", "south", "west"]);
    // The lone dust derives the cross the other wrote, and one slot holds both.
    assert_eq!(derived_at(ba, 4, 0, 4), Vec::<&str>::new());
    assert_eq!(state_at(ba, 4, 0, 4), state_at(ba, 1, 0, 4));
}

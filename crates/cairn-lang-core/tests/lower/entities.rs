//! An entity member places one entity where its line says, facing the way it says, holding what
//! its keys write; a `trade` joins the villager it names, and a `hologram` is built as the member
//! form its slot binds (`spec/entities` "Two tiers").

use cairn_lang_core::block_array::lower_to_block_array;
use cairn_lang_core::block_array::{
    AbsentEntity, Billboard, BlockEntityData, BlockIdSet, BlockState, Compass, Enchantment, Entity,
    EntityData, Face, InadmissibleId, Item, PaintingLookup, PaintingVariant, Profession, SignText,
    StackCount, StateDomain, TargetRegistry, Trade, VillagerLevel,
};
use cairn_lang_core::{BlockArrayIr, DiagnosticCode, Edition, lower, parse, resolve};

use crate::common::{
    Finding, blocks, findings, lowered, lowered_with, lowered_with_resolver_diagnostics,
    only_structure,
};

const THEME: &str = "theme t:\n  slot wall -> @cobblestone\n\n";

/// A 7x5 struct with a floor and 3-row walls, `members` after them; with no overhang its front
/// wall is `z=4` and its left `x=0`.
fn room(members: &str) -> String {
    format!(
        "{THEME}struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  \
         {members}\n"
    )
}

/// The entities `out` places.
fn placed(out: &BlockArrayIr) -> Vec<Entity> {
    only_structure(out).entities.clone()
}

/// The entities `members` places in [`room`] with no target, which it must place without a
/// finding.
fn place(members: &str) -> Vec<Entity> {
    let src = room(members);
    let out = lowered(&src);
    assert_eq!(findings(&src, &out), Vec::<Finding<'_>>::new(), "{members}");
    placed(&out)
}

fn entity(id: &str, pos: (f64, f64, f64), block_pos: (u32, u32, u32), data: EntityData) -> Entity {
    Entity {
        id: id.to_owned(),
        pos,
        block_pos,
        data,
        nbt: None,
    }
}

fn item(id: &str, count: i64) -> Item {
    Item {
        id: format!("minecraft:{id}"),
        count: StackCount::new(count).expect("a stack's count"),
        enchantment: None,
    }
}

/// A target whose painting table has `kebab` 1x1 and `pointer` 4x4, and `dennis` only at another
/// version; it lacks every display when `bedrock`.
struct Paintings {
    bedrock: bool,
}

impl TargetRegistry for Paintings {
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

    fn painting(&self, variant: &str) -> PaintingLookup {
        let known = |spelling: &str, side| {
            PaintingLookup::Known(PaintingVariant {
                spelling: spelling.to_owned(),
                width: blocks(side),
                height: blocks(side),
            })
        };
        match variant {
            "kebab" => known("Kebab", 1),
            "pointer" => known("Pointer", 4),
            other => PaintingLookup::Unknown {
                registry: "java 1.21".to_owned(),
                known: vec!["kebab".to_owned(), "pointer".to_owned()],
                elsewhere: if other == "dennis" {
                    vec!["26.3".to_owned()]
                } else {
                    Vec::new()
                },
            },
        }
    }

    fn absent_entity(&self, id: &str) -> Option<AbsentEntity> {
        (self.bedrock && id.ends_with("_display")).then(|| AbsentEntity {
            registry: "bedrock 1.21.60".to_owned(),
            declared_by: Edition::Java,
            reason: "Bedrock has no display entity".to_owned(),
        })
    }

    fn inadmissible_id(&self, id: &str) -> Option<InadmissibleId> {
        (!self.bedrock && id != id.to_ascii_lowercase()).then(|| InadmissibleId {
            registry: "java 26.3".to_owned(),
            admitted_by: Edition::Bedrock,
            reason: "a Java identifier holds no upper-case letter".to_owned(),
        })
    }
}

#[test]
fn a_painting_by_a_wall_hangs_in_the_cell_inside_it_facing_away() {
    assert_eq!(
        place("painting at=inside.front offset=2 y=1 variant=kebab"),
        [entity(
            "minecraft:painting",
            (2.5, 1.5, 3.968_75),
            (2, 1, 3),
            EntityData::Painting {
                facing: Compass::North,
                variant: "kebab".to_owned(),
                spelling: None,
                width: blocks(1),
                height: blocks(1),
            },
        )],
    );
}

#[test]
fn a_wide_painting_runs_right_and_up_from_its_anchor_and_hangs_by_the_game_s_cell() {
    let src = format!(
        "{THEME}struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=4\n  \
         painting at=inside.front offset=4 y=1 variant=pointer\n"
    );
    let out = lowered_with(&src, &Paintings { bedrock: false });
    assert_eq!(findings(&src, &out), Vec::<Finding<'_>>::new());
    assert_eq!(
        placed(&out),
        [entity(
            "minecraft:painting",
            (3.0, 3.0, 3.968_75),
            (3, 2, 3),
            EntityData::Painting {
                facing: Compass::North,
                variant: "pointer".to_owned(),
                spelling: Some("Pointer".to_owned()),
                width: blocks(4),
                height: blocks(4),
            },
        )],
    );
}

#[test]
fn a_wide_painting_on_each_wall_runs_to_the_right_as_seen_from_in_front_of_it() {
    let src = format!(
        "{THEME}struct s size=9x9\n  floor mat_slot=wall\n  walls mat_slot=wall height=6\n  \
         painting at=inside.front offset=4 y=1 variant=pointer\n  \
         painting at=inside.left offset=4 y=1 variant=pointer\n  \
         painting at=inside.back offset=4 y=1 variant=pointer\n  \
         painting at=inside.right offset=4 y=1 variant=pointer\n"
    );
    let out = lowered_with(&src, &Paintings { bedrock: false });
    assert_eq!(findings(&src, &out), Vec::<Finding<'_>>::new());
    let pointer = |pos, cell, facing| {
        entity(
            "minecraft:painting",
            pos,
            cell,
            EntityData::Painting {
                facing,
                variant: "pointer".to_owned(),
                spelling: Some("Pointer".to_owned()),
                width: blocks(4),
                height: blocks(4),
            },
        )
    };
    // Each runs from its anchor, offset 4 along its wall, to the viewer's right: west on the front
    // wall, north on the left, east on the back and south on the right; its point is its middle.
    assert_eq!(
        placed(&out),
        [
            pointer((6.0, 3.0, 1.031_25), (5, 2, 1), Compass::South),
            pointer((1.031_25, 3.0, 3.0), (1, 2, 3), Compass::East),
            pointer((7.968_75, 3.0, 6.0), (7, 2, 5), Compass::West),
            pointer((3.0, 3.0, 7.968_75), (3, 2, 7), Compass::North),
        ],
    );
}

#[test]
fn an_entity_moves_with_the_cells_of_its_level_and_of_an_overhang() {
    let kebab = |pos, cell| {
        entity(
            "minecraft:painting",
            pos,
            cell,
            EntityData::Painting {
                facing: Compass::North,
                variant: "kebab".to_owned(),
                spelling: Some("Kebab".to_owned()),
                width: blocks(1),
                height: blocks(1),
            },
        )
    };
    let stand = |pos, cell| {
        entity(
            "minecraft:armor_stand",
            pos,
            cell,
            EntityData::ArmorStand {
                facing: Compass::South,
            },
        )
    };
    let members = |indent| {
        format!("armor_stand at=2,1,2\n{indent}painting at=inside.front offset=2 y=1 variant=kebab")
    };
    let src = format!(
        "{THEME}struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=7\n  \
         level id=up y=3\n    {}\n",
        members("    ")
    );
    let out = lowered_with(&src, &Paintings { bedrock: false });
    assert_eq!(findings(&src, &out), Vec::<Finding<'_>>::new());
    assert_eq!(
        placed(&out),
        [
            stand((2.5, 4.0, 2.5), (2, 4, 2)),
            kebab((2.5, 4.5, 3.968_75), (2, 4, 3)),
        ],
    );
    let src = format!(
        "{THEME}struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  \
         roof kind=flat mat_slot=wall overhang=1\n  {}\n",
        members("  ")
    );
    let out = lowered_with(&src, &Paintings { bedrock: false });
    assert_eq!(findings(&src, &out), Vec::<Finding<'_>>::new());
    assert_eq!(
        placed(&out),
        [
            stand((3.5, 1.0, 3.5), (3, 1, 3)),
            kebab((3.5, 1.5, 4.968_75), (3, 1, 4)),
        ],
    );
}

#[test]
fn a_painting_variant_the_target_lacks_is_refused_with_what_it_has() {
    let src = room(
        "painting at=inside.front offset=2 y=1 variant=kebabs\n  \
         painting at=inside.back offset=3 y=1 variant=dennis",
    );
    let out = lowered_with(&src, &Paintings { bedrock: false });
    assert_eq!(
        findings(&src, &out),
        [
            (
                DiagnosticCode::InvalidMember,
                "painting at=inside.front offset=2 y=1 variant=kebabs",
                "painting `variant=kebabs` is no painting `java 1.21` has",
                vec![
                    "did you mean `variant=kebab`?",
                    "`java 1.21` has the paintings kebab, pointer",
                ],
            ),
            (
                DiagnosticCode::InvalidMember,
                "painting at=inside.back offset=3 y=1 variant=dennis",
                "painting `variant=dennis` is no painting `java 1.21` has",
                vec![
                    "`dennis` is a painting of 26.3: pass a `--target` that has it, or pick another"
                ],
            ),
        ],
    );
    assert_eq!(placed(&out), []);
}

#[test]
fn an_item_frame_hangs_on_a_wall_or_on_the_face_its_facing_turns_from() {
    assert_eq!(
        place(
            "item_frame at=inside.back offset=3 y=2 item=diamond\n  \
             item_frame at=2,1,2 facing=up glowing=true"
        ),
        [
            entity(
                "minecraft:glow_item_frame",
                (2.5, 1.031_25, 2.5),
                (2, 1, 2),
                EntityData::ItemFrame {
                    facing: Face::Up,
                    item: None
                },
            ),
            entity(
                "minecraft:item_frame",
                (3.5, 2.5, 1.031_25),
                (3, 2, 1),
                EntityData::ItemFrame {
                    facing: Face::South,
                    item: Some(item("diamond", 1)),
                },
            ),
        ],
    );
}

#[test]
fn a_hanging_entity_at_a_triple_needs_a_facing_and_one_by_a_wall_takes_none() {
    let src = room(
        "item_frame at=2,1,2\n  \
         painting at=inside.front offset=2 y=1 facing=south variant=kebab",
    );
    let out = lowered(&src);
    assert_eq!(
        findings(&src, &out),
        [
            (
                DiagnosticCode::InvalidMember,
                "item_frame at=2,1,2",
                "item_frame at a coordinate triple has no `facing=`, so nothing says which block \
                 it hangs on",
                vec![
                    "write `facing=` with the way it faces, one of north, south, east, west, up, \
                     down: it hangs on the block behind it"
                ],
            ),
            (
                DiagnosticCode::InvalidMember,
                "painting at=inside.front offset=2 y=1 facing=south variant=kebab",
                "painting `facing=south` by a wall: it hangs on the wall and faces away from it, \
                 so `facing=` has nothing to choose",
                vec!["drop `facing=`, or place it at a coordinate triple, which takes one"],
            ),
        ],
    );
    assert_eq!(placed(&out), []);
}

/// The text each note of each finding of `out` points at, for the notes that point at a line.
fn noted_lines<'a>(src: &'a str, out: &BlockArrayIr) -> Vec<Vec<&'a str>> {
    out.diagnostics
        .iter()
        .map(|d| {
            d.notes
                .iter()
                .filter_map(|note| note.span.clone())
                .map(|span| &src[span])
                .collect()
        })
        .collect()
}

/// Each entity `out` places, as its id and cell.
fn cells(out: &BlockArrayIr) -> Vec<(String, (u32, u32, u32))> {
    placed(out)
        .into_iter()
        .map(|entity| (entity.id, entity.block_pos))
        .collect()
}

#[test]
fn a_bedrock_frame_in_a_cell_a_block_holds_is_refused_with_the_line_that_built_it() {
    let src = room(
        "fill mat_slot=wall from=2,1,2 to=2,1,2\n  \
         item_frame id=f at=2,1,2 facing=up item=diamond",
    );
    let bedrock = lowered_for(&src, Edition::Bedrock);
    assert_eq!(
        findings(&src, &bedrock),
        [(
            DiagnosticCode::FrameCellTaken,
            "item_frame id=f at=2,1,2 facing=up item=diamond",
            "`item_frame` hangs `minecraft:item_frame` at 2,1,2, a cell that holds \
             `minecraft:cobblestone`, and Bedrock builds an item frame as a block of its cell",
            vec![
                "`fill` builds `minecraft:cobblestone` at 2,1,2",
                "on Bedrock, an item frame hangs only in a cell that holds air and no other frame",
                "move the frame, or the block, to a cell of its own",
            ],
        )],
    );
    assert_eq!(
        noted_lines(&src, &bedrock),
        [["fill mat_slot=wall from=2,1,2 to=2,1,2"]]
    );
    assert_eq!(placed(&bedrock), []);

    let java = lowered_for(&src, Edition::Java);
    assert_eq!(findings(&src, &java), Vec::<Finding<'_>>::new());
    assert_eq!(
        cells(&java),
        [("minecraft:item_frame".to_owned(), (2, 1, 2))]
    );
}

#[test]
fn a_bedrock_frame_in_a_cell_an_earlier_line_hangs_a_frame_in_is_refused_and_that_one_kept() {
    let src = room(
        "item_frame id=a at=2,1,2 facing=up\n  \
         item_frame id=b at=2,1,2 facing=north glowing=true",
    );
    let bedrock = lowered_for(&src, Edition::Bedrock);
    assert_eq!(
        findings(&src, &bedrock),
        [(
            DiagnosticCode::FrameCellTaken,
            "item_frame id=b at=2,1,2 facing=north glowing=true",
            "`item_frame` hangs `minecraft:glow_item_frame` at 2,1,2, a cell another frame hangs \
             in, and Bedrock builds an item frame as a block of its cell",
            vec![
                "`item_frame` hangs `minecraft:item_frame` at 2,1,2 first",
                "on Bedrock, an item frame hangs only in a cell that holds air and no other frame",
                "move one of the two frames to a cell of its own",
            ],
        )],
    );
    assert_eq!(
        noted_lines(&src, &bedrock),
        [["item_frame id=a at=2,1,2 facing=up"]]
    );
    assert_eq!(
        cells(&bedrock),
        [("minecraft:item_frame".to_owned(), (2, 1, 2))]
    );

    let java = lowered_for(&src, Edition::Java);
    assert_eq!(findings(&src, &java), Vec::<Finding<'_>>::new());
    assert_eq!(
        cells(&java),
        [
            ("minecraft:item_frame".to_owned(), (2, 1, 2)),
            ("minecraft:glow_item_frame".to_owned(), (2, 1, 2)),
        ],
    );
}

#[test]
fn a_bedrock_frame_in_a_cell_a_later_line_builds_a_block_in_is_refused_with_that_line() {
    let src = room(
        "item_frame id=f at=2,1,2 facing=up\n  \
         fill mat_slot=wall from=2,1,2 to=2,1,2",
    );
    let bedrock = lowered_for(&src, Edition::Bedrock);
    assert_eq!(
        findings(&src, &bedrock),
        [(
            DiagnosticCode::FrameCellTaken,
            "item_frame id=f at=2,1,2 facing=up",
            "`item_frame` hangs `minecraft:item_frame` at 2,1,2, a cell that holds \
             `minecraft:cobblestone`, and Bedrock builds an item frame as a block of its cell",
            vec![
                "`fill` builds `minecraft:cobblestone` at 2,1,2",
                "on Bedrock, an item frame hangs only in a cell that holds air and no other frame",
                "move the frame, or the block, to a cell of its own",
            ],
        )],
    );
    assert_eq!(
        noted_lines(&src, &bedrock),
        [["fill mat_slot=wall from=2,1,2 to=2,1,2"]]
    );
    assert_eq!(placed(&bedrock), []);
}

#[test]
fn a_refused_bedrock_frame_names_its_cell_as_its_line_wrote_it_under_an_overhang() {
    let src = format!(
        "{THEME}struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  \
         roof kind=flat mat_slot=wall overhang=2\n  \
         fill mat_slot=wall from=2,1,2 to=2,1,2\n  \
         item_frame id=f at=2,1,2 facing=up\n"
    );
    let bedrock = lowered_for(&src, Edition::Bedrock);
    assert_eq!(
        findings(&src, &bedrock),
        [(
            DiagnosticCode::FrameCellTaken,
            "item_frame id=f at=2,1,2 facing=up",
            "`item_frame` hangs `minecraft:item_frame` at 2,1,2, a cell that holds \
             `minecraft:cobblestone`, and Bedrock builds an item frame as a block of its cell",
            vec![
                "`fill` builds `minecraft:cobblestone` at 2,1,2",
                "on Bedrock, an item frame hangs only in a cell that holds air and no other frame",
                "move the frame, or the block, to a cell of its own",
            ],
        )],
    );
    assert_eq!(placed(&bedrock), []);
}

#[test]
fn every_later_bedrock_frame_in_a_frame_s_cell_is_refused_with_the_frame_kept_there() {
    let src = room(
        "item_frame id=a at=2,1,2 facing=up\n  \
         item_frame id=b at=2,1,2 facing=north\n  \
         item_frame id=c at=2,1,2 facing=south",
    );
    let bedrock = lowered_for(&src, Edition::Bedrock);
    let refused = |line| {
        (
            DiagnosticCode::FrameCellTaken,
            line,
            "`item_frame` hangs `minecraft:item_frame` at 2,1,2, a cell another frame hangs in, \
             and Bedrock builds an item frame as a block of its cell",
            vec![
                "`item_frame` hangs `minecraft:item_frame` at 2,1,2 first",
                "on Bedrock, an item frame hangs only in a cell that holds air and no other frame",
                "move one of the two frames to a cell of its own",
            ],
        )
    };
    assert_eq!(
        findings(&src, &bedrock),
        [
            refused("item_frame id=b at=2,1,2 facing=north"),
            refused("item_frame id=c at=2,1,2 facing=south"),
        ],
    );
    assert_eq!(
        noted_lines(&src, &bedrock),
        [
            ["item_frame id=a at=2,1,2 facing=up"],
            ["item_frame id=a at=2,1,2 facing=up"],
        ],
    );
    assert_eq!(
        cells(&bedrock),
        [("minecraft:item_frame".to_owned(), (2, 1, 2))]
    );
}

#[test]
fn an_unread_argument_of_a_refused_bedrock_frame_says_the_frame_is_not_built() {
    let src = room(
        "fill mat_slot=wall from=2,1,2 to=2,1,2\n  \
         item_frame id=f at=2,1,2 facing=up item=4",
    );
    let ignored = |note| {
        (
            DiagnosticCode::IgnoredArgument,
            "4",
            "`item=` must be an id in lower case, such as `diamond` or `minecraft:diamond`, not \
             integer `4`; the value was ignored",
            vec![note],
        )
    };
    let bedrock = lowered_for(&src, Edition::Bedrock);
    let bedrock = findings(&src, &bedrock);
    assert_eq!(
        bedrock.iter().map(|finding| finding.0).collect::<Vec<_>>(),
        [
            DiagnosticCode::FrameCellTaken,
            DiagnosticCode::IgnoredArgument
        ],
    );
    assert_eq!(
        bedrock[1],
        ignored("this entity is not built either way — see the finding on the same line"),
    );
    assert_eq!(
        findings(&src, &lowered_for(&src, Edition::Java)),
        [ignored("the frame is hung empty")],
    );
}

#[test]
fn a_bedrock_frame_hangs_in_the_air_cell_beside_the_block_it_hangs_on() {
    let src = room(
        "fill mat_slot=wall from=2,1,2 to=2,1,2\n  \
         item_frame id=f at=2,2,2 facing=up\n  \
         item_frame id=g at=2,1,3 facing=south",
    );
    let bedrock = lowered_for(&src, Edition::Bedrock);
    assert_eq!(findings(&src, &bedrock), Vec::<Finding<'_>>::new());
    assert_eq!(
        cells(&bedrock),
        [
            ("minecraft:item_frame".to_owned(), (2, 1, 3)),
            ("minecraft:item_frame".to_owned(), (2, 2, 2)),
        ],
    );
}

#[test]
fn a_standing_entity_stands_on_its_cell_s_floor_facing_south_unless_told() {
    assert_eq!(
        place("armor_stand at=3,1,2 facing=east\n  armor_stand at=1,1,1"),
        [
            entity(
                "minecraft:armor_stand",
                (1.5, 1.0, 1.5),
                (1, 1, 1),
                EntityData::ArmorStand {
                    facing: Compass::South
                },
            ),
            entity(
                "minecraft:armor_stand",
                (3.5, 1.0, 2.5),
                (3, 1, 2),
                EntityData::ArmorStand {
                    facing: Compass::East
                },
            ),
        ],
    );
}

#[test]
fn an_ignored_facing_says_a_standing_entity_faces_away_from_its_wall_or_south() {
    let src =
        room("armor_stand at=inside.front offset=2 y=1 facing=5\n  armor_stand at=4,1,2 facing=5");
    let out = lowered(&src);
    let ignored = |note| {
        (
            DiagnosticCode::IgnoredArgument,
            "5",
            "`facing=` must be a face such as `north`, at a coordinate triple (by a wall the \
             entity takes none), not integer `5`; the value was ignored",
            vec![note],
        )
    };
    assert_eq!(
        findings(&src, &out),
        [
            ignored("it faces away from the wall it stands by"),
            ignored("it faces south"),
        ],
    );
    let facings: Vec<Face> = placed(&out).iter().map(Entity::facing).collect();
    assert_eq!(facings, [Face::South, Face::North]);
}

#[test]
fn a_villager_offers_the_trades_that_name_it_in_the_order_written() {
    assert_eq!(
        place(
            "villager id=lib at=2,1,2 profession=librarian level=expert\n  \
             trade villager=lib buy=emerald count=24 sell=enchanted_book enchant=mending \
             enchant_level=1\n  \
             trade villager=lib buy=book sell=emerald sell_count=2"
        ),
        [entity(
            "minecraft:villager",
            (2.5, 1.0, 2.5),
            (2, 1, 2),
            EntityData::Villager {
                facing: Compass::South,
                profession: Profession::Librarian,
                level: VillagerLevel::Expert,
                trades: vec![
                    Trade {
                        buy: item("emerald", 24),
                        sell: Item {
                            enchantment: Some(Enchantment {
                                id: "minecraft:mending".to_owned(),
                                level: 1,
                            }),
                            ..item("enchanted_book", 1)
                        },
                    },
                    Trade {
                        buy: item("book", 1),
                        sell: item("emerald", 2),
                    },
                ],
            },
        )],
    );
}

#[test]
fn trades_join_the_villager_each_names_among_a_body_s_villagers() {
    let trade = |buy, buy_count, sell, sell_count| Trade {
        buy: item(buy, buy_count),
        sell: item(sell, sell_count),
    };
    assert_eq!(
        place(
            "villager id=farmer at=2,1,2\n  villager id=mason at=4,1,2 profession=mason\n  \
             trade villager=mason buy=clay_ball sell=emerald\n  \
             trade villager=farmer buy=wheat count=20 sell=emerald\n  \
             trade villager=mason buy=emerald sell=bricks sell_count=10"
        ),
        [
            entity(
                "minecraft:villager",
                (2.5, 1.0, 2.5),
                (2, 1, 2),
                EntityData::Villager {
                    facing: Compass::South,
                    profession: Profession::None,
                    level: VillagerLevel::Novice,
                    trades: vec![trade("wheat", 20, "emerald", 1)],
                },
            ),
            entity(
                "minecraft:villager",
                (4.5, 1.0, 2.5),
                (4, 1, 2),
                EntityData::Villager {
                    facing: Compass::South,
                    profession: Profession::Mason,
                    level: VillagerLevel::Novice,
                    trades: vec![
                        trade("clay_ball", 1, "emerald", 1),
                        trade("emerald", 1, "bricks", 10),
                    ],
                },
            ),
        ],
    );
}

#[test]
fn a_profession_or_level_the_villager_does_not_take_is_refused_with_the_words_it_takes() {
    const PROFESSIONS: &str = "`profession=` takes none, armorer, butcher, cartographer, cleric, \
                               farmer, fisherman, fletcher, leatherworker, librarian, mason, \
                               nitwit, shepherd, toolsmith, weaponsmith";
    const LEVELS: &str = "`level=` takes novice, apprentice, journeyman, expert, master";
    let src = room(
        "villager at=1,1,1 profession=librarin\n  villager at=2,1,1 profession=5\n  \
         villager at=3,1,1 level=grandmaster\n  villager at=4,1,1 level=6",
    );
    let out = lowered(&src);
    assert_eq!(
        findings(&src, &out),
        [
            (
                DiagnosticCode::InvalidMember,
                "villager at=1,1,1 profession=librarin",
                "unknown villager `profession=librarin`",
                vec![PROFESSIONS, "did you mean `profession=librarian`?"],
            ),
            (
                DiagnosticCode::InvalidMember,
                "villager at=2,1,1 profession=5",
                "villager `profession=` must be a word, not integer `5`",
                vec![PROFESSIONS],
            ),
            (
                DiagnosticCode::InvalidMember,
                "villager at=3,1,1 level=grandmaster",
                "unknown villager `level=grandmaster`",
                vec![LEVELS],
            ),
            (
                DiagnosticCode::InvalidMember,
                "villager at=4,1,1 level=6",
                "villager `level=` must be a word, not integer `6`",
                vec![LEVELS],
            ),
        ],
    );
    assert_eq!(placed(&out), []);
}

#[test]
fn a_trade_count_outside_a_stack_or_of_another_kind_is_ignored_for_one() {
    let src = room(
        "villager id=lib at=2,1,2\n  \
         trade villager=lib buy=book count=0 sell=emerald sell_count=65\n  \
         trade villager=lib buy=book count=book sell=emerald sell_count=1.5",
    );
    let out = lowered(&src);
    let ignored = |value, key, kind, note| {
        (
            DiagnosticCode::IgnoredArgument,
            value,
            format!(
                "`{key}=` must be a whole number from 1 to 64, not {kind} `{value}`; the value was \
                 ignored"
            ),
            vec![note],
        )
    };
    let found: Vec<_> = findings(&src, &out)
        .into_iter()
        .map(|(code, at, message, notes)| (code, at, message.to_owned(), notes))
        .collect();
    assert_eq!(
        found,
        [
            ignored("0", "count", "integer", "the trade buys one"),
            ignored("65", "sell_count", "integer", "the trade sells one"),
            ignored("book", "count", "identifier", "the trade buys one"),
            ignored("1.5", "sell_count", "decimal", "the trade sells one"),
        ],
    );
    let one_for_one = Trade {
        buy: item("book", 1),
        sell: item("emerald", 1),
    };
    assert_eq!(
        placed(&out),
        [entity(
            "minecraft:villager",
            (2.5, 1.0, 2.5),
            (2, 1, 2),
            EntityData::Villager {
                facing: Compass::South,
                profession: Profession::None,
                level: VillagerLevel::Novice,
                trades: vec![one_for_one.clone(), one_for_one],
            },
        )],
    );
}

#[test]
fn a_trade_no_villager_offers_is_refused() {
    let src = room("villager id=lib at=2,1,2\n  trade villager=libr buy=book sell=emerald");
    let out = lowered(&src);
    assert_eq!(
        findings(&src, &out),
        [(
            DiagnosticCode::InvalidMember,
            "trade villager=libr buy=book sell=emerald",
            "trade `villager=libr`: no villager of this body has `id=libr`",
            vec![
                "did you mean `villager=lib`?",
                "this body's villagers are lib",
            ],
        )],
    );
}

#[test]
fn a_trade_in_a_body_with_no_villager_or_none_with_an_id_says_which_to_write() {
    for (members, note) in [
        (
            "trade villager=lib buy=book sell=emerald",
            "this body places no villager: write a `villager id=lib` line in it",
        ),
        (
            "villager at=2,1,2\n  trade villager=lib buy=book sell=emerald",
            "no villager of this body has an `id=`: give the one that trades `id=lib`",
        ),
    ] {
        let src = room(members);
        let out = lowered(&src);
        assert_eq!(
            findings(&src, &out),
            [(
                DiagnosticCode::InvalidMember,
                "trade villager=lib buy=book sell=emerald",
                "trade `villager=lib`: no villager of this body has `id=lib`",
                vec![note],
            )],
            "{members}",
        );
    }
}

/// `src` lowered for `edition`'s build with no target.
fn lowered_for(src: &str, edition: Edition) -> BlockArrayIr {
    let ir = lower(&parse(src).expect("parses"));
    lower_to_block_array(&ir, &resolve(&ir, Some(edition)), None)
}

/// A librarian expert at `2,1,2` holding `nbt`, who offers a book for an emerald.
fn librarian(nbt: &str) -> Entity {
    Entity {
        nbt: Some(nbt.to_owned()),
        ..entity(
            "minecraft:villager",
            (2.5, 1.0, 2.5),
            (2, 1, 2),
            EntityData::Villager {
                facing: Compass::South,
                profession: Profession::Librarian,
                level: VillagerLevel::Expert,
                trades: vec![Trade {
                    buy: item("book", 1),
                    sell: item("emerald", 1),
                }],
            },
        )
    }
}

#[test]
fn a_trade_of_a_villager_the_other_edition_s_guard_holds_is_dropped_with_it() {
    let src = room(
        "@edition java\n    villager id=lib at=2,1,2 profession=librarian level=expert \
         nbt={NoAI:1b}\n  trade villager=lib buy=book sell=emerald",
    );
    let java = lowered_for(&src, Edition::Java);
    assert_eq!(findings(&src, &java), Vec::<Finding<'_>>::new());
    assert_eq!(placed(&java), [librarian("{NoAI:1b}")]);
    let bedrock = lowered_for(&src, Edition::Bedrock);
    assert_eq!(findings(&src, &bedrock), Vec::<Finding<'_>>::new());
    assert_eq!(placed(&bedrock), []);
}

#[test]
fn a_trade_is_kept_by_each_edition_whose_guard_holds_a_villager_of_its_id() {
    let src = room(
        "@edition java\n    villager id=lib at=2,1,2 profession=librarian level=expert \
         nbt={NoAI:1b}\n  @edition bedrock\n    villager id=lib at=2,1,2 profession=librarian \
         level=expert nbt={Persistent:1b}\n  trade villager=lib buy=book sell=emerald",
    );
    for (edition, nbt) in [
        (Edition::Java, "{NoAI:1b}"),
        (Edition::Bedrock, "{Persistent:1b}"),
    ] {
        let out = lowered_for(&src, edition);
        assert_eq!(
            findings(&src, &out),
            Vec::<Finding<'_>>::new(),
            "{edition:?}"
        );
        assert_eq!(placed(&out), [librarian(nbt)], "{edition:?}");
    }
}

#[test]
fn an_id_of_the_minecraft_namespace_in_upper_case_is_no_id() {
    let src = room(
        "spawn at=1,1,1 type=Cat\n  spawn at=2,1,1 type=minecraft:Text_Display\n  \
         spawn at=3,1,1 type=Minecraft:cat\n  item_display at=4,1,1 item=Diamond\n  \
         villager id=v at=5,1,1\n  trade villager=v buy=Emerald sell=book\n  \
         trade villager=v buy=emerald sell=book enchant=Mending\n  \
         item_frame at=inside.front offset=2 y=1 item=Diamond",
    );
    let refused = |at, said, fix| (DiagnosticCode::InvalidMember, at, said, vec![fix]);
    let ignored = |at, said, fix, kept| {
        let notes = vec![fix, kept];
        (DiagnosticCode::IgnoredArgument, at, said, notes)
    };
    let out = lowered(&src);
    assert_eq!(
        findings(&src, &out),
        [
            refused(
                "spawn at=1,1,1 type=Cat",
                "spawn `type=` must be an entity id in lower case, not identifier `Cat`",
                "did you mean `type=cat`?",
            ),
            refused(
                "spawn at=2,1,1 type=minecraft:Text_Display",
                "spawn `type=` must be an entity id in lower case, not block id \
                 `minecraft:Text_Display`",
                "did you mean `type=minecraft:text_display`?",
            ),
            refused(
                "spawn at=3,1,1 type=Minecraft:cat",
                "spawn `type=` must be an entity id in lower case, not block id `Minecraft:cat`",
                "did you mean `type=minecraft:cat`?",
            ),
            refused(
                "item_display at=4,1,1 item=Diamond",
                "item_display `item=` must be an id in lower case, such as `diamond` or \
                 `minecraft:diamond`, not identifier `Diamond`",
                "did you mean `item=diamond`?",
            ),
            refused(
                "trade villager=v buy=Emerald sell=book",
                "trade `buy=` must be an id in lower case, such as `diamond` or \
                 `minecraft:diamond`, not identifier `Emerald`",
                "did you mean `buy=emerald`?",
            ),
            ignored(
                "Mending",
                "`enchant=` must be an id in lower case, such as `diamond` or \
                 `minecraft:diamond`, not identifier `Mending`; the value was ignored",
                "did you mean `enchant=mending`?",
                "the item it sells carries no enchantment",
            ),
            ignored(
                "Diamond",
                "`item=` must be an id in lower case, such as `diamond` or `minecraft:diamond`, \
                 not identifier `Diamond`; the value was ignored",
                "did you mean `item=diamond`?",
                "the frame is hung empty",
            ),
        ],
    );
    assert_eq!(
        cells(&out),
        [
            ("minecraft:villager".to_owned(), (5, 1, 1)),
            ("minecraft:item_frame".to_owned(), (2, 1, 3)),
        ],
    );
}

#[test]
fn an_id_of_another_namespace_in_upper_case_is_one_where_the_edition_admits_it() {
    let src = room(
        "spawn at=1,1,1 type=mymod:Golem\n  villager id=v at=5,1,1\n  \
         trade villager=v buy=mymod:Orb sell=book\n  \
         trade villager=v buy=emerald sell=book enchant=mymod:Glow\n  \
         item_frame at=inside.front offset=2 y=1 item=mymod:Orb",
    );
    let bedrock = lowered_with(&src, &Paintings { bedrock: true });
    assert_eq!(findings(&src, &bedrock), Vec::<Finding<'_>>::new());
    assert_eq!(cells(&bedrock)[0], ("mymod:Golem".to_owned(), (1, 1, 1)));

    let rule = "a Java identifier holds no upper-case letter";
    let guard = "hold the line under `@edition bedrock`, so that only Bedrock's build reads it";
    let java = lowered_with(&src, &Paintings { bedrock: false });
    assert_eq!(
        findings(&src, &java),
        [
            (
                DiagnosticCode::InvalidMember,
                "spawn at=1,1,1 type=mymod:Golem",
                "spawn `type=` must be an id `java 26.3` can have, not block id `mymod:Golem`",
                vec![rule, guard],
            ),
            (
                DiagnosticCode::InvalidMember,
                "trade villager=v buy=mymod:Orb sell=book",
                "trade `buy=` must be an id `java 26.3` can have, not block id `mymod:Orb`",
                vec![rule, guard],
            ),
            (
                DiagnosticCode::IgnoredArgument,
                "mymod:Glow",
                "`enchant=` must be an id `java 26.3` can have, not block id `mymod:Glow`; the \
                 value was ignored",
                vec![rule, guard, "the item it sells carries no enchantment"],
            ),
            (
                DiagnosticCode::IgnoredArgument,
                "mymod:Orb",
                "`item=` must be an id `java 26.3` can have, not block id `mymod:Orb`; the value \
                 was ignored",
                vec![rule, guard, "the frame is hung empty"],
            ),
        ],
    );
    assert_eq!(
        cells(&java),
        [
            ("minecraft:villager".to_owned(), (5, 1, 1)),
            ("minecraft:item_frame".to_owned(), (2, 1, 3)),
        ],
    );
}

#[test]
fn a_line_refused_for_an_id_only_the_other_edition_admits_is_moved_where_a_guard_holds_it() {
    let src = room(
        "@edition java\n    spawn at=1,1,1 type=mymod:Golem\n  \
         item_display at=4,1,1 item=mymod:Orb",
    );
    let out = lowered_as(&src, Edition::Java);
    let rule = "a Java identifier holds no upper-case letter";
    assert_eq!(
        findings(&src, &out),
        [
            (
                DiagnosticCode::InvalidMember,
                "spawn at=1,1,1 type=mymod:Golem",
                "spawn `type=` must be an id `java 26.3` can have, not block id `mymod:Golem`",
                vec![
                    rule,
                    "move the line from under `@edition java` to under `@edition bedrock`, so \
                     that only Bedrock's build reads it",
                ],
            ),
            (
                DiagnosticCode::InvalidMember,
                "item_display at=4,1,1 item=mymod:Orb",
                "item_display `item=` must be an id `java 26.3` can have, not block id `mymod:Orb`",
                vec![
                    rule,
                    "write `item=` with the item's id, such as `item=diamond_sword`",
                ],
            ),
        ],
    );
}

#[test]
fn an_item_display_that_names_no_item_is_refused() {
    let src = room("item_display at=2,1,2\n  item_display at=3,1,2 item=\"sword\" scale=2");
    let out = lowered(&src);
    let fix = "write `item=` with the item's id, such as `item=diamond_sword`";
    assert_eq!(
        findings(&src, &out),
        [
            (
                DiagnosticCode::InvalidMember,
                "item_display at=2,1,2",
                "item_display has no `item=`, so nothing says what it shows",
                vec![fix],
            ),
            (
                DiagnosticCode::InvalidMember,
                "item_display at=3,1,2 item=\"sword\" scale=2",
                "item_display `item=` must be an id in lower case, such as `diamond` or \
                 `minecraft:diamond`, not string `\"sword\"`",
                vec![fix],
            ),
        ],
    );
    assert_eq!(placed(&out), []);
}

/// The entities in cell order: by row, then z, then x.
#[test]
fn a_display_stands_on_its_cell_s_floor_showing_what_its_keys_name() {
    assert_eq!(
        place(
            "text_display at=3,2,2 text=[\"Inn\", \"rooms\"] billboard=center scale=1.5\n  \
             block_display at=1,1,1 mat_slot=wall scale=0.5\n  \
             item_display at=5,1,3 item=diamond_sword facing=west"
        ),
        [
            entity(
                "minecraft:block_display",
                (1.5, 1.0, 1.5),
                (1, 1, 1),
                EntityData::BlockDisplay {
                    facing: Compass::South,
                    block: BlockState::bare("minecraft:cobblestone"),
                    scale: 0.5,
                },
            ),
            entity(
                "minecraft:item_display",
                (5.5, 1.0, 3.5),
                (5, 1, 3),
                EntityData::ItemDisplay {
                    facing: Compass::West,
                    item: item("diamond_sword", 1),
                    scale: 1.0,
                },
            ),
            entity(
                "minecraft:text_display",
                (3.5, 2.0, 2.5),
                (3, 2, 2),
                EntityData::TextDisplay {
                    facing: Compass::South,
                    lines: vec!["Inn".to_owned(), "rooms".to_owned()],
                    billboard: Billboard::Center,
                    scale: 1.5,
                },
            ),
        ],
    );
}

#[test]
fn a_scale_the_saved_float_does_not_hold_above_zero_is_ignored() {
    let big = format!("{}.0", "9".repeat(42));
    let tiny = format!("0.{}1", "0".repeat(47));
    let lines = [
        "block_display at=1,1,1 mat_slot=wall scale=0".to_owned(),
        format!("block_display at=3,1,1 mat_slot=wall scale={big}"),
        format!("block_display at=4,1,1 mat_slot=wall scale={tiny}"),
    ];
    let src = room(&lines.join("\n  "));
    let out = lowered(&src);
    let ignored = |value: &str, kind: &str| {
        (
            DiagnosticCode::IgnoredArgument,
            value.to_owned(),
            format!(
                "`scale=` must be a number above 0 that a float holds, such as `1.5`, not {kind} \
                 `{value}`; the value was ignored"
            ),
            vec!["the display is scale 1"],
        )
    };
    let found: Vec<_> = findings(&src, &out)
        .into_iter()
        .map(|(code, at, message, notes)| (code, at.to_owned(), message.to_owned(), notes))
        .collect();
    assert_eq!(
        found,
        [
            ignored("0", "integer"),
            ignored(&big, "decimal"),
            ignored(&tiny, "decimal"),
        ],
    );
    let scales: Vec<_> = placed(&out)
        .into_iter()
        .map(|entity| match entity.data {
            EntityData::BlockDisplay { scale, .. } => scale,
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(scales, [1.0; 3]);
}

#[test]
fn a_billboard_the_display_does_not_take_is_ignored_for_a_fixed_one() {
    let src = room(
        "text_display at=3,1,2 text=\"Inn\" billboard=diagonal\n  \
         text_display at=4,1,2 text=\"Inn\" billboard=3",
    );
    let out = lowered(&src);
    let ignored = |value, kind| {
        (
            DiagnosticCode::IgnoredArgument,
            value,
            format!(
                "`billboard=` must be one of `fixed`, `vertical`, `horizontal` and `center`, not \
                 {kind} `{value}`; the value was ignored"
            ),
            vec!["the display is fixed"],
        )
    };
    let found: Vec<_> = findings(&src, &out)
        .into_iter()
        .map(|(code, at, message, notes)| (code, at, message.to_owned(), notes))
        .collect();
    assert_eq!(
        found,
        [ignored("diagonal", "identifier"), ignored("3", "integer")],
    );
    let billboards: Vec<_> = placed(&out)
        .into_iter()
        .map(|entity| match entity.data {
            EntityData::TextDisplay { billboard, .. } => billboard,
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(billboards, [Billboard::Fixed; 2]);
}

#[test]
fn a_display_the_target_s_edition_lacks_is_refused_with_what_to_write() {
    let src = room("text_display at=3,2,2 text=\"Inn\"");
    let out = lowered_with(&src, &Paintings { bedrock: true });
    assert_eq!(
        findings(&src, &out),
        [(
            DiagnosticCode::ParityUnsupported,
            "text_display at=3,2,2 text=\"Inn\"",
            "`minecraft:text_display` is an entity only Java has, so `bedrock 1.21.60` cannot \
             build it",
            vec![
                "Bedrock has no display entity",
                "the semantic layer is edition-neutral: write floating text as a `hologram` whose \
                 slot a `theme NAME_java` binds to `text_display` and a `theme NAME_bedrock` to \
                 `sign`, or place a block or an `item_frame`, which both editions have",
            ],
        )],
    );
    assert_eq!(placed(&out), []);
}

#[test]
fn a_spawn_of_an_entity_the_target_s_edition_lacks_is_refused_with_the_guard_that_holds_it() {
    let src = room(
        "spawn type=text_display at=3,2,2\n  \
         spawn type=minecraft:item_display at=4,1,2\n  \
         spawn type=cat at=2,1,2",
    );
    let out = lowered_with(&src, &Paintings { bedrock: true });
    let refused = |line, id| {
        (
            DiagnosticCode::ParityUnsupported,
            line,
            format!("`{id}` is an entity only Java has, so `bedrock 1.21.60` cannot build it"),
            vec![
                "Bedrock has no display entity",
                "the semantic layer is edition-neutral: write floating text as a `hologram` whose \
                 slot a `theme NAME_java` binds to `text_display` and a `theme NAME_bedrock` to \
                 `sign`, or place a block or an `item_frame`, which both editions have",
                "or, since a `spawn` is the escape hatch, hold the line under `@edition java`, so \
                 that only Java's build places it",
            ],
        )
    };
    let found: Vec<_> = findings(&src, &out)
        .into_iter()
        .map(|(code, at, message, notes)| (code, at, message.to_owned(), notes))
        .collect();
    assert_eq!(
        found,
        [
            refused("spawn type=text_display at=3,2,2", "minecraft:text_display"),
            refused(
                "spawn type=minecraft:item_display at=4,1,2",
                "minecraft:item_display",
            ),
        ],
    );
    assert_eq!(
        placed(&out),
        [entity(
            "minecraft:cat",
            (2.5, 1.0, 2.5),
            (2, 1, 2),
            EntityData::Spawn {
                facing: Compass::South
            },
        )],
    );
}

/// `src` lowered for `edition`, with [`Paintings`] answering as that edition's pack.
fn lowered_as(src: &str, edition: Edition) -> BlockArrayIr {
    let ir = lower(&parse(src).expect("parses"));
    let registry = Paintings {
        bedrock: edition == Edition::Bedrock,
    };
    lower_to_block_array(&ir, &resolve(&ir, Some(edition)), Some(&registry))
}

#[test]
fn a_spawn_of_a_display_under_the_guard_its_note_asks_for_is_built_by_that_edition_alone() {
    let src = room("@edition java\n    spawn type=text_display at=3,2,2");
    let bedrock = lowered_as(&src, Edition::Bedrock);
    assert_eq!(findings(&src, &bedrock), Vec::<Finding<'_>>::new());
    assert_eq!(placed(&bedrock), []);
    let java = lowered_as(&src, Edition::Java);
    assert_eq!(findings(&src, &java), Vec::<Finding<'_>>::new());
    assert_eq!(
        placed(&java),
        [entity(
            "minecraft:text_display",
            (3.5, 2.0, 2.5),
            (3, 2, 2),
            EntityData::Spawn {
                facing: Compass::South
            },
        )],
    );
}

#[test]
fn a_spawn_of_a_display_under_the_lacking_edition_s_guard_is_asked_to_move_to_the_other() {
    let src = room("@edition bedrock\n    spawn type=text_display at=3,2,2");
    let out = lowered_as(&src, Edition::Bedrock);
    assert_eq!(
        findings(&src, &out),
        [(
            DiagnosticCode::ParityUnsupported,
            "spawn type=text_display at=3,2,2",
            "`minecraft:text_display` is an entity only Java has, so `bedrock 1.21.60` cannot \
             build it",
            vec![
                "Bedrock has no display entity",
                "the semantic layer is edition-neutral: write floating text as a `hologram` whose \
                 slot a `theme NAME_java` binds to `text_display` and a `theme NAME_bedrock` to \
                 `sign`, or place a block or an `item_frame`, which both editions have",
                "or, since a `spawn` is the escape hatch, move the line from under `@edition \
                 bedrock` to under `@edition java`, so that only Java's build places it",
            ],
        )],
    );
    assert_eq!(placed(&out), []);
}

#[test]
fn a_spawn_under_its_edition_s_guard_places_its_type_with_its_nbt_as_written() {
    let src = room("@edition java\n    spawn type=cat at=2,1,2 nbt={variant:\"minecraft:black\"}");
    let out = lowered_for(&src, Edition::Java);
    assert_eq!(findings(&src, &out), Vec::<Finding<'_>>::new());
    assert_eq!(
        placed(&out),
        [Entity {
            nbt: Some("{variant:\"minecraft:black\"}".to_owned()),
            ..entity(
                "minecraft:cat",
                (2.5, 1.0, 2.5),
                (2, 1, 2),
                EntityData::Spawn {
                    facing: Compass::South
                },
            )
        }],
    );
}

/// A hologram in [`room`] whose slot `holo` `binding` binds, lowered with no target.
fn hologram(binding: &str) -> BlockArrayIr {
    let src = format!(
        "theme t:\n  slot wall -> @cobblestone\n  slot holo -> {binding}\n\n\
         struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  \
         hologram at=3,1,2 facing=north text=\"Inn\" mat_slot=holo\n"
    );
    let out = lowered(&src);
    assert_eq!(findings(&src, &out), Vec::<Finding<'_>>::new(), "{binding}");
    out
}

#[test]
fn a_hologram_is_built_as_the_member_form_its_slot_binds_with_the_form_s_keys() {
    assert_eq!(
        placed(&hologram("text_display billboard=vertical")),
        [entity(
            "minecraft:text_display",
            (3.5, 1.0, 2.5),
            (3, 1, 2),
            EntityData::TextDisplay {
                facing: Compass::North,
                lines: vec!["Inn".to_owned()],
                billboard: Billboard::Vertical,
                scale: 1.0,
            },
        )],
    );
    let as_sign = hologram("sign glowing=true");
    assert_eq!(placed(&as_sign), []);
    let array = only_structure(&as_sign);
    let face = |lines: &[&str]| {
        SignText::new(lines.iter().map(|line| (*line).to_owned()).collect(), true)
            .expect("a sign's lines")
    };
    assert_eq!(
        array
            .block_entities
            .iter()
            .map(|entity| (entity.pos, &entity.data))
            .collect::<Vec<_>>(),
        [(
            (3, 1, 2),
            &BlockEntityData::Sign {
                front: face(&["Inn"]),
                back: face(&[]),
            }
        )],
    );
}

#[test]
fn a_hologram_at_a_target_without_displays_says_to_bind_its_slot_to_a_sign() {
    let src = "theme t:\n  slot wall -> @cobblestone\n  slot holo -> text_display\n\n\
               struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  \
               hologram at=3,1,2 facing=north text=\"Inn\" mat_slot=holo\n";
    let out = lowered_with(src, &Paintings { bedrock: true });
    assert_eq!(
        findings(src, &out),
        [(
            DiagnosticCode::ParityUnsupported,
            "hologram at=3,1,2 facing=north text=\"Inn\" mat_slot=holo",
            "`minecraft:text_display` is an entity only Java has, so `bedrock 1.21.60` cannot \
             build it",
            vec![
                "Bedrock has no display entity",
                "bind the hologram's slot to `sign` in this edition's theme, as `slot NAME -> sign \
                 glowing=true`, and to `text_display` in the other's",
            ],
        )],
    );
    assert_eq!(placed(&out), []);
}

#[test]
fn a_member_form_binds_only_a_hologram_and_takes_only_its_own_keys() {
    let src = "theme t:\n  slot wall -> @cobblestone\n  \
               slot holo -> text_display scale=2 glowing=true\n  slot blk -> @stone\n\n\
               struct s size=7x5\n  floor mat_slot=holo\n  walls mat_slot=wall height=3\n  \
               hologram at=3,1,2 text=\"Inn\" mat_slot=blk\n";
    let out = lowered_with_resolver_diagnostics(src);
    assert_eq!(
        findings(src, &out),
        [
            (
                DiagnosticCode::UnknownArgument,
                "true",
                "member form `text_display` takes no `glowing=`",
                vec![
                    "the member form `text_display` takes `billboard=` and `scale=`; the \
                     `hologram` line places it and writes its text",
                ],
            ),
            (
                DiagnosticCode::InvalidMember,
                "text_display",
                "floor `mat_slot=holo` binds the member form `text_display`, which only a \
                 `hologram` is built as",
                vec![
                    "bind `holo` to a block, as `slot holo -> @oak_planks`, or give the floor a \
                     slot that binds one",
                ],
            ),
            (
                DiagnosticCode::InvalidMember,
                "hologram at=3,1,2 text=\"Inn\" mat_slot=blk",
                "hologram `mat_slot=blk` binds token `@stone`, a block, where a hologram is built \
                 as the member form its slot binds",
                vec![
                    "bind the slot to a member form in the theme: `slot blk -> text_display`, or \
                     `slot blk -> sign`",
                ],
            ),
        ],
    );
    assert_eq!(placed(&out), []);
}

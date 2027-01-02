//! What the entities a build places look like in each writer's file: Java's `entities` list, in
//! the shape each `DataVersion` reads, and Bedrock's, with an item frame built as a frame block
//! (`spec/entities` "Two tiers").

use cairn_lang_core::Edition;
use cairn_lang_core::block_array::{AtCell, BlockArray, BlockState, Dims, Entity, EntityData};
use cairn_lang_formats::bedrock_structure::{BedrockStructureError, build_mcstructure_tag};
use cairn_lang_formats::data_version::{resolve_bedrock_target, resolve_java_target};
use cairn_lang_formats::java_structure::{
    JavaStructureError, build_structure_tag, prepare_structure,
};
use cairn_lang_nbt::read_java_gzip;
use cairn_lang_nbt::tag::{Compound, Tag};

use crate::common::{
    array_of, item_frame_at, lower_source, lowered_with_an_overlong_string, position_data, snbt,
    states_for, structure_compound, written_palette,
};

/// A 7x5 room, its front wall `z=4`: a librarian who sells a book of mending, an armor stand, a
/// painting inside the front wall and a frame holding a diamond inside the back one.
const ROOM: &str = "theme t:\n  slot wall -> @cobblestone\n\n\
                    struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3 to_roof=false\n  \
                    villager id=lib at=2,1,2 profession=librarian level=apprentice\n  \
                    trade villager=lib buy=emerald count=24 sell=enchanted_book enchant=mending\n  \
                    armor_stand at=4,1,2 facing=east\n  \
                    painting at=inside.front offset=2 y=1 variant=kebab\n  \
                    item_frame at=inside.back offset=3 y=2 item=diamond\n";

/// [`ROOM`] with a text display and a block display, which only Java has.
fn java_room() -> String {
    format!(
        "{ROOM}  text_display at=3,2,2 text=[\"Inn\", \"rooms\"]\n  \
         block_display at=5,1,3 mat_slot=wall scale=0.5\n"
    )
}

/// `source`'s one struct, lowered for `edition` at `mc_version` without a finding.
fn lowered(source: &str, edition: Edition, mc_version: &str) -> BlockArray {
    let mut ir = lower_source(source, edition, Some(mc_version));
    assert_eq!(ir.diagnostics, []);
    ir.structures.swap_remove("struct::s").expect("struct s")
}

/// [`lowered`] for a `source` with one string longer than NBT holds, which lowering refuses.
fn overlong(source: &str, edition: Edition, mc_version: &str) -> BlockArray {
    lowered_with_an_overlong_string(source, "s", edition, mc_version)
}

/// The `entities` of `array`'s Java structure at `mc_version`, each in SNBT.
fn java_entities(array: &BlockArray, mc_version: &str) -> Vec<String> {
    let target = resolve_java_target(mc_version).expect("a shipped target");
    let root = build_structure_tag(array, &target).expect("build");
    listed(&root)
}

/// Each entry of `compound`'s `entities` list, in SNBT.
fn listed(compound: &Compound) -> Vec<String> {
    match compound.entries.get("entities") {
        Some(Tag::List(list)) => list.items.iter().map(snbt).collect(),
        other => panic!("entities is not a List: {other:?}"),
    }
}

/// The Java `nbt` of one entity of `array` at `mc_version`, the `n`th the list holds.
fn java_nbt(array: &BlockArray, mc_version: &str, n: usize) -> String {
    let target = resolve_java_target(mc_version).expect("a shipped target");
    let root = build_structure_tag(array, &target).expect("build");
    let Some(Tag::List(list)) = root.entries.get("entities") else {
        panic!("no entities list");
    };
    let Tag::Compound(entry) = &list.items[n] else {
        panic!("entity entry: {:?}", list.items[n]);
    };
    snbt(entry.entries.get("nbt").expect("an nbt"))
}

const TRANSFORMATION: &str = "{left_rotation:[0f,0f,0f,1f],right_rotation:[0f,0f,0f,1f],\
                              translation:[0f,0f,0f],scale:[1f,1f,1f]}";

#[test]
fn a_java_structure_lists_each_entity_with_its_point_its_cell_and_its_nbt() {
    let array = lowered(&java_room(), Edition::Java, "26.3");
    assert_eq!(
        java_entities(&array, "26.3"),
        [
            "{pos:[2.5d,1d,2.5d],blockPos:[2,1,2],nbt:{id:\"minecraft:villager\",\
             Rotation:[0f,0f],VillagerData:{type:\"minecraft:plains\",\
             profession:\"minecraft:librarian\",level:2},Xp:10,Offers:{Recipes:[{buy:{id:\
             \"minecraft:emerald\",count:24},sell:{id:\"minecraft:enchanted_book\",count:1,\
             components:{minecraft:stored_enchantments:{minecraft:mending:1}}},uses:0,maxUses:12,\
             rewardExp:1b,xp:1,priceMultiplier:0.05f,specialPrice:0,demand:0}]}}}"
                .to_owned(),
            "{pos:[4.5d,1d,2.5d],blockPos:[4,1,2],nbt:{id:\"minecraft:armor_stand\",\
             Rotation:[270f,0f]}}"
                .to_owned(),
            "{pos:[2.5d,1.5d,3.96875d],blockPos:[2,1,3],nbt:{id:\"minecraft:painting\",\
             variant:\"minecraft:kebab\",facing:2b}}"
                .to_owned(),
            "{pos:[5.5d,1d,3.5d],blockPos:[5,1,3],nbt:{id:\"minecraft:block_display\",\
             Rotation:[0f,0f],billboard:\"fixed\",transformation:{left_rotation:[0f,0f,0f,1f],\
             right_rotation:[0f,0f,0f,1f],translation:[-0.25f,0f,-0.25f],scale:[0.5f,0.5f,0.5f]},\
             block_state:{id:\"minecraft:cobblestone\"}}}"
                .to_owned(),
            "{pos:[3.5d,2.5d,1.03125d],blockPos:[3,2,1],nbt:{id:\"minecraft:item_frame\",\
             Facing:3b,Item:{id:\"minecraft:diamond\",count:1}}}"
                .to_owned(),
            format!(
                "{{pos:[3.5d,2d,2.5d],blockPos:[3,2,2],nbt:{{id:\"minecraft:text_display\",\
                 Rotation:[0f,0f],billboard:\"fixed\",transformation:{TRANSFORMATION},\
                 text:\"Inn\\nrooms\"}}}}"
            ),
        ],
    );
}

#[test]
fn a_java_display_stands_what_it_draws_on_the_middle_of_its_cell_floor() {
    let source = format!(
        "{ROOM}  block_display at=1,1,3 mat_slot=wall facing=east\n  \
         block_display at=5,1,3 mat_slot=wall scale=0.5\n  \
         item_display at=5,2,1 item=diamond_sword scale=0.75\n  \
         text_display at=3,2,2 text=\"Inn\" scale=2\n"
    );
    let array = lowered(&source, Edition::Java, "26.3");
    let displays: Vec<String> = java_entities(&array, "26.3")
        .into_iter()
        .filter(|entity| entity.contains("_display\""))
        .collect();
    let fixed = |rotation: &str, translation: &str, scale: &str| {
        format!(
            "Rotation:[{rotation},0f],billboard:\"fixed\",transformation:{{left_rotation:\
             [0f,0f,0f,1f],right_rotation:[0f,0f,0f,1f],translation:[{translation}],\
             scale:[{scale},{scale},{scale}]}}"
        )
    };
    assert_eq!(
        displays,
        [
            format!(
                "{{pos:[1.5d,1d,3.5d],blockPos:[1,1,3],nbt:{{id:\"minecraft:block_display\",{},\
                 block_state:{{id:\"minecraft:cobblestone\"}}}}}}",
                fixed("270f", "-0.5f,0f,-0.5f", "1f"),
            ),
            format!(
                "{{pos:[5.5d,1d,3.5d],blockPos:[5,1,3],nbt:{{id:\"minecraft:block_display\",{},\
                 block_state:{{id:\"minecraft:cobblestone\"}}}}}}",
                fixed("0f", "-0.25f,0f,-0.25f", "0.5f"),
            ),
            format!(
                "{{pos:[5.5d,2d,1.5d],blockPos:[5,2,1],nbt:{{id:\"minecraft:item_display\",{},\
                 item:{{id:\"minecraft:diamond_sword\",count:1}}}}}}",
                fixed("0f", "0f,0.375f,0f", "0.75f"),
            ),
            format!(
                "{{pos:[3.5d,2d,2.5d],blockPos:[3,2,2],nbt:{{id:\"minecraft:text_display\",{},\
                 text:\"Inn\"}}}}",
                fixed("0f", "0f,0f,0f", "2f"),
            ),
        ]
    );
}

#[test]
fn a_java_item_and_text_take_the_shape_each_data_version_reads() {
    let stacks = |mc_version: &str| {
        let array = lowered(&java_room(), Edition::Java, mc_version);
        [0, 3, 4, 5].map(|n| java_nbt(&array, mc_version, n))
    };
    let villager = |stack: &str, book: &str| {
        format!(
            "{{id:\"minecraft:villager\",Rotation:[0f,0f],VillagerData:{{type:\"minecraft:plains\",\
             profession:\"minecraft:librarian\",level:2}},Xp:10,Offers:{{Recipes:[{{buy:{stack},\
             sell:{book},uses:0,maxUses:12,rewardExp:1b,xp:1,priceMultiplier:0.05f,\
             specialPrice:0,demand:0}}]}}}}"
        )
    };
    let block_display = |state: &str| {
        format!(
            "{{id:\"minecraft:block_display\",Rotation:[0f,0f],billboard:\"fixed\",\
             transformation:{{left_rotation:[0f,0f,0f,1f],right_rotation:[0f,0f,0f,1f],\
             translation:[-0.25f,0f,-0.25f],scale:[0.5f,0.5f,0.5f]}},block_state:{state}}}"
        )
    };
    let frame = |stack: &str| format!("{{id:\"minecraft:item_frame\",Facing:3b,Item:{stack}}}");
    let text = |text: &str| {
        format!(
            "{{id:\"minecraft:text_display\",Rotation:[0f,0f],billboard:\"fixed\",\
             transformation:{TRANSFORMATION},text:{text}}}"
        )
    };
    assert_eq!(
        stacks("1.20.4"),
        [
            villager(
                "{id:\"minecraft:emerald\",Count:24b}",
                "{id:\"minecraft:enchanted_book\",Count:1b,tag:{StoredEnchantments:[{id:\
                 \"minecraft:mending\",lvl:1s}]}}",
            ),
            block_display("{Name:\"minecraft:cobblestone\"}"),
            frame("{id:\"minecraft:diamond\",Count:1b}"),
            text("\"\\\"Inn\\\\u000arooms\\\"\""),
        ],
    );
    assert_eq!(
        stacks("1.21.4"),
        [
            villager(
                "{id:\"minecraft:emerald\",count:24}",
                "{id:\"minecraft:enchanted_book\",count:1,components:{minecraft:\
                 stored_enchantments:{levels:{minecraft:mending:1}}}}",
            ),
            block_display("{Name:\"minecraft:cobblestone\"}"),
            frame("{id:\"minecraft:diamond\",count:1}"),
            text("\"\\\"Inn\\\\u000arooms\\\"\""),
        ],
    );
}

#[test]
fn a_novice_is_saved_with_one_experience_to_keep_its_profession() {
    let source = java_room().replace("level=apprentice", "level=novice");
    let array = lowered(&source, Edition::Java, "26.3");
    assert_eq!(
        java_nbt(&array, "26.3", 0),
        "{id:\"minecraft:villager\",Rotation:[0f,0f],VillagerData:{type:\"minecraft:plains\",\
         profession:\"minecraft:librarian\",level:1},Xp:1,Offers:{Recipes:[{buy:{id:\
         \"minecraft:emerald\",count:24},sell:{id:\"minecraft:enchanted_book\",count:1,\
         components:{minecraft:stored_enchantments:{minecraft:mending:1}}},uses:0,maxUses:12,\
         rewardExp:1b,xp:1,priceMultiplier:0.05f,specialPrice:0,demand:0}]}}",
    );
}

#[test]
fn an_nbt_compound_is_put_over_what_the_writer_builds_key_by_key() {
    let source = "theme t:\n  slot wall -> @cobblestone\n\n\
                  struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3 to_roof=false\n  \
                  @edition java\n    \
                  armor_stand at=2,1,2 nbt={Rotation:[90f,0f],ShowArms:1b}\n    \
                  spawn type=cat at=4,1,2 nbt={variant:\"minecraft:black\",Tags:[\"a\",\"b\"]}\n    \
                  raw_block mat=minecraft:chest at=3,1,3 nbt={Lock:\"key\"}\n";
    let array = lowered(source, Edition::Java, "26.3");
    assert_eq!(
        [0, 1].map(|n| java_nbt(&array, "26.3", n)),
        [
            "{id:\"minecraft:armor_stand\",Rotation:[90f,0f],ShowArms:1b}",
            "{id:\"minecraft:cat\",Rotation:[0f,0f],variant:\"minecraft:black\",\
             Tags:[\"a\",\"b\"]}",
        ],
    );
    let target = resolve_java_target("26.3").expect("a shipped target");
    let root = build_structure_tag(&array, &target).expect("build");
    let Some(Tag::List(blocks)) = root.entries.get("blocks") else {
        panic!("no blocks");
    };
    let kept: Vec<String> = blocks
        .items
        .iter()
        .filter_map(|block| match block {
            Tag::Compound(block) => block.entries.get("nbt").map(snbt),
            _ => None,
        })
        .collect();
    assert_eq!(kept, ["{Lock:\"key\"}"]);
}

#[test]
fn an_entity_string_outside_ascii_reads_back_as_it_was_built() {
    let text = "Caf\u{e9} \u{770b}\u{677f}";
    let source = java_room().replace("text=[\"Inn\", \"rooms\"]", &format!("text={text:?}"));
    let array = lowered(&source, Edition::Java, "26.3");
    assert_eq!(
        java_nbt(&array, "26.3", 5),
        format!(
            "{{id:\"minecraft:text_display\",Rotation:[0f,0f],billboard:\"fixed\",\
             transformation:{TRANSFORMATION},text:{text:?}}}"
        ),
    );
    let target = resolve_java_target("26.3").expect("a shipped target");
    let mut bytes = Vec::new();
    prepare_structure(&array, &target)
        .expect("the structure prepares")
        .write_gzip(&mut bytes)
        .expect("the file writes");
    let (_, read) = read_java_gzip(bytes.as_slice()).expect("the bytes read back");
    assert_eq!(read, build_structure_tag(&array, &target).expect("build"));
}

#[test]
fn an_entity_string_longer_than_an_nbt_string_holds_is_refused() {
    let long = "a".repeat(usize::from(u16::MAX) + 1);
    let source = java_room().replace("text=[\"Inn\", \"rooms\"]", &format!("text={long:?}"));
    let array = overlong(&source, Edition::Java, "26.3");
    let target = resolve_java_target("26.3").expect("a shipped target");
    match build_structure_tag(&array, &target) {
        Err(err @ JavaStructureError::UnencodableEntity { .. }) => assert_eq!(
            err.to_string(),
            format!(
                "the `minecraft:text_display` at 3,2,2 holds the string `{}…`, which cannot \
                 be written as NBT: nbt: the string takes 65536 bytes of Modified UTF-8, past the \
                 65535 an NBT string holds. Fix: shorten that string",
                "a".repeat(32)
            ),
        ),
        other => panic!("expected UnencodableEntity, got {other:?}"),
    }
}

/// `source` under a gable roof whose `overhang=1` widens its array a cell past each side, so a
/// cell its array counts differs from the cell an `at=` names.
fn roofed(source: &str) -> String {
    format!("{source}  roof kind=gable mat_slot=roof overhang=1\n").replacen(
        "theme t:\n",
        "theme t:\n  slot roof -> @roof.dark_wood\n",
        1,
    )
}

/// A 7x5 room holding `line` under `edition`'s guard.
fn guarded(edition: &str, line: &str) -> String {
    format!(
        "theme t:\n  slot wall -> @cobblestone\n\nstruct s size=7x5\n  floor mat_slot=wall\n  \
         walls mat_slot=wall height=3 to_roof=false\n  @edition {edition}\n    {line}\n"
    )
}

#[test]
fn each_writer_measures_an_nbt_string_in_its_own_encoding() {
    // An astral character is 6 bytes of Modified UTF-8 and 4 of UTF-8, so Java holds 10,922.
    let fits = "\u{1f600}".repeat(10_922);
    let refused = format!("{fits}\u{1f600}");
    let stand = |name: &str| format!("armor_stand at=2,1,2 nbt={{CustomName:{name:?}}}");
    let chest =
        |lock: &str| format!("raw_block mat=minecraft:chest at=3,1,3 nbt={{Lock:{lock:?}}}");
    let target = resolve_java_target("26.3").expect("a shipped target");

    let java = lowered(&guarded("java", &stand(&fits)), Edition::Java, "26.3");
    assert_eq!(
        java_nbt(&java, "26.3", 0),
        format!("{{id:\"minecraft:armor_stand\",Rotation:[0f,0f],CustomName:{fits:?}}}")
    );
    let mut bytes = Vec::new();
    prepare_structure(&java, &target)
        .expect("the structure prepares")
        .write_gzip(&mut bytes)
        .expect("the file writes");
    let (_, read) = read_java_gzip(bytes.as_slice()).expect("the bytes read back");
    assert_eq!(read, build_structure_tag(&java, &target).expect("build"));

    let shown = "\u{1f600}".repeat(32);
    for (line, id, at) in [
        (stand(&refused), "minecraft:armor_stand", "2,1,2"),
        (chest(&refused), "raw_block", "3,1,3"),
    ] {
        let room = guarded("java", &line);
        for (label, source) in [("flat", room.clone()), ("roofed", roofed(&room))] {
            let java = overlong(&source, Edition::Java, "26.3");
            match build_structure_tag(&java, &target) {
                Err(err @ JavaStructureError::UnencodableEntity { .. }) => assert_eq!(
                    err.to_string(),
                    format!(
                        "the `{id}` at {at} holds the string `{shown}…`, which cannot be \
                         written as NBT: nbt: the string takes 65538 bytes of Modified UTF-8, \
                         past the 65535 an NBT string holds. Fix: shorten that string"
                    ),
                    "{label}",
                ),
                other => panic!("expected UnencodableEntity, got {other:?}"),
            }
        }
    }

    let bedrock = lowered(
        &guarded("bedrock", &stand(&refused)),
        Edition::Bedrock,
        "1.21.60",
    );
    assert_eq!(
        listed(structure_compound(&bedrock_root(&bedrock, "1.21.60"))),
        [format!(
            "{{identifier:\"minecraft:armor_stand\",Pos:[2.5f,1f,2.5f],Rotation:[0f,0f],\
             Motion:[0f,0f,0f],UniqueID:1L,definitions:[\"+minecraft:armor_stand\"],\
             CustomName:{refused:?}}}"
        )],
    );
    let bedrock = lowered(
        &guarded("bedrock", &chest(&refused)),
        Edition::Bedrock,
        "1.21.60",
    );
    assert_eq!(
        position_data(&bedrock_root(&bedrock, "1.21.60")),
        [(
            "68".to_owned(),
            format!("{{block_entity_data:{{Lock:{refused:?},x:3,y:1,z:3}}}}")
        )],
    );
}

#[test]
fn a_bedrock_entity_string_longer_than_an_nbt_string_holds_is_refused() {
    // Each `é` takes two bytes of UTF-8.
    let name = "\u{e9}".repeat(32_768);
    let line = format!("armor_stand at=2,1,2 nbt={{CustomName:{name:?}}}");
    let room = guarded("bedrock", &line);
    let target = resolve_bedrock_target("1.21.60").expect("a shipped target");
    for (label, source) in [("flat", room.clone()), ("roofed", roofed(&room))] {
        let bedrock = overlong(&source, Edition::Bedrock, "1.21.60");
        match build_mcstructure_tag(&bedrock, &target, &states_for(&target)) {
            Err(err @ BedrockStructureError::UnencodableEntity { .. }) => assert_eq!(
                err.to_string(),
                format!(
                    "the `minecraft:armor_stand` at 2,1,2 holds the string `{}…`, which \
                     cannot be written as NBT: nbt: the string takes 65536 bytes of UTF-8, past \
                     the 65535 an NBT string holds. Fix: shorten that string",
                    "\u{e9}".repeat(32)
                ),
                "{label}",
            ),
            other => panic!("expected UnencodableEntity, got {other:?}"),
        }
    }
}

/// `array`'s Bedrock structure at `mc_version`.
fn bedrock_root(array: &BlockArray, mc_version: &str) -> Compound {
    let target = resolve_bedrock_target(mc_version).expect("a shipped target");
    let (root, notes) = build_mcstructure_tag(array, &target, &states_for(&target)).expect("build");
    assert_eq!(notes, []);
    root
}

#[test]
fn a_bedrock_structure_lists_each_entity_and_builds_an_item_frame_as_a_frame_block() {
    let array = lowered(ROOM, Edition::Bedrock, "1.21.60");
    let root = bedrock_root(&array, "1.21.60");
    assert_eq!(
        listed(structure_compound(&root)),
        [
            "{identifier:\"minecraft:villager_v2\",Pos:[2.5f,1f,2.5f],Rotation:[0f,0f],\
             Motion:[0f,0f,0f],UniqueID:1L,Variant:5,PreferredProfession:\"librarian\",\
             TradeTier:1,TradeExperience:10,Offers:{Recipes:[{buyA:{Name:\"minecraft:emerald\",\
             Count:24b,Damage:0s,WasPickedUp:0b},buyCountA:24,buyCountB:0,sell:{Name:\
             \"minecraft:enchanted_book\",Count:1b,Damage:0s,WasPickedUp:0b,tag:{ench:[{id:26s,\
             lvl:1s}]}},uses:0,maxUses:12,rewardExp:1b,tier:1,traderExp:1,\
             priceMultiplierA:0.05f,priceMultiplierB:0f,demand:0}]},\
             definitions:[\"+minecraft:villager_v2\",\"+librarian\"]}",
            "{identifier:\"minecraft:armor_stand\",Pos:[4.5f,1f,2.5f],Rotation:[270f,0f],\
             Motion:[0f,0f,0f],UniqueID:2L,definitions:[\"+minecraft:armor_stand\"]}",
            "{identifier:\"minecraft:painting\",Pos:[2.5f,1.5f,3.96875f],Rotation:[180f,0f],\
             Motion:[0f,0f,0f],UniqueID:3L,Motive:\"Kebab\",Direction:2b,\
             definitions:[\"+minecraft:painting\"]}",
        ],
    );
    assert_eq!(
        written_palette(&root),
        [
            "minecraft:air[]",
            "minecraft:cobblestone[]",
            "minecraft:frame[facing_direction=3,item_frame_map_bit=0,item_frame_photo_bit=0]",
        ],
    );
    // A voxel's place in `block_indices` is `(x * 4 + y) * 5 + z` in this 7x4x5 array.
    assert_eq!(
        position_data(&root),
        [(
            "71".to_owned(),
            "{block_entity_data:{id:\"ItemFrame\",Item:{Name:\"minecraft:diamond\",Count:1b,\
             Damage:0s,WasPickedUp:0b},ItemRotation:0f,ItemDropChance:1f,x:3,y:2,z:1}}"
                .to_owned()
        )],
    );
}

#[test]
fn a_bedrock_nbt_compound_is_put_over_what_the_writer_builds_key_by_key() {
    let source = "theme t:\n  slot wall -> @cobblestone\n\n\
                  struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3 to_roof=false\n  \
                  @edition bedrock\n    \
                  armor_stand at=2,1,2 nbt={Rotation:[90f,0f],ShowArms:1b}\n    \
                  spawn type=cat at=4,1,2 nbt={Variant:3,Tags:[\"a\",\"b\"]}\n";
    let array = lowered(source, Edition::Bedrock, "1.21.60");
    let root = bedrock_root(&array, "1.21.60");
    assert_eq!(
        listed(structure_compound(&root)),
        [
            "{identifier:\"minecraft:armor_stand\",Pos:[2.5f,1f,2.5f],Rotation:[90f,0f],\
             Motion:[0f,0f,0f],UniqueID:1L,definitions:[\"+minecraft:armor_stand\"],ShowArms:1b}",
            "{identifier:\"minecraft:cat\",Pos:[4.5f,1f,2.5f],Rotation:[0f,0f],Motion:[0f,0f,0f],\
             UniqueID:2L,definitions:[\"+minecraft:cat\"],Variant:3,Tags:[\"a\",\"b\"]}",
        ],
    );
}

/// The game hangs a loaded painting by the cell its `pos` lies in, so an even side's middle, on
/// the border of two cells, would move it.
#[test]
fn java_points_a_painting_at_the_cell_it_hangs_by() {
    let hung = |line: &str| {
        let array = lowered(
            &format!(
                "theme t:\n  slot wall -> @cobblestone\n\nstruct s size=11x11\n  \
                 floor mat_slot=wall\n  walls mat_slot=wall height=5\n  painting {line}\n"
            ),
            Edition::Java,
            "26.3",
        );
        let entities = java_entities(&array, "26.3");
        let [painting] = entities.as_slice() else {
            panic!("one painting: {entities:?}");
        };
        let (place, _) = painting.split_once(",nbt:").expect("an nbt");
        place.trim_start_matches('{').to_owned()
    };
    for (line, place) in [
        // 1x1, 2x1, 1x2 and 2x2, each hung by its bottom-left cell, and 4x4, hung by the cell one
        // right of it and one up.
        (
            "at=inside.back offset=4 y=2 variant=kebab",
            "pos:[6.5d,2.5d,1.03125d],blockPos:[6,2,1]",
        ),
        (
            "at=inside.back offset=4 y=2 variant=sunset",
            "pos:[6.5d,2.5d,1.03125d],blockPos:[6,2,1]",
        ),
        (
            "at=inside.back offset=4 y=2 variant=graham",
            "pos:[6.5d,2.5d,1.03125d],blockPos:[6,2,1]",
        ),
        (
            "at=inside.back offset=4 y=2 variant=match",
            "pos:[6.5d,2.5d,1.03125d],blockPos:[6,2,1]",
        ),
        (
            "at=3,2,1 facing=south variant=pointer",
            "pos:[4.5d,3.5d,1.03125d],blockPos:[4,3,1]",
        ),
        (
            "at=inside.front offset=4 y=2 variant=match",
            "pos:[4.5d,2.5d,9.96875d],blockPos:[4,2,9]",
        ),
        (
            "at=inside.left offset=4 y=2 variant=match",
            "pos:[1.03125d,2.5d,4.5d],blockPos:[1,2,4]",
        ),
        (
            "at=inside.right offset=4 y=2 variant=match",
            "pos:[9.96875d,2.5d,6.5d],blockPos:[9,2,6]",
        ),
    ] {
        assert_eq!(hung(line), place, "{line}");
    }
}

/// A painting inside each wall of a 7x5 room, so one faces each compass direction.
const GALLERY: &str = "theme t:\n  slot wall -> @cobblestone\n\n\
                       struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3 to_roof=false\n  \
                       painting at=inside.front offset=2 y=1 variant=kebab\n  \
                       painting at=inside.back offset=2 y=1 variant=kebab\n  \
                       painting at=inside.left offset=2 y=1 variant=kebab\n  \
                       painting at=inside.right offset=2 y=1 variant=kebab\n";

/// Each entity of `array` by the way it faces, beside the byte `key` holds in `entries`, the
/// written list of its entities, inside each entry's `nbt` when `in_nbt`.
fn saved_facings(
    array: &BlockArray,
    entries: &Compound,
    key: &str,
    in_nbt: bool,
) -> Vec<(&'static str, i8)> {
    let Some(Tag::List(list)) = entries.entries.get("entities") else {
        panic!("no entities list");
    };
    let mut saved: Vec<(&'static str, i8)> = array
        .entities
        .iter()
        .zip(&list.items)
        .map(|(entity, entry)| {
            let Tag::Compound(written) = entry else {
                panic!("entity entry: {entry:?}");
            };
            let fields = match written.entries.get("nbt") {
                Some(Tag::Compound(nbt)) if in_nbt => nbt,
                _ if !in_nbt => written,
                _ => panic!("no nbt: {entry:?}"),
            };
            let Some(Tag::Byte(number)) = fields.entries.get(key) else {
                panic!("no byte `{key}`: {entry:?}");
            };
            (entity.facing().as_str(), *number)
        })
        .collect();
    saved.sort_unstable_by_key(|(_, number)| *number);
    saved
}

#[test]
fn each_writer_numbers_a_painting_s_facing_south_west_north_east() {
    let expected = [("south", 0), ("west", 1), ("north", 2), ("east", 3)];
    let java = lowered(GALLERY, Edition::Java, "26.3");
    let target = resolve_java_target("26.3").expect("a shipped target");
    let root = build_structure_tag(&java, &target).expect("build");
    assert_eq!(saved_facings(&java, &root, "facing", true), expected);
    let bedrock = lowered(GALLERY, Edition::Bedrock, "1.21.60");
    let root = bedrock_root(&bedrock, "1.21.60");
    assert_eq!(
        saved_facings(&bedrock, structure_compound(&root), "Direction", false),
        expected
    );
}

#[test]
fn a_bedrock_frame_in_a_cell_a_block_holds_is_refused() {
    let target = resolve_bedrock_target("1.21.60").expect("a shipped target");
    for (label, source) in [("flat", ROOM.to_owned()), ("roofed", roofed(ROOM))] {
        let mut array = lowered(&source, Edition::Bedrock, "1.21.60");
        let (x, _, z) = array.at_origin;
        for entity in &mut array.entities {
            if matches!(entity.data, EntityData::ItemFrame { .. }) {
                entity.block_pos = (x + 3, 2, z);
            }
        }
        match build_mcstructure_tag(&array, &target, &states_for(&target)) {
            Err(BedrockStructureError::FrameCellTaken { id, at, block }) => assert_eq!(
                (id.as_str(), at, block.as_str()),
                (
                    "minecraft:item_frame",
                    AtCell { x: 3, y: 2, z: 0 },
                    "minecraft:cobblestone"
                ),
                "{label}",
            ),
            other => panic!("expected FrameCellTaken in the {label} room, got {other:?}"),
        }
    }
}

#[test]
fn a_bedrock_frame_in_a_structure_void_s_cell_is_refused() {
    let mut array = lowered(ROOM, Edition::Bedrock, "1.21.60");
    let (x, y, z) = array
        .entities
        .iter()
        .find(|entity| matches!(entity.data, EntityData::ItemFrame { .. }))
        .expect("the room hangs a frame")
        .block_pos;
    let void = array
        .palette
        .intern(BlockState::bare(BlockState::STRUCTURE_VOID_ID));
    let cell = array
        .dims
        .index(x, y, z)
        .expect("the frame hangs in the grid");
    array.voxels[cell] = void;
    let target = resolve_bedrock_target("1.21.60").expect("a shipped target");
    match build_mcstructure_tag(&array, &target, &states_for(&target)) {
        Err(BedrockStructureError::FrameCellTaken { id, at, block }) => assert_eq!(
            (id.as_str(), at, block.as_str()),
            (
                "minecraft:item_frame",
                AtCell { x: 3, y: 2, z: 1 },
                BlockState::STRUCTURE_VOID_ID
            ),
        ),
        other => panic!("expected FrameCellTaken, got {other:?}"),
    }
}

#[test]
fn a_bedrock_frame_in_a_cell_another_frame_hangs_in_is_refused_naming_that_frame() {
    let mut array = lowered(ROOM, Edition::Bedrock, "1.21.60");
    let frame = array
        .entities
        .iter()
        .find(|entity| matches!(entity.data, EntityData::ItemFrame { .. }))
        .cloned()
        .expect("the room hangs a frame");
    array.entities.push(Entity {
        id: "minecraft:glow_item_frame".to_owned(),
        ..frame
    });
    let target = resolve_bedrock_target("1.21.60").expect("a shipped target");
    match build_mcstructure_tag(&array, &target, &states_for(&target)) {
        Err(BedrockStructureError::FrameCellTaken { id, at, block }) => assert_eq!(
            (id.as_str(), at, block.as_str()),
            (
                "minecraft:glow_item_frame",
                AtCell { x: 3, y: 2, z: 1 },
                "minecraft:item_frame"
            ),
        ),
        other => panic!("expected FrameCellTaken, got {other:?}"),
    }
}

#[test]
fn a_bedrock_frame_outside_the_grid_is_refused_naming_the_grid_and_a_fix() {
    let target = resolve_bedrock_target("1.21.60").expect("a shipped target");
    let refusal = |dims: Dims, slots: &[u16]| {
        let mut array = array_of("wall", dims, &["minecraft:stone"], slots);
        array.entities.push(item_frame_at((3, 0, 0)));
        build_mcstructure_tag(&array, &target, &states_for(&target))
            .expect_err("no cell holds the frame")
            .to_string()
    };
    assert_eq!(
        refusal(Dims { x: 2, y: 1, z: 3 }, &[1; 6]),
        "the `minecraft:item_frame` at (3, 0, 0) hangs outside the 2x1x3 grid; the grid's cells \
         run from (0, 0, 0) to (1, 0, 2). Fix: move it onto one of those cells, or widen the grid \
         to hold it"
    );
    assert_eq!(
        refusal(Dims { x: 2, y: 0, z: 3 }, &[]),
        "the `minecraft:item_frame` at (3, 0, 0) hangs outside the 2x0x3 grid; the grid holds no \
         cell. Fix: widen the grid to hold it"
    );
}

#[test]
fn a_bedrock_trade_enchanted_with_one_the_writer_has_no_number_for_is_refused_at_its_villager() {
    let source = ROOM.replace("enchant=mending", "enchant=sweeping_edge");
    let array = lowered(&source, Edition::Bedrock, "1.21.60");
    let target = resolve_bedrock_target("1.21.60").expect("a shipped target");
    match build_mcstructure_tag(&array, &target, &states_for(&target)) {
        Err(BedrockStructureError::UnmappedEnchantment { holder, at, id, .. }) => assert_eq!(
            (holder.as_str(), at, id.as_str()),
            (
                "minecraft:villager",
                AtCell { x: 2, y: 1, z: 2 },
                "minecraft:sweeping_edge"
            ),
        ),
        other => panic!("expected UnmappedEnchantment, got {other:?}"),
    }
}

#[test]
fn a_bedrock_writer_refuses_a_display_it_has_no_entity_for() {
    let java = lowered(&java_room(), Edition::Java, "26.3");
    let mut array = lowered(ROOM, Edition::Bedrock, "1.21.60");
    array.entities.extend(
        java.entities
            .into_iter()
            .filter(|entity| entity.id == "minecraft:text_display"),
    );
    let target = resolve_bedrock_target("1.21.60").expect("a shipped target");
    match build_mcstructure_tag(&array, &target, &states_for(&target)) {
        Err(BedrockStructureError::UnmappedEntity { id, at }) => {
            assert_eq!(
                (id.as_str(), at),
                ("minecraft:text_display", AtCell { x: 3, y: 2, z: 2 })
            );
        }
        other => panic!("expected UnmappedEntity, got {other:?}"),
    }
}

#[test]
fn a_bedrock_writer_refuses_a_spawned_entity_whose_id_is_a_display() {
    let target = resolve_bedrock_target("1.21.60").expect("a shipped target");
    for display in [
        "minecraft:text_display",
        "minecraft:block_display",
        "minecraft:item_display",
    ] {
        let mut array = lowered(
            &format!("{ROOM}  spawn type=cat at=3,2,2\n"),
            Edition::Bedrock,
            "1.21.60",
        );
        for entity in &mut array.entities {
            if entity.id == "minecraft:cat" {
                display.clone_into(&mut entity.id);
            }
        }
        match build_mcstructure_tag(&array, &target, &states_for(&target)) {
            Err(BedrockStructureError::UnmappedEntity { id, at }) => {
                assert_eq!((id.as_str(), at), (display, AtCell { x: 3, y: 2, z: 2 }));
            }
            other => panic!("expected UnmappedEntity for {display}, got {other:?}"),
        }
    }
}

#[test]
fn a_painting_no_table_spells_is_namespaced_by_java_and_refused_by_bedrock() {
    let unspell = |mut array: BlockArray| {
        for entity in &mut array.entities {
            if let EntityData::Painting { spelling, .. } = &mut entity.data {
                *spelling = None;
            }
        }
        array
    };
    let java = unspell(lowered(ROOM, Edition::Java, "26.3"));
    let painting = java_entities(&java, "26.3")
        .into_iter()
        .find(|entity| entity.contains("minecraft:painting"))
        .expect("the room hangs a painting");
    assert_eq!(
        painting,
        "{pos:[2.5d,1.5d,3.96875d],blockPos:[2,1,3],nbt:{id:\"minecraft:painting\",\
         variant:\"minecraft:kebab\",facing:2b}}",
    );
    let target = resolve_bedrock_target("1.21.60").expect("a shipped target");
    for (label, source) in [("flat", ROOM.to_owned()), ("roofed", roofed(ROOM))] {
        let bedrock = unspell(lowered(&source, Edition::Bedrock, "1.21.60"));
        match build_mcstructure_tag(&bedrock, &target, &states_for(&target)) {
            Err(BedrockStructureError::UnspelledPainting { at, variant }) => {
                assert_eq!(
                    (at, variant.as_str()),
                    (AtCell { x: 2, y: 1, z: 3 }, "kebab"),
                    "{label}",
                );
            }
            other => panic!("expected UnspelledPainting in the {label} room, got {other:?}"),
        }
    }
}

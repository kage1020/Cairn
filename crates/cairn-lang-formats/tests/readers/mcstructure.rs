//! `read_mcstructure` over what the `.mcstructure` writer wrote, and over files only the game or
//! another tool would write.

use cairn_lang_core::Edition;
use cairn_lang_core::block_array::{BlockState, Dims, PaletteIndex};
use cairn_lang_formats::bedrock_state::translate_states;
use cairn_lang_formats::bedrock_structure::{
    BedrockBlock, McStructureReadError, build_mcstructure_tag, read_mcstructure, write_mcstructure,
};
use cairn_lang_formats::data_version::{BedrockTarget, resolve_bedrock_target};
use cairn_lang_formats::volume::StoredBlockEntity;
use cairn_lang_nbt::tag::{Compound, List, Tag};
use cairn_lang_nbt::{CompoundStream, NbtReadError, stream_bedrock_uncompressed};

use crate::common::{
    comparator_array, examples, latest, lower_example, states_for, stream_storing_twice,
};

fn target(version: &str) -> BedrockTarget {
    resolve_bedrock_target(version).expect("a targetable version")
}

fn bytes(root: &Compound) -> Vec<u8> {
    let mut bytes = Vec::new();
    write_mcstructure(&mut bytes, root).expect("the root writes");
    bytes
}

fn structure_mut(root: &mut Compound) -> &mut Compound {
    match root.entries.get_mut("structure") {
        Some(Tag::Compound(structure)) => structure,
        other => panic!("`structure` is not a compound: {other:?}"),
    }
}

fn default_mut(root: &mut Compound) -> &mut Compound {
    match structure_mut(root).entries.get_mut("palette") {
        Some(Tag::Compound(palette)) => match palette.entries.get_mut("default") {
            Some(Tag::Compound(default)) => default,
            other => panic!("`default` is not a compound: {other:?}"),
        },
        other => panic!("`palette` is not a compound: {other:?}"),
    }
}

fn block_palette_mut(root: &mut Compound) -> &mut List {
    match default_mut(root).entries.get_mut("block_palette") {
        Some(Tag::List(entries)) => entries,
        other => panic!("`block_palette` is not a list: {other:?}"),
    }
}

fn layers_mut(root: &mut Compound) -> &mut List {
    match structure_mut(root).entries.get_mut("block_indices") {
        Some(Tag::List(layers)) => layers,
        other => panic!("`block_indices` is not a list: {other:?}"),
    }
}

fn layer_mut(root: &mut Compound, layer: usize) -> &mut Vec<Tag> {
    match &mut layers_mut(root).items[layer] {
        Tag::List(items) => &mut items.items,
        other => panic!("a layer is not a list: {other:?}"),
    }
}

#[test]
fn a_struct_reads_back_in_the_grids_order_with_its_water_and_block_entity() {
    let mut array = comparator_array("minecraft:powered_comparator");
    let mut slab = BlockState::bare("minecraft:oak_slab");
    slab.properties
        .insert("waterlogged".to_owned(), "true".to_owned());
    let wet = array.palette.intern(slab);
    let at = array.dims.index(0, 1, 2).expect("in dims");
    array.voxels[at] = wet;
    let target = target("1.21.60");
    let (root, _) =
        build_mcstructure_tag(&array, &target, &states_for(&target)).expect("the array writes");
    let read = read_mcstructure(bytes(&root).as_slice()).expect("the file reads back");
    assert_eq!(read.world_origin, (0, 0, 0));
    assert_eq!(read.entities, []);
    let volume = &read.volume;
    assert_eq!(volume.dims(), Dims { x: 2, y: 2, z: 3 });
    let names: Vec<(&str, Option<&str>)> = volume
        .blocks()
        .iter()
        .zip(volume.liquids())
        .map(|(block, liquid)| {
            let name = |slot: &Option<PaletteIndex>| {
                slot.map(|slot| volume.palette()[usize::from(slot.0)].name.as_str())
            };
            (name(block).expect("no structure void"), name(liquid))
        })
        .collect();
    let stone = ("minecraft:stone", None);
    let air = ("minecraft:air", None);
    assert_eq!(
        names,
        [
            stone,
            stone,
            stone,
            stone,
            stone,
            stone,
            air,
            air,
            air,
            ("minecraft:powered_comparator", None),
            ("minecraft:oak_slab", Some("minecraft:water")),
            air,
        ]
    );
    assert!(
        volume
            .palette()
            .iter()
            .all(|block| block.version == Some(target.block_version))
    );
    let mut fields = Compound::new();
    fields.insert("OutputSignal", Tag::Int(3));
    assert_eq!(
        volume.block_entities(),
        [StoredBlockEntity {
            pos: (1, 1, 1),
            id: "Comparator".to_owned(),
            data: fields,
        }]
    );
}

#[test]
fn every_shipped_example_reads_back_as_the_bedrock_blocks_its_arrays_translate_to() {
    let target = target(latest(Edition::Bedrock));
    let states = states_for(&target);
    for (name, _) in examples() {
        let ir = lower_example(&name, Edition::Bedrock, Some(&target.mc_version));
        for array in ir.structures.values() {
            let (root, _) =
                build_mcstructure_tag(array, &target, &states).expect("the array writes");
            let read = read_mcstructure(bytes(&root).as_slice()).expect("the file reads back");
            let read_blocks: Vec<Option<(String, Compound)>> = read
                .volume
                .blocks()
                .iter()
                .map(|slot| {
                    slot.map(|slot| {
                        let block = &read.volume.palette()[usize::from(slot.0)];
                        (block.name.clone(), block.states.clone())
                    })
                })
                .collect();
            let mut translated: Vec<Option<(String, Compound)>> = array
                .voxels
                .iter()
                .map(|slot| {
                    let state = &array.palette.entries[usize::from(slot.0)];
                    (!state.is_structure_void()).then(|| {
                        let form = translate_states(&states, state, &[]).expect("the state maps");
                        (form.id, form.states)
                    })
                })
                .collect();
            // Bedrock builds an item frame as a block in the frame's cell, which no voxel holds.
            for entity in &array.entities {
                let frame = match entity.id.as_str() {
                    "minecraft:item_frame" => "minecraft:frame",
                    "minecraft:glow_item_frame" => "minecraft:glow_frame",
                    _ => continue,
                };
                let (x, y, z) = entity.block_pos;
                let at = array.dims.index(x, y, z).expect("a cell of the array");
                let states = read_blocks[at].as_ref().map(|(_, states)| states.clone());
                translated[at] = Some((frame.to_owned(), states.expect("a frame's block")));
            }
            assert_eq!(read_blocks, translated, "{name}");
        }
    }
}

/// A one-voxel structure of stone, at 1.21.60.
pub(crate) fn one_stone() -> Compound {
    let target = target("1.21.60");
    let array =
        crate::common::array_of("one", Dims { x: 1, y: 1, z: 1 }, &["minecraft:stone"], &[1]);
    build_mcstructure_tag(&array, &target, &states_for(&target))
        .expect("the array writes")
        .0
}

#[test]
fn a_structure_void_reads_as_no_block() {
    let mut root = one_stone();
    layer_mut(&mut root, 0)[0] = Tag::Int(-1);
    let read = read_mcstructure(bytes(&root).as_slice()).expect("the file reads");
    assert_eq!(
        (read.volume.blocks(), read.volume.liquids()),
        ([None].as_slice(), [None].as_slice())
    );
}

#[test]
fn a_layer_or_index_the_structure_cannot_hold_is_refused() {
    let mut short = one_stone();
    layer_mut(&mut short, 1).push(Tag::Int(-1));
    let mut past = one_stone();
    layer_mut(&mut past, 0)[0] = Tag::Int(5);
    let mut below = one_stone();
    layer_mut(&mut below, 1)[0] = Tag::Int(-2);
    let palette_of = |len: usize| {
        let mut root = one_stone();
        let entries = block_palette_mut(&mut root);
        entries.items.truncate(len);
        if entries.items.is_empty() {
            *entries = List::empty();
        }
        root
    };
    let format_version = |version: i32| {
        let mut root = one_stone();
        root.insert("format_version", Tag::Int(version));
        root
    };
    let mut huge = one_stone();
    huge.insert("size", Tag::List(List::of_ints([300, 300, 300])));
    let refused: Vec<String> = [
        short,
        past,
        below,
        palette_of(1),
        palette_of(0),
        format_version(2),
        format_version(0),
        huge,
    ]
    .iter()
    .map(|root| {
        read_mcstructure(bytes(root).as_slice())
            .expect_err("refused")
            .to_string()
    })
    .collect();
    assert_eq!(
        refused,
        [
            "`block_indices[1]` holds 2 indices; the structure's voxels need 1",
            "`block_indices[0]` has palette index 5 at voxel 0, past the palette's end; an index \
             is -1, a structure void, or 0 to 1, one of the palette's 2 entries",
            "`block_indices[1]` has palette index -2 at voxel 0, below -1; an index is -1, a \
             structure void, or 0 to 1, one of the palette's 2 entries",
            "`block_indices[0]` has palette index 1 at voxel 0, past the palette's end; an index \
             is -1, a structure void, or 0, the palette's one entry",
            "`block_indices[0]` has palette index 1 at voxel 0, past the palette's end; the \
             palette is empty, so an index is -1, a structure void",
            "`.mcstructure` `format_version` 2 is newer than this reader reads (1); a newer \
             `cairn` may read it",
            "`.mcstructure` `format_version` 0 is not one this reader reads (1)",
            "the structure holds 27000000 voxels, past the 16777216 a block array may hold",
        ]
    );
}

#[test]
fn a_field_of_the_wrong_shape_is_refused_by_its_path() {
    let mut no_version = one_stone();
    no_version.entries.shift_remove("format_version");
    let mut short_size = one_stone();
    short_size.insert("size", Tag::List(List::of_ints([1, 1])));
    let mut no_palette = one_stone();
    structure_mut(&mut no_palette)
        .entries
        .shift_remove("palette");
    let mut one_layer = one_stone();
    layers_mut(&mut one_layer).items.pop();
    let mut nameless = one_stone();
    let mut entry = Compound::new();
    entry.insert("states", Tag::Compound(Compound::new()));
    default_mut(&mut nameless).insert("block_palette", Tag::List(List::of_compounds(vec![entry])));
    let with_position_data = |data: Tag| {
        let mut root = one_stone();
        default_mut(&mut root).insert("block_position_data", data);
        root
    };
    let one_entry = |key: &str, entry: Tag| {
        let mut data = Compound::new();
        data.insert(key, entry);
        with_position_data(Tag::Compound(data))
    };
    let stray = one_entry("7", Tag::Compound(Compound::new()));
    let listed = with_position_data(Tag::List(List::of_compounds(vec![Compound::new()])));
    let valued = with_position_data(Tag::Int(0));
    let listed_entry = one_entry("0", Tag::List(List::of_ints([1, 2])));
    let valued_entry = one_entry("0", Tag::Byte(1));
    let refused: Vec<(String, &str)> = [
        no_version,
        short_size,
        no_palette,
        one_layer,
        nameless,
        stray,
        listed,
        valued,
        listed_entry,
        valued_entry,
    ]
    .iter()
    .map(|root| match read_mcstructure(bytes(root).as_slice()) {
        Err(McStructureReadError::Malformed { path, expected }) => (path, expected),
        other => panic!("not malformed: {other:?}"),
    })
    .collect();
    assert_eq!(
        refused,
        [
            ("format_version".to_owned(), "an int"),
            ("size".to_owned(), "a list of three ints, none negative"),
            ("structure.palette.default".to_owned(), "a compound"),
            (
                "structure.block_indices".to_owned(),
                "a list of two lists of ints"
            ),
            (
                "structure.palette.default.block_palette".to_owned(),
                "a list of blocks, each a `name` and its `states`"
            ),
            (
                "structure.palette.default.block_position_data.7".to_owned(),
                "keyed by a voxel's index, in decimal as the game writes it"
            ),
            (
                "structure.palette.default.block_position_data".to_owned(),
                "a compound"
            ),
            (
                "structure.palette.default.block_position_data".to_owned(),
                "a compound"
            ),
            (
                "structure.palette.default.block_position_data.0".to_owned(),
                "a compound"
            ),
            (
                "structure.palette.default.block_position_data.0".to_owned(),
                "a compound"
            ),
        ]
    );
}

#[test]
fn a_palette_entry_keeps_its_typed_states_and_version() {
    let read = read_mcstructure(bytes(&one_stone()).as_slice()).expect("the file reads");
    assert_eq!(
        read.volume.palette(),
        ["minecraft:air", "minecraft:stone"].map(|name| BedrockBlock {
            name: name.to_owned(),
            states: Compound::new(),
            version: Some(target("1.21.60").block_version),
        })
    );
}

#[test]
fn bytes_that_end_inside_the_root_are_an_nbt_error() {
    let err = read_mcstructure(&b"\x0a"[..]).expect_err("refused");
    assert!(
        matches!(
            err,
            McStructureReadError::Nbt(NbtReadError::Truncated { offset: 1 })
        ),
        "got {err:?}"
    );
}

#[test]
fn input_past_the_root_is_refused() {
    let mut bytes = bytes(&one_stone());
    let end = bytes.len() as u64;
    bytes.push(0);
    let err = read_mcstructure(bytes.as_slice()).expect_err("refused");
    assert!(
        matches!(err, McStructureReadError::Nbt(NbtReadError::TrailingBytes { offset }) if offset == end),
        "got {err:?}"
    );
}

/// [`one_stone`] with `block_position_data` holding `entry` under `key`.
fn one_stone_with_position_data(key: &str, entry: Compound) -> Compound {
    let mut root = one_stone();
    let mut data = Compound::new();
    data.insert(key, Tag::Compound(entry));
    default_mut(&mut root).insert("block_position_data", Tag::Compound(data));
    root
}

/// The bytes of [`one_stone`] with `block_position_data` holding `entries` in order, a key given
/// twice stored twice.
fn one_stone_storing_position_data(entries: &[(&str, Tag)]) -> Vec<u8> {
    let stone = one_stone();
    let with_entries = |default: &Compound, stream: &mut CompoundStream<'_, Vec<u8>>| {
        for (name, tag) in &default.entries {
            if name != "block_position_data" {
                stream.tag(name, tag)?;
            }
        }
        stream.compound("block_position_data", |data| {
            entries
                .iter()
                .try_for_each(|(key, entry)| data.tag(key, entry))
        })
    };
    let mut bytes = Vec::new();
    stream_bedrock_uncompressed(&mut bytes, "", |root| {
        for (name, tag) in &stone.entries {
            let Tag::Compound(structure) = tag else {
                root.tag(name, tag)?;
                continue;
            };
            root.compound(name, |root| {
                for (name, tag) in &structure.entries {
                    let Tag::Compound(palettes) = tag else {
                        root.tag(name, tag)?;
                        continue;
                    };
                    root.compound(name, |root| {
                        palettes.entries.iter().try_for_each(|(name, tag)| {
                            let Tag::Compound(default) = tag else {
                                return root.tag(name, tag);
                            };
                            root.compound(name, |root| with_entries(default, root))
                        })
                    })?;
                }
                Ok(())
            })?;
        }
        Ok(())
    })
    .expect("the root writes");
    bytes
}

#[test]
fn a_position_key_stored_twice_is_refused() {
    let mut chest = Compound::new();
    chest.insert("id", Tag::String("Chest".to_owned()));
    let mut entry = Compound::new();
    entry.insert("block_entity_data", Tag::Compound(chest));
    let entry = Tag::Compound(entry);
    let mut ticks = Compound::new();
    ticks.insert("tick_queue_data", Tag::List(List::of_compounds(Vec::new())));
    let ticks = Tag::Compound(ticks);
    let once =
        read_mcstructure(one_stone_storing_position_data(&[("0", entry.clone())]).as_slice())
            .expect("the file reads");
    assert_eq!(
        once.volume.block_entities(),
        [StoredBlockEntity {
            pos: (0, 0, 0),
            id: "Chest".to_owned(),
            data: Compound::new(),
        }]
    );
    // Only block entities, only ticks, and a second entry that is no compound.
    for stored in [
        [("0", entry.clone()), ("0", entry)],
        [("0", ticks.clone()), ("0", ticks.clone())],
        [("0", ticks), ("0", Tag::Byte(0))],
    ] {
        let err = read_mcstructure(one_stone_storing_position_data(&stored).as_slice())
            .expect_err("the key is stored twice");
        assert!(
            matches!(
                &err,
                McStructureReadError::StoredTwice { path }
                    if path == "structure.palette.default.block_position_data.0"
            ),
            "for {stored:?}, got {err:?}"
        );
        assert_eq!(
            err.to_string(),
            "`structure.palette.default.block_position_data.0` is stored twice, where a compound \
             holds each name once"
        );
    }
}

#[test]
fn a_field_stored_twice_is_refused_by_its_path() {
    let root = one_stone();
    let storing_twice = |again: &str| {
        let mut bytes = Vec::new();
        stream_bedrock_uncompressed(&mut bytes, "", |stream| {
            stream_storing_twice(stream, &root, "", again)
        })
        .expect("the root writes");
        bytes
    };
    read_mcstructure(storing_twice("").as_slice()).expect("each field stored once reads");
    let paths = [
        "format_version",
        "size",
        "structure",
        "structure.block_indices",
        "structure.entities",
        "structure.palette",
        "structure.palette.default",
        "structure.palette.default.block_palette",
        "structure.palette.default.block_position_data",
        "structure_world_origin",
    ];
    let refused: Vec<String> = paths
        .iter()
        .map(
            |again| match read_mcstructure(storing_twice(again).as_slice()) {
                Err(McStructureReadError::StoredTwice { path }) => path,
                other => format!("not refused as stored twice: {other:?}"),
            },
        )
        .collect();
    assert_eq!(refused, paths);
}

/// The game keeps the last of two `default`s, whichever type comes first.
#[test]
fn a_default_palette_stored_again_as_another_type_is_refused() {
    let mut root = one_stone();
    let default = Tag::Compound(default_mut(&mut root).clone());
    let scalar = Tag::Int(0);
    for (first, second) in [(&default, &scalar), (&scalar, &default)] {
        let mut bytes = Vec::new();
        stream_bedrock_uncompressed(&mut bytes, "", |stream| {
            for (name, tag) in &root.entries {
                let Tag::Compound(structure) = tag else {
                    stream.tag(name, tag)?;
                    continue;
                };
                stream.compound(name, |stream| {
                    for (name, tag) in &structure.entries {
                        if name == "palette" {
                            stream.compound(name, |palette| {
                                palette.tag("default", first)?;
                                palette.tag("default", second)
                            })?;
                        } else {
                            stream.tag(name, tag)?;
                        }
                    }
                    Ok(())
                })?;
            }
            Ok(())
        })
        .expect("the root writes");
        match read_mcstructure(bytes.as_slice()) {
            Err(McStructureReadError::StoredTwice { path }) => {
                assert_eq!(
                    path, "structure.palette.default",
                    "{first:?} then {second:?}"
                );
            }
            other => panic!("{first:?} then {second:?} is not refused: {other:?}"),
        }
    }
}

#[test]
fn a_position_key_the_game_would_not_write_is_refused() {
    for key in ["00", "+0"] {
        let root = one_stone_with_position_data(key, Compound::new());
        match read_mcstructure(bytes(&root).as_slice()) {
            Err(McStructureReadError::Malformed { path, expected }) => assert_eq!(
                (path.as_str(), expected),
                (
                    format!("structure.palette.default.block_position_data.{key}").as_str(),
                    "keyed by a voxel's index, in decimal as the game writes it"
                )
            ),
            other => panic!("`{key}` is not refused: {other:?}"),
        }
    }
}

#[test]
fn a_block_entity_with_no_string_id_is_named_by_the_block_at_its_cell() {
    let target = target("1.21.60");
    let array = crate::common::array_of(
        "box",
        Dims { x: 2, y: 1, z: 2 },
        &[
            "minecraft:stone",
            "minecraft:barrel",
            "minecraft:chest",
            "minecraft:dirt",
        ],
        &[1, 2, 3, 4],
    );
    let mut root = build_mcstructure_tag(&array, &target, &states_for(&target))
        .expect("the array writes")
        .0;
    let mut items = Compound::new();
    items.insert("Items", Tag::List(List::of_compounds(Vec::new())));
    let mut numbered = items.clone();
    numbered.insert("id", Tag::Int(5));
    let mut data = Compound::new();
    // A key counts z fastest, so `1` is (0, 0, 1) and `2` is (1, 0, 0).
    for (key, entity) in [("1", &items), ("2", &numbered)] {
        let mut entry = Compound::new();
        entry.insert("block_entity_data", Tag::Compound(entity.clone()));
        data.insert(key, Tag::Compound(entry));
    }
    default_mut(&mut root).insert("block_position_data", Tag::Compound(data));
    let named = |root: &Compound| {
        read_mcstructure(bytes(root).as_slice())
            .expect("the file reads")
            .volume
            .block_entities()
            .iter()
            .map(|entity| (entity.pos, entity.id.clone(), entity.data.clone()))
            .collect::<Vec<_>>()
    };
    let barrel = ((1, 0, 0), "minecraft:barrel".to_owned(), numbered.clone());
    assert_eq!(
        named(&root),
        [
            ((0, 0, 1), "minecraft:chest".to_owned(), items.clone()),
            barrel.clone()
        ]
    );
    layer_mut(&mut root, 0)[1] = Tag::Int(-1);
    assert_eq!(
        named(&root),
        [
            ((0, 0, 1), "minecraft:structure_void".to_owned(), items),
            barrel
        ]
    );
}

#[test]
fn position_data_other_than_a_block_entity_is_counted_by_its_key() {
    let mut chest = Compound::new();
    chest.insert("id", Tag::String("Chest".to_owned()));
    let mut entry = Compound::new();
    entry.insert("block_entity_data", Tag::Compound(chest));
    entry.insert("tick_queue_data", Tag::List(List::of_compounds(Vec::new())));
    let read = read_mcstructure(bytes(&one_stone_with_position_data("0", entry)).as_slice())
        .expect("the file reads");
    assert_eq!(
        read.volume.block_entities(),
        [StoredBlockEntity {
            pos: (0, 0, 0),
            id: "Chest".to_owned(),
            data: Compound::new(),
        }]
    );
    assert_eq!(
        read.other_position_data,
        [("tick_queue_data".to_owned(), 1)]
    );

    let mut ticks = Compound::new();
    ticks.insert("tick_queue_data", Tag::List(List::of_compounds(Vec::new())));
    let read = read_mcstructure(bytes(&one_stone_with_position_data("0", ticks)).as_slice())
        .expect("the file reads");
    assert_eq!(read.volume.block_entities(), []);
    assert_eq!(
        read.other_position_data,
        [("tick_queue_data".to_owned(), 1)]
    );
}

#[test]
fn a_position_key_that_would_change_the_line_is_escaped_in_the_refusal() {
    let stored = [("a\nb\u{1b}[31m", Tag::Compound(Compound::new()))];
    let err = read_mcstructure(one_stone_storing_position_data(&stored).as_slice())
        .expect_err("the key is no voxel's index");
    assert_eq!(
        err.to_string(),
        "`structure.palette.default.block_position_data.a\\nb\\u{1b}[31m` is missing or is not keyed by \
         a voxel's index, in decimal as the game writes it"
    );
}

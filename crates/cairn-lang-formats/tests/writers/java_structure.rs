//! The Java structure tag tree, and the file name a scope writes to.

use cairn_lang_core::Edition;
use cairn_lang_core::block_array::{
    BlockArray, BlockEntity, BlockEntityData, BlockState, Dims, Palette, PaletteIndex,
};
use cairn_lang_formats::data_version::{JavaTarget, resolve_java_target};
use cairn_lang_formats::java_structure::{
    JavaStructureError, OutputExt, build_structure_tag, output_filename, read_structure,
    write_structure_gzip,
};
use cairn_lang_nbt::tag::{Compound, List, Tag};

use crate::common::{
    comparator_array, latest, lower_example, lower_source, on_a_2x3x4_air_grid,
    row_with_a_structure_void,
};

fn target_1_21_4() -> JavaTarget {
    resolve_java_target("1.21.4").expect("known target")
}

fn output_filename_nbt(stem: &str) -> String {
    output_filename(stem, OutputExt::Nbt)
}

fn unit_air() -> BlockArray {
    BlockArray {
        dims: Dims { x: 1, y: 1, z: 1 },
        palette: Palette::new_with_air(),
        voxels: vec![PaletteIndex::AIR],
        block_entities: vec![],
        entities: vec![],
        source_scope: "struct::unit_air".to_owned(),
        at_origin: (0, 0, 0),
        derived: Vec::new(),
    }
}

fn synthetic_cottage() -> BlockArray {
    // A cobblestone floor and one plank wall cell, built without lowering.
    let mut palette = Palette::new_with_air();
    let cobble = palette.intern(BlockState::bare("minecraft:cobblestone"));
    let planks = palette.intern(BlockState::bare("minecraft:oak_planks"));
    let dims = Dims { x: 2, y: 2, z: 2 };
    let mut voxels = vec![PaletteIndex::AIR; dims.volume()];
    for z in 0..2 {
        for x in 0..2 {
            voxels[dims.index(x, 0, z).unwrap()] = cobble;
        }
    }
    voxels[dims.index(0, 1, 0).unwrap()] = planks;
    BlockArray {
        dims,
        palette,
        voxels,
        block_entities: vec![],
        entities: vec![],
        source_scope: "struct::cottage".to_owned(),
        at_origin: (0, 0, 0),
        derived: Vec::new(),
    }
}

#[test]
fn unit_air_root_has_size_palette_blocks_entities_dataversion() {
    let target = target_1_21_4();
    let root = build_structure_tag(&unit_air(), &target).expect("build");
    let keys: Vec<&String> = root.entries.keys().collect();
    assert_eq!(
        keys,
        vec!["size", "palette", "blocks", "entities", "DataVersion"]
    );

    match &root.entries["size"] {
        Tag::List(l) => assert_eq!(l.items, vec![Tag::Int(1), Tag::Int(1), Tag::Int(1)]),
        _ => panic!("size is not a List"),
    }
    match &root.entries["palette"] {
        Tag::List(l) => {
            assert_eq!(l.items.len(), 1);
            match &l.items[0] {
                Tag::Compound(c) => {
                    assert_eq!(
                        c.entries.get("Name"),
                        Some(&Tag::String("minecraft:air".to_owned()))
                    );
                    assert!(!c.entries.contains_key("Properties"));
                }
                _ => panic!("palette entry not a compound"),
            }
        }
        _ => panic!("palette is not a List"),
    }
    match &root.entries["blocks"] {
        Tag::List(l) => {
            assert_eq!(l.items.len(), 1);
            match &l.items[0] {
                Tag::Compound(c) => {
                    assert_eq!(c.entries.get("state"), Some(&Tag::Int(0)));
                    match c.entries.get("pos") {
                        Some(Tag::List(ps)) => {
                            assert_eq!(ps.items, vec![Tag::Int(0), Tag::Int(0), Tag::Int(0)]);
                        }
                        _ => panic!("pos not a list"),
                    }
                }
                _ => panic!("block entry not a compound"),
            }
        }
        _ => panic!("blocks is not a List"),
    }
    match &root.entries["entities"] {
        Tag::List(l) => assert_eq!(l.items, [] as [Tag; 0]),
        _ => panic!("entities is not a List"),
    }
    assert_eq!(
        root.entries.get("DataVersion"),
        Some(&Tag::Int(target.data_version))
    );
}

#[test]
fn cottage_palette_contains_three_concrete_entries() {
    let root = build_structure_tag(&synthetic_cottage(), &target_1_21_4()).expect("build");
    let Tag::List(palette) = &root.entries["palette"] else {
        unreachable!()
    };
    assert_eq!(palette.items.len(), 3);
    let names: Vec<String> = palette
        .items
        .iter()
        .map(|t| match t {
            Tag::Compound(c) => match c.entries.get("Name") {
                Some(Tag::String(s)) => s.clone(),
                _ => panic!("Name not a string"),
            },
            _ => panic!("palette entry not a compound"),
        })
        .collect();
    assert_eq!(
        names,
        vec![
            "minecraft:air".to_owned(),
            "minecraft:cobblestone".to_owned(),
            "minecraft:oak_planks".to_owned(),
        ]
    );
}

#[test]
fn palette_entry_without_properties_omits_properties_compound() {
    let root = build_structure_tag(&unit_air(), &target_1_21_4()).expect("build");
    let Tag::List(palette) = &root.entries["palette"] else {
        unreachable!()
    };
    let Tag::Compound(air) = &palette.items[0] else {
        unreachable!()
    };
    assert!(!air.entries.contains_key("Properties"));
}

#[test]
fn palette_entry_with_properties_keeps_them() {
    let mut palette = Palette::new_with_air();
    let mut stairs = BlockState::bare("minecraft:oak_stairs");
    stairs
        .properties
        .insert("facing".to_owned(), "north".to_owned());
    stairs
        .properties
        .insert("half".to_owned(), "bottom".to_owned());
    let idx = palette.intern(stairs);
    let dims = Dims { x: 1, y: 1, z: 1 };
    let mut voxels = vec![PaletteIndex::AIR; 1];
    voxels[0] = idx;
    let ba = BlockArray {
        dims,
        palette,
        voxels,
        block_entities: vec![],
        entities: vec![],
        source_scope: "struct::stairs".to_owned(),
        at_origin: (0, 0, 0),
        derived: Vec::new(),
    };
    let root = build_structure_tag(&ba, &target_1_21_4()).expect("build");
    let Tag::List(palette) = &root.entries["palette"] else {
        unreachable!()
    };
    let Tag::Compound(stairs_entry) = &palette.items[1] else {
        unreachable!()
    };
    let Some(Tag::Compound(props)) = stairs_entry.entries.get("Properties") else {
        panic!("Properties missing")
    };
    assert_eq!(
        props.entries.get("facing"),
        Some(&Tag::String("north".to_owned()))
    );
    assert_eq!(
        props.entries.get("half"),
        Some(&Tag::String("bottom".to_owned()))
    );
}

/// The game reads a block state as `id` and `properties` from `DataVersion` 5006, a 26.3
/// snapshot, and runs no fixer on a file that already carries a version that new.
#[test]
fn a_palette_entry_names_its_block_and_properties_in_lower_case_from_data_version_5006() {
    let mut palette = Palette::new_with_air();
    let mut stairs = BlockState::bare("minecraft:oak_stairs");
    stairs
        .properties
        .insert("facing".to_owned(), "north".to_owned());
    let idx = palette.intern(stairs);
    let ba = BlockArray {
        dims: Dims { x: 1, y: 1, z: 1 },
        palette,
        voxels: vec![idx],
        block_entities: vec![],
        entities: vec![],
        source_scope: "struct::stairs".to_owned(),
        at_origin: (0, 0, 0),
        derived: Vec::new(),
    };
    let keys_of = |data_version: i32| {
        let target = JavaTarget {
            mc_version: "26.3".to_owned(),
            data_version,
        };
        let root = build_structure_tag(&ba, &target).expect("build");
        let Tag::List(palette) = &root.entries["palette"] else {
            unreachable!()
        };
        let Tag::Compound(entry) = &palette.items[1] else {
            unreachable!()
        };
        entry.entries.keys().cloned().collect::<Vec<_>>()
    };
    assert_eq!(keys_of(5005), ["Name", "Properties"]);
    assert_eq!(keys_of(5006), ["id", "properties"]);
    let shipped = |mc_version| resolve_java_target(mc_version).expect("known").data_version;
    assert_eq!(keys_of(shipped("1.21.4")), ["Name", "Properties"]);
    assert_eq!(keys_of(shipped("26.3")), ["id", "properties"]);
}

#[test]
fn blocks_entries_count_equals_dims_volume() {
    let root = build_structure_tag(&synthetic_cottage(), &target_1_21_4()).expect("build");
    let Tag::List(blocks) = &root.entries["blocks"] else {
        unreachable!()
    };
    assert_eq!(blocks.items.len(), 2 * 2 * 2);
}

#[test]
fn blocks_entries_walk_yzx_order() {
    let root = build_structure_tag(&synthetic_cottage(), &target_1_21_4()).expect("build");
    let Tag::List(blocks) = &root.entries["blocks"] else {
        unreachable!()
    };
    let positions: Vec<(i32, i32, i32)> = blocks
        .items
        .iter()
        .map(|t| match t {
            Tag::Compound(c) => match c.entries.get("pos") {
                Some(Tag::List(l)) => (
                    int_at(&l.items, 0),
                    int_at(&l.items, 1),
                    int_at(&l.items, 2),
                ),
                _ => panic!("pos missing"),
            },
            _ => panic!("block not compound"),
        })
        .collect();
    let expected = vec![
        (0, 0, 0),
        (1, 0, 0),
        (0, 0, 1),
        (1, 0, 1),
        (0, 1, 0),
        (1, 1, 0),
        (0, 1, 1),
        (1, 1, 1),
    ];
    assert_eq!(positions, expected);
}

#[test]
fn a_structure_void_is_left_out_of_blocks_and_out_of_the_palette() {
    let array = row_with_a_structure_void();
    assert_eq!(
        array.palette.entries[2],
        BlockState::bare(BlockState::STRUCTURE_VOID_ID)
    );
    let root = build_structure_tag(&array, &target_1_21_4()).expect("build");
    let Tag::List(palette) = &root.entries["palette"] else {
        unreachable!()
    };
    let names: Vec<&Tag> = palette
        .items
        .iter()
        .map(|entry| match entry {
            Tag::Compound(c) => &c.entries["Name"],
            other => panic!("not a compound: {other:?}"),
        })
        .collect();
    assert_eq!(
        names,
        [
            &Tag::String("minecraft:air".to_owned()),
            &Tag::String("minecraft:stone".to_owned()),
            &Tag::String("minecraft:tnt".to_owned()),
        ]
    );
    let Tag::List(blocks) = &root.entries["blocks"] else {
        unreachable!()
    };
    let cells: Vec<(i32, i32)> = blocks
        .items
        .iter()
        .map(|block| match block {
            Tag::Compound(c) => match (&c.entries["state"], &c.entries["pos"]) {
                (Tag::Int(state), Tag::List(pos)) => (*state, int_at(&pos.items, 0)),
                other => panic!("not a state and a pos: {other:?}"),
            },
            other => panic!("not a compound: {other:?}"),
        })
        .collect();
    assert_eq!(cells, [(2, 0), (1, 2), (0, 3)]);
}

#[test]
fn a_structure_void_reads_back_as_a_cell_the_file_leaves_as_the_world_has_it() {
    let mut bytes = Vec::new();
    write_structure_gzip(&mut bytes, &row_with_a_structure_void(), &target_1_21_4())
        .expect("write");
    let stored = read_structure(bytes.as_slice()).expect("read");
    assert_eq!(stored.voids, [false, true, false, false]);
    assert_eq!(
        stored.volume.palette(),
        [
            BlockState::air(),
            BlockState::bare("minecraft:stone"),
            BlockState::bare("minecraft:tnt"),
        ]
    );
    assert_eq!(
        stored.volume.voxels(),
        [
            PaletteIndex(2),
            PaletteIndex::AIR,
            PaletteIndex(1),
            PaletteIndex::AIR
        ]
    );
}

#[test]
fn a_block_entity_on_a_structure_void_s_cell_lists_the_cell_and_the_void_in_the_palette() {
    let mut array = row_with_a_structure_void();
    array.block_entities = vec![BlockEntity {
        pos: (1, 0, 0),
        data: BlockEntityData::Nbt {
            compound: "{Items:[],id:\"minecraft:chest\"}".to_owned(),
        },
    }];
    let root = build_structure_tag(&array, &target_1_21_4()).expect("build");
    let Tag::List(palette) = &root.entries["palette"] else {
        unreachable!()
    };
    let names: Vec<&Tag> = palette
        .items
        .iter()
        .map(|entry| match entry {
            Tag::Compound(c) => &c.entries["Name"],
            other => panic!("not a compound: {other:?}"),
        })
        .collect();
    let name = |id: &str| Tag::String(id.to_owned());
    assert_eq!(
        names,
        [
            &name("minecraft:air"),
            &name("minecraft:stone"),
            &name(BlockState::STRUCTURE_VOID_ID),
            &name("minecraft:tnt"),
        ]
    );
    let Tag::List(blocks) = &root.entries["blocks"] else {
        unreachable!()
    };
    let cells: Vec<(i32, i32, Option<&Tag>)> = blocks
        .items
        .iter()
        .map(|block| match block {
            Tag::Compound(c) => match (&c.entries["state"], &c.entries["pos"]) {
                (Tag::Int(state), Tag::List(pos)) => {
                    (*state, int_at(&pos.items, 0), c.entries.get("nbt"))
                }
                other => panic!("not a state and a pos: {other:?}"),
            },
            other => panic!("not a compound: {other:?}"),
        })
        .collect();
    let mut chest = Compound::new();
    chest.insert("Items", Tag::List(List::empty()));
    chest.insert("id", name("minecraft:chest"));
    let chest = Tag::Compound(chest);
    assert_eq!(
        cells,
        [
            (3, 0, None),
            (2, 1, Some(&chest)),
            (1, 2, None),
            (0, 3, None)
        ]
    );
    let mut bytes = Vec::new();
    write_structure_gzip(&mut bytes, &array, &target_1_21_4()).expect("write");
    let stored = read_structure(bytes.as_slice()).expect("read");
    assert_eq!(stored.voids, Vec::<bool>::new());
    assert_eq!(
        stored.volume.voxels(),
        [
            PaletteIndex(3),
            PaletteIndex(2),
            PaletteIndex(1),
            PaletteIndex::AIR
        ]
    );
}

#[test]
fn a_walkway_that_detours_round_a_building_writes_only_the_cells_its_strip_lays() {
    let source = "theme t:\n  slot floor -> @oak_planks\n  slot wall  -> @cobblestone\n\n\
         def pad size=3x3:\n  floor id=floor mat_slot=floor\n\n\
         def floored_hut size=3x3:\n  floor id=floor mat_slot=floor\n  \
         walls id=walls mat_slot=wall height=4\n  level y=1\n    \
         door id=east side=right at=center\n    door id=west side=left  at=center\n\n\
         site s:\n  place id=a use=pad         theme=t at=origin\n  \
         place id=b use=floored_hut theme=t east_of=a gap=2\n  \
         place id=c use=floored_hut theme=t north_of=b gap=2\n  \
         connect b.east to c.west path=@cobblestone\n";
    let ir = lower_source(source, Edition::Java, Some(latest(Edition::Java)));
    assert_eq!(ir.diagnostics, []);
    let walkway = &ir.structures["walkway::s::b.east__c.west"];
    let void = walkway
        .palette
        .entries
        .iter()
        .position(BlockState::is_structure_void)
        .expect("a detour leaves cells of its box unlaid");
    // `blocks` lists in the grid's index order, each laid cell by its slot past the void's.
    let laid: Vec<(i32, i32, i32, i32)> = walkway
        .voxels
        .iter()
        .enumerate()
        .filter(|(_, slot)| usize::from(slot.0) != void)
        .map(|(i, slot)| {
            let (x, y, z) = walkway.dims.position(i).expect("a voxel of the grid");
            let slot = usize::from(slot.0) - usize::from(usize::from(slot.0) > void);
            let int = |v: u32| i32::try_from(v).expect("a small walkway");
            (
                i32::try_from(slot).expect("a small palette"),
                int(x),
                int(y),
                int(z),
            )
        })
        .collect();
    let root = build_structure_tag(walkway, &target_1_21_4()).expect("build");
    let Tag::List(blocks) = &root.entries["blocks"] else {
        unreachable!()
    };
    let written: Vec<(i32, i32, i32, i32)> = blocks
        .items
        .iter()
        .map(|block| match block {
            Tag::Compound(c) => match (&c.entries["state"], &c.entries["pos"]) {
                (Tag::Int(state), Tag::List(pos)) => (
                    *state,
                    int_at(&pos.items, 0),
                    int_at(&pos.items, 1),
                    int_at(&pos.items, 2),
                ),
                other => panic!("not a state and a pos: {other:?}"),
            },
            other => panic!("not a compound: {other:?}"),
        })
        .collect();
    assert_eq!(written, laid);
}

fn int_at(items: &[Tag], i: usize) -> i32 {
    match items[i] {
        Tag::Int(v) => v,
        _ => panic!("not an int"),
    }
}

#[test]
fn dataversion_matches_target() {
    let t = resolve_java_target("1.20.4").expect("known");
    let root = build_structure_tag(&unit_air(), &t).expect("build");
    assert_eq!(root.entries.get("DataVersion"), Some(&Tag::Int(3700)));
}

#[test]
fn abstract_palette_id_rejected() {
    let mut palette = Palette::new_with_air();
    palette.intern(BlockState::bare("@cobblestone"));
    let dims = Dims { x: 1, y: 1, z: 1 };
    let ba = BlockArray {
        dims,
        palette,
        voxels: vec![PaletteIndex::AIR],
        block_entities: vec![],
        entities: vec![],
        source_scope: "struct::abs".to_owned(),
        at_origin: (0, 0, 0),
        derived: Vec::new(),
    };
    let err = build_structure_tag(&ba, &target_1_21_4()).expect_err("abstract");
    match err {
        JavaStructureError::AbstractPaletteEntry { id } => assert_eq!(id, "@cobblestone"),
        other => panic!("expected AbstractPaletteEntry, got {other:?}"),
    }
}

#[test]
fn output_filename_appends_the_extension_to_the_stem() {
    assert_eq!(output_filename_nbt("cottage"), "cottage.nbt");
    assert_eq!(
        output_filename_nbt("hamlet_walkway_home1_entry__home2_entry"),
        "hamlet_walkway_home1_entry__home2_entry.nbt",
    );
    assert_eq!(output_filename_nbt("塔"), "塔.nbt");
}

#[test]
fn gzip_output_begins_with_magic_bytes() {
    let mut buf = Vec::new();
    write_structure_gzip(&mut buf, &unit_air(), &target_1_21_4()).expect("write");
    assert!(buf.len() >= 2);
    assert_eq!(&buf[..2], &[0x1f, 0x8b], "gzip magic prefix");
}

#[test]
fn unit_air_debug_snapshot_is_stable() {
    let root = build_structure_tag(&unit_air(), &target_1_21_4()).expect("build");
    insta::assert_debug_snapshot!(root);
}

/// The cottage example's structure tag, lowered as `cairn compile --edition java` lowers it.
fn cottage_structure_tag() -> cairn_lang_formats::java_structure::Compound {
    let block_array = lower_example("cottage.crn", Edition::Java, Some(latest(Edition::Java)));
    let ba = block_array
        .structures
        .get("struct::cottage")
        .expect("cottage struct lowered");
    build_structure_tag(ba, &target_1_21_4()).expect("build")
}

#[test]
fn cottage_end_to_end_palette_carries_spruce_stairs_properties() {
    let root = cottage_structure_tag();
    let Tag::List(palette) = &root.entries["palette"] else {
        panic!("palette must be a list")
    };
    let mut stair_entries = 0;
    for item in &palette.items {
        let Tag::Compound(c) = item else {
            panic!("palette entry must be a compound")
        };
        let Some(Tag::String(name)) = c.entries.get("Name") else {
            panic!("palette Name must be a string")
        };
        if name != "minecraft:spruce_stairs" {
            continue;
        }
        stair_entries += 1;
        let Some(Tag::Compound(props)) = c.entries.get("Properties") else {
            panic!("spruce_stairs palette entry must carry Properties")
        };
        assert!(
            matches!(props.entries.get("facing"), Some(Tag::String(_))),
            "spruce_stairs entry must carry `facing`",
        );
        assert!(
            matches!(props.entries.get("half"), Some(Tag::String(_))),
            "spruce_stairs entry must carry `half`",
        );
    }
    assert!(
        stair_entries >= 3,
        "expected at least 3 spruce_stairs blockstates, got {stair_entries}",
    );
}

#[test]
fn cottage_end_to_end_size_matches_overhang_inflated_dims() {
    let root = cottage_structure_tag();
    match &root.entries["size"] {
        Tag::List(l) => assert_eq!(
            l.items,
            vec![Tag::Int(11), Tag::Int(10), Tag::Int(9)],
            "size should be [11, 10, 9] after overhang inflation",
        ),
        _ => panic!("size is not a List"),
    }
}

#[test]
fn a_block_entity_on_no_voxel_of_the_grid_is_refused() {
    let mut ba = on_a_2x3x4_air_grid(comparator_array("minecraft:comparator"));
    ba.block_entities[0].pos = (2, 0, 0);
    let err = build_structure_tag(&ba, &target_1_21_4()).expect_err("off the grid");
    assert_eq!(
        err.to_string(),
        "block entity `minecraft:comparator` at (2, 0, 0) lies outside the 2x3x4 grid, so no \
         block holds it; the grid's cells run from (0, 0, 0) to (1, 2, 3). Fix: move it onto one \
         of those cells, or widen the grid to hold it"
    );
}

#[test]
fn a_voxel_naming_a_slot_the_palette_does_not_have_is_refused() {
    let mut ba = unit_air();
    ba.voxels[0] = PaletteIndex(7);
    let err = build_structure_tag(&ba, &target_1_21_4()).expect_err("out-of-range index");
    assert!(
        matches!(
            err,
            JavaStructureError::PaletteIndexOutOfRange { index: 7, len: 1 }
        ),
        "unexpected error: {err}"
    );
    assert!(
        err.to_string().contains('7') && err.to_string().contains('1'),
        "the message should name both the index and the palette length: {err}"
    );
}

#[test]
fn the_check_lands_exactly_on_the_first_index_that_is_not_a_slot() {
    // Both sides of the boundary, since only `len` tells `>=` from `>`.
    let ba = synthetic_cottage();
    let len = ba.palette.entries.len();
    let highest = ba.voxels.iter().map(|i| i.0).max().expect("non-empty");
    assert_eq!(
        usize::from(highest) + 1,
        len,
        "fixture should use the last palette slot, or this proves nothing"
    );
    build_structure_tag(&ba, &target_1_21_4()).expect("in-range indices");

    let mut past_the_end = ba;
    past_the_end.voxels[0] = PaletteIndex(u16::try_from(len).expect("small palette"));
    let err =
        build_structure_tag(&past_the_end, &target_1_21_4()).expect_err("one past the last slot");
    assert!(
        matches!(err, JavaStructureError::PaletteIndexOutOfRange { index, .. }
            if usize::from(index) == len),
        "unexpected error: {err}"
    );
}

#[test]
fn a_block_entity_rides_on_its_voxels_blocks_entry_as_nbt() {
    let root = build_structure_tag(&comparator_array("minecraft:comparator"), &target_1_21_4())
        .expect("build");
    let Tag::List(blocks) = &root.entries["blocks"] else {
        unreachable!()
    };
    let carried: Vec<(usize, &Tag)> = blocks
        .items
        .iter()
        .enumerate()
        .filter_map(|(i, block)| match block {
            Tag::Compound(c) => c.entries.get("nbt").map(|nbt| (i, nbt)),
            _ => panic!("block not compound"),
        })
        .collect();
    let mut nbt = Compound::new();
    nbt.insert("id", Tag::String("minecraft:comparator".to_owned()));
    nbt.insert("OutputSignal", Tag::Int(3));
    // `blocks` walks y, then z, then x: (1, 1, 1) is entry (1 * 3 + 1) * 2 + 1.
    assert_eq!(carried, [(9, &Tag::Compound(nbt))]);
}

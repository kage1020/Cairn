//! The streaming structure writers write the tree builders' bytes, and both refuse every grid the
//! writers could not stream.

use cairn_lang_core::Edition;
use cairn_lang_core::block_array::{
    BlockArray, BlockState, Dims, Entity, EntityData, Face, Palette, PaletteIndex,
};
use cairn_lang_formats::bedrock_structure::{
    BedrockStructureError, ParityNote, build_mcstructure_tag, frames_as_blocks,
    prepare_mcstructure, write_mcstructure,
};
use cairn_lang_formats::data_version::{
    BedrockTarget, resolve_bedrock_target, resolve_java_target,
};
use cairn_lang_formats::java_structure::{
    JavaStructureError, build_structure_tag, prepare_structure, write_compound_gzip,
    write_structure_gzip,
};
use cairn_lang_nbt::NbtIoError;
use cairn_lang_nbt::tag::Tag;

use cairn_lang_formats::registry::builtin_pack;

use crate::common::{
    block_palette, comparator_array, examples, ir_of, latest, lower_source, states_for,
    supported_versions,
};

/// Asserts two encodings match, reporting the first offset where they differ.
fn assert_same_bytes(label: &str, what: &str, actual: &[u8], expected: &[u8]) {
    if actual == expected {
        return;
    }
    let first_difference = actual
        .iter()
        .zip(expected)
        .position(|(a, b)| a != b)
        .unwrap_or(actual.len().min(expected.len()));
    panic!(
        "{label}: {what} differs from the tree's: {} bytes against {}, first difference at \
         offset {first_difference}",
        actual.len(),
        expected.len(),
    );
}

/// Asserts both Java write paths agree with the tree for `array`, at a target on each side of the
/// `DataVersion` that renames a palette entry's keys.
fn assert_java_streams_the_tree(label: &str, array: &BlockArray) {
    for mc_version in ["1.21.4", "26.3"] {
        let label = format!("{label} at {mc_version}");
        assert_java_target_streams_the_tree(&label, array, mc_version);
    }
}

fn assert_java_target_streams_the_tree(label: &str, array: &BlockArray, mc_version: &str) {
    let target = resolve_java_target(mc_version).expect("a shipped target");
    let mut tree = Vec::new();
    write_compound_gzip(
        &mut tree,
        &build_structure_tag(array, &target).expect("build"),
    )
    .expect("tree write");
    let mut streamed = Vec::new();
    prepare_structure(array, &target)
        .expect("prepare")
        .write_gzip(&mut streamed)
        .expect("stream write");
    assert_same_bytes(label, "streamed .nbt", &streamed, &tree);
    let mut one_step = Vec::new();
    write_structure_gzip(&mut one_step, array, &target).expect("one-step write");
    assert_same_bytes(label, "write_structure_gzip", &one_step, &tree);
}

fn latest_bedrock() -> BedrockTarget {
    resolve_bedrock_target("latest").expect("latest")
}

/// Asserts the Bedrock write path at `target` agrees with the tree and its `block_palette` is a
/// set, returning the parity notes and how many of the array's palette entries translation merged.
fn assert_bedrock_streams_the_tree(
    label: &str,
    array: &BlockArray,
    target: &BedrockTarget,
) -> (Vec<ParityNote>, usize) {
    let states = states_for(target);
    let (root, _) = build_mcstructure_tag(array, target, &states).expect("build");
    let mut tree = Vec::new();
    write_mcstructure(&mut tree, &root).expect("tree write");
    let (prepared, notes) = prepare_mcstructure(array, target, &states).expect("prepare");
    let mut streamed = Vec::new();
    prepared.write(&mut streamed).expect("stream write");
    assert_same_bytes(label, "streamed .mcstructure", &streamed, &tree);
    let written = block_palette(&root);
    for (i, entry) in written.iter().enumerate() {
        assert!(
            !written[..i].contains(entry),
            "{label}: block_palette lists {entry:?} twice"
        );
    }
    (
        notes,
        array.palette.entries.len() + frame_blocks(written) - written.len(),
    )
}

/// How many of `palette`'s entries are frame blocks, which the writer adds for an item frame.
fn frame_blocks(palette: &[Tag]) -> usize {
    palette
        .iter()
        .filter(|entry| {
            matches!(entry, Tag::Compound(block) if matches!(
                block.entries.get("name"),
                Some(Tag::String(name)) if name == "minecraft:frame" || name == "minecraft:glow_frame"
            ))
        })
        .count()
}

#[test]
fn every_shipped_structure_streams_the_bytes_its_tree_writes() {
    let examples = examples();
    let mut compared = 0;
    for (name, source) in &examples {
        let ir = lower_source(source, Edition::Java, Some(latest(Edition::Java)));
        for (scope, array) in &ir.structures {
            assert_java_streams_the_tree(&format!("{name} {scope} (java)"), array);
            compared += 1;
        }
    }
    assert!(compared > 0, "java: the examples lowered to nothing");

    let mut notes = 0;
    let mut merged = 0;
    for version in supported_versions(builtin_pack(Edition::Bedrock)) {
        let target = resolve_bedrock_target(version).expect("a targetable version resolves");
        for (name, source) in &examples {
            let ir = lower_source(source, Edition::Bedrock, Some(version));
            for (scope, array) in &ir.structures {
                let label = format!("{name} {scope} (bedrock {version})");
                let (raised, folded) = assert_bedrock_streams_the_tree(&label, array, &target);
                notes += raised.len();
                merged += folded;
            }
        }
    }
    // At a version without a stair corner state, `themed-tower` raises a note and `roof-hip`
    // folds two corner stairs into one block.
    assert!(
        notes > 0,
        "no shipped example raised a parity note on Bedrock"
    );
    assert!(
        merged > 0,
        "no shipped example merged two palette entries on Bedrock"
    );
}

/// A 2×3×4 array that a loop nested in the wrong order writes differently.
fn asymmetric_array() -> BlockArray {
    let mut palette = Palette::new_with_air();
    let slots = [
        PaletteIndex::AIR,
        palette.intern(BlockState::bare("minecraft:oak_planks")),
        palette.intern(BlockState::bare("minecraft:cobblestone")),
    ];
    let dims = Dims { x: 2, y: 3, z: 4 };
    let mut voxels = vec![PaletteIndex::AIR; dims.volume()];
    for y in 0..dims.y {
        for z in 0..dims.z {
            for x in 0..dims.x {
                let i = dims.index(x, y, z).expect("in dims");
                voxels[i] = slots[i % slots.len()];
            }
        }
    }
    BlockArray {
        dims,
        palette,
        voxels,
        block_entities: vec![],
        entities: vec![],
        source_scope: "struct::asymmetric".to_owned(),
        derived: Vec::new(),
    }
}

#[test]
fn an_asymmetric_array_streams_the_bytes_its_tree_writes() {
    let array = asymmetric_array();
    assert_java_streams_the_tree("asymmetric", &array);
    assert_bedrock_streams_the_tree("asymmetric", &array, &latest_bedrock());
}

#[test]
fn a_block_entity_streams_the_bytes_its_tree_writes() {
    assert_java_streams_the_tree("comparator", &comparator_array("minecraft:comparator"));
    let bedrock = comparator_array("minecraft:powered_comparator");
    assert_bedrock_streams_the_tree("comparator", &bedrock, &latest_bedrock());
}

#[test]
fn an_empty_array_streams_the_bytes_its_tree_writes() {
    for dims in [Dims { x: 0, y: 0, z: 0 }, Dims { x: 2, y: 0, z: 3 }] {
        let array = BlockArray {
            dims,
            palette: Palette::new_with_air(),
            voxels: vec![],
            block_entities: vec![],
            entities: vec![],
            source_scope: "struct::empty".to_owned(),
            derived: Vec::new(),
        };
        let label = format!("empty {}x{}x{}", dims.x, dims.y, dims.z);
        assert_java_streams_the_tree(&label, &array);
        assert_bedrock_streams_the_tree(&label, &array, &latest_bedrock());
    }
}

/// `dims` over `voxels` air voxels.
fn grid(dims: Dims, voxels: usize) -> BlockArray {
    BlockArray {
        dims,
        palette: Palette::new_with_air(),
        voxels: vec![PaletteIndex::AIR; voxels],
        block_entities: vec![],
        entities: vec![],
        source_scope: "struct::grid".to_owned(),
        derived: Vec::new(),
    }
}

#[test]
fn a_voxel_count_past_the_list_limit_is_refused_before_a_byte_is_written() {
    // 2000 fits an `i32` on every axis, but 2000^3 does not.
    let array = grid(
        Dims {
            x: 2000,
            y: 2000,
            z: 2000,
        },
        0,
    );
    let java = resolve_java_target("latest").expect("latest");
    let err = prepare_structure(&array, &java).expect_err("java prepare");
    assert!(
        matches!(
            err,
            JavaStructureError::ListTooLong {
                list: "blocks",
                len: 8_000_000_000,
            }
        ),
        "java: got {err:?}",
    );
    let mut written = Vec::new();
    write_structure_gzip(&mut written, &array, &java).expect_err("java one-step write");
    assert!(written.is_empty(), "java wrote {} bytes", written.len());

    let bedrock = resolve_bedrock_target("latest").expect("latest");
    let err =
        prepare_mcstructure(&array, &bedrock, &states_for(&bedrock)).expect_err("bedrock prepare");
    assert!(
        matches!(
            err,
            BedrockStructureError::ListTooLong {
                list: "block_indices",
                len: 8_000_000_000,
            }
        ),
        "bedrock: got {err:?}",
    );
}

/// A refusal of a grid that disagrees with its dims, as both backends' errors carry it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GridRefusal {
    Mismatch { volume: usize, voxels: usize },
    Overflow { x: u32, y: u32, z: u32 },
}

fn java_grid_refusal(err: &JavaStructureError) -> Option<GridRefusal> {
    match *err {
        JavaStructureError::VoxelCountMismatch { volume, voxels } => {
            Some(GridRefusal::Mismatch { volume, voxels })
        }
        JavaStructureError::VolumeOverflow { x, y, z } => Some(GridRefusal::Overflow { x, y, z }),
        _ => None,
    }
}

fn bedrock_grid_refusal(err: &BedrockStructureError) -> Option<GridRefusal> {
    match *err {
        BedrockStructureError::VoxelCountMismatch { volume, voxels } => {
            Some(GridRefusal::Mismatch { volume, voxels })
        }
        BedrockStructureError::VolumeOverflow { x, y, z } => {
            Some(GridRefusal::Overflow { x, y, z })
        }
        _ => None,
    }
}

/// Grids that disagree with their dims, each with how both backends refuse it.
fn disagreeing_grids() -> [(&'static str, BlockArray, GridRefusal); 4] {
    let small = Dims { x: 2, y: 2, z: 2 };
    // Each axis fits an `i32`, and the product overflows `usize`.
    let huge = Dims {
        x: 2_000_000_000,
        y: 2_100_000_000,
        z: u32::try_from(i32::MAX).expect("fits"),
    };
    [
        (
            "short",
            grid(small, 3),
            GridRefusal::Mismatch {
                volume: 8,
                voxels: 3,
            },
        ),
        (
            "long",
            grid(small, 100),
            GridRefusal::Mismatch {
                volume: 8,
                voxels: 100,
            },
        ),
        (
            "empty with voxels",
            grid(Dims { x: 2, y: 0, z: 3 }, 1),
            GridRefusal::Mismatch {
                volume: 0,
                voxels: 1,
            },
        ),
        (
            "overflowing",
            grid(huge, 0),
            GridRefusal::Overflow {
                x: huge.x,
                y: huge.y,
                z: huge.z,
            },
        ),
    ]
}

#[test]
fn a_grid_that_disagrees_with_its_dims_is_refused_by_every_builder_before_a_byte_is_written() {
    let java = resolve_java_target("latest").expect("latest");
    let bedrock = resolve_bedrock_target("latest").expect("latest");
    for (label, array, expected) in disagreeing_grids() {
        let mut written = Vec::new();
        let java_refusals = [
            ("prepare_structure", prepare_structure(&array, &java).err()),
            (
                "build_structure_tag",
                build_structure_tag(&array, &java).err(),
            ),
            (
                "write_structure_gzip",
                write_structure_gzip(&mut written, &array, &java).err(),
            ),
        ];
        for (builder, err) in java_refusals {
            let Some(err) = err else {
                panic!("{label} grid, {builder}: accepted");
            };
            assert_eq!(
                java_grid_refusal(&err),
                Some(expected),
                "{label} grid, {builder}: got {err:?}",
            );
        }
        assert!(
            written.is_empty(),
            "{label} grid: wrote {} bytes",
            written.len()
        );

        let bedrock_refusals = [
            (
                "prepare_mcstructure",
                prepare_mcstructure(&array, &bedrock, &states_for(&bedrock)).err(),
            ),
            (
                "build_mcstructure_tag",
                build_mcstructure_tag(&array, &bedrock, &states_for(&bedrock)).err(),
            ),
        ];
        for (builder, err) in bedrock_refusals {
            let Some(err) = err else {
                panic!("{label} grid, {builder}: accepted");
            };
            assert_eq!(
                bedrock_grid_refusal(&err),
                Some(expected),
                "{label} grid, {builder}: got {err:?}",
            );
        }
    }
}

#[test]
fn an_item_frame_on_a_grid_that_disagrees_with_its_dims_is_left_where_it_is() {
    for (label, mut array, _) in disagreeing_grids() {
        let Dims { x, y, z } = array.dims;
        let far = (
            x.saturating_sub(1),
            y.saturating_sub(1),
            z.saturating_sub(1),
        );
        array.entities.push(Entity {
            id: "minecraft:item_frame".to_owned(),
            pos: (f64::from(far.0), f64::from(far.1), f64::from(far.2)),
            block_pos: far,
            data: EntityData::ItemFrame {
                facing: Face::North,
                item: None,
            },
            nbt: None,
        });
        let ir = ir_of(array);
        assert_eq!(frames_as_blocks(&ir), ir, "{label} grid");
    }
}

#[test]
fn a_palette_string_the_encoder_refuses_is_named_with_its_entry() {
    let id = format!("minecraft:{}", "a".repeat(usize::from(u16::MAX)));
    let mut array = grid(Dims { x: 1, y: 1, z: 1 }, 1);
    array.voxels[0] = array.palette.intern(BlockState::bare(&id));
    let too_long = |source: &NbtIoError, in_encoding: &str| {
        matches!(
            source,
            NbtIoError::StringTooLong {
                len: 65_545,
                encoding,
            } if *encoding == in_encoding
        )
    };

    let err = prepare_structure(&array, &resolve_java_target("latest").expect("latest"))
        .expect_err("java prepare");
    assert!(
        matches!(
            &err,
            JavaStructureError::UnencodablePaletteString { id: named, field, source }
                if *named == id && field == "its id" && too_long(source, "Modified UTF-8")
        ),
        "java: got {err:?}",
    );
    let bedrock = resolve_bedrock_target("latest").expect("latest");
    let err =
        prepare_mcstructure(&array, &bedrock, &states_for(&bedrock)).expect_err("bedrock prepare");
    assert!(
        matches!(
            &err,
            BedrockStructureError::UnencodablePaletteString { id: named, field, source }
                if *named == id && field == "its id" && too_long(source, "UTF-8")
        ),
        "bedrock: got {err:?}",
    );
    assert_eq!(
        err.to_string(),
        format!(
            "palette entry `minecraft:{}…`: its id cannot be written as NBT: nbt: the string takes \
             65545 bytes of UTF-8, past the 65535 an NBT string holds. Fix: shorten the `mat=` of \
             the `raw_block` or `raw_fill` that names it",
            "a".repeat(22)
        ),
    );

    let mut array = grid(Dims { x: 1, y: 1, z: 1 }, 1);
    let mut state = BlockState::bare("minecraft:oak_stairs");
    state
        .properties
        .insert("facing".to_owned(), "n".repeat(usize::from(u16::MAX) + 1));
    array.voxels[0] = array.palette.intern(state);
    let err = prepare_structure(&array, &resolve_java_target("latest").expect("latest"))
        .expect_err("java prepare");
    assert!(
        matches!(
            &err,
            JavaStructureError::UnencodablePaletteString { field, .. }
                if field == "the value of property `facing`"
        ),
        "java property: got {err:?}",
    );
}

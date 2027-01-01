//! `read_structure` over what the `.nbt` writer wrote, and over files only the game or another
//! tool would write.

use cairn_lang_core::Edition;
use cairn_lang_core::block_array::{BlockState, Dims, PaletteIndex};
use cairn_lang_formats::data_version::{JavaTarget, resolve_java_target};
use cairn_lang_formats::java_structure::{
    StoredStructure, StructureReadError, prepare_structure, read_structure,
};
use cairn_lang_formats::volume::{BlockVolume, StoredBlockEntity};
use cairn_lang_nbt::tag::{Compound, List, Tag};
use cairn_lang_nbt::{NbtReadError, write_java_gzip, write_java_uncompressed};

use crate::common::{
    comparator_array, examples, gzip, latest, lower_example, nbt_volume_of, structure_voids,
};

fn target(version: &str) -> JavaTarget {
    resolve_java_target(version).expect("a targetable version")
}

fn compound<const N: usize>(entries: [(&str, Tag); N]) -> Compound {
    let mut compound = Compound::new();
    for (name, tag) in entries {
        compound.insert(name, tag);
    }
    compound
}

fn named(id: &str) -> Compound {
    compound([("Name", Tag::String(id.to_owned()))])
}

fn block(state: i32, pos: [i32; 3]) -> Compound {
    compound([
        ("state", Tag::Int(state)),
        ("pos", Tag::List(List::of_ints(pos))),
    ])
}

/// A structure root of `size` with `palette` and `blocks`, saved at 1.21.4.
fn structure(size: [i32; 3], palette: Vec<Compound>, blocks: Vec<Compound>) -> Compound {
    compound([
        ("size", Tag::List(List::of_ints(size))),
        ("palette", Tag::List(List::of_compounds(palette))),
        ("blocks", Tag::List(List::of_compounds(blocks))),
        ("entities", Tag::List(List::empty())),
        ("DataVersion", Tag::Int(4189)),
    ])
}

fn bytes(root: &Compound) -> Vec<u8> {
    let mut bytes = Vec::new();
    write_java_gzip(&mut bytes, "", root).expect("the root writes");
    bytes
}

fn read(root: &Compound) -> StoredStructure {
    read_structure(bytes(root).as_slice()).expect("the file reads")
}

fn read_error(root: &Compound) -> StructureReadError {
    read_structure(bytes(root).as_slice()).expect_err("the file is refused")
}

#[test]
fn a_struct_reads_back_as_its_block_array_with_its_block_entity() {
    let array = comparator_array("minecraft:comparator");
    let mut bytes = Vec::new();
    prepare_structure(&array, &target("1.20.4"))
        .expect("the array prepares")
        .write_gzip(&mut bytes)
        .expect("the file writes");
    let read = read_structure(bytes.as_slice()).expect("the file reads back");
    assert_eq!(
        read,
        StoredStructure {
            data_version: 3700,
            volume: nbt_volume_of(&array, &target("1.20.4")),
            voids: Vec::new(),
            palettes: 1,
            entities: vec![],
        }
    );
}

#[test]
fn every_shipped_example_reads_back_as_its_block_arrays_under_either_palette_key_pair() {
    for version in ["1.20.4", latest(Edition::Java)] {
        for (name, _) in examples() {
            let ir = lower_example(&name, Edition::Java, None);
            for array in ir.structures.values() {
                let mut bytes = Vec::new();
                prepare_structure(array, &target(version))
                    .expect("the array prepares")
                    .write_gzip(&mut bytes)
                    .expect("the file writes");
                let read = read_structure(bytes.as_slice()).expect("the file reads back");
                assert_eq!(
                    read.volume,
                    nbt_volume_of(array, &target(version)),
                    "{name} at {version}"
                );
                assert_eq!(read.voids, structure_voids(array), "{name} at {version}");
            }
        }
    }
}

#[test]
fn a_cell_blocks_lists_nothing_at_reads_as_air_added_to_a_palette_without_it() {
    let stone = || named("minecraft:stone");
    let mut chest = block(0, [2, 0, 0]);
    chest.insert(
        "nbt",
        Tag::Compound(compound([
            ("id", Tag::String("minecraft:chest".to_owned())),
            ("Lock", Tag::String(String::new())),
        ])),
    );
    let root = structure([3, 1, 1], vec![stone()], vec![chest, block(0, [0, 0, 0])]);
    assert_eq!(
        read(&root),
        StoredStructure {
            data_version: 4189,
            volume: BlockVolume::new(
                Dims { x: 3, y: 1, z: 1 },
                vec![BlockState::bare("minecraft:stone"), BlockState::air()],
                vec![PaletteIndex(0), PaletteIndex(1), PaletteIndex(0)],
                vec![StoredBlockEntity {
                    pos: (2, 0, 0),
                    id: "minecraft:chest".to_owned(),
                    data: compound([("Lock", Tag::String(String::new()))]),
                }],
            )
            .expect("a volume"),
            voids: vec![false, true, false],
            palettes: 1,
            entities: vec![],
        }
    );
}

#[test]
fn of_several_palettes_the_first_is_read_and_the_rest_counted() {
    let mut root = structure([1, 1, 1], vec![], vec![block(0, [0, 0, 0])]);
    root.entries.shift_remove("palette");
    let palette = |id: &str| Tag::List(List::of_compounds(vec![named(id)]));
    root.insert(
        "palettes",
        Tag::List(List::of_tags(
            9,
            vec![
                palette("minecraft:white_wool"),
                palette("minecraft:red_wool"),
                palette("minecraft:blue_wool"),
            ],
        )),
    );
    let read = read(&root);
    assert_eq!(
        (read.volume.palette(), read.palettes),
        ([BlockState::bare("minecraft:white_wool")].as_slice(), 3)
    );
}

#[test]
fn a_palette_name_without_a_namespace_is_read_in_minecraft() {
    let log = compound([
        ("id", Tag::String("oak_log".to_owned())),
        (
            "properties",
            Tag::Compound(compound([("axis", Tag::String("y".to_owned()))])),
        ),
    ]);
    let root = structure(
        [3, 1, 1],
        vec![named("stone"), named("air"), log],
        vec![block(0, [0, 0, 0]), block(2, [2, 0, 0])],
    );
    let read = read(&root);
    let mut log = BlockState::bare("minecraft:oak_log");
    log.properties.insert("axis".to_owned(), "y".to_owned());
    assert_eq!(
        (read.volume.palette(), read.volume.voxels(), read.voids),
        (
            [BlockState::bare("minecraft:stone"), BlockState::air(), log].as_slice(),
            [PaletteIndex(0), PaletteIndex(1), PaletteIndex(2)].as_slice(),
            vec![false, true, false],
        )
    );
}

#[test]
fn a_block_entry_the_palette_or_size_cannot_place_is_refused() {
    let stone = || vec![named("minecraft:stone")];
    let two = || vec![named("minecraft:stone"), named("minecraft:dirt")];
    let refused: Vec<String> = [
        structure([2, 1, 1], stone(), vec![block(1, [0, 0, 0])]),
        structure([2, 1, 1], two(), vec![block(2, [0, 0, 0])]),
        structure([2, 1, 1], two(), vec![block(-1, [0, 0, 0])]),
        structure([2, 1, 1], vec![], vec![block(0, [0, 0, 0])]),
        structure([2, 1, 1], stone(), vec![block(0, [2, 0, 0])]),
        structure([2, 1, 1], stone(), vec![block(0, [-1, 0, 0])]),
        structure(
            [2, 1, 1],
            stone(),
            vec![block(0, [1, 0, 0]), block(0, [1, 0, 0])],
        ),
        structure([300, 300, 300], stone(), vec![]),
    ]
    .iter()
    .map(|root| read_error(root).to_string())
    .collect();
    assert_eq!(
        refused,
        [
            "`blocks[0]` has state 1, past the palette's end; a state is 0, the palette's one \
             entry",
            "`blocks[0]` has state 2, past the palette's end; a state is 0 to 1, one of the \
             palette's 2 entries",
            "`blocks[0]` has state -1, below 0; a state is 0 to 1, one of the palette's 2 entries",
            "`blocks[0]` has state 0, past the palette's end; the palette has no entries for a \
             state to name",
            "`blocks[0]` is at 2,0,0, outside the structure's 2x1x1",
            "`blocks[0]` is at -1,0,0, outside the structure's 2x1x1",
            "`blocks[1]` is at 1,0,0, where an earlier entry already is",
            "the structure holds 27000000 voxels, past the 16777216 a block array may hold",
        ]
    );
}

#[test]
fn a_field_of_the_wrong_shape_is_refused_by_its_path() {
    let base = || {
        structure(
            [1, 1, 1],
            vec![named("minecraft:stone")],
            vec![block(0, [0, 0, 0])],
        )
    };
    let mut no_data_version = base();
    no_data_version.entries.shift_remove("DataVersion");
    let mut short_size = base();
    short_size.insert("size", Tag::List(List::of_ints([1, 1])));
    let mut no_palette = base();
    no_palette.entries.shift_remove("palette");
    let unnamed = structure([1, 1, 1], vec![Compound::new()], vec![block(0, [0, 0, 0])]);
    let mut no_blocks = base();
    no_blocks.entries.shift_remove("blocks");
    let mut stateless = block(0, [0, 0, 0]);
    stateless.entries.shift_remove("state");
    let stateless = structure([1, 1, 1], vec![named("minecraft:stone")], vec![stateless]);
    let mut short_pos = block(0, [0, 0, 0]);
    short_pos.insert("pos", Tag::List(List::of_ints([0, 0])));
    let short_pos = structure([1, 1, 1], vec![named("minecraft:stone")], vec![short_pos]);
    let refused: Vec<(String, &str)> = [
        no_data_version,
        short_size,
        no_palette,
        unnamed,
        no_blocks,
        stateless,
        short_pos,
    ]
    .iter()
    .map(|root| match read_error(root) {
        StructureReadError::Malformed { path, expected } => (path, expected),
        other => panic!("not malformed: {other:?}"),
    })
    .collect();
    assert_eq!(
        refused,
        [
            ("DataVersion".to_owned(), "an int"),
            ("size".to_owned(), "a list of three ints, none negative"),
            ("palette".to_owned(), "a list of block states"),
            ("palette[0].Name".to_owned(), "a block id string"),
            ("blocks".to_owned(), "a list of compounds"),
            ("blocks[0].state".to_owned(), "an int"),
            ("blocks[0].pos".to_owned(), "a list of three ints"),
        ]
    );
}

#[test]
fn a_block_entity_with_no_string_id_is_named_by_the_block_at_its_cell() {
    let items = || ("Items", Tag::List(List::of_compounds(Vec::new())));
    let mut barrel = block(1, [0, 0, 0]);
    barrel.insert(
        "nbt",
        Tag::Compound(compound([("id", Tag::Int(5)), items()])),
    );
    let mut chest = block(0, [1, 0, 0]);
    chest.insert("nbt", Tag::Compound(compound([items()])));
    let root = structure(
        [2, 1, 1],
        vec![named("minecraft:chest"), named("minecraft:barrel")],
        vec![chest, barrel],
    );
    assert_eq!(
        read(&root).volume.block_entities(),
        [
            StoredBlockEntity {
                pos: (1, 0, 0),
                id: "minecraft:chest".to_owned(),
                data: compound([items()]),
            },
            StoredBlockEntity {
                pos: (0, 0, 0),
                id: "minecraft:barrel".to_owned(),
                data: compound([("id", Tag::Int(5)), items()]),
            },
        ]
    );
}

#[test]
fn bytes_that_are_not_gzip_are_an_nbt_error() {
    let err = read_structure(&b"not a structure"[..]).expect_err("refused");
    assert!(
        matches!(err, StructureReadError::Nbt(NbtReadError::Io(_))),
        "got {err:?}"
    );
}

/// The kind of I/O failure the gzip decoder refuses `bytes` with.
fn gzip_error(bytes: &[u8]) -> std::io::ErrorKind {
    match read_structure(bytes).expect_err("the file is refused") {
        StructureReadError::Nbt(NbtReadError::Io(io)) => io.kind(),
        other => panic!("not a gzip failure: {other:?}"),
    }
}

#[test]
fn a_gzip_trailer_that_does_not_match_is_refused() {
    let bytes = bytes(&structure([1, 1, 1], vec![], vec![block(0, [0, 0, 0])]));
    let mut crc = bytes.clone();
    let at = crc.len() - 8;
    crc[at] ^= 1;
    let mut size = bytes.clone();
    let at = size.len() - 1;
    size[at] ^= 1;
    let kinds = [crc.as_slice(), size.as_slice(), &bytes[..bytes.len() - 8]].map(gzip_error);
    assert_eq!(
        kinds,
        [
            std::io::ErrorKind::InvalidInput,
            std::io::ErrorKind::InvalidInput,
            std::io::ErrorKind::UnexpectedEof,
        ]
    );
}

#[test]
fn input_past_the_root_is_refused_in_the_stream_and_after_the_gzip_member() {
    let root = structure([1, 1, 1], vec![], vec![block(0, [0, 0, 0])]);
    let mut uncompressed = Vec::new();
    write_java_uncompressed(&mut uncompressed, "", &root).expect("the root writes");
    let end = uncompressed.len() as u64;
    let mut in_stream = uncompressed.clone();
    in_stream.push(0);
    let mut second_member = gzip(&uncompressed);
    second_member.extend(gzip(&uncompressed));
    for bytes in [gzip(&in_stream), second_member] {
        let err = read_structure(bytes.as_slice()).expect_err("the file is refused");
        assert!(
            matches!(err, StructureReadError::Nbt(NbtReadError::TrailingBytes { offset }) if offset == end),
            "got {err:?}"
        );
    }

    let mut garbage = gzip(&uncompressed);
    garbage.extend(b"not a gzip member");
    assert_eq!(gzip_error(&garbage), std::io::ErrorKind::InvalidInput);
}

/// `root`'s bytes with each entry of `again` stored a second time after its own.
fn stored_twice(root: &Compound, again: &Compound) -> Vec<u8> {
    let mut first = Vec::new();
    write_java_uncompressed(&mut first, "", root).expect("the root writes");
    let mut second = Vec::new();
    write_java_uncompressed(&mut second, "", again).expect("the entries write");
    // Each is a root compound: a type byte and an empty name, its entries, then its end tag.
    first.pop();
    first.extend_from_slice(&second[3..]);
    gzip(&first)
}

#[test]
fn a_field_of_the_root_stored_twice_is_refused() {
    let base = || {
        structure(
            [2, 1, 1],
            vec![named("minecraft:chest")],
            vec![block(0, [0, 0, 0])],
        )
    };
    let mut chest = block(0, [1, 0, 0]);
    chest.insert(
        "nbt",
        Tag::Compound(compound([(
            "id",
            Tag::String("minecraft:chest".to_owned()),
        )])),
    );
    let mut listed = base();
    listed.insert(
        "blocks",
        Tag::List(List::of_compounds(vec![block(0, [0, 0, 0]), chest])),
    );
    let mut palettes = base();
    palettes.entries.shift_remove("palette");
    let palette = || Tag::List(List::of_compounds(vec![named("minecraft:stone")]));
    palettes.insert(
        "palettes",
        Tag::List(List::of_tags(9, vec![palette(), palette()])),
    );
    let cases = [
        (base(), "DataVersion", Tag::Int(3955)),
        (base(), "size", Tag::List(List::of_ints([1, 1, 1]))),
        (base(), "palette", palette()),
        (
            palettes,
            "palettes",
            Tag::List(List::of_tags(9, vec![palette()])),
        ),
        (listed, "blocks", Tag::List(List::empty())),
        (base(), "entities", Tag::List(List::empty())),
    ];
    for (root, name, tag) in cases {
        let bytes = stored_twice(&root, &compound([(name, tag)]));
        match read_structure(bytes.as_slice()) {
            Err(StructureReadError::StoredTwice { path }) => assert_eq!(path, name),
            other => panic!("`{name}` stored twice is not refused: {other:?}"),
        }
    }
    let message = StructureReadError::StoredTwice {
        path: "blocks".to_owned(),
    }
    .to_string();
    assert_eq!(
        message,
        "`blocks` is stored twice, where a compound holds each name once"
    );
}

#[test]
fn palettes_is_read_over_palette_in_either_order_as_the_game_reads_it() {
    let palette = |id: &str| Tag::List(List::of_compounds(vec![named(id)]));
    let palettes = || {
        Tag::List(List::of_tags(
            9,
            vec![
                palette("minecraft:white_wool"),
                palette("minecraft:red_wool"),
            ],
        ))
    };
    let mut after = structure(
        [1, 1, 1],
        vec![named("minecraft:stone")],
        vec![block(0, [0, 0, 0])],
    );
    after.insert("palettes", palettes());
    let mut before = structure([1, 1, 1], vec![], vec![block(0, [0, 0, 0])]);
    before.entries.shift_remove("palette");
    before
        .entries
        .shift_insert(0, "palettes".to_owned(), palettes());
    before.insert("palette", palette("minecraft:stone"));
    for root in [after, before] {
        let read = read(&root);
        assert_eq!(
            (read.volume.palette(), read.palettes),
            ([BlockState::bare("minecraft:white_wool")].as_slice(), 2)
        );
    }
}

#[test]
fn a_property_name_that_would_change_the_line_is_escaped_in_the_refusal() {
    let mut properties = Compound::new();
    properties.insert("a\nb\u{1b}[31m", Tag::Int(2));
    let mut stairs = named("minecraft:oak_stairs");
    stairs.insert("Properties", Tag::Compound(properties));
    assert_eq!(
        read_error(&structure([1, 1, 1], vec![stairs], vec![])).to_string(),
        r"`palette[0].Properties.a\nb\u{1b}[31m` is missing or is not a string"
    );
}

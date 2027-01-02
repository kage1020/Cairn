//! Importing a `.mcstructure`: its blocks spelled in the canonical vocabulary, its water layer,
//! how it is stamped, and what it loses.

use cairn_lang_core::CAIRN_VERSION;
use cairn_lang_core::Edition;
use cairn_lang_core::block_array::{BlockArray, Dims, PaletteIndex};
use cairn_lang_core::transliterate::TransliterateError;
use cairn_lang_formats::bedrock_structure::read_mcstructure;
use cairn_lang_formats::data_version::{BedrockTarget, resolve_bedrock_target};
use cairn_lang_formats::import::{
    ImportError, ImportFormat, LossKind, RawImport, SavedVersion, SemanticLoss, StampFit,
    decode_structure, import_raw,
};
use cairn_lang_formats::registry::builtin_pack;
use cairn_lang_nbt::tag::{Compound, List, Tag};

use crate::common::{
    BedrockCell, bedrock_cells, compile_source, mcstructure_bytes, mcstructure_root, spelled_array,
};

fn target(version: &str) -> BedrockTarget {
    resolve_bedrock_target(version).expect("a shipped target")
}

fn imported(root: &Compound, name: &str) -> RawImport {
    import_raw(
        mcstructure_bytes(root).as_slice(),
        ImportFormat::Mcstructure,
        name,
    )
    .unwrap_or_else(|error| panic!("{name} does not import: {error}"))
}

/// The `structure.palette.default` compound of `root`, to edit.
fn default_palette(root: &mut Compound) -> &mut Compound {
    let Some(Tag::Compound(structure)) = root.entries.get_mut("structure") else {
        panic!("a structure");
    };
    let Some(Tag::Compound(palette)) = structure.entries.get_mut("palette") else {
        panic!("a palette");
    };
    let Some(Tag::Compound(default)) = palette.entries.get_mut("default") else {
        panic!("a default palette");
    };
    default
}

/// The `block_palette` entries of `root`, to edit.
fn block_palette(root: &mut Compound) -> &mut Vec<Tag> {
    let Some(Tag::List(list)) = default_palette(root).entries.get_mut("block_palette") else {
        panic!("a block palette");
    };
    &mut list.items
}

/// The `block_indices` layer `layer` of `root`, to edit.
fn layer(root: &mut Compound, layer: usize) -> &mut Vec<Tag> {
    let Some(Tag::Compound(structure)) = root.entries.get_mut("structure") else {
        panic!("a structure");
    };
    let Some(Tag::List(layers)) = structure.entries.get_mut("block_indices") else {
        panic!("block indices");
    };
    let Tag::List(layer) = &mut layers.items[layer] else {
        panic!("a layer");
    };
    &mut layer.items
}

fn header(file: &str, saved: &str, version: &str, reason: &str) -> String {
    format!(
        "# imported from `{file}`, a Bedrock structure saved at {saved}\n\
         # stamped bedrock {version}: {reason}\n\
         # raw transliteration: blocks and their regularity, not the author's intent \
         (W_SEMANTIC_LOSS)\n\
         @cairn {CAIRN_VERSION}\n\
         @requires bedrock version>={version}\n\
         @intended_targets [\"{version}\"]\n"
    )
}

fn loss(unit: &str, kind: LossKind, what: &str) -> SemanticLoss {
    SemanticLoss {
        unit: Some(unit.to_owned()),
        kind,
        what: what.to_owned(),
    }
}

/// Each cell of a `.mcstructure`'s bytes.
fn cells(bytes: &[u8]) -> Vec<BedrockCell> {
    bedrock_cells(&read_mcstructure(bytes).expect("the file reads").volume)
}

#[test]
fn a_bedrock_structure_imports_in_the_canonical_vocabulary_and_builds_the_same_file() {
    let built = spelled_array(
        "stoop",
        Dims { x: 3, y: 2, z: 1 },
        &[
            "minecraft:stone",
            "minecraft:stone",
            "minecraft:stone",
            "minecraft:oak_stairs[facing=east,half=top,waterlogged=true]",
            "minecraft:redstone_torch[lit=false]",
            "minecraft:oak_slab[type=double]",
        ],
    );
    let root = mcstructure_root(&built, "1.21.60");
    let import = imported(&root, "stoop.mcstructure");
    assert_eq!(
        import.transliteration.source,
        format!(
            "{}\n\
             struct stoop size=3x1\n  \
               raw_fill mat=minecraft:stone from=0,0,0 to=2,0,0 origin=imported\n  \
               raw_block mat=minecraft:oak_stairs[facing=east,half=top,waterlogged=true] \
             at=0,1,0 origin=imported\n  \
               raw_block mat=minecraft:redstone_torch[lit=false] at=1,1,0 origin=imported\n  \
               raw_block mat=minecraft:oak_slab[type=double] at=2,1,0 origin=imported\n",
            header(
                "stoop.mcstructure",
                "block version 1.21.60.33",
                "1.21.60",
                "a shipped target that saves that block version"
            )
        )
    );
    let kinds: Vec<LossKind> = import.decoded.losses.iter().map(|loss| loss.kind).collect();
    assert_eq!(kinds, [LossKind::Intent]);
    let compiled = compile_source(&import.transliteration.source, Edition::Bedrock, "1.21.60")
        .expect("the import builds");
    let again = mcstructure_root(&compiled.structures["struct::stoop"], "1.21.60");
    assert_eq!(
        cells(&mcstructure_bytes(&again)),
        cells(&mcstructure_bytes(&root))
    );
}

/// `source`'s struct `name` built at bedrock `version` as `cairn compile` builds it, written as a
/// `.mcstructure` and imported: the import, the file's cells, and the cells of what compiling the
/// import at its stamp builds.
fn round_trip(
    source: &str,
    name: &str,
    version: &str,
) -> (RawImport, Vec<BedrockCell>, Vec<BedrockCell>) {
    let scope = format!("struct::{name}");
    let built = compile_source(source, Edition::Bedrock, version)
        .unwrap_or_else(|codes| panic!("the source builds at {version}: {codes:?}"));
    let file = mcstructure_bytes(&mcstructure_root(&built.structures[&scope], version));
    let import = import_raw(
        file.as_slice(),
        ImportFormat::Mcstructure,
        &format!("{name}.mcstructure"),
    )
    .unwrap_or_else(|error| panic!("{name} imports at {version}: {error}"));
    let stamp = import.decoded.stamp.mc_version().to_owned();
    let rebuilt = compile_source(&import.transliteration.source, Edition::Bedrock, &stamp)
        .unwrap_or_else(|codes| panic!("the import builds at {stamp}: {codes:?}"));
    let again = mcstructure_bytes(&mcstructure_root(&rebuilt.structures[&scope], &stamp));
    (import, cells(&file), cells(&again))
}

/// The written source past its header.
fn body(source: &str) -> &str {
    source.split_once("\n\n").map_or(source, |(_, body)| body)
}

/// A row of blocks Bedrock writes as the id of another Java block too, which their `facing` or
/// `half` tells apart, at its default but in the upper seagrass, with a wall behind them.
const PICKED_BY_DEFAULT: &str = "@cairn 2026.11.0

struct walls size=10x2
  raw_fill mat=minecraft:stone from=0,0,1 to=9,1,1 origin=imported
  raw_block mat=minecraft:redstone_torch[facing=north] at=0,0,0 origin=imported
  raw_block mat=minecraft:unlit_redstone_torch[facing=north,lit=false] at=1,0,0 origin=imported
  raw_block mat=minecraft:torch[facing=north] at=2,0,0 origin=imported
  raw_block mat=minecraft:soul_torch[facing=north] at=3,0,0 origin=imported
  raw_block mat=minecraft:oak_hanging_sign[facing=north] at=4,0,0 origin=imported
  raw_block mat=minecraft:bamboo_hanging_sign[facing=north,waterlogged=true] at=5,0,0 origin=imported
  raw_block mat=minecraft:melon_stem[facing=north] at=6,0,0 origin=imported
  raw_block mat=minecraft:pumpkin_stem[facing=north] at=7,0,0 origin=imported
  raw_block mat=minecraft:seagrass[half=lower] at=8,0,0 origin=imported
  raw_block mat=minecraft:seagrass[half=upper] at=8,1,0 origin=imported
";

#[test]
fn a_state_at_its_default_that_picks_the_block_is_written_at_every_target() {
    for version in builtin_pack(Edition::Bedrock).targetable_versions() {
        let (import, file, rebuilt) = round_trip(PICKED_BY_DEFAULT, "walls", &version);
        assert_eq!(
            body(&import.transliteration.source),
            "struct walls size=10x2\n  \
               raw_block mat=minecraft:redstone_torch[facing=north] at=0,0,0 origin=imported\n  \
               raw_block mat=minecraft:unlit_redstone_torch[facing=north,lit=false] at=1,0,0 \
             origin=imported\n  \
               raw_block mat=minecraft:torch[facing=north] at=2,0,0 origin=imported\n  \
               raw_block mat=minecraft:soul_torch[facing=north] at=3,0,0 origin=imported\n  \
               raw_block mat=minecraft:oak_hanging_sign[facing=north] at=4,0,0 origin=imported\n  \
               raw_block mat=minecraft:bamboo_hanging_sign[facing=north,waterlogged=true] \
             at=5,0,0 origin=imported\n  \
               raw_block mat=minecraft:melon_stem[facing=north] at=6,0,0 origin=imported\n  \
               raw_block mat=minecraft:pumpkin_stem[facing=north] at=7,0,0 origin=imported\n  \
               raw_block mat=minecraft:seagrass[half=lower] at=8,0,0 origin=imported\n  \
               raw_fill mat=minecraft:stone from=0,0,1 to=9,1,1 origin=imported\n  \
               raw_block mat=minecraft:seagrass[half=upper] at=8,1,0 origin=imported\n",
            "at {version}"
        );
        let kinds: Vec<LossKind> = import.decoded.losses.iter().map(|loss| loss.kind).collect();
        assert_eq!(kinds, [LossKind::Intent], "at {version}");
        assert_eq!(rebuilt, file, "at {version}");
    }
}

/// A wall head of each kind, facing north from the wall behind it.
const WALL_HEADS: &str = "@cairn 2026.11.0

struct heads size=7x2
  raw_fill mat=minecraft:stone from=0,0,1 to=6,0,1 origin=imported
  raw_block mat=minecraft:skeleton_skull[facing=north] at=0,0,0 origin=imported
  raw_block mat=minecraft:wither_skeleton_skull[facing=north] at=1,0,0 origin=imported
  raw_block mat=minecraft:zombie_head[facing=north] at=2,0,0 origin=imported
  raw_block mat=minecraft:player_head[facing=north] at=3,0,0 origin=imported
  raw_block mat=minecraft:creeper_head[facing=north] at=4,0,0 origin=imported
  raw_block mat=minecraft:dragon_head[facing=north] at=5,0,0 origin=imported
  raw_block mat=minecraft:piglin_head[facing=north] at=6,0,0 origin=imported
";

#[test]
fn a_wall_head_is_written_with_the_facing_that_picks_it_from_the_floor_head() {
    for version in ["1.21.60", "1.26.60", "1.26.70"] {
        let (import, file, rebuilt) = round_trip(WALL_HEADS, "heads", version);
        assert_eq!(
            body(&import.transliteration.source),
            "struct heads size=7x2\n  \
               raw_block mat=minecraft:skeleton_skull[facing=north] at=0,0,0 origin=imported\n  \
               raw_block mat=minecraft:wither_skeleton_skull[facing=north] at=1,0,0 \
             origin=imported\n  \
               raw_block mat=minecraft:zombie_head[facing=north] at=2,0,0 origin=imported\n  \
               raw_block mat=minecraft:player_head[facing=north] at=3,0,0 origin=imported\n  \
               raw_block mat=minecraft:creeper_head[facing=north] at=4,0,0 origin=imported\n  \
               raw_block mat=minecraft:dragon_head[facing=north] at=5,0,0 origin=imported\n  \
               raw_block mat=minecraft:piglin_head[facing=north] at=6,0,0 origin=imported\n  \
               raw_fill mat=minecraft:stone from=0,0,1 to=6,0,1 origin=imported\n",
            "at {version}"
        );
        assert_eq!(rebuilt, file, "at {version}");
    }
}

/// Blocks 1.21.0 writes as the block another Java block is, each at its default `axis`, `facing`
/// or `rotation`: the pillars merged into their blocks, and a wall and a floor head merged into
/// `skull`, the floor head turned, which Bedrock keeps in its block entity.
const MERGED_AT_1_21_0: &str = "@cairn 2026.11.0

struct merged size=4x2
  raw_fill mat=minecraft:stone from=0,0,1 to=2,0,1 origin=imported
  raw_block mat=minecraft:quartz_block[axis=y] at=0,0,0 origin=imported
  raw_block mat=minecraft:purpur_block[axis=y] at=1,0,0 origin=imported
  raw_block mat=minecraft:skull[facing=north] at=2,0,0 origin=imported
  raw_block mat=minecraft:skull[rotation=8] at=3,0,0 origin=imported
";

#[test]
fn a_pillar_or_head_1_21_0_merges_into_another_block_is_written_with_the_state_that_picks_it() {
    let (import, file, rebuilt) = round_trip(MERGED_AT_1_21_0, "merged", "1.21.0");
    assert_eq!(
        body(&import.transliteration.source),
        "struct merged size=4x2\n  \
           raw_block mat=minecraft:quartz_block[axis=y] at=0,0,0 origin=imported\n  \
           raw_block mat=minecraft:purpur_block[axis=y] at=1,0,0 origin=imported\n  \
           raw_block mat=minecraft:skull[facing=north] at=2,0,0 origin=imported\n  \
           raw_block mat=minecraft:skull[rotation=0] at=3,0,0 origin=imported\n  \
           raw_fill mat=minecraft:stone from=0,0,1 to=2,0,1 origin=imported\n"
    );
    assert_eq!(rebuilt, file);
}

#[test]
fn a_shared_block_version_is_stamped_with_the_oldest_target_whose_map_spells_every_block() {
    let corner = spelled_array(
        "corner",
        Dims { x: 1, y: 1, z: 1 },
        &["minecraft:oak_stairs[shape=outer_left]"],
    );
    let plain = spelled_array("plain", Dims { x: 1, y: 1, z: 1 }, &["minecraft:stone"]);
    let stamped = |array: &BlockArray| {
        imported(&mcstructure_root(array, "1.26.60"), "a.mcstructure")
            .decoded
            .stamp
            .mc_version()
            .to_owned()
    };
    assert_eq!(
        (stamped(&corner), stamped(&plain)),
        ("1.26.60".to_owned(), "1.21.60".to_owned())
    );
}

#[test]
fn a_shared_block_version_no_map_spells_whole_is_stamped_with_the_oldest_that_spells_the_most() {
    let mut root = mcstructure_root(
        &spelled_array(
            "corner",
            Dims { x: 2, y: 1, z: 1 },
            &["minecraft:oak_stairs[shape=outer_left]", "minecraft:dirt"],
        ),
        "1.26.60",
    );
    let Tag::Compound(dirt) = &mut block_palette(&mut root)[2] else {
        panic!("a compound");
    };
    let mut odd = Compound::new();
    odd.insert("bogus", Tag::Int(1));
    dirt.insert("states", Tag::Compound(odd));
    let import = imported(&root, "corner.mcstructure");
    assert_eq!(import.decoded.stamp.mc_version(), "1.26.60");
    assert_eq!(
        import.decoded.losses[1..],
        [loss(
            "corner",
            LossKind::Unspelled,
            "`minecraft:dirt[bogus=1]` (1 cell) has no canonical state at bedrock 1.26.60, so it \
             is written by its id alone and builds that block's default states"
        )]
    );
}

#[test]
fn a_shared_block_version_is_stamped_with_the_target_that_declares_every_block_when_neither_spells_it()
 {
    let mut root = mcstructure_root(
        &spelled_array(
            "slab",
            Dims { x: 2, y: 1, z: 1 },
            &["minecraft:dirt", "minecraft:stone"],
        ),
        "1.26.60",
    );
    let Tag::Compound(slab) = &mut block_palette(&mut root)[1] else {
        panic!("a compound");
    };
    slab.insert(
        "name",
        Tag::String("minecraft:lime_wool_double_slab".to_owned()),
    );
    let mut half = Compound::new();
    half.insert("minecraft:vertical_half", Tag::String("top".to_owned()));
    slab.insert("states", Tag::Compound(half));
    let import = imported(&root, "slab.mcstructure");
    assert_eq!(import.decoded.stamp.mc_version(), "1.26.60");
    assert_eq!(
        import.decoded.losses[1..],
        [loss(
            "slab",
            LossKind::Unspelled,
            "`minecraft:lime_wool_double_slab[minecraft:vertical_half=top]` (1 cell) has no \
             canonical state at bedrock 1.26.60, so it is written by its id alone and builds that \
             block's default states"
        )]
    );
}

/// A `.mcstructure` of `minecraft:chain`, which bedrock 1.21.60 declares and 1.26.60 does not,
/// then each of `slabs` as a wool double slab with `vertical_half` at `half`, which only 1.26.60
/// declares, at the block version the two share.
fn chain_and_slabs(slabs: &[&str], half: &str) -> Compound {
    let mut cells = vec!["minecraft:chain[axis=y]"];
    cells.extend(std::iter::repeat_n("minecraft:stone", slabs.len()));
    let dims = Dims {
        x: u32::try_from(cells.len()).expect("a few cells"),
        y: 1,
        z: 1,
    };
    let mut root = mcstructure_root(&spelled_array("mixed", dims, &cells), "1.21.60");
    let palette = block_palette(&mut root);
    assert_eq!(palette.len(), 3, "air, the chain and one stone entry");
    let Tag::Compound(stone) = palette.pop().expect("the stone entry") else {
        panic!("a compound");
    };
    for colour in slabs {
        let mut slab = stone.clone();
        slab.insert(
            "name",
            Tag::String(format!("minecraft:{colour}_wool_double_slab")),
        );
        let mut states = Compound::new();
        states.insert("minecraft:vertical_half", Tag::String(half.to_owned()));
        slab.insert("states", Tag::Compound(states));
        palette.push(Tag::Compound(slab));
    }
    for (cell, index) in layer(&mut root, 0).iter_mut().skip(1).zip(2..) {
        *cell = Tag::Int(index);
    }
    root
}

/// The bedrock target `root` is stamped with.
fn stamped(root: &Compound) -> String {
    decode_structure(
        mcstructure_bytes(root).as_slice(),
        ImportFormat::Mcstructure,
        "mixed.mcstructure",
    )
    .expect("the file decodes")
    .stamp
    .mc_version()
    .to_owned()
}

/// The target `root`'s import is refused at, with the code and line of each error.
fn refused(root: &Compound) -> (String, Vec<(String, String)>) {
    let error = import_raw(
        mcstructure_bytes(root).as_slice(),
        ImportFormat::Mcstructure,
        "mixed.mcstructure",
    )
    .expect_err("the stamped target refuses a block");
    let ImportError::Transliterate(TransliterateError::Refused {
        target,
        source,
        errors,
        ..
    }) = &error
    else {
        panic!("expected the compile's refusal, got {error:?}");
    };
    let found = errors
        .iter()
        .map(|e| {
            (
                e.code.as_str().to_owned(),
                source[e.span.clone()].to_owned(),
            )
        })
        .collect();
    (target.clone(), found)
}

#[test]
fn a_shared_block_version_no_target_declares_whole_is_stamped_with_the_one_declaring_the_most() {
    let root = chain_and_slabs(&["lime", "black"], "top");
    assert_eq!(stamped(&root), "1.26.60");
    assert_eq!(
        refused(&root),
        (
            "bedrock 1.26.60".to_owned(),
            vec![("E_UNKNOWN_ID".to_owned(), "minecraft:chain".to_owned())]
        )
    );
}

/// The target `root`'s import is refused at, and whether the file counts as saved there.
fn refused_as_saved(root: &Compound) -> (String, bool) {
    let error = import_raw(
        mcstructure_bytes(root).as_slice(),
        ImportFormat::Mcstructure,
        "mixed.mcstructure",
    )
    .expect_err("the stamped target refuses a block");
    let ImportError::Transliterate(TransliterateError::Refused {
        target,
        saved_there,
        ..
    }) = error
    else {
        panic!("expected the compile's refusal, got {error:?}");
    };
    (target, saved_there)
}

#[test]
fn a_file_counts_as_saved_at_its_stamp_only_when_its_whole_palette_was_first_saved_there() {
    let wool_at = |versions: [Option<i32>; 2]| {
        let mut root = mcstructure_root(
            &spelled_array("mixed", Dims { x: 1, y: 1, z: 1 }, &["minecraft:stone"]),
            "1.21.60",
        );
        let palette = block_palette(&mut root);
        assert_eq!(palette.len(), 2, "air and the stone entry");
        for (entry, version) in palette.iter_mut().zip(versions) {
            let Tag::Compound(entry) = entry else {
                panic!("a compound");
            };
            if entry.entries["name"] == Tag::String("minecraft:stone".to_owned()) {
                entry.insert("name", Tag::String("minecraft:wool".to_owned()));
            }
            entry.entries.shift_remove("version");
            if let Some(version) = version {
                entry.insert("version", Tag::Int(version));
            }
        }
        root
    };
    let shared = target("1.21.60").block_version;
    assert_eq!(target("1.26.60").block_version, shared);
    assert_eq!(
        [
            wool_at([Some(shared), Some(shared)]),
            chain_and_slabs(&["lime", "black"], "top"),
            wool_at([Some(shared), Some(17_959_425)]),
            wool_at([Some(shared), None]),
            wool_at([Some(18_160_000), Some(18_160_000)]),
            wool_at([None, None]),
        ]
        .map(|root| refused_as_saved(&root)),
        [
            ("bedrock 1.21.60".to_owned(), true),
            ("bedrock 1.26.60".to_owned(), false),
            ("bedrock 1.21.60".to_owned(), false),
            ("bedrock 1.21.60".to_owned(), false),
            ("bedrock 1.21.40".to_owned(), false),
            ("bedrock 1.26.70".to_owned(), false),
        ]
    );
}

#[test]
fn a_shared_block_version_whose_targets_tie_on_what_they_declare_and_spell_takes_the_oldest() {
    let mut root = chain_and_slabs(&["lime"], "bottom");
    assert_eq!(stamped(&root), "1.21.60");
    let palette = block_palette(&mut root);
    let Some(Tag::Compound(slab)) = palette.last() else {
        panic!("the slab entry");
    };
    let mut black = slab.clone();
    black.insert(
        "name",
        Tag::String("minecraft:black_wool_double_slab".to_owned()),
    );
    palette.push(Tag::Compound(black));
    let unplaced = stamped(&root);
    layer(&mut root, 1)[0] = Tag::Int(3);
    assert_eq!(
        (unplaced, stamped(&root)),
        ("1.21.60".to_owned(), "1.21.60".to_owned()),
        "a block no cell of the first layer holds is no block the file places"
    );
}

#[test]
fn a_state_stored_as_a_tag_no_state_map_reads_is_reported_by_its_key() {
    let mut root = mcstructure_root(
        &spelled_array("bed", Dims { x: 1, y: 1, z: 1 }, &["minecraft:dirt"]),
        "1.21.60",
    );
    let Tag::Compound(dirt) = &mut block_palette(&mut root)[1] else {
        panic!("a compound");
    };
    let mut odd = Compound::new();
    odd.insert("dirt_type", Tag::Short(1));
    dirt.insert("states", Tag::Compound(odd));
    let import = imported(&root, "bed.mcstructure");
    assert_eq!(
        import.decoded.losses[1..],
        [loss(
            "bed",
            LossKind::Unspelled,
            "`minecraft:dirt[dirt_type=1s]` (1 cell) stores `dirt_type` as a tag other than a \
             byte, an int or a string, which no state map reads, so it is written by its id alone \
             and builds that block's default states"
        )]
    );
}

#[test]
fn an_entry_no_canonical_state_writes_counts_its_cells_in_water_and_out_of_it_as_one() {
    let mut root = mcstructure_root(
        &spelled_array(
            "bed",
            Dims { x: 2, y: 1, z: 1 },
            &["minecraft:dirt", "minecraft:dirt"],
        ),
        "1.21.60",
    );
    let palette = block_palette(&mut root);
    let Tag::Compound(dirt) = &mut palette[1] else {
        panic!("a compound");
    };
    let mut bogus = Compound::new();
    bogus.insert("bogus", Tag::Int(1));
    dirt.insert("states", Tag::Compound(bogus));
    palette.push(water_entry("1.21.60"));
    let water = i32::try_from(palette.len() - 1).expect("a small palette");
    layer(&mut root, 1)[1] = Tag::Int(water);
    let import = imported(&root, "bed.mcstructure");
    assert_eq!(
        import.decoded.losses[1..],
        [loss(
            "bed",
            LossKind::Unspelled,
            "`minecraft:dirt[bogus=1]` (2 cells) has no canonical state at bedrock 1.21.60, so it \
             is written by its id alone and builds that block's default states"
        )]
    );
}

#[test]
fn a_state_of_a_java_block_the_target_does_not_declare_says_what_the_entry_id_spells() {
    let import = imported(
        &mcstructure_root(
            &spelled_array(
                "well",
                Dims { x: 1, y: 1, z: 1 },
                &["minecraft:water_cauldron[level=1]"],
            ),
            "1.21.60",
        ),
        "well.mcstructure",
    );
    assert_eq!(
        import.decoded.losses[1..],
        [loss(
            "well",
            LossKind::Unspelled,
            "`minecraft:cauldron[cauldron_liquid=water,fill_level=3]` (1 cell) is a state of \
             `minecraft:water_cauldron`, which bedrock 1.21.60 does not declare, and the state map \
             refuses `minecraft:cauldron[level=1]`: `minecraft:cauldron` is \
             `minecraft:powder_snow_cauldron` or `minecraft:water_cauldron` there, and these \
             states do not say which; so it is written by its id alone and builds that block's \
             default states"
        )]
    );
}

#[test]
fn a_block_whose_id_alone_the_map_refuses_is_refused_with_the_compile_error() {
    let mut root = mcstructure_root(
        &spelled_array("wood", Dims { x: 1, y: 1, z: 1 }, &["minecraft:stone"]),
        "1.21.40",
    );
    let Tag::Compound(block) = &mut block_palette(&mut root)[1] else {
        panic!("a compound");
    };
    block.insert("name", Tag::String("minecraft:cherry_wood".to_owned()));
    block.insert("states", Tag::Compound(Compound::new()));
    let error = import_raw(
        mcstructure_bytes(&root).as_slice(),
        ImportFormat::Mcstructure,
        "wood.mcstructure",
    )
    .expect_err("the target refuses the block");
    let ImportError::Transliterate(TransliterateError::Refused {
        target,
        source,
        errors,
        ..
    }) = &error
    else {
        panic!("expected the compile's refusal, got {error:?}");
    };
    let found: Vec<(&str, &str)> = errors
        .iter()
        .map(|e| (e.code.as_str(), &source[e.span.clone()]))
        .collect();
    assert_eq!(
        (target.as_str(), found),
        (
            "bedrock 1.21.40",
            vec![(
                "E_STATE_UNMAPPED",
                "raw_block mat=minecraft:cherry_wood at=0,0,0 origin=imported"
            )]
        )
    );
}

#[test]
fn a_state_value_no_state_map_types_is_spelled_in_snbt() {
    let mut root = mcstructure_root(
        &spelled_array("odd", Dims { x: 1, y: 1, z: 1 }, &["minecraft:dirt"]),
        "1.21.60",
    );
    let Tag::Compound(dirt) = &mut block_palette(&mut root)[1] else {
        panic!("a compound");
    };
    let mut keyed = Compound::new();
    keyed.insert("ok_key", Tag::Byte(1));
    keyed.insert("a.b-c+d", Tag::String("a\\b".to_owned()));
    keyed.insert("", Tag::Int(0));
    keyed.insert("two words", Tag::String("say \"hi\"".to_owned()));
    keyed.insert("a\\b", Tag::Short(2));
    let mut odd = Compound::new();
    odd.insert("float", Tag::Float(1.5));
    odd.insert("double", Tag::Double(0.5));
    odd.insert("huge", Tag::Float(1e20));
    odd.insert("tiny", Tag::Double(1e-7));
    odd.insert("nan", Tag::Float(f32::NAN));
    odd.insert("infinite", Tag::Double(f64::INFINITY));
    odd.insert("negative", Tag::Float(f32::NEG_INFINITY));
    odd.insert("short", Tag::Short(3));
    odd.insert("long", Tag::Long(-4));
    odd.insert("list", Tag::List(List::of_ints([1, 2])));
    odd.insert("compound", Tag::Compound(keyed));
    odd.insert("bytes", Tag::ByteArray(vec![1, -2]));
    odd.insert("ints", Tag::IntArray(vec![3]));
    odd.insert("longs", Tag::LongArray(vec![5, 6]));
    dirt.insert("states", Tag::Compound(odd));
    let import = imported(&root, "odd.mcstructure");
    assert_eq!(
        import.decoded.losses[1..],
        [loss(
            "odd",
            LossKind::Unspelled,
            "`minecraft:dirt[float=1.5f,double=0.5d,huge=100000000000000000000f,tiny=0.0000001d,\
             nan=NaNf,infinite=Infinityd,negative=-Infinityf,short=3s,long=-4L,list=[1,2],\
             compound={ok_key:1b,a.b-c+d:\"a\\\\b\",\"\":0,\"two words\":\"say \\\"hi\\\"\",\
             \"a\\\\b\":2s},bytes=[B;1b,-2b],ints=[I;3],longs=[L;5L,6L]]` (1 cell) stores \
             `float`, `double`, `huge`, `tiny`, `nan`, `infinite`, `negative`, `short`, `long`, \
             `list`, `compound`, `bytes`, `ints` and `longs` as tags other than a byte, an int or \
             a string, which no state map reads, so it is written by its id alone and builds that \
             block's default states"
        )]
    );
}

#[test]
fn a_block_version_between_shipped_targets_is_stamped_with_the_next() {
    let mut root = mcstructure_root(
        &spelled_array("one", Dims { x: 1, y: 1, z: 1 }, &["minecraft:stone"]),
        "1.21.40",
    );
    for entry in block_palette(&mut root) {
        let Tag::Compound(entry) = entry else {
            panic!("a compound");
        };
        entry.insert("version", Tag::Int(18_160_000));
    }
    let import = imported(&root, "one.mcstructure");
    let stamp = &import.decoded.stamp;
    assert_eq!(
        (stamp.edition(), stamp.mc_version(), stamp.saved()),
        (
            Edition::Bedrock,
            "1.21.40",
            Some(SavedVersion {
                version: 18_160_000,
                fit: StampFit::Later,
            })
        )
    );
    assert!(import.transliteration.source.starts_with(&header(
        "one.mcstructure",
        "block version 1.21.25.128",
        "1.21.40",
        "the nearest shipped target after the version the file was saved at"
    )));
}

#[test]
fn a_palette_with_no_version_is_stamped_with_the_latest_target() {
    let mut root = mcstructure_root(
        &spelled_array("one", Dims { x: 1, y: 1, z: 1 }, &["minecraft:stone"]),
        "1.21.60",
    );
    for entry in block_palette(&mut root) {
        let Tag::Compound(entry) = entry else {
            panic!("a compound");
        };
        entry.entries.shift_remove("version");
    }
    let import = imported(&root, "one.mcstructure");
    assert!(import.transliteration.source.starts_with(&header(
        "one.mcstructure",
        "no block version",
        "1.26.70",
        "the latest shipped target, since the file names no version"
    )));
}

#[test]
fn a_block_version_past_every_shipped_target_is_refused() {
    let mut root = mcstructure_root(
        &spelled_array("one", Dims { x: 1, y: 1, z: 1 }, &["minecraft:stone"]),
        "1.21.60",
    );
    for entry in block_palette(&mut root) {
        let Tag::Compound(entry) = entry else {
            panic!("a compound");
        };
        entry.insert("version", Tag::Int(0x0140_0000));
    }
    let error = import_raw(
        mcstructure_bytes(&root).as_slice(),
        ImportFormat::Mcstructure,
        "one.mcstructure",
    )
    .expect_err("no target checks a file from the future");
    assert!(matches!(error, ImportError::Unshipped(_)), "{error:?}");
    assert_eq!(
        error.to_string(),
        "the file was saved at block version 1.64.0.0, past every bedrock target this build \
         ships (the newest is 1.26.70), so no target can check its blocks. Fix: save it from \
         1.26.70 or older, or import it with a newer cairn"
    );
}

#[test]
fn what_no_raw_member_writes_is_reported_lost() {
    let mut root = mcstructure_root(
        &spelled_array(
            "shed",
            Dims { x: 4, y: 1, z: 1 },
            &[
                "minecraft:stone",
                "minecraft:stone",
                "minecraft:dirt",
                "minecraft:dirt",
            ],
        ),
        "1.21.60",
    );
    let mut snow = Compound::new();
    snow.insert("name", Tag::String("minecraft:snow_layer".to_owned()));
    snow.insert("states", Tag::Compound(Compound::new()));
    snow.insert("version", Tag::Int(target("1.21.60").block_version));
    let palette = block_palette(&mut root);
    palette.push(Tag::Compound(snow));
    let snow = i32::try_from(palette.len() - 1).expect("a small palette");
    let water = {
        let mut water = Compound::new();
        water.insert("name", Tag::String("minecraft:water".to_owned()));
        let mut states = Compound::new();
        states.insert("liquid_depth", Tag::Int(0));
        water.insert("states", Tag::Compound(states));
        water.insert("version", Tag::Int(target("1.21.60").block_version));
        water
    };
    palette.push(Tag::Compound(water));
    let water = snow + 1;
    let Tag::Compound(dirt) = &mut palette[2] else {
        panic!("a compound");
    };
    let mut odd = Compound::new();
    odd.insert("bogus", Tag::Int(1));
    dirt.insert("states", Tag::Compound(odd));
    // z fastest then y then x, so each voxel of a 4x1x1 row is its x.
    layer(&mut root, 0)[1] = Tag::Int(-1);
    let liquids = layer(&mut root, 1);
    liquids[0] = Tag::Int(water);
    liquids[3] = Tag::Int(snow);
    let import = imported(&root, "shed.mcstructure");
    assert!(import.transliteration.source.ends_with(
        "struct shed size=4x1\n  \
           raw_block mat=minecraft:stone at=0,0,0 origin=imported\n  \
           raw_fill mat=minecraft:dirt from=2,0,0 to=3,0,0 origin=imported\n"
    ));
    assert_eq!(
        import.decoded.losses[1..],
        [
            loss(
                "shed",
                LossKind::StructureVoids,
                "1 cell holds a structure void, which a placement leaves as the world has it, \
                 and the import writes air there, which a placement clears"
            ),
            loss(
                "shed",
                LossKind::Unspelled,
                "`minecraft:dirt[bogus=1]` (2 cells) has no canonical state at bedrock 1.21.60, \
                 so it is written by its id alone and builds that block's default states"
            ),
            loss(
                "shed",
                LossKind::Dried,
                "water stands at 1 cell whose block cannot hold it as `waterlogged`; the water \
                 is not written"
            ),
            loss(
                "shed",
                LossKind::Layered,
                "the second layer holds `minecraft:snow_layer` at 1 cell, which no raw member \
                 writes; it is not written"
            ),
        ]
    );
}

#[test]
fn a_wall_with_no_canonical_state_is_written_by_its_id_whatever_connections_the_compile_derives() {
    let walls = spelled_array(
        "walls",
        Dims { x: 2, y: 1, z: 1 },
        &[
            "minecraft:andesite_wall",
            "minecraft:andesite_wall[east=low,up=true]",
        ],
    );
    let import = imported(&mcstructure_root(&walls, "1.21.0"), "walls.mcstructure");
    assert_eq!(
        body(&import.transliteration.source),
        "struct walls size=2x1\n  \
           raw_fill mat=minecraft:cobblestone_wall from=0,0,0 to=1,0,0 origin=imported\n"
    );
    assert_eq!(
        import.decoded.losses[1..],
        [wall_loss(
            "andesite",
            "; the same goes for 1 more state of `minecraft:cobblestone_wall` (1 cell)"
        )]
    );
}

/// The loss of a lone `kind` wall saved at bedrock 1.21.0 in 1 cell of `walls`, ending in `others`.
fn wall_loss(kind: &str, others: &str) -> SemanticLoss {
    loss(
        "walls",
        LossKind::Unspelled,
        &format!(
            "`minecraft:cobblestone_wall[wall_block_type={kind},wall_connection_type_east=none,\
             wall_connection_type_north=none,wall_connection_type_south=none,\
             wall_connection_type_west=none,wall_post_bit=1]` (1 cell) is a state of \
             `minecraft:{kind}_wall`, which bedrock 1.21.0 does not declare, and the state map \
             writes `minecraft:cobblestone_wall[east=none,north=none,south=none,up=true,\
             waterlogged=false,west=none]` as `minecraft:cobblestone_wall[\
             wall_block_type=cobblestone,wall_connection_type_east=none,\
             wall_connection_type_north=none,wall_connection_type_south=none,\
             wall_connection_type_west=none,wall_post_bit=1]`; so it is written by its id alone \
             and builds that block's default states, its connection states as the rules derive \
             them{others}"
        ),
    )
}

#[test]
fn states_of_one_id_with_no_canonical_state_for_one_reason_share_a_loss() {
    let walls = spelled_array(
        "walls",
        Dims { x: 6, y: 1, z: 1 },
        &[
            "minecraft:andesite_wall",
            "minecraft:diorite_wall",
            "minecraft:andesite_wall[east=low,up=true]",
            "minecraft:andesite_wall[west=low,up=true]",
            "minecraft:andesite_wall[east=low,up=true]",
            "minecraft:cobblestone_wall",
        ],
    );
    let mut root = mcstructure_root(&walls, "1.21.0");
    let palette = block_palette(&mut root);
    let Some(Tag::Compound(plain)) = palette.last_mut() else {
        panic!("a compound");
    };
    let mut bogus = Compound::new();
    bogus.insert("bogus", Tag::Int(1));
    plain.insert("states", Tag::Compound(bogus));
    let import = imported(&root, "walls.mcstructure");
    assert_eq!(
        import.decoded.losses[1..],
        [
            wall_loss(
                "andesite",
                "; the same goes for 2 more states of `minecraft:cobblestone_wall` (3 cells)"
            ),
            wall_loss("diorite", ""),
            loss(
                "walls",
                LossKind::Unspelled,
                "`minecraft:cobblestone_wall[bogus=1]` (1 cell) has no canonical state at bedrock \
                 1.21.0, so it is written by its id alone and builds that block's default states, \
                 its connection states as the rules derive them"
            ),
        ]
    );
}

#[test]
fn a_joining_block_with_a_state_no_map_reads_is_written_by_its_id_and_builds_its_connections() {
    for (block, unit) in [
        ("minecraft:cobblestone_wall", "walls"),
        ("minecraft:chest", "chests"),
    ] {
        let mut root = mcstructure_root(
            &spelled_array(unit, Dims { x: 2, y: 1, z: 1 }, &[block, block]),
            "1.21.60",
        );
        let Tag::Compound(entry) = &mut block_palette(&mut root)[1] else {
            panic!("a compound");
        };
        let mut bogus = Compound::new();
        bogus.insert("bogus", Tag::Int(1));
        entry.insert("states", Tag::Compound(bogus));
        let import = imported(&root, &format!("{unit}.mcstructure"));
        assert_eq!(
            body(&import.transliteration.source),
            format!(
                "struct {unit} size=2x1\n  raw_fill mat={block} from=0,0,0 to=1,0,0 origin=imported\n"
            ),
        );
        assert_eq!(
            import.decoded.losses[1..],
            [loss(
                unit,
                LossKind::Unspelled,
                &format!(
                    "`{block}[bogus=1]` (2 cells) has no canonical state at bedrock 1.21.60, so it \
                     is written by its id alone and builds that block's default states, its \
                     connection states as the rules derive them"
                ),
            )],
        );
    }
}

#[test]
fn a_block_that_always_stands_in_water_is_reported_where_the_file_holds_none() {
    let mut root = mcstructure_root(
        &spelled_array("bed", Dims { x: 1, y: 1, z: 1 }, &["minecraft:seagrass"]),
        "1.21.60",
    );
    layer(&mut root, 1)[0] = Tag::Int(-1);
    let import = imported(&root, "bed.mcstructure");
    assert_eq!(
        import.decoded.losses[1..],
        [loss(
            "bed",
            LossKind::Flooded,
            "the written block stands in water at 1 cell where the file's second layer holds \
             none, since that block always does"
        )]
    );
}

/// A `minecraft:water` palette entry at `version`'s block version.
fn water_entry(version: &str) -> Tag {
    let mut water = Compound::new();
    water.insert("name", Tag::String("minecraft:water".to_owned()));
    let mut states = Compound::new();
    states.insert("liquid_depth", Tag::Int(0));
    water.insert("states", Tag::Compound(states));
    water.insert("version", Tag::Int(target(version).block_version));
    Tag::Compound(water)
}

#[test]
fn water_over_a_structure_void_is_reported_lost() {
    let mut root = mcstructure_root(
        &spelled_array(
            "pool",
            Dims { x: 2, y: 1, z: 1 },
            &["minecraft:stone", "minecraft:stone"],
        ),
        "1.21.60",
    );
    let palette = block_palette(&mut root);
    palette.push(water_entry("1.21.60"));
    let water = i32::try_from(palette.len() - 1).expect("a small palette");
    layer(&mut root, 0)[1] = Tag::Int(-1);
    layer(&mut root, 1)[1] = Tag::Int(water);
    let import = imported(&root, "pool.mcstructure");
    assert_eq!(
        import.decoded.losses[1..],
        [
            loss(
                "pool",
                LossKind::StructureVoids,
                "1 cell holds a structure void, which a placement leaves as the world has it, \
                 and the import writes air there, which a placement clears"
            ),
            loss(
                "pool",
                LossKind::VoidWater,
                "water stands over a structure void at 1 cell, which the import writes as air; \
                 the water is not written"
            ),
        ]
    );
}

#[test]
fn a_block_written_alike_in_water_and_out_of_it_takes_one_palette_slot() {
    let mut root = mcstructure_root(
        &spelled_array(
            "wet",
            Dims { x: 2, y: 1, z: 1 },
            &["minecraft:stone", "minecraft:stone"],
        ),
        "1.21.60",
    );
    let palette = block_palette(&mut root);
    palette.push(water_entry("1.21.60"));
    let water = i32::try_from(palette.len() - 1).expect("a small palette");
    layer(&mut root, 1)[0] = Tag::Int(water);
    let import = imported(&root, "wet.mcstructure");
    let grid = &import.decoded.units[0].grid;
    let ids: Vec<&str> = grid
        .palette()
        .iter()
        .map(|entry| entry.state.id.as_str())
        .collect();
    assert_eq!(ids, ["minecraft:air", "minecraft:stone"]);
    assert_eq!(grid.voxels(), [PaletteIndex(1), PaletteIndex(1)]);
    let kinds: Vec<LossKind> = import.decoded.losses.iter().map(|loss| loss.kind).collect();
    assert_eq!(kinds, [LossKind::Intent, LossKind::Dried]);
}

/// A 97-block row named `name` of stone at either end and air between, at 1.21.60.
fn gapped_row(name: &str) -> Compound {
    let mut cells = vec!["."; 97];
    cells[0] = "minecraft:stone";
    cells[96] = "minecraft:stone";
    mcstructure_root(
        &spelled_array(name, Dims { x: 97, y: 1, z: 1 }, &cells),
        "1.21.60",
    )
}

#[test]
fn a_chunk_of_air_reports_itself_unwritten_after_its_bodys_position_data_and_the_rest_builds() {
    let mut root = gapped_row("edge");
    let mut ticks = Compound::new();
    ticks.insert("tick_queue_data", Tag::List(List::of_compounds(Vec::new())));
    let mut data = Compound::new();
    data.insert("96", Tag::Compound(ticks));
    default_palette(&mut root).insert("block_position_data", Tag::Compound(data));
    let import = imported(&root, "edge.mcstructure");
    assert_eq!(
        import.decoded.losses[1..],
        [
            loss(
                "edge",
                LossKind::PositionData,
                "`block_position_data` holds `tick_queue_data` at 1 cell, which no raw member \
                 carries; it is not written"
            ),
            loss(
                "edge",
                LossKind::AirOnly,
                "its chunk `edge_x1_z0` holds no block other than `minecraft:air` and \
                 `minecraft:structure_void`, and a scope that lowers to those alone does not \
                 build (`E_PARTIAL_BUILD`), so it is not written; the `site` places each other \
                 chunk where it stands"
            ),
        ]
    );
    let built = compile_source(&import.transliteration.source, Edition::Bedrock, "1.21.60")
        .expect("the import builds");
    let placed: Vec<(&str, (i32, i32, i32))> = built
        .placements
        .iter()
        .map(|(key, placement)| (key.as_str(), placement.origin))
        .collect();
    assert_eq!(
        placed,
        [
            ("site::edge::edge_x0_z0", (0, 0, 0)),
            ("site::edge::edge_x2_z0", (96, 0, 0)),
        ]
    );
}

#[test]
fn the_voids_and_void_water_of_a_chunk_left_out_are_not_reported_as_written_air() {
    let mut root = gapped_row("gap");
    let palette = block_palette(&mut root);
    palette.push(water_entry("1.21.60"));
    let water = i32::try_from(palette.len() - 1).expect("a small palette");
    for x in [10, 50, 60] {
        layer(&mut root, 0)[x] = Tag::Int(-1);
    }
    for x in [10, 50] {
        layer(&mut root, 1)[x] = Tag::Int(water);
    }
    let import = imported(&root, "gap.mcstructure");
    assert_eq!(
        import.decoded.losses[1..],
        [
            loss(
                "gap",
                LossKind::StructureVoids,
                "1 cell holds a structure void, which a placement leaves as the world has it, \
                 and the import writes air there, which a placement clears"
            ),
            loss(
                "gap",
                LossKind::VoidWater,
                "water stands over a structure void at 1 cell, which the import writes as air; \
                 the water is not written"
            ),
            loss(
                "gap",
                LossKind::AirOnly,
                "its chunk `gap_x1_z0` holds no block other than `minecraft:air` and \
                 `minecraft:structure_void`, and a scope that lowers to those alone does not \
                 build (`E_PARTIAL_BUILD`), so it is not written; the `site` places each other \
                 chunk where it stands"
            ),
        ]
    );
}

#[test]
fn a_body_of_air_reports_itself_unwritten_after_its_entities_and_before_its_position_data() {
    let mut root = mcstructure_root(
        &spelled_array("still", Dims { x: 2, y: 1, z: 1 }, &[".", "."]),
        "1.21.60",
    );
    let palette = block_palette(&mut root);
    palette.push(water_entry("1.21.60"));
    let water = i32::try_from(palette.len() - 1).expect("a small palette");
    layer(&mut root, 0)[1] = Tag::Int(-1);
    layer(&mut root, 1)[1] = Tag::Int(water);
    let mut ticks = Compound::new();
    ticks.insert("tick_queue_data", Tag::List(List::of_compounds(Vec::new())));
    let mut data = Compound::new();
    data.insert("0", Tag::Compound(ticks));
    default_palette(&mut root).insert("block_position_data", Tag::Compound(data));
    let mut cow = Compound::new();
    cow.insert("identifier", Tag::String("minecraft:cow".to_owned()));
    let Some(Tag::Compound(structure)) = root.entries.get_mut("structure") else {
        panic!("a structure");
    };
    structure.insert("entities", Tag::List(List::of_compounds(vec![cow])));
    let decoded = decode_structure(
        mcstructure_bytes(&root).as_slice(),
        ImportFormat::Mcstructure,
        "still.mcstructure",
    )
    .expect("the file decodes");
    assert_eq!(decoded.units, []);
    assert_eq!(
        decoded.losses[1..],
        [
            loss(
                "still",
                LossKind::Entities,
                "1 entity is not written, since an import writes blocks only: 1 `minecraft:cow`"
            ),
            loss(
                "still",
                LossKind::AirOnly,
                "the body holds no block other than `minecraft:air` and \
                 `minecraft:structure_void`, and a scope that lowers to those alone does not \
                 build (`E_PARTIAL_BUILD`), so it is not written"
            ),
            loss(
                "still",
                LossKind::PositionData,
                "`block_position_data` holds `tick_queue_data` at 1 cell, which no raw member \
                 carries; it is not written"
            ),
        ]
    );
}

#[test]
fn position_data_other_than_a_block_entity_is_reported_lost() {
    let mut root = mcstructure_root(
        &spelled_array("tick", Dims { x: 1, y: 1, z: 1 }, &["minecraft:stone"]),
        "1.21.60",
    );
    let mut ticks = Compound::new();
    ticks.insert("tick_queue_data", Tag::List(List::of_compounds(Vec::new())));
    let mut data = Compound::new();
    data.insert("0", Tag::Compound(ticks));
    default_palette(&mut root).insert("block_position_data", Tag::Compound(data));
    let import = imported(&root, "tick.mcstructure");
    assert_eq!(
        import.decoded.losses[1..],
        [loss(
            "tick",
            LossKind::PositionData,
            "`block_position_data` holds `tick_queue_data` at 1 cell, which no raw member \
             carries; it is not written"
        )]
    );
}

#[test]
fn an_entity_is_named_by_its_identifier_or_its_id_in_either_case() {
    let mut root = mcstructure_root(
        &spelled_array("pen", Dims { x: 1, y: 1, z: 1 }, &["minecraft:stone"]),
        "1.21.60",
    );
    let entity = |key: &str, id: &str| {
        let mut entity = Compound::new();
        entity.insert(key, Tag::String(id.to_owned()));
        entity
    };
    let entities = vec![
        entity("identifier", "minecraft:cow"),
        entity("Id", "minecraft:pig"),
        entity("id", "minecraft:sheep"),
    ];
    let Some(Tag::Compound(structure)) = root.entries.get_mut("structure") else {
        panic!("a structure");
    };
    structure.insert("entities", Tag::List(List::of_compounds(entities)));
    let import = imported(&root, "pen.mcstructure");
    assert_eq!(
        import.decoded.losses[1..],
        [loss(
            "pen",
            LossKind::Entities,
            "3 entities are not written, since an import writes blocks only: 1 `minecraft:cow`, \
             1 `minecraft:pig`, 1 `minecraft:sheep`"
        )]
    );
}

#[test]
fn blocks_past_what_a_palette_holds_once_air_is_added_are_refused() {
    let version = target("1.21.60").block_version;
    let mut root = mcstructure_root(
        &spelled_array("many", Dims { x: 1, y: 1, z: 1 }, &["minecraft:stone"]),
        "1.21.60",
    );
    root.insert("size", Tag::List(List::of_ints([256, 1, 256])));
    let entries: Vec<Compound> = (0..65_536)
        .map(|i| {
            let mut entry = Compound::new();
            entry.insert("name", Tag::String(format!("test:block_{i}")));
            entry.insert("states", Tag::Compound(Compound::new()));
            entry.insert("version", Tag::Int(version));
            entry
        })
        .collect();
    default_palette(&mut root).insert("block_palette", Tag::List(List::of_compounds(entries)));
    *layer(&mut root, 0) = (0..65_536).map(Tag::Int).collect();
    *layer(&mut root, 1) = vec![Tag::Int(-1); 65_536];
    let error = import_raw(
        mcstructure_bytes(&root).as_slice(),
        ImportFormat::Mcstructure,
        "many.mcstructure",
    )
    .expect_err("air takes one slot past the palette");
    assert!(
        matches!(error, ImportError::GridPaletteTooLarge),
        "{error:?}"
    );
    assert_eq!(
        error.to_string(),
        "the structure's blocks, with air and each block standing in water told apart, take more \
         than the 65536 palette entries a block array holds. Fix: save it as smaller structures"
    );
}

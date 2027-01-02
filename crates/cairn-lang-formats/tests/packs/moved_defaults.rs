//! The states the built-in packs have lowering write because the edition's targets disagree on
//! their default (`spec/blockstate` "Defaults that move between targets").

use std::collections::BTreeSet;

use cairn_lang_core::Edition;
use cairn_lang_core::block_array::{BlockArray, BlockState, TargetRegistry};
use cairn_lang_formats::bedrock_structure::build_mcstructure_tag;
use cairn_lang_formats::data_version::resolve_bedrock_target;
use cairn_lang_formats::registry::builtin_pack;

use crate::common::{lower_source, note_fields, states_for, supported_versions, written_palette};

/// The woods with a standing sign and a ceiling hanging sign before the default moved.
const WOODS: [&str; 12] = [
    "oak", "spruce", "birch", "jungle", "acacia", "dark_oak", "mangrove", "cherry", "bamboo",
    "crimson", "warped", "pale_oak",
];

const COLORS: [&str; 16] = [
    "white",
    "orange",
    "magenta",
    "light_blue",
    "yellow",
    "lime",
    "pink",
    "gray",
    "light_gray",
    "cyan",
    "purple",
    "blue",
    "brown",
    "green",
    "red",
    "black",
];

/// The bare block `id`'s moved defaults, each as `key=value`.
fn moved(edition: Edition, version: Option<&str>, id: &str) -> Vec<String> {
    builtin_pack(edition)
        .view(version)
        .moved_defaults(&BlockState::bare(id))
        .into_iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect()
}

fn written_at(array: &BlockArray, x: u32) -> String {
    let at = array.dims.index(x, 0, 0).expect("inside the struct");
    let state = &array.palette.entries[usize::from(array.voxels[at].0)];
    format!("{}[{}]", state.id, state.properties_text())
}

/// A struct one row deep whose cell `x` a fill lays with the `x`th of `tokens`.
fn row_of(tokens: &[&str]) -> String {
    let slots: Vec<String> = tokens
        .iter()
        .enumerate()
        .map(|(x, token)| format!("  slot s{x} -> {token}\n"))
        .collect();
    let fills: Vec<String> = (0..tokens.len())
        .map(|x| format!("  fill mat_slot=s{x} from={x},0,0 to={x},0,0\n"))
        .collect();
    format!(
        "theme t:\n{}\nstruct s size={}x1\n{}",
        slots.concat(),
        tokens.len(),
        fills.concat(),
    )
}

/// The Java blocks whose `rotation` turned around: a standing sign and a ceiling hanging sign of
/// each wood, and a banner of each color.
fn turned() -> BTreeSet<String> {
    let signs = WOODS
        .iter()
        .flat_map(|wood| ["sign", "hanging_sign"].map(|sign| format!("minecraft:{wood}_{sign}")));
    let banners = COLORS
        .iter()
        .map(|color| format!("minecraft:{color}_banner"));
    signs.chain(banners).collect()
}

/// Each of `ids` `edition`'s pack at `version` has lowering write a default for, after checking
/// that it is `rotation=0` alone.
fn turned_among<'a>(
    ids: impl Iterator<Item = &'a str>,
    edition: Edition,
    version: Option<&str>,
) -> BTreeSet<String> {
    let ids: BTreeSet<&str> = ids.collect();
    ids.into_iter()
        .filter(|id| {
            let states = moved(edition, version, id);
            assert!(
                states.is_empty() || states == ["rotation=0"],
                "{id} on {edition} at {version:?}: {states:?}",
            );
            !states.is_empty()
        })
        .map(str::to_owned)
        .collect()
}

#[test]
fn the_rotation_of_a_standing_sign_a_ceiling_hanging_sign_and_a_banner_is_all_that_moved() {
    let java = builtin_pack(Edition::Java);
    for version in supported_versions(java).into_iter().map(Some).chain([None]) {
        assert_eq!(
            turned_among(java.blocks().declared_ids(), Edition::Java, version),
            turned(),
            "{version:?}",
        );
    }
}

#[test]
fn on_bedrock_the_same_blocks_and_the_ids_they_are_written_under_are_all_that_moved() {
    let bedrock = builtin_pack(Edition::Bedrock);
    let ids = || {
        bedrock
            .blocks()
            .declared_ids()
            .chain(builtin_pack(Edition::Java).blocks().declared_ids())
    };
    let spellings = WOODS.iter().map(|wood| match *wood {
        "oak" => "minecraft:standing_sign".to_owned(),
        "dark_oak" => "minecraft:darkoak_standing_sign".to_owned(),
        wood => format!("minecraft:{wood}_standing_sign"),
    });
    let mut expected = turned();
    expected.extend(spellings);
    expected.insert("minecraft:standing_banner".to_owned());
    for version in supported_versions(bedrock)
        .into_iter()
        .map(Some)
        .chain([None])
    {
        assert_eq!(
            turned_among(ids(), Edition::Bedrock, version),
            expected,
            "{version:?}",
        );
    }
}

#[test]
fn a_state_that_writes_the_property_has_no_default_to_write() {
    let mut turned = BlockState::bare("minecraft:oak_sign");
    turned
        .properties
        .insert("rotation".to_owned(), "4".to_owned());
    for edition in [Edition::Java, Edition::Bedrock] {
        assert_eq!(
            builtin_pack(edition).view(None).moved_defaults(&turned),
            [],
            "{edition}",
        );
    }
}

#[test]
fn a_block_whose_default_every_target_gives_alike_keeps_it() {
    for (edition, id) in [
        (Edition::Java, "minecraft:poplar_sign"),
        (Edition::Java, "minecraft:oak_wall_sign"),
        (Edition::Java, "minecraft:skeleton_skull"),
        (Edition::Java, "minecraft:sea_pickle"),
        (Edition::Bedrock, "minecraft:poplar_sign"),
        (Edition::Bedrock, "minecraft:sea_pickle"),
    ] {
        assert_eq!(
            moved(edition, None, id),
            Vec::<String>::new(),
            "{id} on {edition}",
        );
    }
}

#[test]
fn a_slot_bound_sign_or_banner_faces_the_way_a_sign_member_does_at_every_java_target() {
    let source = row_of(&[
        "@sign.oak",
        "@oak_hanging_sign",
        "@white_banner",
        "@oak_sign[rotation=4]",
    ]) + "  raw_block mat=minecraft:oak_sign at=0,1,0 origin=imported\n";
    for version in ["1.21.4", "26.3", "26.4.1"] {
        let out = lower_source(&source, Edition::Java, Some(version));
        assert_eq!(out.diagnostics, [], "{version}");
        let array = &out.structures["struct::s"];
        assert_eq!(
            [0, 1, 2, 3].map(|x| written_at(array, x)),
            [
                "minecraft:oak_sign[rotation=0]",
                "minecraft:oak_hanging_sign[rotation=0]",
                "minecraft:white_banner[rotation=0]",
                "minecraft:oak_sign[rotation=4]",
            ],
            "{version}",
        );
        let raw = array.dims.index(0, 1, 0).expect("the raw line's cell");
        assert_eq!(
            array.palette.entries[usize::from(array.voxels[raw].0)],
            BlockState::bare("minecraft:oak_sign"),
            "{version}",
        );
    }
}

#[test]
fn a_slot_bound_sign_or_banner_faces_one_way_at_every_bedrock_target() {
    let source = row_of(&[
        "@oak_sign",
        "@darkoak_standing_sign",
        "@oak_hanging_sign",
        "@standing_banner",
    ]);
    for version in ["1.21.60", "1.26.60", "1.26.70"] {
        let out = lower_source(&source, Edition::Bedrock, Some(version));
        assert_eq!(out.diagnostics, [], "{version}");
        let target = resolve_bedrock_target(version).expect("a shipped target");
        let (root, notes) =
            build_mcstructure_tag(&out.structures["struct::s"], &target, &states_for(&target))
                .unwrap_or_else(|err| panic!("{version} not written: {err}"));
        assert_eq!(note_fields(&notes), [], "{version}");
        assert_eq!(
            written_palette(&root),
            [
                "minecraft:air[]",
                "minecraft:darkoak_standing_sign[ground_sign_direction=0]",
                "minecraft:oak_hanging_sign[attached_bit=0,facing_direction=3,\
                 ground_sign_direction=0,hanging=1]",
                "minecraft:standing_banner[ground_sign_direction=0]",
                "minecraft:standing_sign[ground_sign_direction=0]",
            ],
            "{version}",
        );
    }
}

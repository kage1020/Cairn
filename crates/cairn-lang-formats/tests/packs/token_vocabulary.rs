//! What the built-in packs answer a word or block id written where a material token belongs with,
//! whatever the target.

use std::collections::BTreeSet;

use cairn_lang_core::check::LineStarts;
use cairn_lang_core::suggest::{IdReading, TokenVocabulary};
use cairn_lang_core::{Edition, parse};
use cairn_lang_formats::build::gate::parse_failure;
use cairn_lang_formats::registry::{BuiltinEditions, builtin_pack};
use indexmap::IndexMap;

#[test]
fn the_built_in_vocabulary_names_each_java_block_and_abstract_token_and_no_bedrock_only_id() {
    let blocks = builtin_pack(Edition::Java).blocks();
    for version in blocks.versions() {
        for id in blocks.ids_for(version).into_iter().flatten() {
            let path = id
                .strip_prefix("minecraft:")
                .expect("a Java block is `minecraft:`");
            assert!(BuiltinEditions.names(path), "{id} at {version}");
        }
    }
    let catalogs: BTreeSet<&str> = [Edition::Java, Edition::Bedrock]
        .into_iter()
        .flat_map(|edition| builtin_pack(edition).materials().tokens())
        .collect();
    let abstract_tokens: BTreeSet<&str> = BuiltinEditions
        .abstract_tokens()
        .iter()
        .map(String::as_str)
        .collect();
    assert_eq!(abstract_tokens, catalogs);
    assert!(catalogs.iter().all(|token| BuiltinEditions.names(token)));
    let named = [
        "bed.blue",
        "brick_block",
        "darkoak_standing_sign",
        "minecraft:stone",
        "stone",
    ]
    .map(|token| BuiltinEditions.names(token));
    assert_eq!(named, [true, false, false, false, true]);
}

/// Each edition's reading of `id`, with its state literal, as `(edition, token)`.
fn read(id: &str) -> Vec<(Edition, String)> {
    let (bare, states) = match id.split_once('[') {
        Some((bare, literal)) => {
            let pairs = literal.strip_suffix(']').expect("a closed literal");
            let states: IndexMap<String, String> = pairs
                .split(',')
                .map(|pair| {
                    let (key, value) = pair.split_once('=').expect("a `key=value` pair");
                    (key.to_owned(), value.to_owned())
                })
                .collect();
            (bare, states)
        }
        None => (id, IndexMap::new()),
    };
    BuiltinEditions
        .readings(bare, &states)
        .into_iter()
        .map(|IdReading { edition, token }| (edition, token))
        .collect()
}

#[test]
fn a_block_id_is_read_as_the_token_each_edition_names_it_by() {
    let java = |token: &str| (Edition::Java, token.to_owned());
    let bedrock = |token: &str| (Edition::Bedrock, token.to_owned());
    for (id, readings) in [
        ("minecraft:stone", vec![java("stone")]),
        (
            "minecraft:oak_stairs[facing=east]",
            vec![java("oak_stairs[facing=east]")],
        ),
        ("minecraft:oak_stairs[facing=up]", vec![]),
        ("minecraft:stone[stone_type=granite]", vec![]),
        ("minecraft:snow", vec![java("snow"), bedrock("snow_block")]),
        (
            "minecraft:stone_stairs[facing=east]",
            vec![
                java("stone_stairs[facing=east]"),
                bedrock("cobblestone_stairs[facing=east]"),
            ],
        ),
        ("minecraft:brick_block", vec![bedrock("bricks")]),
        ("minecraft:golden_rail", vec![bedrock("powered_rail")]),
        (
            "minecraft:darkoak_standing_sign",
            vec![bedrock("dark_oak_sign")],
        ),
        (
            "minecraft:darkoak_standing_sign[rotation=4]",
            vec![bedrock("dark_oak_sign[rotation=4]")],
        ),
        (
            "minecraft:darkoak_standing_sign[ground_sign_direction=4]",
            vec![],
        ),
        (
            "minecraft:daylight_detector_inverted",
            vec![bedrock("daylight_detector[inverted=true]")],
        ),
        (
            "minecraft:lit_redstone_lamp",
            vec![bedrock("redstone_lamp[lit=true]")],
        ),
        (
            "minecraft:lit_furnace[facing=east]",
            vec![bedrock("furnace[facing=east,lit=true]")],
        ),
        ("minecraft:lit_furnace[lit=false]", vec![]),
        ("minecraft:yellow_flower", vec![bedrock("dandelion")]),
        (
            "minecraft:underwater_tnt",
            vec![bedrock("tnt[unstable=true]")],
        ),
        ("minecraft:border_block", vec![bedrock("border_block")]),
        ("minecraft:stonebrick", vec![bedrock("stonebrick")]),
        ("minecraft:wool", vec![]),
        ("my_mod:brick_block", vec![]),
    ] {
        assert_eq!(read(id), readings, "{id}");
    }
}

#[test]
fn a_slot_row_binding_a_block_id_is_offered_the_token_each_edition_reads_it_as() {
    let refusal = |id: &str, repair: &str| {
        format!(
            "a slot row binds a canonical token, not the block id `{id}`; {repair}, or place the \
             block as written with a `raw_block` or `raw_fill`"
        )
    };
    let in_general = "write a canonical token, as `@stone`";
    for (id, repair) in [
        (
            "minecraft:oak_stairs[facing=east]",
            "write its canonical token, `@oak_stairs[facing=east]`",
        ),
        (
            "minecraft:darkoak_standing_sign",
            "write the canonical token of the block it names, `@dark_oak_sign`",
        ),
        (
            "minecraft:snow",
            "write `@snow` for Java's block of that id or `@snow_block` for Bedrock's",
        ),
        (
            "minecraft:border_block",
            "write its canonical token, `@border_block`",
        ),
        ("minecraft:stone[stone_type=granite]", in_general),
        ("my_mod:copper_lamp", in_general),
    ] {
        let source =
            format!("theme t:\n  slot sign -> {id}\n\nstruct s size=3x3\n  floor mat_slot=sign\n");
        let err = parse(&source).expect_err("a slot row binds no block id");
        let diagnostic = parse_failure(&source, &LineStarts::new(&source), &err);
        assert_eq!(diagnostic.primary, refusal(id, repair), "{id:?}");
    }
}

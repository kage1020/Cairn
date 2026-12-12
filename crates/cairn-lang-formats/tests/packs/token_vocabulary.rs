//! The tokens the built-in packs answer a word or block id written where a material token belongs
//! with, before any target is pinned.

use cairn_lang_core::check::LineStarts;
use cairn_lang_core::suggest::TokenVocabulary;
use cairn_lang_core::{Edition, diagnose_parse_failure, parse};
use cairn_lang_formats::registry::{BuiltinEditions, builtin_pack};

#[test]
fn the_built_in_vocabulary_names_each_java_block_and_abstract_token_and_no_bedrock_only_id() {
    let tokens = BuiltinEditions.tokens();
    assert!(
        tokens.windows(2).all(|pair| pair[0] < pair[1]),
        "the tokens are sorted and unrepeated",
    );
    let blocks = builtin_pack(Edition::Java).blocks();
    for version in blocks.versions() {
        for id in blocks.ids_for(version).into_iter().flatten() {
            let path = id
                .strip_prefix("minecraft:")
                .expect("a Java block is `minecraft:`");
            assert!(BuiltinEditions.names(path), "{id} at {version}");
        }
    }
    for edition in [Edition::Java, Edition::Bedrock] {
        for token in builtin_pack(edition).materials().tokens() {
            assert!(
                BuiltinEditions.names(token),
                "{token} in {edition}'s catalog"
            );
        }
    }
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

#[test]
fn a_block_id_is_mapped_to_the_one_java_block_the_bedrock_pack_writes_as_it() {
    let mapped = [
        "minecraft:darkoak_standing_sign",
        "minecraft:brick_block",
        "minecraft:golden_rail",
        "minecraft:stonebrick",
        "minecraft:wool",
        "my_mod:brick_block",
    ]
    .map(|id| BuiltinEditions.mapped_token(id));
    assert_eq!(
        mapped,
        [
            Some("dark_oak_sign".to_owned()),
            Some("bricks".to_owned()),
            Some("powered_rail".to_owned()),
            None,
            None,
            None,
        ],
    );
}

#[test]
fn a_slot_row_binding_a_block_id_is_offered_the_token_the_built_in_packs_name_for_it() {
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
        ("minecraft:stonebrick", in_general),
        ("my_mod:copper_lamp", in_general),
    ] {
        let source =
            format!("theme t:\n  slot sign -> {id}\n\nstruct s size=3x3\n  floor mat_slot=sign\n");
        let err = parse(&source).expect_err("a slot row binds no block id");
        let diagnostic = diagnose_parse_failure(
            &source,
            &LineStarts::new(&source),
            &err,
            Some(&BuiltinEditions),
        );
        assert_eq!(diagnostic.primary, refusal(id, repair), "{id:?}");
    }
}

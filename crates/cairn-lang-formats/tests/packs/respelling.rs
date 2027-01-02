//! How a pinned version writes a canonical token its table does not declare, and the block a
//! meaning token picks, per `spec/materials-themes` "Mappings across version and edition".

use cairn_lang_core::block_array::{
    BlockState, DomainFault, IdStanding, StateDomain, TargetRegistry, findings_without_target,
};
use cairn_lang_core::resolve::SpellingTable;
use cairn_lang_core::{Edition, lower, parse};
use cairn_lang_formats::registry::{BuiltinEditions, Respelling, builtin_pack};

use crate::common::{
    compile_source, lower_source, mcstructure_root, supported_versions, written_palette,
};

fn state(id: &str, properties: &[(&str, &str)]) -> BlockState {
    let mut state = BlockState::bare(id);
    for (key, value) in properties {
        state
            .properties
            .insert((*key).to_owned(), (*value).to_owned());
    }
    state.properties.sort_keys();
    state
}

/// The palette id, the written id and the table, when `version` respells the bare `id`.
fn respelled(edition: Edition, version: &str, id: &str) -> Option<(String, String, SpellingTable)> {
    let view = builtin_pack(edition).view(Some(version));
    let token = BlockState::bare(id);
    match (view.respelled(&token), view.respelling(&token)) {
        (Some(palette), Some(Respelling { written, through })) => {
            Some((palette.id, written, through))
        }
        (None, None) => None,
        (palette, respelling) => panic!(
            "{edition:?} {version} `{id}`: the palette holds {palette:?} but writes {respelling:?}"
        ),
    }
}

fn spelled(
    palette: &str,
    written: &str,
    through: SpellingTable,
) -> (String, String, SpellingTable) {
    (palette.to_owned(), written.to_owned(), through)
}

#[test]
fn a_rename_is_written_as_the_pinned_version_spells_it() {
    let chain = "minecraft:chain";
    let iron_chain = "minecraft:iron_chain";
    assert_eq!(
        respelled(Edition::Java, "26.3", chain),
        Some(spelled(iron_chain, iron_chain, SpellingTable::Aliases))
    );
    assert_eq!(
        respelled(Edition::Java, "1.21.4", iron_chain),
        Some(spelled(chain, chain, SpellingTable::Aliases))
    );
    assert_eq!(respelled(Edition::Java, "1.21.4", chain), None);
    assert_eq!(
        respelled(Edition::Bedrock, "1.26.60", chain),
        Some(spelled(iron_chain, iron_chain, SpellingTable::Aliases))
    );
}

/// Bedrock 1.21.0 spells the dandelion `yellow_flower`, which its alias group and its state map
/// both answer; the alias table is asked first.
#[test]
fn a_rename_is_followed_before_the_state_map() {
    let yellow_flower = "minecraft:yellow_flower";
    assert_eq!(
        respelled(Edition::Bedrock, "1.21.0", "minecraft:dandelion"),
        Some(spelled(
            yellow_flower,
            yellow_flower,
            SpellingTable::Aliases
        ))
    );
}

#[test]
fn a_spelling_no_version_of_the_edition_declares_is_not_respelled() {
    for id in ["minecraft:standing_sign", "minecraft:grass_path"] {
        assert_eq!(respelled(Edition::Java, "1.21.4", id), None, "{id}");
    }
}

/// 1.21.40 spells the light block sixteen ways, so no one spelling succeeds `light_block`.
#[test]
fn a_group_one_version_declares_several_of_is_not_followed() {
    assert_eq!(
        respelled(Edition::Bedrock, "1.21.0", "minecraft:light_block_5"),
        None
    );
}

/// The palette keeps the Java id, so the writer reads its states as that block's.
#[test]
fn a_java_block_bedrock_writes_apart_keeps_its_java_id_in_the_palette() {
    for (version, id, written) in [
        ("1.21.60", "minecraft:oak_sign", "minecraft:standing_sign"),
        ("1.21.0", "minecraft:stone_bricks", "minecraft:stonebrick"),
        (
            "1.21.0",
            "minecraft:mossy_stone_bricks",
            "minecraft:stonebrick",
        ),
        ("1.21.60", "minecraft:water_cauldron", "minecraft:cauldron"),
    ] {
        assert_eq!(
            respelled(Edition::Bedrock, version, id),
            Some(spelled(id, written, SpellingTable::StateMap)),
            "bedrock {version} writes `{id}` as `{written}`",
        );
    }
    assert_eq!(
        respelled(Edition::Bedrock, "1.21.60", "minecraft:stone_bricks"),
        None,
        "1.21.60 declares the id",
    );
}

/// Bedrock's `snow` is Java's `snow_block`, and its `stone_stairs` Java's `cobblestone_stairs`.
#[test]
fn a_token_whose_id_bedrock_gives_another_block_is_written_as_its_own_java_block() {
    let bedrock = builtin_pack(Edition::Bedrock);
    for version in supported_versions(bedrock) {
        // 1.26.60 is the first version to write a stair's corner.
        let corner = if ["1.26.60", "1.26.70"].contains(&version) {
            "minecraft:corner=none,"
        } else {
            ""
        };
        let stairs =
            |id: &str| format!("minecraft:{id}[{corner}upside_down_bit=0,weirdo_direction=0]");
        for (token, written) in [
            (
                "snow",
                "minecraft:snow_layer[covered_bit=0,height=0]".to_owned(),
            ),
            (
                "snow[layers=3]",
                "minecraft:snow_layer[covered_bit=0,height=2]".to_owned(),
            ),
            ("snow_block", "minecraft:snow[]".to_owned()),
            ("stone_stairs[facing=east]", stairs("normal_stone_stairs")),
            ("cobblestone_stairs[facing=east]", stairs("stone_stairs")),
        ] {
            let source = format!(
                "theme t:\n  slot block -> @{token}\nstruct cell size=1x1\n  \
                 fill mat_slot=block from=0,0,0 to=0,0,0\n"
            );
            let ir = compile_source(&source, Edition::Bedrock, version).expect("the source builds");
            let root = mcstructure_root(&ir.structures["struct::cell"], version);
            assert_eq!(
                written_palette(&root),
                ["minecraft:air[]".to_owned(), written],
                "`@{token}` at {version}"
            );
        }
    }
}

#[test]
fn a_token_whose_id_bedrock_gives_another_block_is_respelled_through_the_state_map() {
    let bedrock = builtin_pack(Edition::Bedrock);
    for (id, written) in [
        ("minecraft:snow", "minecraft:snow_layer"),
        ("minecraft:stone_stairs", "minecraft:normal_stone_stairs"),
    ] {
        for version in supported_versions(bedrock) {
            assert_eq!(
                respelled(Edition::Bedrock, version, id),
                Some(spelled(written, written, SpellingTable::StateMap)),
                "{id} at {version}",
            );
        }
        assert_eq!(
            bedrock.view(None).respelled(&BlockState::bare(id)),
            Some(BlockState::bare(written)),
            "every version writes `{id}` as `{written}`",
        );
        assert_eq!(respelled(Edition::Java, "1.21.4", id), None);
    }
}

#[test]
fn a_token_on_a_raw_member_is_answered_with_the_id_every_edition_weighed_writes_its_block_under() {
    const JAVA: Option<Edition> = Some(Edition::Java);
    const BEDROCK: Option<Edition> = Some(Edition::Bedrock);
    for (token, edition, raw) in [
        ("stone_stairs", JAVA, Some("minecraft:stone_stairs")),
        (
            "stone_stairs",
            BEDROCK,
            Some("minecraft:normal_stone_stairs"),
        ),
        ("stone_stairs", None, None),
        ("oak_planks", None, Some("minecraft:oak_planks")),
        (
            "cauldron[fluid=water]",
            JAVA,
            Some("minecraft:water_cauldron"),
        ),
        // Bedrock's `cauldron` holds the water in a state, which no id names.
        ("cauldron[fluid=water]", BEDROCK, None),
        ("no_such_block", JAVA, None),
    ] {
        let source = format!("struct s size=1x1\n  raw_block mat=@{token} at=0,0,0\n");
        let ir = lower(&parse(&source).expect("the source parses"));
        let notes: Vec<Vec<String>> = findings_without_target(&ir, edition, &BuiltinEditions)
            .into_iter()
            .map(|finding| finding.notes.into_iter().map(|note| note.message).collect())
            .collect();
        let place = raw.map_or_else(String::new, |id| {
            format!("; write `mat={id}` to place the block it names")
        });
        assert_eq!(
            notes,
            [[
                "write `mat=` as the block id itself, `namespace:path`, as in \
                 `mat=minecraft:stone`"
                    .to_owned(),
                format!(
                    "`@{token}` is a canonical token, which a theme binds to a `mat_slot=`{place}"
                ),
            ]],
            "@{token} for {edition:?}",
        );
    }
}

/// Bedrock keeps a bed's colour and a pot's plant in the block entity, so every bed is one block.
#[test]
fn a_java_block_whose_bedrock_form_another_takes_is_not_respelled() {
    let bedrock = builtin_pack(Edition::Bedrock);
    for version in supported_versions(bedrock) {
        for id in ["minecraft:black_bed", "minecraft:potted_poppy"] {
            assert_eq!(
                respelled(Edition::Bedrock, version, id),
                None,
                "{id} at {version}"
            );
        }
    }
}

#[test]
fn a_split_id_no_one_spelling_succeeds_is_not_respelled() {
    assert_eq!(
        respelled(Edition::Bedrock, "1.21.60", "minecraft:stonebrick"),
        None,
        "1.21.40 split `stonebrick` four ways",
    );
}

#[test]
fn a_version_that_refuses_the_states_writes_no_other_id() {
    let view = builtin_pack(Edition::Bedrock).view(Some("1.21.0"));
    let sign = state("minecraft:oak_sign", &[("rotation", "99")]);
    assert_eq!(
        view.respelled(&sign),
        Some(sign.clone()),
        "the palette keeps it for `E_STATE_DOMAIN` to refuse"
    );
    assert_eq!(view.respelling(&sign), None);
}

#[test]
fn a_meaning_token_a_version_declares_the_block_of_is_written_through_the_meaning_table() {
    let view = builtin_pack(Edition::Java).view(Some("1.21.4"));
    assert_eq!(
        view.respelling(&state("minecraft:cauldron", &[("fluid", "water")])),
        Some(Respelling {
            written: "minecraft:water_cauldron".to_owned(),
            through: SpellingTable::Meanings,
        }),
    );
    assert_eq!(
        view.respelling(&state("minecraft:cauldron", &[("fluid", "milk")])),
        None
    );
    assert_eq!(
        view.respelling(&state(
            "minecraft:cauldron",
            &[("fluid", "water"), ("level", "9")]
        )),
        None,
        "1.21.4 refuses `level=9`"
    );
}

#[test]
fn a_version_names_the_id_it_writes_each_token_it_builds_under() {
    for (version, token, written) in [
        (
            "1.21.40",
            BlockState::bare("minecraft:stone_bricks"),
            Some("minecraft:stone_bricks"),
        ),
        (
            "1.21.0",
            BlockState::bare("minecraft:stone_bricks"),
            Some("minecraft:stonebrick"),
        ),
        (
            "1.21.0",
            BlockState::bare("minecraft:dandelion"),
            Some("minecraft:yellow_flower"),
        ),
        (
            "1.21.0",
            state("minecraft:cauldron", &[("fluid", "water")]),
            Some("minecraft:cauldron"),
        ),
        // The version declares the id, and its state map writes the block under another.
        (
            "1.21.0",
            BlockState::bare("minecraft:stonecutter"),
            Some("minecraft:stonecutter_block"),
        ),
        // Neither `rotation=99` nor `facing` is a state of the block the token names.
        (
            "1.21.0",
            state("minecraft:oak_sign", &[("rotation", "99")]),
            None,
        ),
        (
            "1.21.0",
            state("minecraft:redstone_torch", &[("facing", "north")]),
            None,
        ),
        ("1.21.40", BlockState::bare("minecraft:stonebrick"), None),
        // The version declares the id, and its state map has no form for the block.
        ("1.21.40", BlockState::bare("minecraft:cherry_wood"), None),
    ] {
        let view = builtin_pack(Edition::Bedrock).view(Some(version));
        assert_eq!(
            view.written_id(&token).as_deref(),
            written,
            "{token:?} at {version}"
        );
    }
    let unpinned = builtin_pack(Edition::Bedrock).view(None);
    assert_eq!(
        unpinned.written_id(&BlockState::bare("minecraft:stone")),
        None
    );
}

#[test]
fn a_token_some_version_writes_under_another_id_stands_as_respelled() {
    let bedrock = builtin_pack(Edition::Bedrock);
    for (id, standing) in [
        ("minecraft:standing_sign", IdStanding::Declared),
        ("minecraft:chain", IdStanding::Declared),
        ("minecraft:oak_sign", IdStanding::Respelled),
        ("minecraft:water_cauldron", IdStanding::Respelled),
        ("minecraft:black_bed", IdStanding::Unknown),
        ("minecraft:no_such_block", IdStanding::Unknown),
    ] {
        assert_eq!(bedrock.id_standing(id), standing, "{id}");
    }
    let java = builtin_pack(Edition::Java);
    assert_eq!(java.id_standing("minecraft:chain"), IdStanding::Declared);
    assert_eq!(
        java.id_standing("minecraft:standing_sign"),
        IdStanding::Unknown
    );
}

#[test]
fn unpinned_no_token_is_respelled() {
    let view = builtin_pack(Edition::Bedrock).view(None);
    let sign = BlockState::bare("minecraft:oak_sign");
    assert_eq!(view.respelled(&sign), None);
    assert_eq!(view.respelling(&sign), None);
}

#[test]
fn a_meaning_token_names_the_block_its_value_picks() {
    for edition in [Edition::Java, Edition::Bedrock] {
        let view = builtin_pack(edition).view(None);
        for (fluid, block) in [
            ("water", "minecraft:water_cauldron"),
            ("lava", "minecraft:lava_cauldron"),
            ("powder_snow", "minecraft:powder_snow_cauldron"),
        ] {
            assert_eq!(
                view.meant(&state(
                    "minecraft:cauldron",
                    &[("fluid", fluid), ("level", "2")]
                )),
                Some(state(block, &[("level", "2")])),
                "{edition:?}: `fluid={fluid}`",
            );
        }
        assert_eq!(view.meant(&BlockState::bare("minecraft:cauldron")), None);
        assert_eq!(
            view.meant(&state("minecraft:cauldron", &[("fluid", "milk")])),
            None
        );
    }
}

/// Each pair of `domain` outside it, as its key and fault.
fn faults(domain: StateDomain) -> Vec<(String, DomainFault)> {
    let StateDomain::Checked(outside) = domain else {
        panic!("the pinned target records the block's states, got {domain:?}");
    };
    outside
        .into_iter()
        .map(|out| (out.key, out.fault))
        .collect()
}

#[test]
fn a_pinned_target_lists_the_meaning_values_beside_a_tokens_states() {
    for (edition, version) in [(Edition::Java, "1.21.4"), (Edition::Bedrock, "1.21.60")] {
        let view = builtin_pack(edition).view(Some(version));
        let milk = state("minecraft:cauldron", &[("fluid", "milk")]);
        assert_eq!(
            faults(view.token_state_domain(&milk)),
            [(
                "fluid".to_owned(),
                DomainFault::ValueOutside {
                    values: vec![
                        "water".to_owned(),
                        "lava".to_owned(),
                        "powder_snow".to_owned()
                    ],
                }
            )],
            "{edition:?}",
        );
    }
}

/// A raw block is not read through the meaning table, so its block has no such state.
#[test]
fn a_block_id_is_checked_without_the_meaning_token() {
    let view = builtin_pack(Edition::Java).view(Some("1.21.4"));
    assert_eq!(
        faults(view.state_domain(&state("minecraft:cauldron", &[("fluid", "water")]))),
        [(
            "fluid".to_owned(),
            DomainFault::UnknownProperty {
                properties: Vec::new()
            }
        )],
    );
}

/// Each finding of `source` lowered at `edition` `version`, as its code, the text it points at
/// and its first line.
fn findings<'s>(
    source: &'s str,
    edition: Edition,
    version: &str,
) -> Vec<(&'static str, &'s str, String)> {
    lower_source(source, edition, Some(version))
        .diagnostics
        .iter()
        .map(|d| (d.code.as_str(), &source[d.span.clone()], d.primary.clone()))
        .collect()
}

#[test]
fn a_raw_block_carrying_a_meaning_token_is_refused_as_a_state_its_block_lacks() {
    for member in [
        "raw_block mat=minecraft:cauldron[fluid=water] at=1,0,1",
        "raw_fill mat=minecraft:cauldron[fluid=water] from=0,0,0 to=1,0,1",
    ] {
        let source = format!("struct s size=3x3\n  {member}\n");
        assert_eq!(
            findings(&source, Edition::Java, "1.21.4"),
            [(
                "E_STATE_DOMAIN",
                "minecraft:cauldron[fluid=water]",
                "`minecraft:cauldron` has no state `fluid` at java 1.21.4; it takes no state"
                    .to_owned()
            )],
            "{member}",
        );
        assert_eq!(
            findings(&source, Edition::Bedrock, "1.21.60"),
            [(
                "E_STATE_DOMAIN",
                "minecraft:cauldron[fluid=water]",
                "`minecraft:cauldron` has no state `fluid` at bedrock 1.21.60; its states are level"
                    .to_owned()
            )],
            "{member}",
        );
    }
}

#[test]
fn a_meaning_value_the_row_does_not_list_is_refused_with_the_values_it_does() {
    let source = "theme t:\n  slot floor -> @cauldron[fluid=milk]\nstruct s size=2x2\n  floor mat_slot=floor\n";
    for (edition, version) in [(Edition::Java, "1.21.4"), (Edition::Bedrock, "1.21.60")] {
        assert_eq!(
            findings(source, edition, version),
            [(
                "E_STATE_DOMAIN",
                "@cauldron[fluid=milk]",
                format!(
                    "`minecraft:cauldron` takes no `fluid=milk` at {} {version}; `fluid` takes \
                     water, lava, powder_snow",
                    edition.as_str()
                )
            )],
            "{edition:?}",
        );
    }
}

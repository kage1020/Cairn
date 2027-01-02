//! Every id a built-in pack can produce is one its target declares or writes under another id, on
//! every supported version.

use cairn_lang_core::Edition;
use cairn_lang_core::block_array::{BUILTIN_BLOCK_IDS, BlockState, DyeColor, TargetRegistry};
use cairn_lang_formats::data_version::resolve_bedrock_target;
use cairn_lang_formats::registry::{RegistryPack, StateValue, builtin_pack};
use indexmap::IndexMap;

use crate::common::{examples, lower_source, states_for, supported_versions};

fn edition(pack: &RegistryPack) -> &'static str {
    pack.manifest().edition.as_str()
}

#[test]
fn every_material_mapping_resolves_to_an_id_its_target_declares_or_writes_under_another() {
    for pack in [builtin_pack(Edition::Java), builtin_pack(Edition::Bedrock)] {
        for version in supported_versions(pack) {
            let ids = pack
                .blocks()
                .ids_for(version)
                .unwrap_or_else(|| panic!("{} {version} has no block table", edition(pack)));
            let view = pack.view(Some(version));
            for (token, pinned, id) in pack.materials().mappings() {
                // A pinned mapping is checked only on its own version.
                if pinned.is_some_and(|v| v != version) {
                    continue;
                }
                // A default is checked only where no override replaces it.
                if pinned.is_none()
                    && pack.materials().lookup_id_for(token, Some(version)) != Some(id)
                {
                    continue;
                }
                assert!(
                    ids.binary_search(&id.to_owned()).is_ok()
                        || view.respelled(&BlockState::bare(id)).is_some(),
                    "the {edition} pack maps `@{token}` to `{id}`, which {edition} {version} \
                     neither declares nor writes under another id",
                    edition = edition(pack),
                );
            }
        }
    }
}

#[test]
fn every_id_core_hardcodes_exists_in_every_supported_target() {
    for pack in [builtin_pack(Edition::Java), builtin_pack(Edition::Bedrock)] {
        for version in supported_versions(pack) {
            let ids = pack
                .blocks()
                .ids_for(version)
                .unwrap_or_else(|| panic!("{} {version} has no block table", edition(pack)));
            for id in BUILTIN_BLOCK_IDS {
                assert!(
                    ids.binary_search(&(*id).to_owned()).is_ok(),
                    "lowering can emit `{id}` with no catalog to correct it, but {} {version} \
                     does not declare it",
                    edition(pack),
                );
            }
        }
    }
}

/// Without the token, lowering falls back to a Java id that Bedrock does not have.
#[test]
fn both_packs_declare_the_tokens_that_redirect_the_member_defaults() {
    for (token, member) in [
        ("pressure_plate.default", "plate"),
        ("door.default", "door"),
        ("chest.default", "chest"),
        ("beam.default", "beam"),
        ("column.default", "column"),
        ("arch.default", "arch"),
        ("staircase.default", "staircase"),
        ("ladder.default", "ladder"),
        ("sign.oak", "standing sign"),
        ("sign.oak_wall", "wall sign"),
        ("bed.default", "bed"),
        ("trapdoor.default", "trapdoor"),
        ("note_block.default", "note block"),
        ("lever.default", "lever"),
        ("button.default", "button"),
        ("daylight.default", "daylight detector"),
        ("observer.default", "observer"),
        ("lamp.default", "lamp"),
        ("piston.default", "piston"),
        ("piston.sticky", "sticky piston"),
        ("dispenser.default", "dispenser"),
        ("repeater.default", "repeater"),
        ("comparator.default", "comparator"),
        ("redstone_torch.default", "redstone torch"),
        ("redstone_torch.wall", "redstone wall torch"),
        ("redstone_dust.default", "redstone dust"),
        ("circuit.block", "circuit block"),
    ] {
        for pack in [builtin_pack(Edition::Java), builtin_pack(Edition::Bedrock)] {
            for version in supported_versions(pack) {
                let id = pack
                    .materials()
                    .lookup_id_for(token, Some(version))
                    .unwrap_or_else(|| {
                        panic!(
                            "the {} pack declares no `{token}`, so lowering falls back to a \
                             hardcoded Java id",
                            edition(pack),
                        )
                    });
                let ids = pack
                    .blocks()
                    .ids_for(version)
                    .unwrap_or_else(|| panic!("{} {version} has no block table", edition(pack)));
                assert!(
                    ids.binary_search(&id.to_owned()).is_ok()
                        || pack
                            .view(Some(version))
                            .respelled(&BlockState::bare(id))
                            .is_some(),
                    "the {edition} pack builds a {member} from `{id}`, which {edition} {version} \
                     neither declares nor writes under another id",
                    edition = edition(pack),
                );
            }
        }
    }
}

#[test]
fn the_bedrock_pack_uses_bedrock_spellings_for_the_blocks_that_differ() {
    let bedrock = builtin_pack(Edition::Bedrock);
    for (token, expected) in [
        ("sign.oak", "minecraft:standing_sign"),
        ("sign.oak_wall", "minecraft:wall_sign"),
        ("bed.default", "minecraft:bed"),
        ("bed.blue", "minecraft:bed"),
        ("pressure_plate.default", "minecraft:wooden_pressure_plate"),
        ("door.default", "minecraft:wooden_door"),
        ("button.default", "minecraft:wooden_button"),
        ("trapdoor.default", "minecraft:trapdoor"),
        ("note_block.default", "minecraft:noteblock"),
        ("repeater.default", "minecraft:unpowered_repeater"),
        ("comparator.default", "minecraft:unpowered_comparator"),
        ("redstone_torch.wall", "minecraft:redstone_torch"),
    ] {
        assert_eq!(
            bedrock.materials().lookup_id(token),
            Some(expected),
            "the Bedrock pack must spell `@{token}` the Bedrock way",
        );
    }

    let java = builtin_pack(Edition::Java);
    for (token, expected) in [
        ("sign.oak", "minecraft:oak_sign"),
        ("sign.oak_wall", "minecraft:oak_wall_sign"),
        ("bed.default", "minecraft:red_bed"),
        ("bed.blue", "minecraft:blue_bed"),
        ("pressure_plate.default", "minecraft:oak_pressure_plate"),
        ("door.default", "minecraft:oak_door"),
        ("button.default", "minecraft:oak_button"),
        ("repeater.default", "minecraft:repeater"),
        ("comparator.default", "minecraft:comparator"),
        ("redstone_torch.wall", "minecraft:redstone_wall_torch"),
    ] {
        assert_eq!(
            java.materials().lookup_id(token),
            Some(expected),
            "the Java pack must keep the Java spelling of `@{token}`",
        );
    }
}

#[test]
fn each_bed_token_stands_for_the_java_bed_its_java_token_names_which_bedrock_writes_as_its_block() {
    let (java, bedrock) = (builtin_pack(Edition::Java), builtin_pack(Edition::Bedrock));
    let mut tokens = vec!["bed.default".to_owned()];
    tokens.extend(DyeColor::ALL.map(|dye| format!("bed.{}", dye.name())));
    let canonical: Vec<(&str, Option<&str>)> = bedrock
        .materials()
        .tokens()
        .filter_map(|token| Some((token, Some(bedrock.materials().canonical_id(token)?))))
        .collect();
    assert_eq!(
        canonical,
        tokens
            .iter()
            .map(|token| (token.as_str(), java.materials().lookup_id(token)))
            .collect::<Vec<_>>(),
    );
    assert_eq!(
        java.materials()
            .tokens()
            .filter_map(|token| java.materials().canonical_id(token))
            .count(),
        0
    );
    for version in supported_versions(bedrock) {
        let target = resolve_bedrock_target(version).expect("a supported target");
        let states = states_for(&target);
        for (token, java_bed) in &canonical {
            let java_bed = java_bed.expect("each Java bed token");
            let id = bedrock
                .materials()
                .lookup_id(token)
                .expect("a mapped token");
            assert!(
                states.java_ids(id, &IndexMap::new()).contains(&java_bed),
                "bedrock {version} maps no `{java_bed}`, which `@{token}` stands for, onto `{id}`",
            );
        }
    }
}

/// Bedrock 1.21.0 predates the split of `stonebrick`, and its state map writes the catalog's
/// `stone_bricks` as `stonebrick[stone_brick_type=default]`, so no override respells it.
#[test]
fn a_catalog_block_the_version_predates_is_written_through_the_state_map() {
    let filled = |token: &str| {
        format!(
            "theme t:\n  slot a -> @{token}\nstruct s size=1x1\n  fill mat_slot=a from=0,0,0 \
             to=0,0,0\n"
        )
    };
    let sources = [
        filled("floor.stone.smooth"),
        filled("wall.stone.smooth"),
        filled("column.default"),
        "struct s size=1x1\n  column at=0,0,0 height=1\n".to_owned(),
    ];
    for source in &sources {
        let out = lower_source(source, Edition::Bedrock, Some("1.21.0"));
        assert_eq!(out.diagnostics, [], "{source}");
        let palette: Vec<&str> = out
            .structures
            .values()
            .flat_map(|array| &array.palette.entries)
            .map(|entry| entry.id.as_str())
            .collect();
        assert_eq!(
            palette,
            ["minecraft:air", "minecraft:stone_bricks"],
            "{source}"
        );
    }
    let bedrock = builtin_pack(Edition::Bedrock);
    let form = bedrock
        .states_at("1.21.0")
        .expect("a state map for 1.21.0")
        .resolve(&BlockState::bare("minecraft:stone_bricks"))
        .expect("the state map writes `stone_bricks`");
    assert_eq!(
        (form.id.as_str(), form.states),
        (
            "minecraft:stonebrick",
            vec![(
                "stone_brick_type".to_owned(),
                StateValue::Str("default".to_owned())
            )]
        ),
    );
    for pack in [builtin_pack(Edition::Java), bedrock] {
        assert_eq!(
            pack.materials().overrides().count(),
            0,
            "the {} pack carries an override, though its tables write every catalog block at \
             every version",
            edition(pack),
        );
    }
}

#[test]
fn every_id_the_examples_intern_is_written_as_one_its_target_declares() {
    let examples = examples();
    for (name, source) in &examples {
        for (pack, pinned_edition) in [
            (builtin_pack(Edition::Java), Edition::Java),
            (builtin_pack(Edition::Bedrock), Edition::Bedrock),
        ] {
            for version in supported_versions(pack) {
                let out = lower_source(source, pinned_edition, Some(version));
                let ids = pack
                    .blocks()
                    .ids_for(version)
                    .unwrap_or_else(|| panic!("{} {version} has no block table", edition(pack)));
                let states = pack.states_at(version);
                for structure in out.structures.values() {
                    for entry in &structure.palette.entries {
                        // Bedrock writes a canonical block it does not declare under its own ids.
                        let written = match &states {
                            Some(states)
                                if ids.binary_search(&entry.id).is_err()
                                    && states.writes_apart(&entry.id) =>
                            {
                                states.resolve(entry).map_or_else(
                                    |refusal| panic!("{name} at {version}: {refusal:?}"),
                                    |form| form.id,
                                )
                            }
                            _ => entry.id.clone(),
                        };
                        assert!(
                            ids.binary_search(&written).is_ok(),
                            "{name} lowered for {edition} {version} interns `{}`, written as \
                             `{written}`, which that target does not declare",
                            entry.id,
                            edition = edition(pack),
                        );
                    }
                }
            }
        }
    }
}

/// Guards the sweeps above, which would pass on a pack supporting no version.
#[test]
fn both_packs_declare_the_versions_these_tests_expect_to_walk() {
    assert_eq!(
        supported_versions(builtin_pack(Edition::Java)),
        vec!["1.20.4", "1.21", "1.21.4", "26.3", "26.4.1"],
    );
    assert_eq!(
        supported_versions(builtin_pack(Edition::Bedrock)),
        vec!["1.21.0", "1.21.40", "1.21.60", "1.26.60", "1.26.70"],
    );
    for pack in [builtin_pack(Edition::Java), builtin_pack(Edition::Bedrock)] {
        for version in supported_versions(pack) {
            let count = pack.blocks().ids_for(version).map_or(0, <[String]>::len);
            assert!(
                count > 500,
                "{} {version} declares only {count} ids, which is not a vanilla block table",
                edition(pack),
            );
        }
    }
}

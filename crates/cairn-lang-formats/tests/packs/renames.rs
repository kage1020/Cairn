//! The Java pack's renames: each block an older release saved otherwise reads as one every later
//! target declares.

use cairn_lang_core::Edition;
use cairn_lang_core::block_array::{BlockState, StateDomain, TargetRegistry};
use cairn_lang_formats::registry::builtin_pack;

/// The `DataVersion` of each release these files were saved at.
const V1_13_2: i32 = 1631;
const V1_15_2: i32 = 2230;
const V1_16_5: i32 = 2586;
const V1_20_2: i32 = 3578;
const V1_21_4: i32 = 4189;
const V1_21_8: i32 = 4440;

/// Each block as a release saved it, with the release that respelled it and the block it became.
const RESPELLED: &[(i32, &str, &str, &str)] = &[
    (
        V1_13_2,
        "sign[rotation=3,waterlogged=false]",
        "1.14",
        "oak_sign[rotation=3,waterlogged=false]",
    ),
    (
        V1_13_2,
        "wall_sign[facing=east,waterlogged=true]",
        "1.14",
        "oak_wall_sign[facing=east,waterlogged=true]",
    ),
    (
        V1_13_2,
        "stone_slab[type=top,waterlogged=false]",
        "1.14",
        "smooth_stone_slab[type=top,waterlogged=false]",
    ),
    (
        V1_15_2,
        "brick_wall[east=false,north=true,south=false,up=true,waterlogged=false,west=true]",
        "1.16",
        "brick_wall[east=none,north=low,south=none,up=true,waterlogged=false,west=low]",
    ),
    (
        V1_15_2,
        "jigsaw[facing=down]",
        "1.16",
        "jigsaw[orientation=down_south]",
    ),
    (
        V1_15_2,
        "redstone_wire[east=none,north=none,power=0,south=none,west=none]",
        "1.16",
        "redstone_wire[east=side,north=side,power=0,south=side,west=side]",
    ),
    (
        V1_15_2,
        "redstone_wire[east=none,north=up,power=9,south=none,west=none]",
        "1.16",
        "redstone_wire[east=none,north=up,power=9,south=side,west=none]",
    ),
    (V1_16_5, "cauldron[level=0]", "1.17", "cauldron"),
    (
        V1_16_5,
        "cauldron[level=2]",
        "1.17",
        "water_cauldron[level=2]",
    ),
    (V1_16_5, "grass_path", "1.17", "dirt_path"),
    (V1_20_2, "grass", "1.20.3", "short_grass"),
    (
        V1_21_4,
        "creaking_heart[active=true,axis=y,natural=false]",
        "1.21.5",
        "creaking_heart[axis=y,creaking_heart_state=awake,natural=false]",
    ),
    (
        V1_21_8,
        "chain[axis=x,waterlogged=false]",
        "1.21.9",
        "iron_chain[axis=x,waterlogged=false]",
    ),
];

/// `name[key=value,..]` as a block of the `minecraft` namespace.
fn block(spelled: &str) -> BlockState {
    let (id, states) = spelled
        .strip_suffix(']')
        .and_then(|spelled| spelled.split_once('['))
        .unwrap_or((spelled, ""));
    let mut block = BlockState::bare(format!("minecraft:{id}"));
    for pair in states.split(',').filter(|pair| !pair.is_empty()) {
        let (key, value) = pair.split_once('=').expect("a state is `key=value`");
        block.properties.insert(key.to_owned(), value.to_owned());
    }
    block
}

#[test]
fn each_block_the_game_respelled_since_1_13_is_read_as_every_later_target_declares_it() {
    let pack = builtin_pack(Edition::Java);
    for target in pack.targetable() {
        let view = pack.view(Some(&target.mc_version));
        for (saved, before, mc_version, after) in RESPELLED {
            let renamed = pack
                .renames()
                .renamed(&block(before), *saved, target.data_version);
            let released = pack
                .data_versions()
                .versions
                .iter()
                .find(|row| row.mc_version == *mc_version)
                .expect("a release");
            if released.data_version > target.data_version {
                assert_eq!(renamed, [], "{before} at {}", target.mc_version);
                continue;
            }
            let first = renamed.first().expect("a respelling");
            assert_eq!(
                (first.mc_version, &first.state),
                (*mc_version, &block(after)),
                "{before} at {}",
                target.mc_version
            );
            let last = &renamed.last().expect("a respelling").state;
            assert_eq!(
                view.state_domain(last),
                StateDomain::Checked(Vec::new()),
                "{before} at {}",
                target.mc_version
            );
        }
    }
}

#[test]
fn every_state_value_a_target_declares_is_read_at_the_next_as_one_it_declares() {
    let pack = builtin_pack(Edition::Java);
    let targets = pack.targetable();
    for (older, newer) in targets.iter().zip(&targets[1..]) {
        let (old, new) = (
            pack.view(Some(&older.mc_version)),
            pack.view(Some(&newer.mc_version)),
        );
        let blocks = pack.blocks();
        for id in blocks.ids_for(&older.mc_version).expect("a block table") {
            let mut bare = BlockState::bare(id);
            bare.properties = old.default_state(id).cloned().unwrap_or_default();
            let mut states = vec![bare.clone()];
            let declared = blocks.states_of(&older.mc_version, id).expect("its states");
            for (property, values) in declared.properties() {
                states.extend(values.iter().map(|value| {
                    let mut state = bare.clone();
                    state
                        .properties
                        .insert(property.to_owned(), value.to_string());
                    state
                }));
            }
            for state in states {
                let read = pack
                    .renames()
                    .renamed(&state, older.data_version, newer.data_version)
                    .pop()
                    .map_or_else(|| state.clone(), |step| step.state);
                assert_eq!(
                    new.state_domain(&read),
                    StateDomain::Checked(Vec::new()),
                    "{state:?} at {}",
                    newer.mc_version
                );
            }
        }
    }
}

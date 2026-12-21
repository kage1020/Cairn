use cairn_lang_core::Edition;
use cairn_lang_core::block_array::{BlockState, Face};

use super::{ALL, Reach, of_block, of_sensor};

fn state(id: &str, properties: &[(&str, &str)]) -> BlockState {
    let mut state = BlockState::bare(format!("minecraft:{id}"));
    for (key, value) in properties {
        state
            .properties
            .insert((*key).to_owned(), (*value).to_owned());
    }
    state
}

/// Power given to every block beside it, and `through` the blocks it powers whole.
fn around(through: &[Face]) -> Reach {
    Reach {
        into: ALL.to_vec(),
        through: through.iter().map(|&face| (face, true)).collect(),
    }
}

/// Power given only to the block toward `face`, which it powers whole.
fn toward(face: Face) -> Reach {
    Reach {
        into: vec![face],
        through: vec![(face, true)],
    }
}

#[test]
fn a_block_that_gives_power_reaches_the_blocks_the_game_powers_from_it() {
    let cases = [
        ("oak_pressure_plate", &[][..], Some(around(&[Face::Down]))),
        (
            "heavy_weighted_pressure_plate",
            &[],
            Some(around(&[Face::Down])),
        ),
        ("trapped_chest", &[], Some(around(&[Face::Down]))),
        ("lectern", &[], Some(around(&[Face::Down]))),
        ("detector_rail", &[], Some(around(&[Face::Down]))),
        ("sculk_sensor", &[], Some(around(&[Face::Down]))),
        ("calibrated_sculk_sensor", &[], Some(around(&[Face::Down]))),
        ("lever", &[], Some(around(&[Face::South]))),
        ("lever", &[("face", "floor")], Some(around(&[Face::Down]))),
        ("lever", &[("face", "ceiling")], Some(around(&[Face::Up]))),
        (
            "stone_button",
            &[("face", "wall"), ("facing", "east")],
            Some(around(&[Face::West])),
        ),
        (
            "tripwire_hook",
            &[("facing", "west")],
            Some(around(&[Face::East])),
        ),
        ("lightning_rod", &[], Some(around(&[Face::Down]))),
        (
            "waxed_lightning_rod",
            &[("facing", "down")],
            Some(around(&[Face::Up])),
        ),
        ("redstone_block", &[], Some(around(&[]))),
        ("daylight_detector", &[], Some(around(&[]))),
        ("target", &[], Some(around(&[]))),
        ("observer", &[], Some(toward(Face::North))),
        ("observer", &[("facing", "up")], Some(toward(Face::Down))),
        ("redstone_torch", &[], Some(around(&[Face::Up]))),
        (
            "redstone_wall_torch",
            &[("facing", "east")],
            Some(around(&[Face::Up])),
        ),
        ("repeater", &[("facing", "west")], Some(toward(Face::East))),
        ("comparator", &[], Some(toward(Face::South))),
        (
            "redstone_wire",
            &[("east", "side"), ("north", "up"), ("west", "none")],
            Some(Reach {
                into: vec![Face::Down, Face::North, Face::East],
                through: vec![
                    (Face::Down, false),
                    (Face::North, false),
                    (Face::East, false),
                ],
            }),
        ),
        ("stone", &[], None),
        ("redstone_lamp", &[], None),
        ("unpowered_repeater", &[("facing", "west")], None),
    ];
    for (id, properties, expected) in cases {
        let state = state(id, properties);
        assert_eq!(
            of_block(Edition::Java, &state),
            expected,
            "{id} {properties:?}"
        );
    }
}

#[test]
fn bedrock_reads_the_ids_it_writes_in_place_of_a_canonical_token() {
    let cases = [
        ("unpowered_repeater", Some(toward(Face::East))),
        ("powered_comparator", Some(toward(Face::East))),
        ("unlit_redstone_torch", Some(around(&[Face::Up]))),
        ("daylight_detector_inverted", Some(around(&[]))),
        ("wooden_pressure_plate", Some(around(&[Face::Down]))),
    ];
    for (id, expected) in cases {
        let state = state(id, &[("facing", "west")]);
        assert_eq!(of_block(Edition::Bedrock, &state), expected, "{id}");
    }
}

#[test]
fn a_sensor_reaches_by_its_keyword_whatever_block_the_target_spells_it_with() {
    let cases = [
        ("pressure_plate", &[][..], Some(around(&[Face::Down]))),
        (
            "lever",
            &[("face", "wall"), ("facing", "north")],
            Some(around(&[Face::South])),
        ),
        (
            "button",
            &[("facing", "south")],
            Some(around(&[Face::North])),
        ),
        ("daylight", &[], Some(around(&[]))),
        ("observer", &[("facing", "up")], Some(toward(Face::Down))),
        ("lamp", &[], None),
    ];
    for (keyword, properties, expected) in cases {
        let state = state(keyword, properties);
        assert_eq!(of_sensor(keyword, &state), expected, "{keyword}");
    }
}

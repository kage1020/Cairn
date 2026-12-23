use cairn_lang_core::Edition;
use cairn_lang_core::block_array::{BlockState, Face, Faces};
use cairn_lang_core::intent::SENSOR_HOSTS;

use super::{ALL, Giver, Spread, of_block, of_sensor};

fn state(id: &str, properties: &[(&str, &str)]) -> BlockState {
    let mut state = BlockState::bare(format!("minecraft:{id}"));
    for (key, value) in properties {
        state
            .properties
            .insert((*key).to_owned(), (*value).to_owned());
    }
    state
}

/// Power given to every block beside it but those `but` names, and whole `through` the blocks
/// `through` names.
fn around_but(but: &[Face], through: &[Face]) -> Spread {
    Spread {
        gives: ALL.into_iter().filter(|face| !but.contains(face)).collect(),
        through: through.iter().copied().collect(),
        whole: true,
    }
}

/// Power given to every block beside it, and whole `through` the blocks `through` names.
fn around(through: &[Face]) -> Spread {
    around_but(&[], through)
}

/// Power given only to the blocks toward `faces`, which it powers whole.
fn toward(faces: &[Face]) -> Spread {
    let faces: Faces = faces.iter().copied().collect();
    Spread {
        gives: faces,
        through: faces,
        whole: true,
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
        ("tripwire_hook", &[], Some(around(&[Face::South]))),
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
        ("observer", &[], Some(toward(&[Face::North]))),
        ("observer", &[("facing", "up")], Some(toward(&[Face::Down]))),
        ("observer", &[("facing", "sideways")], Some(toward(&[]))),
        (
            "repeater",
            &[("facing", "west")],
            Some(toward(&[Face::East])),
        ),
        ("comparator", &[], Some(toward(&[Face::South]))),
        ("stone", &[], None),
        ("redstone_lamp", &[], None),
        ("unpowered_repeater", &[("facing", "west")], None),
    ];
    for (id, properties, expected) in cases {
        let state = state(id, properties);
        assert_eq!(
            of_block(Edition::Java, &state),
            expected.map(Giver::Settled),
            "{id} {properties:?}"
        );
    }
}

#[test]
fn a_torch_gives_no_power_to_the_block_it_is_attached_to() {
    let cases = [
        ("redstone_torch", &[][..], Face::Down),
        ("redstone_wall_torch", &[], Face::South),
        ("redstone_wall_torch", &[("facing", "east")], Face::West),
    ];
    for (id, properties, attached) in cases {
        let state = state(id, properties);
        assert_eq!(
            of_block(Edition::Java, &state),
            Some(Giver::Settled(around_but(&[attached], &[Face::Up]))),
            "{id} {properties:?}"
        );
    }
}

#[test]
fn dust_is_a_dot_while_its_state_writes_no_side_but_none() {
    let cases = [
        (&[][..], true),
        (&[("east", "none"), ("north", "none"), ("power", "3")], true),
        (
            &[("east", "side"), ("north", "none"), ("west", "none")],
            false,
        ),
        (&[("north", "up"), ("south", "none")], false),
    ];
    for (properties, dot) in cases {
        let state = state("redstone_wire", properties);
        assert_eq!(
            of_block(Edition::Java, &state),
            Some(Giver::Dust { dot }),
            "{properties:?}"
        );
    }
}

#[test]
fn bedrock_reads_the_ids_it_writes_in_place_of_a_canonical_token() {
    let cases = [
        (
            "unpowered_repeater",
            Some(Giver::Settled(toward(&[Face::East]))),
        ),
        (
            "powered_repeater",
            Some(Giver::Settled(toward(&[Face::East]))),
        ),
        (
            "unpowered_comparator",
            Some(Giver::Settled(toward(&[Face::East]))),
        ),
        (
            "powered_comparator",
            Some(Giver::Settled(toward(&[Face::East]))),
        ),
        (
            "daylight_detector_inverted",
            Some(Giver::Settled(around(&[]))),
        ),
        (
            "wooden_pressure_plate",
            Some(Giver::Settled(around(&[Face::Down]))),
        ),
    ];
    for (id, expected) in cases {
        let state = state(id, &[("facing", "west")]);
        assert_eq!(of_block(Edition::Bedrock, &state), expected, "{id}");
    }
}

#[test]
fn bedrock_reads_a_torch_that_keeps_its_facing_as_hung_on_the_block_behind_it() {
    for id in ["redstone_torch", "unlit_redstone_torch"] {
        let cases = [
            (&[][..], Face::Down),
            (&[("facing", "east")][..], Face::West),
        ];
        for (properties, attached) in cases {
            let state = state(id, properties);
            assert_eq!(
                of_block(Edition::Bedrock, &state),
                Some(Giver::Settled(around_but(&[attached], &[Face::Up]))),
                "{id} {properties:?}"
            );
        }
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
        ("observer", &[("facing", "up")], Some(toward(&[Face::Down]))),
        ("lamp", &[], None),
    ];
    for (keyword, properties, expected) in cases {
        let state = state("stone", properties);
        assert_eq!(of_sensor(keyword, &state), expected, "{keyword}");
    }
}

#[test]
fn every_sensor_keyword_reaches_somewhere() {
    let stone = state("stone", &[]);
    let unread: Vec<&str> = (SENSOR_HOSTS.iter().copied())
        .filter(|keyword| of_sensor(keyword, &stone).is_none())
        .collect();
    assert_eq!(unread, Vec::<&str>::new());
}

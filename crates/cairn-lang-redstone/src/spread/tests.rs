use cairn_lang_core::Edition;
use cairn_lang_core::block_array::{
    BlockArray, BlockIdSet, BlockState, Dims, Face, Faces, JoinKind, Joins, Palette, PaletteIndex,
    TargetRegistry,
};
use cairn_lang_core::intent::SENSOR_HOSTS;

use super::{ALL, Cell, Giver, Spread, of_block, of_dust, of_sensor};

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

/// A target where stone conducts, glass does not, and neither `mud` nor `sea_lantern` is settled.
struct Unsettled;

impl TargetRegistry for Unsettled {
    fn lookup(&self, _token: &str) -> Option<BlockState> {
        None
    }

    fn known_tokens(&self) -> Vec<String> {
        Vec::new()
    }

    fn block_ids(&self) -> Option<BlockIdSet<'_>> {
        None
    }

    fn conducts(&self, state: &BlockState) -> Option<bool> {
        match state.id.as_str() {
            "minecraft:stone" => Some(true),
            "minecraft:glass" => Some(false),
            _ => None,
        }
    }

    fn joins(&self, state: &BlockState) -> Option<Joins> {
        match state.id.as_str() {
            "minecraft:redstone_wire" => Some(Joins {
                kind: Some(JoinKind::Dust),
                ..Joins::default()
            }),
            "minecraft:stone" => Some(Joins {
                sturdy: Faces::ALL,
                ..Joins::default()
            }),
            _ => None,
        }
    }
}

/// The sides dust at the middle of a 3x3x3 array points into on Bedrock, among `blocks`.
fn pointed(blocks: &[(Cell, &str)]) -> Vec<Face> {
    let middle = (1, 1, 1);
    let dims = Dims { x: 3, y: 3, z: 3 };
    let mut palette = Palette::new_with_air();
    let mut voxels = vec![PaletteIndex(0); 27];
    for &((x, y, z), id) in [(middle, "redstone_wire")].iter().chain(blocks) {
        voxels[dims.index(x, y, z).expect("in the array")] = palette.intern(state(id, &[]));
    }
    let array = BlockArray {
        dims,
        palette,
        voxels,
        block_entities: Vec::new(),
        entities: Vec::new(),
        source_scope: String::new(),
        at_origin: (0, 0, 0),
        derived: Vec::new(),
    };
    let spread = of_dust(&array, middle, Edition::Bedrock, true, Some(&Unsettled));
    Face::SIDES
        .into_iter()
        .filter(|&side| spread.gives.contains(side))
        .collect()
}

#[test]
fn dust_under_a_block_no_table_settles_points_only_where_it_does_either_way() {
    let north_a_row_up = [((1, 1, 0), "stone"), ((1, 2, 0), "redstone_wire")];
    for (over, expected) in [
        ("stone", &Face::SIDES[..]),
        ("glass", &[Face::North, Face::South]),
        ("mud", &[Face::North, Face::South]),
    ] {
        let blocks: Vec<_> = north_a_row_up
            .into_iter()
            .chain([((1, 2, 1), over)])
            .collect();
        assert_eq!(pointed(&blocks), expected, "{over}");
    }
}

/// Dust a row down beyond each of two blocks: while both conduct, or neither does, the dust points
/// west, and while the northern one alone lets its diagonal past it does not.
#[test]
fn two_blocks_no_table_settles_are_read_apart() {
    let blocks = |north, west| {
        pointed(&[
            ((1, 1, 0), north),
            ((1, 0, 0), "redstone_wire"),
            ((0, 1, 1), west),
            ((0, 0, 1), "redstone_wire"),
        ])
    };
    assert_eq!(blocks("stone", "stone"), Face::SIDES);
    assert_eq!(blocks("glass", "glass"), [Face::North, Face::West]);
    assert_eq!(blocks("glass", "stone"), [Face::North, Face::South]);
    assert_eq!(blocks("mud", "sea_lantern"), []);
    assert_eq!(blocks("mud", "mud"), [Face::North, Face::West]);
}

#[test]
fn a_cell_left_as_the_world_has_it_is_read_as_air() {
    let beside = |north: Option<&'static str>| {
        let blocks: Vec<_> = north
            .into_iter()
            .map(|id| ((1, 1, 0), id))
            .chain([
                ((1, 0, 0), "redstone_wire"),
                ((0, 1, 1), "stone"),
                ((0, 0, 1), "redstone_wire"),
            ])
            .collect();
        pointed(&blocks)
    };
    assert_eq!(beside(None), [Face::North, Face::South]);
    assert_eq!(beside(Some("structure_void")), beside(None));
}

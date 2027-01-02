use std::collections::BTreeSet;

use super::*;
use crate::intent::MemberRole;

// `tests/lower/conditional_arguments.rs` reads the table, so only this sees a kind with no row.
#[test]
fn every_roof_kind_the_dispatch_knows_has_an_arm() {
    let conditional = MemberRole::Roof.conditional_arguments();
    let [axis] = conditional else {
        panic!("`roof` dispatches on one selector, got {conditional:?}");
    };
    let from_dispatch: BTreeSet<&str> = RoofKind::ALL.iter().map(|kind| kind.name()).collect();
    let from_table: BTreeSet<&str> = axis
        .arms
        .iter()
        .map(|arm| {
            arm.value
                .ident()
                .expect("every `kind=` arm names an identifier; a roof with none defers")
        })
        .collect();
    assert_eq!(
        from_dispatch, from_table,
        "`RoofKind` and `MemberRole::Roof.conditional_arguments()` disagree about the kinds",
    );
    for name in from_table {
        assert!(
            RoofKind::from_ident(name).is_some(),
            "`kind={name}` has an arm and is not a kind `from_ident` knows",
        );
    }
}

#[test]
fn gable_extra_height_ceils_half_span() {
    assert_eq!(gable_extra_height(7), 4);
    assert_eq!(gable_extra_height(6), 3);
    assert_eq!(gable_extra_height(1), 1);
    assert_eq!(gable_extra_height(2), 1);
}

#[test]
fn cottage_dimensions_produce_99_voxels() {
    // An 11x9 box: four layers of two 11-stair rows, then one ridge row.
    let voxels = gable_voxels(11, 9, 4);
    let expected: usize = 4 * 2 * 11 + 11;
    assert_eq!(voxels.len(), expected);
}

#[test]
fn cottage_layer_zero_uses_low_and_high_slope_faces() {
    let voxels = gable_voxels(11, 9, 4);
    let layer0_low: Vec<&GableVoxel> = voxels
        .iter()
        .filter(|v| v.pos.1 == 5 && v.pos.2 == 0)
        .collect();
    assert_eq!(layer0_low.len(), 11);
    for v in &layer0_low {
        assert_eq!(v.face, StairFace::LowSlope);
    }
    let state = gable_block(Axis::X, StairFace::LowSlope).state(STAIR_BASE_ID);
    assert_eq!(state.id, "minecraft:spruce_stairs");
    assert_eq!(state.properties.get("facing").unwrap(), "south");
    assert_eq!(state.properties.get("half").unwrap(), "bottom");

    let layer0_high: Vec<&GableVoxel> = voxels
        .iter()
        .filter(|v| v.pos.1 == 5 && v.pos.2 == 8)
        .collect();
    assert_eq!(layer0_high.len(), 11);
    for v in &layer0_high {
        assert_eq!(v.face, StairFace::HighSlope);
    }
    assert_eq!(
        gable_block(Axis::X, StairFace::HighSlope)
            .state(STAIR_BASE_ID)
            .properties
            .get("facing")
            .unwrap(),
        "north",
    );
}

#[test]
fn an_odd_span_meets_in_one_low_slope_row() {
    let ridge: Vec<GableVoxel> = gable_voxels(11, 9, 4)
        .into_iter()
        .filter(|v| v.pos.1 == 9)
        .collect();
    let expected: Vec<GableVoxel> = (0..11)
        .map(|x| GableVoxel {
            pos: (x, 9, 4),
            face: StairFace::LowSlope,
        })
        .collect();
    assert_eq!(ridge, expected);
}

#[test]
fn an_even_span_meets_in_a_row_of_each_slope() {
    let ridge: Vec<GableVoxel> = gable_voxels(8, 4, 4)
        .into_iter()
        .filter(|v| v.pos.1 == 6)
        .collect();
    let expected: Vec<GableVoxel> = [(1, StairFace::LowSlope), (2, StairFace::HighSlope)]
        .into_iter()
        .flat_map(|(z, face)| {
            (0..8).map(move |x| GableVoxel {
                pos: (x, 6, z),
                face,
            })
        })
        .collect();
    assert_eq!(ridge, expected);
}

#[test]
fn z_axis_ridge_picks_east_west_facing() {
    let voxels = gable_voxels(7, 11, 4);
    let low = voxels.iter().find(|v| v.pos == (0, 5, 0)).expect("(0,5,0)");
    assert_eq!(low.face, StairFace::LowSlope);
    assert_eq!(
        gable_block(Axis::Z, StairFace::LowSlope)
            .state(STAIR_BASE_ID)
            .properties
            .get("facing")
            .unwrap(),
        "east",
    );
    let high = voxels.iter().find(|v| v.pos == (6, 5, 0)).expect("(6,5,0)");
    assert_eq!(high.face, StairFace::HighSlope);
    assert_eq!(
        gable_block(Axis::Z, StairFace::HighSlope)
            .state(STAIR_BASE_ID)
            .properties
            .get("facing")
            .unwrap(),
        "west",
    );
}

#[test]
fn square_footprint_breaks_tie_to_x_axis_ridge() {
    let voxels = gable_voxels(9, 9, 4);
    let y5_positions: Vec<(u32, u32, u32)> = voxels
        .iter()
        .filter(|v| v.pos.1 == 5)
        .map(|v| v.pos)
        .collect();
    for (_, _, z) in &y5_positions {
        assert!(*z == 0 || *z == 8, "expected z=0|8, got z={z}");
    }
}

#[test]
fn parse_roof_kind_recognises_four_idents() {
    assert_eq!(RoofKind::from_ident("gable"), Some(RoofKind::Gable));
    assert_eq!(RoofKind::from_ident("shed"), Some(RoofKind::Shed));
    assert_eq!(RoofKind::from_ident("hip"), Some(RoofKind::Hip));
    assert_eq!(RoofKind::from_ident("flat"), Some(RoofKind::Flat));
    assert_eq!(RoofKind::from_ident("pyramid"), None);
    assert_eq!(RoofKind::from_ident(""), None);
}

#[test]
fn roof_kind_base_block_id_picks_stairs_or_planks() {
    assert_eq!(RoofKind::Gable.base_block_id(), STAIR_BASE_ID);
    assert_eq!(RoofKind::Shed.base_block_id(), STAIR_BASE_ID);
    assert_eq!(RoofKind::Hip.base_block_id(), STAIR_BASE_ID);
    assert_eq!(RoofKind::Flat.base_block_id(), FLAT_BASE_ID);
}

#[test]
fn shed_extra_height_equals_slope_span() {
    assert_eq!(shed_extra_height(7), 7);
    assert_eq!(shed_extra_height(1), 1);
    assert_eq!(shed_extra_height(0), 1);
}

#[test]
fn shed_voxels_climb_one_layer_per_step_toward_high_side() {
    let expected: Vec<(u32, u32, u32)> = (0..4)
        .flat_map(|layer| (0..5).map(move |x| (x, 5 + layer, layer)))
        .collect();
    assert_eq!(shed_voxels(5, 4, 4, WallSide::Front), expected);
}

#[test]
fn shed_voxels_left_high_runs_along_x() {
    let expected: Vec<(u32, u32, u32)> = (0..4)
        .flat_map(|layer| (0..5).map(move |z| (3 - layer, 4 + layer, z)))
        .collect();
    assert_eq!(shed_voxels(4, 5, 3, WallSide::Left), expected);
}

#[test]
fn a_shed_is_one_stair_facing_its_high_side() {
    let states = [
        WallSide::Front,
        WallSide::Back,
        WallSide::Left,
        WallSide::Right,
    ]
    .map(|side| facing_half_shape(&shed_block(side).state(STAIR_BASE_ID)));
    assert_eq!(
        states,
        ["south", "north", "west", "east"].map(|facing| format!("{facing} bottom straight")),
    );
}

#[test]
fn hip_extra_height_matches_gable_short_span_formula() {
    assert_eq!(hip_extra_height(11, 9), 5); // ceil(9/2)
    assert_eq!(hip_extra_height(11, 11), 6);
    assert_eq!(hip_extra_height(5, 5), 3);
}

/// The top layer's `(x, z)` cells and faces, in emission order.
fn hip_ridge(roof_w: u32, roof_h: u32, wall_top: u32) -> Vec<((u32, u32), HipFace)> {
    let ridge_y = wall_top + hip_extra_height(roof_w, roof_h);
    hip_voxels(roof_w, roof_h, wall_top)
        .into_iter()
        .filter(|v| v.pos.1 == ridge_y)
        .map(|v| ((v.pos.0, v.pos.2), v.face))
        .collect()
}

fn facing_half_shape(state: &BlockState) -> String {
    ["facing", "half", "shape"]
        .map(|name| state.properties[name].as_str())
        .join(" ")
}

#[test]
fn a_square_hip_meets_as_an_x_ridge() {
    assert_eq!(hip_ridge(5, 5, 4), [((2, 2), HipFace::SlopeNorth)]);
    assert_eq!(
        hip_ridge(4, 4, 3),
        [
            ((1, 1), HipFace::SlopeNorth),
            ((1, 2), HipFace::SlopeSouth),
            ((2, 1), HipFace::SlopeNorth),
            ((2, 2), HipFace::SlopeSouth),
        ],
    );
}

#[test]
fn an_even_short_span_hip_meets_in_two_rows_facing_the_ridge() {
    let x_ridge: Vec<((u32, u32), HipFace)> = (1..=6)
        .flat_map(|x| [((x, 1), HipFace::SlopeNorth), ((x, 2), HipFace::SlopeSouth)])
        .collect();
    assert_eq!(hip_ridge(8, 4, 4), x_ridge);
    let z_ridge: Vec<((u32, u32), HipFace)> = (1..=6)
        .flat_map(|z| [((1, z), HipFace::SlopeWest), ((2, z), HipFace::SlopeEast)])
        .collect();
    assert_eq!(hip_ridge(4, 8, 4), z_ridge);
}

#[test]
fn an_odd_short_span_hip_meets_in_one_low_slope_row() {
    let x_ridge: Vec<((u32, u32), HipFace)> =
        (2..=6).map(|x| ((x, 2), HipFace::SlopeNorth)).collect();
    assert_eq!(hip_ridge(9, 5, 4), x_ridge);
    let z_ridge: Vec<((u32, u32), HipFace)> =
        (2..=6).map(|z| ((2, z), HipFace::SlopeWest)).collect();
    assert_eq!(hip_ridge(5, 9, 4), z_ridge);
}

#[test]
fn hip_layer_zero_has_four_corners_and_four_edge_rows() {
    let voxels = hip_voxels(9, 5, 4);
    let l0: Vec<&HipVoxel> = voxels.iter().filter(|v| v.pos.1 == 5).collect();
    assert_eq!(l0.len(), 2 * 9 + 2 * 5 - 4);
    assert!(
        l0.iter()
            .any(|v| v.pos == (0, 5, 0) && v.face == HipFace::CornerNorthWest)
    );
    assert!(
        l0.iter()
            .any(|v| v.pos == (8, 5, 0) && v.face == HipFace::CornerNorthEast)
    );
    assert!(
        l0.iter()
            .any(|v| v.pos == (0, 5, 4) && v.face == HipFace::CornerSouthWest)
    );
    assert!(
        l0.iter()
            .any(|v| v.pos == (8, 5, 4) && v.face == HipFace::CornerSouthEast)
    );
}

#[test]
fn hip_stairs_face_the_ridge_and_turn_at_the_corners() {
    let states = [
        HipFace::SlopeNorth,
        HipFace::SlopeSouth,
        HipFace::SlopeWest,
        HipFace::SlopeEast,
        HipFace::CornerNorthWest,
        HipFace::CornerNorthEast,
        HipFace::CornerSouthWest,
        HipFace::CornerSouthEast,
    ]
    .map(|face| facing_half_shape(&hip_block(face).state(STAIR_BASE_ID)));
    assert_eq!(
        states,
        [
            "south bottom straight",
            "north bottom straight",
            "east bottom straight",
            "west bottom straight",
            "south bottom outer_left",
            "south bottom outer_right",
            "north bottom outer_right",
            "north bottom outer_left",
        ],
    );
}

#[test]
fn flat_extra_height_is_one() {
    assert_eq!(flat_extra_height(), 1);
}

#[test]
fn flat_voxels_cover_full_inflated_bbox_at_single_layer() {
    let voxels = flat_voxels(11, 9, 4);
    assert_eq!(voxels.len(), 11 * 9);
    for (x, y, z) in &voxels {
        assert_eq!(*y, 5, "flat layer sits at wall_top + 1");
        assert!(*x < 11 && *z < 9);
    }
}

#[test]
fn the_stair_family_is_keyed_off_the_identifier_path() {
    for id in [
        "minecraft:oak_stairs",
        "minecraft:dark_oak_stairs",
        "oak_stairs",
        "create:brass_stairs",
    ] {
        assert!(is_stair(id), "`{id}` is a stair");
    }
    for id in [
        "minecraft:cobblestone",
        "minecraft:stairs",
        "mystairs",
        "minecraft:oak_stairs_slab",
        "weird_stairs:cobblestone",
        "create:cogwheel",
        "",
    ] {
        assert!(!is_stair(id), "`{id}` is not a stair");
    }
}

#[test]
fn only_the_kinds_that_attach_states_require_a_stair() {
    for kind in [RoofKind::Gable, RoofKind::Shed, RoofKind::Hip] {
        assert!(kind.paints_stairs(), "{kind:?}");
        assert!(
            is_stair(kind.base_block_id()),
            "{kind:?}: its own fallback must pass the check it imposes",
        );
    }
    assert!(
        !RoofKind::Flat.paints_stairs(),
        "a flat deck attaches no states, so every block is as valid as another",
    );
}

#[test]
fn flat_block_state_is_spruce_planks() {
    let bs = RoofBlock::Full.state(RoofKind::Flat.base_block_id());
    assert_eq!(bs.id, FLAT_BASE_ID);
    assert!(bs.properties.is_empty());
}

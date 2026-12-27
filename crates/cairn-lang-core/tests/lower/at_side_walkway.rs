//! `at-side-walkway.crn`'s `at=right` and `at=left` doors anchor one straight walkway at z=2.

use cairn_lang_core::block_array::{BlockArrayIr, Footprint, PaletteIndex};

use crate::common::{lowered_with_resolver_diagnostics, read_example};

fn lower_at_side_walkway() -> BlockArrayIr {
    lowered_with_resolver_diagnostics(&read_example("at-side-walkway.crn"))
}

const WALKWAY_KEY: &str = "walkway::duo::west.east_corner__east.west_corner";

#[test]
fn at_side_walkway_pins_endpoint_anchors_at_wall_corners() {
    // Ports at (7, 0, 2) and (15, 0, 2); `at=center` on either end would move dx off 9.
    let out = lower_at_side_walkway();
    let walkway = out.walkways.get(WALKWAY_KEY).expect("walkway present");
    assert_eq!(walkway.site, "duo");
    assert_eq!(walkway.from.place, "west");
    assert_eq!(walkway.from.port, "east_corner");
    assert_eq!(walkway.to.place, "east");
    assert_eq!(walkway.to.port, "west_corner");
    assert_eq!(walkway.path_material, "minecraft:gravel");
    assert_eq!(
        walkway.origin,
        (7, 0, 2),
        "at-side-walkway origin pins the (min_x, _, min_z) corner of the bounding box",
    );
    assert_eq!(
        walkway.footprint,
        Footprint { x: 9, z: 1 },
        "at-side-walkway is a single x-axis leg between the two corner ports",
    );
}

#[test]
fn at_side_walkway_paints_nine_gravel_cells_along_the_leg() {
    // One 9-cell x-leg at z = 2; dropping the endpoints would leave 7, an off-by-one 8 or 10.
    let out = lower_at_side_walkway();
    let ba = out
        .structures
        .get(WALKWAY_KEY)
        .expect("walkway BlockArray present");
    let gravel_idx = ba
        .palette
        .entries
        .iter()
        .position(|s| s.id == "minecraft:gravel")
        .map(|p| PaletteIndex(u16::try_from(p).expect("palette index fits in u16")))
        .expect("walkway palette contains gravel");
    let gravel_count = ba.voxels.iter().filter(|i| **i == gravel_idx).count();
    assert_eq!(
        gravel_count, 9,
        "expected 9 gravel cells (one per x in 7..=15), got {gravel_count}",
    );
}

//! The ring a roof's `overhang=` adds on the base row stays as the world has it where no member
//! builds in it (`spec/compilation` "Level grouping and volume derivation").

use std::collections::HashSet;

use cairn_lang_core::block_array::{BlockArray, BlockArrayIr};
use cairn_lang_core::check::Severity;

use crate::common::{
    bin, blocks_where, findings, layer, lowered, only_structure, read_example, state_at,
};

/// The cells of `array` left as the world has them, as `(x, y, z)`.
fn left_cells(array: &BlockArray) -> Vec<(u32, u32, u32)> {
    blocks_where(array, |id| id == "minecraft:structure_void")
        .into_iter()
        .map(|(cell, _)| cell)
        .collect()
}

/// `source` lowered, which raises no error.
fn built(source: &str) -> BlockArrayIr {
    let out = lowered(source);
    let errors: Vec<_> = out
        .diagnostics
        .iter()
        .filter(|found| found.severity() == Severity::Error)
        .collect();
    assert!(errors.is_empty(), "{errors:#?}");
    out
}

#[test]
fn only_the_ring_s_base_row_is_left_and_the_footprint_and_the_rows_above_hold_air() {
    let out = built(&bin(""));
    let array = only_structure(&out);
    assert_eq!(
        layer(array, 0),
        [
            "_______", "_....._", "_....._", "_....._", "_....._", "_______",
        ],
    );
    assert_eq!(
        layer(array, 1),
        [
            ".......", ".#####.", ".#...#.", ".#...#.", ".#####.", ".......",
        ],
    );
}

#[test]
fn a_struct_whose_roof_has_no_overhang_leaves_no_cell() {
    let source = "theme t:\n  slot w -> @stone\n\nstruct s size=3x3\n  \
                  walls mat_slot=w height=2\n  roof kind=flat mat_slot=w\n";
    assert_eq!(left_cells(only_structure(&built(source))), []);
}

#[test]
fn a_block_or_an_entity_in_the_ring_keeps_its_cell() {
    let front = |array: &BlockArray| -> Vec<String> {
        (0..array.dims.x)
            .map(|x| state_at(array, x, 0, 5).id.clone())
            .collect()
    };
    let left = "minecraft:structure_void";
    for (member, held) in [
        (
            "pressure_plate id=p at=front.outside offset=1",
            "minecraft:oak_pressure_plate",
        ),
        (
            "villager id=v at=front.outside offset=1 y=0",
            "minecraft:air",
        ),
    ] {
        let out = built(&bin(member));
        assert_eq!(
            front(only_structure(&out)),
            [left, left, held, left, left, left, left],
            "{member}",
        );
    }
}

#[test]
fn a_strip_under_the_eaves_of_the_placements_it_joins_stands_in_cells_they_leave() {
    let source = read_example("village.crn");
    let out = lowered(&source);
    assert_eq!(findings(&source, &out), []);
    let mut under_eaves = HashSet::new();
    for (key, walkway) in &out.walkways {
        let strip = &out.structures[key.as_str()];
        for ((x, _, z), _) in blocks_where(strip, |id| id == "minecraft:gravel") {
            let world = |origin: i32, local: u32| origin + i32::try_from(local).expect("in range");
            let (wx, wz) = (world(walkway.origin.0, x), world(walkway.origin.2, z));
            for (key, placement) in &out.placements {
                let array = &out.structures[key];
                let inside = |at: i32, origin: i32, side: u32| {
                    u32::try_from(at - origin).ok().filter(|at| *at < side)
                };
                if let (Some(x), Some(z)) = (
                    inside(wx, placement.origin.0, array.dims.x),
                    inside(wz, placement.origin.2, array.dims.z),
                ) {
                    assert_eq!(
                        state_at(array, x, 0, z).id,
                        "minecraft:structure_void",
                        "{key} at ({x}, 0, {z})",
                    );
                    under_eaves.insert((wx, wz));
                }
            }
        }
    }
    assert_eq!(under_eaves.len(), 26);
}

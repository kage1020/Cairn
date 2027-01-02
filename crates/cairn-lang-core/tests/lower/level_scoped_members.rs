//! `level y=N` grouping does not change what its members mean: a painted member lowers as if
//! written in the body, and a deferred one as if never written.

use std::collections::BTreeSet;

use cairn_lang_core::DiagnosticCode;
use cairn_lang_core::block_array::{BlockArray, BlockArrayIr};

use crate::common::{blocks_where, codes, layer, lowered, notes, only_structure};

fn defer_reasons(ir: &BlockArrayIr) -> Vec<String> {
    ir.diagnostics.iter().map(|d| d.primary.clone()).collect()
}

/// What a roof left unbuilt for one over a higher storey draws.
const LOWER_ROOF: &str = "a `roof` over a lower storey is not yet supported";

/// What a floor with no cell left to lie in draws.
const FLOOR_TAKEN: &str =
    "none of this floor is laid: walls and the roof take every cell of its row";

/// A theme binding the members' slots, and a struct header wide enough for a roof ridge.
const PRELUDE: &str = "theme t:\n  \
                       slot wall -> @cobblestone\n  \
                       slot roof -> @spruce_stairs\n  \
                       slot deck -> @oak_planks\n  \
                       slot plate -> @stone_pressure_plate\n\n\
                       struct t size=9x7\n  \
                       walls mat_slot=wall height=3 to_roof=false\n";

fn source(body: &str) -> String {
    format!("{PRELUDE}{body}")
}

#[test]
fn a_roof_under_level_zero_builds_what_the_same_roof_in_the_body_builds() {
    let nested = lowered(&source(
        "\n  level id=l0 y=0\n    roof kind=gable mat_slot=roof overhang=1\n",
    ));
    let direct = lowered(&source("  roof kind=gable mat_slot=roof overhang=1\n"));

    // Dims, palette and every voxel: a volume of the right size can still be missing the roof.
    assert_eq!(only_structure(&nested), only_structure(&direct));
    assert_eq!(defer_reasons(&nested), Vec::<String>::new());
    // Guard: neither side may pass by building no roof at all.
    assert!(
        only_structure(&direct).dims.y > 4,
        "the direct roof must raise the volume above the wall top for this comparison to mean anything",
    );
}

#[test]
fn a_floor_under_level_zero_builds_what_the_same_floor_in_the_body_builds() {
    let nested = lowered(&source("\n  level id=l0 y=0\n    floor mat_slot=deck\n"));
    let direct = lowered(&source("  floor mat_slot=deck\n"));

    assert_eq!(only_structure(&nested), only_structure(&direct));
    assert_eq!(defer_reasons(&nested), Vec::<String>::new());
    assert!(
        only_structure(&direct)
            .palette
            .entries
            .iter()
            .any(|s| s.id == "minecraft:oak_planks"),
        "the direct floor must reach the palette for this comparison to mean anything",
    );
}

#[test]
fn a_deferred_roof_under_a_lower_level_does_not_inflate_the_volume() {
    let upper = "\n  level id=upper y=5\n    roof kind=flat mat_slot=roof\n";
    let with_roof = lowered(&source(&format!(
        "\n  level id=mid y=2\n    roof kind=gable mat_slot=roof overhang=1\n{upper}"
    )));
    let without = lowered(&source(upper));

    assert_eq!(only_structure(&with_roof), only_structure(&without));
    assert_eq!(defer_reasons(&with_roof), [LOWER_ROOF]);
}

#[test]
fn a_roof_under_the_highest_level_builds_what_the_same_roof_in_the_body_builds() {
    let walls = "level id=upper y=4\n    walls mat_slot=wall height=2 to_roof=false\n";
    let roof = "roof kind=gable mat_slot=roof overhang=1\n";
    let nested = lowered(&source(&format!("\n  {walls}    {roof}")));
    let direct = lowered(&source(&format!("  {roof}\n  {walls}")));

    assert_eq!(only_structure(&nested), only_structure(&direct));
    assert_eq!(defer_reasons(&nested), Vec::<String>::new());
    assert_eq!(only_structure(&nested).dims.y, 7 + 5);
}

/// The rows of `array` holding a plank, each with its [`layer`].
fn planked(array: &BlockArray) -> Vec<(u32, Vec<String>)> {
    let rows: BTreeSet<u32> = blocks_where(array, |id| id == "minecraft:oak_planks")
        .into_iter()
        .map(|((_, y, _), _)| y)
        .collect();
    rows.into_iter().map(|y| (y, layer(array, y))).collect()
}

#[test]
fn a_floor_under_a_raised_level_lies_on_the_levels_base_row_inside_the_walls() {
    let ir = lowered(&source("\n  level id=upper y=2\n    floor mat_slot=deck\n"));
    assert_eq!(defer_reasons(&ir), Vec::<String>::new());
    let array = only_structure(&ir);
    assert_eq!(array.dims.y, 4);
    assert_eq!(
        planked(array),
        [(
            2,
            [
                "#########",
                "#+++++++#",
                "#+++++++#",
                "#+++++++#",
                "#+++++++#",
                "#+++++++#",
                "#########",
            ]
            .map(str::to_owned)
            .to_vec(),
        )],
    );
}

#[test]
fn a_floor_between_two_storeys_of_walls_covers_the_footprint() {
    let ir = lowered(&source(
        "\n  level id=upper y=4\n    walls mat_slot=wall height=2\n    floor mat_slot=deck\n",
    ));
    assert_eq!(defer_reasons(&ir), Vec::<String>::new());
    assert_eq!(
        planked(only_structure(&ir)),
        [(4, vec!["+++++++++".to_owned(); 7])],
    );
}

#[test]
fn a_floor_over_every_wall_raises_the_volume_to_its_own_row() {
    let ir = lowered(&source("\n  level id=deck y=5\n    floor mat_slot=deck\n"));
    assert_eq!(defer_reasons(&ir), Vec::<String>::new());
    let array = only_structure(&ir);
    assert_eq!(array.dims.y, 6);
    assert_eq!(planked(array), [(5, vec!["+++++++++".to_owned(); 7])]);
}

#[test]
fn a_floor_the_walls_leave_no_cell_of_is_refused() {
    let ir =
        lowered(&source("\n  level id=upper y=2\n    floor mat_slot=deck\n").replace("9x7", "2x2"));
    assert_eq!(ir.diagnostics[0].code, DiagnosticCode::InvalidMember);
    assert_eq!(defer_reasons(&ir), [FLOOR_TAKEN]);
    assert_eq!(planked(only_structure(&ir)), []);
}

#[test]
fn a_floor_on_a_row_the_roof_takes_whole_is_refused() {
    for (kind, row) in [
        ("flat", 4),
        ("gable", 7),
        ("hip", 7),
        ("shed slope_to=back", 10),
    ] {
        let roof = format!("  roof kind={kind} mat_slot=roof\n");
        let bare = lowered(&source(&roof));
        let ir = lowered(&source(&format!(
            "{roof}\n  level id=top y={row}\n    floor mat_slot=deck\n"
        )));
        assert_eq!(defer_reasons(&bare), Vec::<String>::new(), "{kind}");
        assert_eq!(defer_reasons(&ir), [FLOOR_TAKEN], "{kind}");
        assert_eq!(only_structure(&ir), only_structure(&bare), "{kind}");
    }
}

#[test]
fn an_attic_floor_stops_at_the_slopes_of_the_roof_and_at_the_walls_carried_up_to_it() {
    let attic = "  roof kind=gable mat_slot=roof\n\n  level id=attic y=5\n    \
                 floor mat_slot=deck\n";
    let open = source(attic);
    let carried = open.replace("to_roof=false", "to_roof=true");
    for (src, gable_end) in [(open, "+++++++++"), (carried, "#+++++++#")] {
        let ir = lowered(&src);
        assert_eq!(defer_reasons(&ir), Vec::<String>::new());
        let eave = "sssssssss";
        assert_eq!(
            planked(only_structure(&ir)),
            [(
                5,
                [
                    ".........",
                    eave,
                    gable_end,
                    gable_end,
                    gable_end,
                    eave,
                    ".........",
                ]
                .map(str::to_owned)
                .to_vec(),
            )],
        );
    }
}

#[test]
fn a_roof_over_a_lower_storey_says_which_roof_is_built() {
    let low = "\n  level id=low y=1\n    roof kind=gable mat_slot=roof\n";
    let give_it_walls = "remove this one, lay it with a `fill`, or give its storey a footprint of \
                         its own with `level at=x,y,z size=WxH`";
    for (higher, built) in [
        ("  roof kind=flat mat_slot=roof\n", "the `roof` in the body"),
        (
            "  level id=up y=3\n    roof kind=flat mat_slot=roof\n",
            "the `roof` under `level y=3`",
        ),
    ] {
        let ir = lowered(&source(&format!("{higher}{low}")));
        let found: Vec<(&str, Vec<&str>)> = ir
            .diagnostics
            .iter()
            .map(|d| (d.primary.as_str(), notes(d)))
            .collect();
        let note = format!(
            "a `roof` seats on the tallest walls of its footprint, and this one has {built}; \
             {give_it_walls}"
        );
        assert_eq!(found, [(LOWER_ROOF, vec![note.as_str()])]);
    }
}

#[test]
fn a_raised_level_still_paints_the_roles_that_have_a_lowering_at_an_offset() {
    // `themed-tower.crn` puts walls, a window and an eave stair under `level y=5`.
    let ir = lowered(&source(
        "  roof kind=gable mat_slot=roof overhang=1\n\n  \
         level id=upper y=4\n    \
         walls mat_slot=wall height=2 to_roof=false\n    \
         window side=front y=1 offset=2 size=2x2 mat_slot=deck\n    \
         stair kind=stairs mat_slot=roof side=back half=top facing=out\n",
    ));
    let ba = only_structure(&ir);

    assert_eq!(defer_reasons(&ir), Vec::<String>::new());
    // The upper walls raise the wall top from 3 to 4+2=6, and the roof sits on that.
    assert!(
        ba.dims.y > 7,
        "level-scoped walls must reach the dim math, got dims.y={}",
        ba.dims.y,
    );
    let ids: Vec<&str> = ba.palette.entries.iter().map(|s| s.id.as_str()).collect();
    assert!(
        ids.contains(&"minecraft:oak_planks"),
        "the level-scoped window must paint, palette was {ids:?}",
    );
}

#[test]
fn dropping_one_member_of_a_raised_level_keeps_its_siblings() {
    let roof = "  roof kind=flat mat_slot=roof\n";
    let walls = "walls id=upper_shell mat_slot=wall height=2\n";
    let mixed = lowered(&source(&format!(
        "{roof}\n  level id=upper y=4\n    \
         roof kind=gable mat_slot=roof overhang=1\n    {walls}",
    )));
    let siblings_only = lowered(&source(&format!(
        "{roof}\n  level id=upper y=4\n    {walls}"
    )));

    assert_eq!(only_structure(&mixed), only_structure(&siblings_only));
    assert_eq!(defer_reasons(&mixed), [LOWER_ROOF]);
    assert_eq!(only_structure(&mixed).dims.y, 8);
}

#[test]
fn a_level_scoped_roofs_overhang_is_validated_exactly_once() {
    // The roof is drawn flush with the wall line, so the finding is for the ignored argument.
    let ir = lowered(&source(
        "\n  level id=l0 y=0\n    roof kind=gable mat_slot=roof overhang=nope\n",
    ));

    assert_eq!(
        ir.diagnostics
            .iter()
            .map(|d| (d.code.as_str(), d.primary.as_str()))
            .collect::<Vec<_>>(),
        vec![(
            "W_IGNORED_ARGUMENT",
            "`overhang=` must be a non-negative integer that fits in u32, not identifier `nope`; \
             the value was ignored",
        )],
    );
}

#[test]
fn a_malformed_overhang_on_a_dropped_roof_is_not_read_at_all() {
    // `spec/lint` "Error vs warning" names this exception to reporting unreadable values.
    let ir = lowered(&source(
        "  roof kind=flat mat_slot=roof\n\n  \
         level id=upper y=5\n    roof kind=gable mat_slot=roof overhang=nope\n",
    ));

    assert_eq!(defer_reasons(&ir), [LOWER_ROOF]);
}

#[test]
fn a_pressure_plate_under_a_raised_level_lands_at_that_level() {
    let raised = lowered(&source(
        "  roof kind=gable mat_slot=roof overhang=1\n\n  \
         level id=upper y=3\n    pressure_plate at=inside.front offset=1 mat_slot=plate\n",
    ));
    let ground = lowered(&source(
        "  roof kind=gable mat_slot=roof overhang=1\n  \
         pressure_plate at=inside.front offset=1 y=3 mat_slot=plate\n",
    ));

    assert_eq!(defer_reasons(&raised), Vec::<String>::new());
    assert_eq!(only_structure(&raised), only_structure(&ground));
    assert!(
        only_structure(&raised)
            .palette
            .entries
            .iter()
            .any(|s| s.id == "minecraft:stone_pressure_plate"),
        "the plate must paint for this comparison to mean anything",
    );
}

#[test]
fn findings_are_reported_in_source_order_not_pass_order() {
    let ir = lowered(&source(
        "  roof kind=bogus mat_slot=roof\n\n  \
         level id=upper y=5\n    roof kind=gable mat_slot=roof\n",
    ));

    assert_eq!(
        defer_reasons(&ir),
        vec![
            "unknown roof `kind=bogus` (expected one of gable, shed, hip, flat)".to_owned(),
            LOWER_ROOF.to_owned(),
        ],
    );
}

#[test]
fn a_placed_def_flattens_its_levels_the_way_a_struct_does() {
    let src = concat!(
        "theme t:\n",
        "  slot wall -> @cobblestone\n",
        "  slot roof -> @spruce_stairs\n",
        "\n",
        "def hut size=9x7:\n",
        "  walls mat_slot=wall height=3\n",
        "\n",
        "  level id=l0 y=0\n",
        "    roof kind=gable mat_slot=roof overhang=1\n",
        "\n",
        "site s:\n",
        "  place id=home use=hut theme=t at=origin\n",
    );
    let ir = lowered(src);
    let ba = ir
        .structures
        .get("site::s::home")
        .expect("place lowered under site::s::home");
    let placement = ir.placements.get("site::s::home").expect("placement");

    assert_eq!(ba.dims.x, 11);
    assert_eq!(ba.dims.z, 9);
    assert!(ba.dims.y > 4, "the roof must raise the volume");
    assert_eq!(
        placement.dims, ba.dims,
        "the placement record must carry the dims the voxels were built into",
    );
}

#[test]
fn a_level_with_members_and_no_offset_is_refused_once_by_check_and_not_again_by_lowering() {
    for level in ["level id=up", "level id=up y=top"] {
        let src = source(&format!("  {level}\n    walls mat_slot=wall height=2\n"));
        assert_eq!(codes(&src), ["E_UNSUPPORTED_NESTING"], "{src}");
        assert_eq!(lowered(&src).diagnostics, [], "{src}");
    }
}

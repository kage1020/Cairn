use cairn_lang_core::voxel_diff::{Cause, MemberRef, Metrics};

use crate::common::read_example;
use crate::{THEME, hut, region_lines, report, units};

#[test]
fn the_patch_sets_back_the_numbers_a_lift_got_wrong() {
    let structure = read_example("cottage.crn");
    let lift = structure
        .replace("height=4", "height=3")
        .replace("offset=2", "offset=1");
    let report = report(&units(&structure), &lift);
    let patch = report.patch.expect("a patch");
    assert_eq!(
        patch.edits,
        [
            "edit walls[0] set height=4",
            "edit window@front[0] set offset=2"
        ]
    );
    assert_eq!(
        patch.metrics,
        Metrics {
            block_iou: 1.0,
            state_accuracy: 1.0,
            residual_ratio: 0.0,
        }
    );
    let placed: Vec<_> = report.regions.iter().map(|r| r.patch.as_deref()).collect();
    assert_eq!(
        placed,
        [
            None,
            None,
            Some("edit walls[0] set height=4"),
            Some("edit window@front[0] set offset=2"),
            None,
            None,
            None,
        ]
    );
}

#[test]
fn a_member_with_an_id_is_patched_through_its_selector() {
    let structure = hut("");
    let lift = structure.replace(
        "walls mat_slot=wall height=3",
        "walls id=w mat_slot=wall height=2",
    );
    let report = report(&units(&structure), &lift);
    assert_eq!(
        report.patch.as_ref().expect("a patch").edits,
        ["edit walls[id=w] set height=3"]
    );
    assert_eq!(
        region_lines(&report),
        [
            "missing s (0,3,0)..(4,3,4): 16 cells of minecraft:cobblestone → likely `walls[id=w]` \
          `height=2` too small"
        ]
    );
}

#[test]
fn a_raw_member_of_the_wrong_block_is_patched_to_the_structures() {
    let structure =
        format!("{THEME}struct s size=3x3\n  raw_fill mat=minecraft:stone from=0,0,0 to=2,0,2\n");
    let lift = structure.replace("minecraft:stone", "minecraft:granite");
    let report = report(&units(&structure), &lift);
    assert_eq!(
        report.patch.expect("a patch").edits,
        ["edit raw_fill[0] set mat=minecraft:stone"]
    );
}

#[test]
fn a_raw_box_is_grown_over_the_cells_it_stops_short_of() {
    let structure =
        format!("{THEME}struct s size=5x5\n  raw_fill mat=minecraft:stone from=0,0,0 to=4,0,4\n");
    let lift = structure.replace("to=4,0,4", "to=4,0,2");
    let report = report(&units(&structure), &lift);
    assert_eq!(
        report.patch.expect("a patch").edits,
        ["edit raw_fill[0] set from=0,0,0 to=4,0,4"]
    );
}

#[test]
fn no_patch_is_offered_when_no_candidate_lowers_the_cells_that_differ() {
    let structure = hut("");
    let lift = structure.replace("slot wall  -> @cobblestone", "slot wall  -> @stone");
    let report = report(&units(&structure), &lift);
    assert_eq!(report.patch, None);
    assert!(!report.converged);
}

#[test]
fn a_patch_holds_at_most_three_lines() {
    let structure = format!(
        "{THEME}struct s size=9x9\n  floor mat_slot=floor\n  walls mat_slot=wall height=3\n  \
         raw_fill mat=minecraft:stone from=1,1,1 to=1,2,1\n  \
         raw_fill mat=minecraft:stone from=7,1,1 to=7,2,1\n  \
         raw_fill mat=minecraft:stone from=1,1,7 to=1,2,7\n  \
         raw_fill mat=minecraft:stone from=7,1,7 to=7,2,7\n"
    );
    let lift = structure.replace(",2,", ",1,");
    let report = report(&units(&structure), &lift);
    assert_eq!(
        report.patch.expect("a patch").edits,
        [
            "edit raw_fill[0] set from=1,1,1 to=1,2,1",
            "edit raw_fill[1] set from=7,1,1 to=7,2,1",
            "edit raw_fill[2] set from=1,1,7 to=1,2,7",
        ]
    );
}

#[test]
fn a_box_under_a_level_is_grown_as_its_line_measures_it() {
    let structure = format!(
        "{THEME}struct s size=5x5\n  walls mat_slot=wall height=7\n  level y=1\n    \
         raw_fill mat=minecraft:stone from=1,0,1 to=3,5,3\n"
    );
    let lift = structure.replace("to=3,5,3", "to=3,5,2");
    let report = report(&units(&structure), &lift);
    assert_eq!(
        region_lines(&report),
        [
            "missing s (1,1,3)..(3,6,3): 18 cells of minecraft:stone → likely \
             `level[0].raw_fill[0]` `from=1,0,1 to=3,5,2` where `from=1,0,1 to=3,5,3` builds it"
        ]
    );
    assert_eq!(report.patch.expect("a patch").counts.differing(), 0);
}

#[test]
fn a_box_of_a_def_placed_away_from_the_sites_corner_is_grown_in_the_def() {
    let lift = format!(
        "{THEME}def shed size=3x3:\n  raw_block mat=minecraft:oak_planks at=1,0,1\n\n\
         def hut size=5x5:\n  raw_fill id=slab mat=minecraft:stone from=0,0,0 to=4,0,2\n\n\
         site v:\n  place id=a use=shed theme=t at=origin\n  \
         place id=b use=hut theme=t east_of=a gap=4\n"
    );
    let structure = format!(
        "{THEME}struct v size=12x5\n  raw_block mat=minecraft:oak_planks at=1,0,1\n  \
         raw_fill mat=minecraft:stone from=7,0,0 to=11,0,4\n"
    );
    let report = report(&units(&structure), &lift);
    assert_eq!(
        region_lines(&report),
        [
            "missing v (7,0,3)..(11,0,4): 10 cells of minecraft:stone → likely `raw_fill[id=slab]` \
             `from=0,0,0 to=4,0,2` where `from=0,0,0 to=4,0,4` builds it"
        ]
    );
    assert_eq!(report.patch.expect("a patch").counts.differing(), 0);
}

#[test]
fn a_raw_box_is_cut_back_from_the_cells_it_overruns() {
    let structure =
        format!("{THEME}struct s size=5x5\n  raw_fill mat=minecraft:stone from=0,0,0 to=4,0,2\n");
    let lift = structure.replace("to=4,0,2", "to=4,0,4");
    let report = report(&units(&structure), &lift);
    assert_eq!(
        region_lines(&report),
        [
            "extra s (0,0,3)..(4,0,4): 10 cells of minecraft:stone → likely `raw_fill[0]` \
             `from=0,0,0 to=4,0,4` where `from=0,0,0 to=4,0,2` builds it"
        ]
    );
    assert_eq!(
        report.patch.expect("a patch").edits,
        ["edit raw_fill[0] set from=0,0,0 to=4,0,2"]
    );
}

#[test]
fn a_number_too_large_is_set_back_down() {
    let structure = hut("");
    let lift = structure.replace("height=3", "height=4");
    let report = report(&units(&structure), &lift);
    assert_eq!(
        region_lines(&report),
        [
            "extra s (0,4,0)..(4,4,4): 16 cells of minecraft:cobblestone → likely `walls[0]` \
             `height=4` too large"
        ]
    );
    assert_eq!(
        report.patch.expect("a patch").edits,
        ["edit walls[0] set height=3"]
    );
}

#[test]
fn a_member_of_the_wrong_slot_is_moved_to_the_slot_that_builds_the_structures_block() {
    let lift = hut("  window id=w side=front y=1 offset=1 size=1x1 mat_slot=glass\n");
    let report = report(&units(&hut("")), &lift);
    assert_eq!(
        region_lines(&report),
        [
            "replaced s (1,1,4)..(1,1,4): 1 cell of minecraft:cobblestone built as \
             minecraft:glass_pane → likely `window[id=w]` `mat_slot=glass` where `mat_slot=wall` \
             builds it"
        ]
    );
    assert_eq!(
        report.patch.expect("a patch").edits,
        ["edit window[id=w] set mat_slot=wall"]
    );
}

#[test]
fn a_state_argument_is_set_to_the_structures_value() {
    let structure = hut("  door side=front at=center hinge=left\n");
    let lift = structure.replace("hinge=left", "hinge=right");
    let report = report(&units(&structure), &lift);
    assert_eq!(
        region_lines(&report),
        [
            "state s (2,1,4)..(2,2,4): 2 cells of minecraft:oak_door (hinge=left built as right) \
             → likely `door@front[0]` `hinge=right` where `hinge=left` builds it"
        ]
    );
    assert_eq!(
        report.patch.expect("a patch").edits,
        ["edit door@front[0] set hinge=left"]
    );
}

#[test]
fn a_number_at_the_top_of_its_range_is_tried_without_overflowing() {
    let lift = hut("  roof kind=flat mat_slot=roof overhang=9223372036854775807\n");
    let report = report(&units(&hut("")), &lift);
    assert_eq!(
        region_lines(&report),
        [
            "extra s (0,4,0)..(4,4,4): 25 cells of minecraft:spruce_stairs → built by `roof[0]` \
             (line 10)"
        ]
    );
    assert_eq!(report.patch, None);
}

/// [`THEME`] and an 11x7 struct `s` of a floor, 4-high walls and a front row of four windows.
fn windowed() -> String {
    format!(
        "{THEME}struct s size=11x7\n  floor mat_slot=floor\n  walls mat_slot=wall height=4\n  \
         window id=w side=front mat_slot=glass repeat=4 y=1 size=1x2 step=2\n"
    )
}

#[test]
fn a_window_row_short_of_the_structures_is_patched_where_the_walls_fill_its_cells() {
    let structure = windowed();
    let lift = structure.replace("repeat=4", "repeat=3");
    let report = report(&units(&structure), &lift);
    assert_eq!(
        region_lines(&report),
        [
            "replaced s (6,1,6)..(6,2,6): 2 cells of minecraft:glass_pane built as \
             minecraft:cobblestone → likely `window[id=w]` `repeat=3` too small"
        ]
    );
    assert_eq!(
        report.patch.expect("a patch").edits,
        ["edit window[id=w] set repeat=4"]
    );
}

#[test]
fn a_window_row_is_patched_after_the_walls_its_region_names() {
    let structure = windowed();
    let lift = structure
        .replace("repeat=4", "repeat=3")
        .replace("height=4", "height=3");
    let report = report(&units(&structure), &lift);
    let patch = report.patch.expect("a patch");
    assert_eq!(
        patch.edits,
        [
            "edit walls[0] set height=4",
            "edit window[id=w] set repeat=4"
        ]
    );
    assert_eq!(patch.counts.differing(), 0);
}

#[test]
fn the_nearest_member_building_a_block_is_tried_beyond_the_reach_of_short_of() {
    let structure = format!(
        "{THEME}struct s size=9x1\n  \
         column id=c mat_slot=wall at=0,0,0 height=1 repeat=3 step=4,0,0\n"
    );
    let lift = structure.replace("repeat=3", "repeat=2");
    let report = report(&units(&structure), &lift);
    let causes: Vec<_> = report.regions.iter().map(|r| r.cause.clone()).collect();
    assert_eq!(causes, [Cause::NoMember]);
    assert_eq!(
        region_lines(&report),
        [
            "missing s (8,0,0)..(8,0,0): 1 cell of minecraft:cobblestone → likely `column[id=c]` \
             `repeat=2` too small"
        ]
    );
    assert_eq!(
        report.patch.expect("a patch").edits,
        ["edit column[id=c] set repeat=3"]
    );
}

#[test]
fn the_nearest_member_of_a_replaced_region_is_tried_as_though_the_region_were_missing() {
    let structure = format!(
        "{THEME}struct s size=5x1\n  floor mat_slot=floor\n  \
         raw_fill id=n mat=minecraft:stone from=0,0,0 to=4,0,0\n"
    );
    let lift = structure.replace("to=4,0,0", "to=2,0,0");
    let report = report(&units(&structure), &lift);
    let causes: Vec<_> = report.regions.iter().map(|r| r.cause.clone()).collect();
    assert_eq!(
        causes,
        [Cause::BuiltBy {
            member: MemberRef {
                keyword: "floor".into(),
                id: None,
                address: Some("floor[0]".into()),
                line: 8,
            }
        }]
    );
    assert_eq!(
        region_lines(&report),
        [
            "replaced s (3,0,0)..(4,0,0): 2 cells of minecraft:stone built as minecraft:oak_planks \
             → likely `raw_fill[id=n]` `from=0,0,0 to=2,0,0` where `from=0,0,0 to=4,0,0` builds it"
        ]
    );
    assert_eq!(
        report.patch.expect("a patch").edits,
        ["edit raw_fill[id=n] set from=0,0,0 to=4,0,0"]
    );
}

#[test]
fn of_a_named_and_a_nearest_candidate_leaving_as_few_cells_the_named_members_is_kept() {
    let structure =
        format!("{THEME}struct s size=5x1\n  raw_fill mat=minecraft:stone from=0,0,0 to=4,0,0\n");
    let lift = format!(
        "{THEME}struct s size=5x1\n  raw_fill id=g mat=minecraft:granite from=3,0,0 to=4,0,0\n  \
         raw_fill id=n mat=minecraft:stone from=0,0,0 to=2,0,0\n"
    );
    let report = report(&units(&structure), &lift);
    let patch = report.patch.expect("a patch");
    assert_eq!(patch.edits, ["edit raw_fill[id=g] set mat=minecraft:stone"]);
    assert_eq!(patch.counts.differing(), 0);
}

#[test]
fn a_member_tried_as_one_regions_nearest_is_still_tried_where_a_later_region_names_it() {
    let structure = format!(
        "{THEME}struct s size=10x1\n  raw_fill mat=minecraft:stone from=0,0,0 to=2,0,0\n  \
         raw_fill mat=minecraft:stone from=6,0,0 to=9,0,0\n"
    );
    let lift = format!(
        "{THEME}struct s size=10x1\n  raw_fill id=n mat=minecraft:stone from=0,0,0 to=4,0,0\n  \
         raw_fill id=g mat=minecraft:granite from=6,0,0 to=9,0,0\n"
    );
    let report = report(&units(&structure), &lift);
    let patch = report.patch.expect("a patch");
    assert_eq!(
        patch.edits,
        [
            "edit raw_fill[id=g] set mat=minecraft:stone",
            "edit raw_fill[id=n] set from=0,0,0 to=2,0,0"
        ]
    );
    assert_eq!(patch.counts.differing(), 0);
}

#[test]
fn a_member_a_region_names_is_still_tried_as_a_later_regions_nearest() {
    let structure = format!(
        "{THEME}struct s size=10x3\n  raw_fill mat=minecraft:stone from=1,0,0 to=5,0,0\n  \
         raw_fill mat=minecraft:stone from=6,0,1 to=8,0,1\n"
    );
    let lift = format!(
        "{THEME}struct s size=10x3\n  \
         column mat_slot=floor at=1,0,0 height=1 repeat=2 step=1,0,0\n  \
         raw_fill id=w mat=minecraft:stone from=3,0,0 to=5,0,0\n"
    );
    let report = report(&units(&structure), &lift);
    assert_eq!(
        report.patch.expect("a patch").edits,
        ["edit raw_fill[id=w] set from=1,0,0 to=5,0,0"]
    );
}

#[test]
fn a_region_whose_cause_and_nearest_are_a_member_an_earlier_region_named_is_passed_over() {
    let structure = format!(
        "{THEME}struct s size=9x3\n  walls mat_slot=wall height=2\n  \
         column id=c mat_slot=floor at=1,0,1 height=1 repeat=3 step=2,0,0\n"
    );
    let lift = structure
        .replace("height=1", "height=2")
        .replace("repeat=3", "repeat=2");
    let report = report(&units(&structure), &lift);
    assert_eq!(
        region_lines(&report),
        [
            "extra s (1,1,1)..(3,1,1): 2 cells of minecraft:oak_planks → likely `column[id=c]` \
             `height=2` too large",
            "missing s (5,0,1)..(5,0,1): 1 cell of minecraft:oak_planks → likely `column[id=c]` \
             (line 9) stops short of it",
        ]
    );
    let patch = report.patch.expect("a patch");
    assert_eq!(patch.edits, ["edit column[id=c] set height=1"]);
    assert_eq!(patch.counts.differing(), 1);
}

#[test]
fn a_member_tried_as_one_regions_nearest_is_not_tried_as_a_later_regions_nearest() {
    let structure = format!(
        "{THEME}struct s size=5x5\n  walls mat_slot=wall height=3\n  \
         column id=c mat_slot=floor at=0,0,0 height=3 repeat=2 step=4,0,0\n"
    );
    let lift = structure.replace("height=3 repeat=2", "height=1 repeat=1");
    let report = report(&units(&structure), &lift);
    assert_eq!(
        region_lines(&report),
        [
            "replaced s (0,1,0)..(0,2,0): 2 cells of minecraft:oak_planks built as \
             minecraft:cobblestone → likely `column[id=c]` `height=1` too small",
            "replaced s (4,1,0)..(4,2,0): 2 cells of minecraft:oak_planks built as \
             minecraft:cobblestone → built by `walls[0]` (line 8)",
            "missing s (4,0,0)..(4,0,0): 1 cell of minecraft:oak_planks → no member builds it",
        ]
    );
    let patch = report.patch.expect("a patch");
    assert_eq!(patch.edits, ["edit column[id=c] set height=3"]);
    assert_eq!(patch.counts.differing(), 3);
}

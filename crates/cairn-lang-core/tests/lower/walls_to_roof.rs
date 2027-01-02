//! `walls` carry each column of their ring up to the roof over it unless they say `to_roof=false`,
//! and the rows gained change nothing else the walls are: `spec/compilation` "Gable roof voxel
//! rules".

use std::collections::{BTreeSet, VecDeque};

use cairn_lang_core::DiagnosticCode;
use cairn_lang_core::block_array::{Bbox, BlockArray, BlockArrayIr, BlockState};

use crate::common::{findings, lowered, notes, only_structure, same_build, state_at};

const THEME: &str = "theme t:\n  \
                     slot floor -> @oak_planks\n  \
                     slot wall  -> @cobblestone\n  \
                     slot post  -> @oak_log\n  \
                     slot roof  -> @spruce_stairs\n  \
                     slot deck  -> @spruce_planks\n  \
                     slot glass -> @glass\n\n";

/// `body` under `struct s size=SIZE`, lowered.
fn built(size: &str, body: &str) -> BlockArrayIr {
    lowered(&format!("{THEME}struct s size={size}\n{body}"))
}

/// A floor, `walls height=3` with `walls` after it, and a roof written as `roof`.
fn shell(walls: &str, roof: &str) -> String {
    let slot = if roof.contains("kind=flat") {
        "deck"
    } else {
        "roof"
    };
    format!(
        "  floor mat_slot=floor\n  \
         walls mat_slot=wall height=3{walls}\n  \
         roof  {roof} mat_slot={slot}\n"
    )
}

/// The shell of `size` under `roof`, with no `to_roof=` and with `to_roof=false`, each lowered with
/// no finding.
fn pair(size: &str, roof: &str) -> (BlockArrayIr, BlockArrayIr) {
    let with = built(size, &shell("", roof));
    let without = built(size, &shell(" to_roof=false", roof));
    for ir in [&with, &without] {
        assert_eq!(summary(ir), Vec::new(), "size={size} roof `{roof}`");
    }
    (with, without)
}

/// Each finding of `ir` as its code and primary, in report order.
fn summary(ir: &BlockArrayIr) -> Vec<(DiagnosticCode, &str)> {
    ir.diagnostics
        .iter()
        .map(|d| (d.code, d.primary.as_str()))
        .collect()
}

/// Each cell `with` and `without` build differently, with the block `with` holds there, in
/// `(x, y, z)` order.
fn gained(with: &BlockArrayIr, without: &BlockArrayIr) -> Vec<((u32, u32, u32), String)> {
    let (with, without) = (only_structure(with), only_structure(without));
    assert_eq!(with.dims, without.dims);
    let mut cells = Vec::new();
    for x in 0..with.dims.x {
        for y in 0..with.dims.y {
            for z in 0..with.dims.z {
                let state = state_at(with, x, y, z);
                if state != state_at(without, x, y, z) {
                    cells.push(((x, y, z), state.id.clone()));
                }
            }
        }
    }
    cells
}

/// `cells`, each of cobblestone, in `(x, y, z)` order.
fn cobblestone(cells: impl IntoIterator<Item = (u32, u32, u32)>) -> Vec<((u32, u32, u32), String)> {
    let cells: BTreeSet<_> = cells.into_iter().collect();
    cells
        .into_iter()
        .map(|cell| (cell, "minecraft:cobblestone".to_owned()))
        .collect()
}

/// Whether the half block of `state` at `(east, up, south)` of its cell is filled, each `true` for
/// the high half of its axis.
fn fills(state: &BlockState, (east, up, south): (bool, bool, bool)) -> bool {
    let id = state.id.trim_start_matches("minecraft:");
    if id == "air" {
        return false;
    }
    if !id.ends_with("_stairs") {
        return true;
    }
    let property = |name: &str| state.properties[name].as_str();
    if up == (property("half") == "top") {
        return true;
    }
    // Ahead is the side the stair faces, and left the side a quarter turn against the clock.
    let (ahead, left) = match property("facing") {
        "south" => (south, east),
        "north" => (!south, !east),
        "east" => (east, !south),
        "west" => (!east, south),
        other => panic!("facing={other}"),
    };
    match property("shape") {
        "straight" => ahead,
        "outer_left" => ahead && left,
        "outer_right" => ahead && !left,
        "inner_left" => ahead || left,
        "inner_right" => ahead || !left,
        other => panic!("shape={other}"),
    }
}

/// The half blocks inside the wall ring, on the rows the `height=3` walls stand in, that air
/// reaches from outside the array through its sides and top.
fn reached_from_outside(array: &BlockArray, overhang: u32, (w, h): (u32, u32)) -> usize {
    let dims = array.dims;
    let halves = [2 * dims.x, 2 * dims.y, 2 * dims.z];
    let index = |[x, y, z]: [u32; 3]| ((y * halves[2] + z) * halves[0] + x) as usize;
    let mut open = vec![false; index([0, halves[1], 0])];
    for y in 0..halves[1] {
        for z in 0..halves[2] {
            for x in 0..halves[0] {
                let state = state_at(array, x / 2, y / 2, z / 2);
                open[index([x, y, z])] = !fills(state, (x % 2 == 1, y % 2 == 1, z % 2 == 1));
            }
        }
    }
    let mut queue = VecDeque::new();
    let mut reach = |cell: [u32; 3], queue: &mut VecDeque<[u32; 3]>| {
        if std::mem::take(&mut open[index(cell)]) {
            queue.push_back(cell);
        }
    };
    for y in 0..halves[1] {
        for z in 0..halves[2] {
            for x in 0..halves[0] {
                let on_a_side = x == 0 || x + 1 == halves[0] || z == 0 || z + 1 == halves[2];
                if on_a_side || y + 1 == halves[1] {
                    reach([x, y, z], &mut queue);
                }
            }
        }
    }
    let inside = |[x, y, z]: [u32; 3]| {
        (1..=3).contains(&(y / 2))
            && (overhang + 1..overhang + w - 1).contains(&(x / 2))
            && (overhang + 1..overhang + h - 1).contains(&(z / 2))
    };
    let mut reached = 0;
    while let Some(cell) = queue.pop_front() {
        reached += usize::from(inside(cell));
        for axis in 0..3 {
            for step in [cell[axis].wrapping_sub(1), cell[axis] + 1] {
                if step < halves[axis] {
                    let mut next = cell;
                    next[axis] = step;
                    reach(next, &mut queue);
                }
            }
        }
    }
    reached
}

// ------------------------------------------------------------------ what the walls gain

#[test]
fn to_roof_true_builds_what_a_line_without_the_key_builds() {
    for roof in [
        "kind=gable",
        "kind=shed slope_to=front",
        "kind=hip overhang=1",
        "kind=flat",
    ] {
        let absent = built("7x5", &shell("", roof));
        let written = built("7x5", &shell(" to_roof=true", roof));
        assert_eq!(summary(&absent), Vec::new(), "{roof}");
        assert_eq!(summary(&written), Vec::new(), "{roof}");
        assert!(same_build(&written, &absent), "{roof}");
    }
}

#[test]
fn a_gable_end_rises_under_the_slopes() {
    // The ridge runs along x, so the end walls are x = 0 and x = 6, under slopes meeting at z = 2.
    let (with, without) = pair("7x5", "kind=gable");
    let expected = cobblestone(
        [0, 6]
            .into_iter()
            .flat_map(|x| [(x, 4, 1), (x, 4, 2), (x, 5, 2), (x, 4, 3)]),
    );
    assert_eq!(gained(&with, &without), expected);
}

#[test]
fn an_even_span_gable_end_rises_under_both_top_rows() {
    let (with, without) = pair("6x4", "kind=gable");
    let expected = cobblestone([0, 5].into_iter().flat_map(|x| [(x, 4, 1), (x, 4, 2)]));
    assert_eq!(gained(&with, &without), expected);
}

#[test]
fn a_gable_whose_ridge_runs_along_z_closes_its_front_and_back() {
    let (with, without) = pair("4x6", "kind=gable");
    let expected = cobblestone([0, 5].into_iter().flat_map(|z| [(1, 4, z), (2, 4, z)]));
    assert_eq!(gained(&with, &without), expected);
}

#[test]
fn under_an_overhang_every_wall_rises_to_its_eave() {
    // The ring is x = 1..=7, z = 1..=5 of a 9x7 array, whose slopes meet at z = 3.
    let (with, without) = pair("7x5", "kind=gable overhang=1");
    let eaves = (1..=7).flat_map(|x| [(x, 4, 1), (x, 4, 5)]);
    let ends = [1, 7].into_iter().flat_map(|x| {
        [
            (x, 4, 2),
            (x, 5, 2),
            (x, 4, 3),
            (x, 5, 3),
            (x, 6, 3),
            (x, 4, 4),
            (x, 5, 4),
        ]
    });
    assert_eq!(gained(&with, &without), cobblestone(eaves.chain(ends)));
}

#[test]
fn a_shed_carries_every_wall_up_to_its_slope() {
    // The slope rises along z to the front wall, z = 3, from the back wall, which it seats on.
    let (with, without) = pair("5x4", "kind=shed slope_to=front");
    let sides = [0, 4]
        .into_iter()
        .flat_map(|x| [(x, 4, 1), (x, 4, 2), (x, 5, 2)]);
    let front = (0..5).flat_map(|x| [(x, 4, 3), (x, 5, 3), (x, 6, 3)]);
    assert_eq!(gained(&with, &without), cobblestone(sides.chain(front)));
}

/// How many columns the ring column `(x, z)` of a 5x4 footprint lies from a shed's low wall.
type FromTheLowWall = fn(u32, u32) -> u32;

/// A shed's low edge seats on the wall opposite `slope_to=`, and its slope climbs a row for each
/// column toward the wall named.
#[test]
fn each_slope_side_raises_a_column_by_its_distance_from_the_low_wall() {
    let sides: [(&str, FromTheLowWall); 4] = [
        ("front", |_, z| z),
        ("back", |_, z| 3 - z),
        ("left", |x, _| 4 - x),
        ("right", |x, _| x),
    ];
    for (side, distance) in sides {
        let (with, without) = pair("5x4", &format!("kind=shed slope_to={side}"));
        let ring = (0..5)
            .flat_map(|x| (0..4).map(move |z| (x, z)))
            .filter(|&(x, z)| x == 0 || x == 4 || z == 0 || z == 3);
        let expected =
            cobblestone(ring.flat_map(|(x, z)| (0..distance(x, z)).map(move |up| (x, 4 + up, z))));
        assert_eq!(gained(&with, &without), expected, "slope_to={side}");
    }
}

#[test]
fn a_hip_gains_the_rows_under_its_eaves_and_no_other() {
    let (with, without) = pair("7x5", "kind=hip");
    assert_eq!(gained(&with, &without), Vec::new());

    // The ring is x = 1..=7, z = 1..=5, one row under the course that passes over it.
    let (with, without) = pair("7x5", "kind=hip overhang=1");
    let ring = (1..=7)
        .flat_map(|x| (1..=5).map(move |z| (x, z)))
        .filter(|&(x, z)| x == 1 || x == 7 || z == 1 || z == 5);
    let expected = cobblestone(ring.map(|(x, z)| (x, 4, z)));
    assert_eq!(gained(&with, &without), expected);

    // The ring is x = 2..=8, z = 2..=6, two rows under the course that passes over it.
    let (with, without) = pair("7x5", "kind=hip overhang=2");
    let ring = (2..=8)
        .flat_map(|x| (2..=6).map(move |z| (x, z)))
        .filter(|&(x, z)| x == 2 || x == 8 || z == 2 || z == 6);
    let expected = cobblestone(ring.flat_map(|(x, z)| [(x, 4, z), (x, 5, z)]));
    assert_eq!(gained(&with, &without), expected);
}

#[test]
fn a_flat_roof_seats_on_every_column_so_nothing_is_gained() {
    for roof in ["kind=flat", "kind=flat overhang=2"] {
        let (with, without) = pair("7x5", roof);
        assert_eq!(gained(&with, &without), Vec::new(), "{roof}");
    }
}

#[test]
fn walls_under_a_level_at_the_base_rise_as_walls_in_the_body_do() {
    let under_a_level = built(
        "7x5",
        "  floor mat_slot=floor\n  \
         level y=0\n    \
         walls mat_slot=wall height=3\n  \
         roof  kind=gable mat_slot=roof overhang=1\n",
    );
    let in_the_body = built("7x5", &shell("", "kind=gable overhang=1"));
    assert_eq!(summary(&under_a_level), Vec::new());
    assert!(same_build(&under_a_level, &in_the_body));
}

#[test]
fn walls_rise_under_a_roof_that_falls_back_for_its_material() {
    let body = |walls: &str| {
        format!(
            "  floor mat_slot=floor\n  \
             walls mat_slot=wall height=3{walls}\n  \
             roof  kind=gable mat_slot=thatch\n"
        )
    };
    let with = built("5x5", &body(""));
    let without = built("5x5", &body(" to_roof=false"));
    assert_eq!(summary(&with), summary(&without));
    let (bound, unraised) = pair("5x5", "kind=gable");
    assert_eq!(gained(&with, &without), gained(&bound, &unraised));
}

#[test]
fn a_theme_trim_runs_up_the_corner_columns() {
    let body = "  floor mat_slot=floor\n  \
                walls class=shell mat_slot=wall height=3\n  \
                roof  kind=gable mat_slot=roof overhang=1\n";
    let source = format!(
        "{}\n  walls[class=shell] -> trim=@oak_log\n\nstruct s size=7x5\n{body}",
        THEME.trim_end_matches('\n'),
    );
    let ir = lowered(&source);
    assert_eq!(summary(&ir), Vec::new());
    let array = only_structure(&ir);
    for (x, z) in [(1, 1), (7, 1), (1, 5), (7, 5)] {
        assert_eq!(
            state_at(array, x, 4, z).id,
            "minecraft:oak_log",
            "({x}, 4, {z})"
        );
    }
    assert_eq!(state_at(array, 2, 4, 1).id, "minecraft:cobblestone");
    assert_eq!(state_at(array, 1, 6, 3).id, "minecraft:cobblestone");
}

#[test]
fn two_roofs_bound_a_column_by_the_lower_one() {
    // The deck lies on the row over the wall top, under every row the gable would let through.
    let roofs = "kind=gable mat_slot=roof\n  roof  kind=flat";
    let with = built("7x5", &shell("", roofs));
    let without = built("7x5", &shell(" to_roof=false", roofs));
    assert_eq!(gained(&with, &without), Vec::new());
    assert_eq!(summary(&with), summary(&without));
}

// ------------------------------------------------------------------ every roof closes

#[test]
fn the_walls_close_the_struct_under_every_roof() {
    let sloped = ["kind=gable", "kind=hip", "kind=flat"]
        .into_iter()
        .flat_map(|kind| ["7x5", "5x7", "6x6", "7x7", "8x5", "5x8"].map(|size| (kind, size)));
    let sheds = [
        "kind=shed slope_to=front",
        "kind=shed slope_to=back",
        "kind=shed slope_to=left",
        "kind=shed slope_to=right",
    ]
    .into_iter()
    .flat_map(|kind| ["5x4", "4x5", "5x5"].map(|size| (kind, size)));
    let mut closed = 0;
    for (kind, size) in sloped.chain(sheds) {
        for overhang in 0..=2 {
            let roof = format!("{kind} overhang={overhang}");
            let (with, _) = pair(size, &roof);
            let (w, h) = size.split_once('x').expect("WxH");
            let footprint = (w.parse().expect("W"), h.parse().expect("H"));
            assert_eq!(
                reached_from_outside(only_structure(&with), overhang, footprint),
                0,
                "size={size} roof `{roof}`",
            );
            closed += 1;
        }
    }
    assert_eq!(closed, 90);
}

#[test]
fn with_to_roof_false_a_gable_a_shed_and_a_wide_eave_are_open() {
    for (size, roof, overhang) in [
        ("7x5", "kind=gable", 0),
        ("5x5", "kind=shed slope_to=front", 0),
        ("7x5", "kind=hip overhang=2", 2),
    ] {
        let (_, without) = pair(size, roof);
        let (w, h) = size.split_once('x').expect("WxH");
        let footprint = (w.parse().expect("W"), h.parse().expect("H"));
        assert_ne!(
            reached_from_outside(only_structure(&without), overhang, footprint),
            0,
            "size={size} roof `{roof}`",
        );
    }
}

// ------------------------------------------------------------------ what stays as `height=` puts it

#[test]
fn the_volume_is_the_one_the_height_rows_give() {
    for roof in [
        "kind=gable overhang=1",
        "kind=shed slope_to=left",
        "kind=hip overhang=2",
    ] {
        let (with, without) = pair("7x5", roof);
        assert_eq!(
            only_structure(&with).dims,
            only_structure(&without).dims,
            "{roof}",
        );
    }
}

#[test]
fn a_beam_along_the_wall_top_lies_on_the_last_height_row() {
    let beam = "  beam kind=pillar at=left.top mat_slot=post\n";
    let with = built("7x5", &format!("{}{beam}", shell("", "kind=gable")));
    let without = built(
        "7x5",
        &format!("{}{beam}", shell(" to_roof=false", "kind=gable")),
    );
    assert_eq!(summary(&with), Vec::new());
    assert_eq!(
        state_at(only_structure(&with), 0, 3, 2).id,
        "minecraft:oak_log"
    );
    // The beam's cells are the ones it holds under `to_roof=false`, so only the rows gained differ.
    let expected = cobblestone(
        [0, 6]
            .into_iter()
            .flat_map(|x| [(x, 4, 1), (x, 4, 2), (x, 5, 2), (x, 4, 3)]),
    );
    assert_eq!(gained(&with, &without), expected);
}

#[test]
fn an_opening_that_reaches_into_the_rows_gained_is_refused_as_without_them() {
    // Rows 3 and 4 of the left wall: row 4 is one the walls gain under the gable.
    let window = "  window side=left offset=2 y=3 size=1x2 mat_slot=glass\n";
    let with = format!("{}{window}", shell("", "kind=gable"));
    let without = format!("{}{window}", shell(" to_roof=false", "kind=gable"));
    let (with_ir, without_ir) = (built("7x5", &with), built("7x5", &without));
    assert_eq!(summary(&with_ir), summary(&without_ir));
    assert_eq!(
        summary(&with_ir)
            .iter()
            .map(|(code, _)| *code)
            .collect::<Vec<_>>(),
        [DiagnosticCode::InvalidMember],
    );
    let array = only_structure(&with_ir);
    assert_eq!(state_at(array, 0, 3, 2).id, "minecraft:cobblestone");
    assert_eq!(state_at(array, 0, 4, 2).id, "minecraft:cobblestone");
}

#[test]
fn the_walls_box_reaches_the_highest_row_gained() {
    let ir = built("7x5", &shell("", "kind=gable overhang=1"));
    let walls = ir.members["struct::s"]
        .iter()
        .find(|member| member.role.as_str() == "walls")
        .expect("the walls member");
    let reach = Bbox::spanning((1, 1, 1), (7, 6, 5));
    assert_eq!(walls.geometry.declared_bbox, reach);
    assert_eq!(walls.geometry.actual_bbox, reach);
}

#[test]
fn a_fill_in_a_row_gained_contests_the_walls_cell() {
    let fill = "  fill mat_slot=glass from=0,4,2 to=0,4,2\n";
    let source = format!(
        "{THEME}struct s size=7x5\n{}{fill}",
        shell("", "kind=gable"),
    );
    let ir = lowered(&source);
    let found = findings(&source, &ir);
    assert_eq!(
        found
            .iter()
            .map(|(code, at, _, _)| (*code, *at))
            .collect::<Vec<_>>(),
        [(DiagnosticCode::PhaseConflict, fill.trim())],
    );
    assert!(found[0].3.contains(&BY_HAND), "{:?}", found[0].3);
    assert_eq!(state_at(only_structure(&ir), 0, 4, 2).id, "minecraft:glass");
}

const BY_HAND: &str = "the `walls` rise past their `height=` rows to the roof over them; write \
                       `to_roof=false` on them to build what stands there by hand";

#[test]
fn a_gable_end_built_by_hand_before_the_walls_is_kept_by_to_roof_false() {
    let body = |walls: &str| {
        format!(
            "{THEME}struct s size=7x5\n  fill mat_slot=glass from=0,4,1 to=0,4,3\n{}",
            shell(walls, "kind=gable"),
        )
    };
    let risen = lowered(&body(""));
    let [found] = &risen.diagnostics[..] else {
        panic!("{:#?}", risen.diagnostics);
    };
    assert_eq!(found.code, DiagnosticCode::PhaseConflict);
    assert!(notes(found).contains(&BY_HAND), "{found:#?}");
    assert_eq!(
        state_at(only_structure(&risen), 0, 4, 2).id,
        "minecraft:cobblestone"
    );

    let kept = lowered(&body(" to_roof=false"));
    assert_eq!(summary(&kept), Vec::new());
    assert_eq!(
        state_at(only_structure(&kept), 0, 4, 2).id,
        "minecraft:glass"
    );
}

#[test]
fn a_fill_in_a_height_row_is_not_told_about_the_roof() {
    let source = format!(
        "{THEME}struct s size=7x5\n{}  fill mat_slot=glass from=0,3,2 to=0,3,2\n",
        shell("", "kind=gable"),
    );
    let ir = lowered(&source);
    let [found] = &ir.diagnostics[..] else {
        panic!("{:#?}", ir.diagnostics);
    };
    assert_eq!(found.code, DiagnosticCode::PhaseConflict);
    assert!(!notes(found).contains(&BY_HAND), "{found:#?}");
}

// ------------------------------------------------------------------ where the key is not read

/// Where the value of the first `to_roof=` in `source` is written.
fn value_of_to_roof(source: &str) -> usize {
    let key = "to_roof=";
    source.find(key).expect("the key is in the source") + key.len()
}

/// The primary and notes of the one finding of `source`, a `W_IGNORED_ARGUMENT` on the value of
/// its first `to_roof=`, where `source` builds what `bare` builds.
fn ignored(source: &str, bare: &str) -> (String, Vec<String>) {
    let (ir, bare) = (lowered(source), lowered(bare));
    assert!(same_build(&ir, &bare), "source:\n{source}");
    assert_eq!(
        ir.diagnostics
            .iter()
            .map(|d| (d.code, d.span.start))
            .collect::<Vec<_>>(),
        [(DiagnosticCode::IgnoredArgument, value_of_to_roof(source))],
        "source:\n{source}",
    );
    let found = findings(source, &ir);
    let (_, at, primary, notes) = &found[0];
    assert!(["true", "false"].contains(at), "{at}");
    (
        (*primary).to_owned(),
        notes.iter().map(|note| (*note).to_owned()).collect(),
    )
}

#[test]
fn a_struct_that_writes_no_roof_reports_the_key() {
    let body = |walls: &str| {
        format!(
            "{THEME}struct s size=7x5\n  \
             floor mat_slot=floor\n  \
             walls mat_slot=wall height=3{walls}\n"
        )
    };
    for (value, does) in [
        ("true", "carries the walls up to"),
        ("false", "ends the walls short of"),
    ] {
        let (primary, notes) = ignored(&body(&format!(" to_roof={value}")), &body(""));
        assert_eq!(
            primary,
            format!(
                "`to_roof={value}` {does} a roof, and this struct writes no `roof`; the value was \
                 ignored"
            ),
        );
        assert_eq!(
            notes,
            [
                "the walls end at the last of their `height=` rows — write a `roof`, or remove the \
                 argument"
            ],
        );
    }
}

#[test]
fn walls_under_another_course_report_the_key() {
    let body = |lower: &str, upper: &str| {
        format!(
            "{THEME}struct s size=7x5\n  \
             floor mat_slot=floor\n  \
             walls mat_slot=wall height=2{lower}\n  \
             level y=2\n    \
             walls mat_slot=wall height=2{upper}\n  \
             roof  kind=gable mat_slot=roof\n"
        )
    };
    for (value, repair) in [
        (
            "true",
            "the walls that end at the wall top rise to the roof without the key — remove the \
             argument",
        ),
        (
            "false",
            "write `to_roof=false` on the walls that end at the wall top to leave the rows under \
             the roof open, or remove the argument",
        ),
    ] {
        let (primary, notes) = ignored(&body(&format!(" to_roof={value}"), ""), &body("", ""));
        assert_eq!(
            primary,
            format!(
                "`to_roof={value}` is read on the walls that end at the wall top, row 4, and these \
                 end at row 2; the value was ignored"
            ),
        );
        assert_eq!(notes, ["these walls end at the wall top", repair]);
    }

    // Neither line needs the key: the upper course alone gains the rows under the gable.
    let with = lowered(&body("", ""));
    let without = lowered(&body("", " to_roof=false"));
    assert_eq!(summary(&with), Vec::new());
    let expected = cobblestone(
        [0, 6]
            .into_iter()
            .flat_map(|x| [(x, 5, 1), (x, 5, 2), (x, 6, 2), (x, 5, 3)]),
    );
    assert_eq!(gained(&with, &without), expected);
}

#[test]
fn a_lower_course_in_a_struct_with_no_roof_reports_the_missing_roof() {
    let body = |lower: &str| {
        format!(
            "{THEME}struct s size=7x5\n  \
             floor mat_slot=floor\n  \
             walls mat_slot=wall height=2{lower}\n  \
             level y=2\n    \
             walls mat_slot=wall height=2\n"
        )
    };
    let (primary, _) = ignored(&body(" to_roof=true"), &body(""));
    assert_eq!(
        primary,
        "`to_roof=true` carries the walls up to a roof, and this struct writes no `roof`; the \
         value was ignored",
    );
}

#[test]
fn a_roof_that_draws_nothing_is_the_only_finding() {
    for roof in [
        "  roof  kind=dome mat_slot=roof\n",
        "  roof  kind=shed mat_slot=roof\n",
    ] {
        let body = |walls: &str| {
            format!(
                "{THEME}struct s size=7x5\n  \
                 floor mat_slot=floor\n  \
                 walls mat_slot=wall height=3{walls}\n{roof}"
            )
        };
        let (with, without) = (lowered(&body(" to_roof=true")), lowered(&body("")));
        assert!(same_build(&with, &without), "{roof}");
        assert_eq!(summary(&with), summary(&without), "{roof}");
        assert_eq!(
            with.diagnostics.iter().map(|d| d.code).collect::<Vec<_>>(),
            [DiagnosticCode::InvalidMember],
            "{roof}",
        );
    }
}

#[test]
fn an_unreadable_value_builds_the_walls_without_the_key() {
    let bare = built("7x5", &shell("", "kind=gable"));
    for (written, described) in [
        ("roof", "identifier `roof`"),
        ("1", "integer `1`"),
        ("\"true\"", "string `\"true\"`"),
        ("1.5", "decimal `1.5`"),
    ] {
        let source = format!(
            "{THEME}struct s size=7x5\n{}",
            shell(&format!(" to_roof={written}"), "kind=gable"),
        );
        let ir = lowered(&source);
        assert!(same_build(&ir, &bare), "to_roof={written}");
        assert_eq!(
            findings(&source, &ir),
            [(
                DiagnosticCode::IgnoredArgument,
                written,
                format!(
                    "`to_roof=` must be `true` or `false`, not {described}; the value was ignored"
                )
                .as_str(),
                vec!["these walls are built as they are without the key, up to a roof over them"],
            )],
            "to_roof={written}",
        );
        assert_eq!(ir.diagnostics[0].span.start, value_of_to_roof(&source));
    }
}

#[test]
fn an_unreadable_value_is_reported_on_walls_that_are_not_built() {
    let source = format!(
        "{THEME}struct s size=7x5\n  \
         floor mat_slot=floor\n  \
         walls mat_slot=wall to_roof=up\n  \
         roof  kind=gable mat_slot=roof\n"
    );
    let ir = lowered(&source);
    assert_eq!(
        findings(&source, &ir),
        [
            (
                DiagnosticCode::InvalidMember,
                "walls mat_slot=wall to_roof=up",
                "walls has no `height=`, so nothing says how many rows it rises",
                vec![
                    "write `height=N`, where `N` is a positive integer: the walls fill the `N` \
                     rows above the base row"
                ],
            ),
            (
                DiagnosticCode::IgnoredArgument,
                "up",
                "`to_roof=` must be `true` or `false`, not identifier `up`; the value was ignored",
                vec!["these walls are not built either way — see the finding on the same line"],
            ),
        ],
    );
}

#[test]
fn to_roof_true_on_walls_that_are_not_built_reports_only_their_refusal() {
    let source = format!(
        "{THEME}struct s size=7x5\n  \
         floor mat_slot=floor\n  \
         walls mat_slot=wall to_roof=true\n"
    );
    let ir = lowered(&source);
    assert_eq!(
        ir.diagnostics.iter().map(|d| d.code).collect::<Vec<_>>(),
        [DiagnosticCode::InvalidMember],
    );
}

//! What a `level` with a footprint of its own builds, alone and where it overlaps its neighbours
//! (`spec/compilation` "Level grouping and volume derivation" and "Overlapping footprints").

use cairn_lang_core::block_array::{BlockArray, Footprint};
use cairn_lang_core::check::DiagnosticCode;

use super::level_rooms::fills;
use crate::common::{
    findings, lowered, notes, only_structure, primaries, same_build, solid_cells, state_at,
};

const THEME: &str = "theme t:\n  \
                     slot floor -> @oak_planks\n  \
                     slot wall  -> @cobblestone\n  \
                     slot glass -> @glass_pane\n  \
                     slot roof  -> @spruce_stairs\n\n";

/// A `struct` of `size` holding `members`, one a line, each indented as it stands in the body.
fn body(size: &str, members: &[&str]) -> String {
    let members = members.join("\n  ");
    format!("{THEME}struct s size={size}\n  {members}\n")
}

/// The one structure of `source`, which builds with no finding.
fn built(source: &str) -> BlockArray {
    let out = lowered(source);
    assert_eq!(primaries(&out.diagnostics), Vec::<&str>::new(), "{source}");
    only_structure(&out).clone()
}

/// Row `y` of `array` from above, one string per `z`: `.` air, ` ` a structure void, `#` a wall, `+`
/// a floor, `p` a pane, `d` a door, `C` a chest, `=` a beam, and a stair as the quarters its upper
/// half fills, such as `▀` for one that climbs north.
fn plan(array: &BlockArray, y: u32) -> Vec<String> {
    const STEPS: [char; 16] = [
        '?', '▘', '▝', '▀', '▖', '▌', '▞', '▛', '▗', '▚', '▐', '▜', '▄', '▙', '▟', '█',
    ];
    let mark = |x, z| {
        let state = state_at(array, x, y, z);
        match state.id.as_str() {
            "minecraft:air" => '.',
            "minecraft:structure_void" => ' ',
            "minecraft:cobblestone" => '#',
            "minecraft:oak_planks" => '+',
            "minecraft:glass_pane" => 'p',
            "minecraft:oak_door" => 'd',
            "minecraft:chest" => 'C',
            "minecraft:oak_log" => '=',
            _ => {
                let filled = (0..4)
                    .filter(|quarter| fills(state, [quarter & 1, 1, quarter >> 1]))
                    .map(|quarter| 1 << quarter);
                STEPS[filled.sum::<usize>()]
            }
        }
    };
    (0..array.dims.z)
        .map(|z| (0..array.dims.x).map(|x| mark(x, z)).collect())
        .collect()
}

/// The two footprints of an L, each walled up to a gable of its own.
const ELL: [&str; 8] = [
    "level id=main at=0,0,0 size=7x4",
    "  floor mat_slot=floor",
    "  walls mat_slot=wall height=2",
    "  roof kind=gable mat_slot=roof",
    "level id=wing at=3,0,0 size=4x7",
    "  floor mat_slot=floor",
    "  walls mat_slot=wall height=2",
    "  roof kind=gable mat_slot=roof",
];

#[test]
fn two_footprints_open_into_one_room_under_two_roofs_that_meet() {
    let array = built(&body("7x7", &ELL));
    let walls = [
        "#######", "#.....#", "#.....#", "####..#", "...#..#", "...#..#", "...####",
    ];
    assert_eq!(
        plan(&array, 0),
        [
            "+++++++", "+++++++", "+++++++", "+++++++", "   ++++", "   ++++", "   ++++",
        ],
    );
    assert_eq!(plan(&array, 1), walls);
    assert_eq!(plan(&array, 2), walls);
    assert_eq!(
        plan(&array, 3),
        [
            "▄▄▄▄##▄",
            "#.....#",
            "#.....#",
            "▀▀▀▜..▛",
            "...▐..▌",
            "...▐..▌",
            "...▐##▌",
        ],
    );
    assert_eq!(
        plan(&array, 4),
        [
            "....▐▌.",
            "▄▄▄▄▄▄▄",
            "▀▀▀▀▀▀▀",
            "....▐▌.",
            "....▐▌.",
            "....▐▌.",
            "....▐▌.",
        ],
    );
}

#[test]
fn gables_side_by_side_share_a_wall_that_fills_the_valley_between_them() {
    let gable = [
        "  walls mat_slot=wall height=1",
        "  roof kind=gable mat_slot=roof",
    ];
    let array = built(&body(
        "7x5",
        &[
            "level at=0,0,0 size=4x5",
            gable[0],
            gable[1],
            "level at=3,0,0 size=4x5",
            gable[0],
            gable[1],
        ],
    ));
    assert_eq!(
        plan(&array, 2),
        ["▐#####▌", "▐..#..▌", "▐..#..▌", "▐..#..▌", "▐#####▌"],
    );
    assert_eq!(plan(&array, 3), [".▐▌.▐▌."; 5]);
}

#[test]
fn a_storey_raised_inside_a_roof_stands_on_it_and_keeps_its_own_walls() {
    let array = built(&body(
        "7x7",
        &[
            "floor mat_slot=floor",
            "walls mat_slot=wall height=2",
            "roof kind=hip mat_slot=roof",
            "level at=2,2,2 size=3x3",
            "  floor mat_slot=floor",
            "  walls mat_slot=wall height=3",
            "  roof kind=hip mat_slot=roof",
        ],
    ));
    assert_eq!(
        plan(&array, 2),
        [
            "#######", "#.....#", "#.+++.#", "#.+++.#", "#.+++.#", "#.....#", "#######",
        ],
    );
    assert_eq!(
        plan(&array, 3),
        [
            "▗▄▄▄▄▄▖",
            "▐.....▌",
            "▐.###.▌",
            "▐.#.#.▌",
            "▐.###.▌",
            "▐.....▌",
            "▝▀▀▀▀▀▘",
        ],
    );
    assert_eq!(
        plan(&array, 4),
        [
            ".......",
            ".▗▄▄▄▖.",
            ".▐###▌.",
            ".▐#.#▌.",
            ".▐###▌.",
            ".▝▀▀▀▘.",
            ".......",
        ],
    );
    assert_eq!(
        plan(&array, 6),
        [
            ".......",
            ".......",
            "..▗▄▖..",
            "..▐.▌..",
            "..▝▀▘..",
            ".......",
            ".......",
        ],
    );
}

#[test]
fn a_level_based_below_the_wall_top_round_it_keeps_its_own_walls_and_doors() {
    let array = built(&body(
        "7x7",
        &[
            "walls mat_slot=wall height=5",
            "level at=2,2,2 size=3x3",
            "  floor mat_slot=floor",
            "  walls mat_slot=wall height=4",
            "  door side=front at=center",
        ],
    ));
    let ring = [
        "#######", "#.....#", "#.....#", "#.....#", "#.....#", "#.....#", "#######",
    ];
    let round = |rows: [&str; 3]| {
        let mut plan = ring.map(str::to_owned);
        for (row, cells) in plan[2..5].iter_mut().zip(rows) {
            row.replace_range(2..5, cells);
        }
        plan.to_vec()
    };
    assert_eq!(plan(&array, 1), ring);
    assert_eq!(plan(&array, 2), round(["+++", "+++", "+++"]));
    assert_eq!(plan(&array, 3), round(["###", "#.#", "#d#"]));
    assert_eq!(plan(&array, 5), round(["###", "#.#", "###"]));
}

#[test]
fn a_turret_in_a_corner_opens_into_the_attic_and_closes_above_it() {
    let array = built(&body(
        "7x5",
        &[
            "walls mat_slot=wall height=2",
            "roof kind=gable mat_slot=roof",
            "level at=0,0,0 size=3x3",
            "  walls mat_slot=wall height=4",
            "  roof kind=hip mat_slot=roof",
        ],
    ));
    assert_eq!(
        plan(&array, 2),
        ["#######", "#.....#", "#.....#", "#.....#", "#######"],
    );
    assert_eq!(
        plan(&array, 3),
        ["###▄▄▄▄", "#.....#", "#.....#", "#.....#", "▀▀▀▀▀▀▀"],
    );
    assert_eq!(
        plan(&array, 4),
        ["###....", "#.#▄▄▄▄", "#.....#", "▀▀▀▀▀▀▀", "......."],
    );
    assert_eq!(
        plan(&array, 5),
        ["▗▄▖....", "▐.▌....", "###▄▄▄▄", ".......", "......."],
    );
}

#[test]
fn a_floor_over_part_of_a_room_lies_inside_the_walls_round_it() {
    let array = built(&body(
        "6x6",
        &[
            "walls mat_slot=wall height=5",
            "level at=0,3,0 size=6x3",
            "  floor mat_slot=floor",
        ],
    ));
    assert_eq!(
        plan(&array, 3),
        ["######", "#++++#", "#++++#", "#....#", "#....#", "######"],
    );
}

#[test]
fn the_base_row_outside_every_footprint_is_left_to_the_world() {
    let array = built(&body(
        "6x4",
        &[
            "level at=0,0,0 size=3x3",
            "  walls mat_slot=wall height=1",
            "level at=4,0,1 size=2x3",
            "  walls mat_slot=wall height=1",
        ],
    ));
    assert_eq!(plan(&array, 0), ["...   ", "... ..", "... ..", "    .."]);
    assert_eq!(plan(&array, 1), ["###...", "#.#.##", "###.##", "....##"]);
}

#[test]
fn members_are_measured_from_the_low_corner_of_their_level() {
    let array = built(&body(
        "9x8",
        &[
            "level at=2,0,1 size=6x6",
            "  walls mat_slot=wall height=3",
            "  door side=front at=center",
            "  window side=left offset=2 y=2 size=1x1 mat_slot=glass",
            "  chest at=inside.back offset=1 y=1",
            "  fill from=3,2,2 to=4,2,2 mat_slot=floor",
        ],
    ));
    assert_eq!(
        plan(&array, 1),
        [
            ".........",
            "..######.",
            "..#...C#.",
            "..#....#.",
            "..#....#.",
            "..#....#.",
            "..###d##.",
            ".........",
        ],
    );
    assert_eq!(
        plan(&array, 2),
        [
            ".........",
            "..######.",
            "..#....#.",
            "..p..++#.",
            "..#....#.",
            "..#....#.",
            "..###d##.",
            ".........",
        ],
    );
}

#[test]
fn a_level_placed_at_the_low_corner_with_no_size_is_the_level_its_row_places() {
    let over = |level: &str| {
        lowered(&body(
            "5x5",
            &[
                "walls mat_slot=wall height=3",
                level,
                "  floor mat_slot=floor",
                "  walls mat_slot=wall height=3",
                "  window side=front offset=1 y=1 size=1x1 mat_slot=glass",
            ],
        ))
    };
    let (at, y) = (over("level at=0,3,0"), over("level y=3"));
    assert!(at.diagnostics.is_empty(), "{:?}", at.diagnostics);
    assert!(same_build(&at, &y));
}

#[test]
fn a_staircase_climbs_to_a_storey_with_a_footprint_of_its_own() {
    let array = built(&body(
        "7x5",
        &[
            "level id=ground at=0,0,0 size=7x5",
            "  walls mat_slot=wall height=3",
            "  staircase mat_slot=roof at=inside.back offset=2",
            "level id=upper at=0,3,0 size=6x5",
            "  floor mat_slot=floor",
            "  walls mat_slot=wall height=3",
        ],
    ));
    assert_eq!(
        [1, 2, 3, 4].map(|y| plan(&array, y)),
        [
            ["#######", "#...▌.#", "#.....#", "#.....#", "#######"],
            ["#######", "#..▌..#", "#.....#", "#.....#", "#######"],
            ["#######", "#+▌...#", "#+++++#", "#+++++#", "#######"],
            ["######.", "#....#.", "#....#.", "#....#.", "######."],
        ],
    );
}

/// A hall 12 columns long with a loft over the 6 of lowest `x`, and the line `flight` in the hall.
fn hall(flight: &str) -> String {
    body(
        "12x7",
        &[
            "floor mat_slot=floor",
            "walls mat_slot=wall height=7",
            flight,
            "level id=loft at=0,4,0 size=6x7",
            "  floor mat_slot=floor",
        ],
    )
}

#[test]
fn a_flight_climbs_to_the_level_it_comes_up_in_wherever_it_starts() {
    for (flight, steps) in [
        (
            "staircase mat_slot=roof at=inside.back offset=3",
            [(8, 1), (7, 2), (6, 3), (5, 4)],
        ),
        (
            "staircase mat_slot=roof at=inside.back offset=9 facing=left",
            [(2, 1), (3, 2), (4, 3), (5, 4)],
        ),
        (
            "ladder at=inside.back offset=6",
            [(5, 1), (5, 2), (5, 3), (5, 4)],
        ),
    ] {
        let array = built(&hall(flight));
        for (x, y) in steps {
            let id = &state_at(&array, x, y, 1).id;
            assert!(
                ["minecraft:spruce_stairs", "minecraft:ladder"].contains(&id.as_str()),
                "{flight}: {id} at x={x}, y={y}",
            );
        }
    }
}

#[test]
fn a_flight_that_comes_up_outside_every_level_is_told_which_to_come_up_in() {
    let fix = "move it with `offset=`, or to another wall, so that it comes up in \
               `level id=loft at=0,4,0`";
    for (flight, primary) in [
        (
            "staircase at=inside.back offset=8 facing=left",
            "staircase starts at x=3, z=1, and its last step comes up in the footprint of no \
             `level` above it",
        ),
        (
            "staircase at=inside.back offset=2",
            "staircase starts at x=9, z=1, and its last step comes up in the footprint of no \
             `level` above it",
        ),
        (
            "ladder at=inside.back offset=5",
            "ladder starts at x=6, z=1, and its top rung comes up in the footprint of no \
             `level` above it",
        ),
        (
            "staircase at=inside.back offset=2 to_level=loft",
            "staircase `to_level=loft` names `level id=loft at=0,4,0`, whose footprint does not \
             hold its last step, at x=6, z=1",
        ),
    ] {
        let source = hall(flight);
        let out = lowered(&source);
        assert_eq!(
            findings(&source, &out),
            [(DiagnosticCode::InvalidMember, flight, primary, vec![fix])],
        );
    }
}

#[test]
fn a_level_line_that_gives_no_readable_footprint_builds_none_of_its_members() {
    let refusals = |level: &str| {
        let source = body("9x7", &[level, "  walls mat_slot=wall height=2"]);
        let out = lowered(&source);
        assert_eq!(solid_cells(only_structure(&out)), 0, "{level}");
        out.diagnostics
            .into_iter()
            .map(|d| (d.code, d.primary))
            .collect::<Vec<_>>()
    };
    for (level, primary) in [
        (
            "level y=2 size=3x3",
            "level has a `size=` and no `at=`, so nothing says where that footprint lies",
        ),
        (
            "level at=1,0,1 y=2 size=3x3",
            "level writes both `at=` and `y=`, and each says which row its members stand on",
        ),
        (
            "level at=1,0,1",
            "level `at=1,0,1` has no `size=`, so nothing says how far it reaches",
        ),
        (
            "level at=1,0,1 size=3",
            "level `size=` must be a footprint, not integer `3`",
        ),
        (
            "level at=7,0,1 size=3x3",
            "level `at=7,0,1 size=3x3` reaches past the struct's `size=9x7` footprint",
        ),
        (
            "level at=0,0,5 size=3x3",
            "level `at=0,0,5 size=3x3` reaches past the struct's `size=9x7` footprint",
        ),
        (
            "level at=4294967296,0,0 size=3x3",
            "level `at=4294967296,0,0 size=3x3` reaches past the struct's `size=9x7` footprint",
        ),
    ] {
        assert_eq!(
            refusals(level),
            [(DiagnosticCode::InvalidMember, primary.to_owned())],
            "{level}",
        );
    }
}

const TAKEN_ROOF: &str = "none of this roof is built: the rooms, walls, floors and roofs of the \
                          body's other levels take every cell it draws";

#[test]
fn a_member_every_cell_of_which_another_level_takes_is_refused() {
    let swallowed = |members: &[&str]| {
        let source = body("9x7", members);
        let out = lowered(&source);
        primaries(&out.diagnostics).join("\n")
    };
    assert_eq!(
        swallowed(&[
            "walls mat_slot=wall height=4",
            "roof kind=flat mat_slot=floor",
            "level at=2,0,2 size=3x3",
            "  walls mat_slot=wall height=3",
        ]),
        "none of these walls is built: they stand inside the walls of the struct",
    );
    assert_eq!(
        swallowed(&[
            "walls mat_slot=wall height=4 to_roof=false",
            "roof kind=hip mat_slot=roof",
            "level at=0,4,0 size=9x7",
            "  walls mat_slot=wall height=4",
            "  roof kind=flat mat_slot=floor",
        ]),
        TAKEN_ROOF,
    );
    assert_eq!(
        swallowed(&[
            "walls mat_slot=wall height=3",
            "roof kind=gable mat_slot=roof",
            "level at=0,0,0 size=9x7",
            "  column mat_slot=wall at=3,1,3 height=3",
            "  roof kind=gable mat_slot=roof",
        ]),
        TAKEN_ROOF,
    );
    assert_eq!(
        swallowed(&[
            "walls mat_slot=wall height=3",
            "level at=0,0,0 size=9x7",
            "  walls mat_slot=glass height=3",
        ]),
        "none of these walls is built: they stand where the walls of the struct are built",
    );
    assert_eq!(
        swallowed(&[
            "walls mat_slot=wall height=4",
            "level at=0,2,0 size=1x7",
            "  floor mat_slot=glass",
        ]),
        "none of this floor is laid: walls and the slope of the roof take every cell of its row",
    );
}

/// What [`ELL`] with `members` under its wing says.
fn ell_with(members: &[&str]) -> Vec<(String, Vec<String>)> {
    let source = body("7x7", &[&ELL[..], members].concat());
    let out = lowered(&source);
    let found = out.diagnostics.iter();
    found
        .map(|d| {
            let notes = notes(d).into_iter().map(str::to_owned).collect();
            (d.primary.clone(), notes)
        })
        .collect()
}

#[test]
fn an_opening_is_cut_only_where_its_wall_stands() {
    let open = |keyword: &str, column: u32| {
        (
            format!(
                "{keyword} is cut in column {column} of the `left` wall, which stands open there, \
                 inside the walls of `level id=main at=0,0,0`"
            ),
            vec![format!(
                "footprints that overlap open into one room, so no wall of one stands inside \
                 another; move the {keyword} along the wall to where it stands, or drop it"
            )],
        )
    };
    assert_eq!(ell_with(&["  door side=left offset=4"]), []);
    assert_eq!(ell_with(&["  door side=left offset=2"]), [open("door", 2)]);
    assert_eq!(
        ell_with(&["  window side=left offset=4 y=1 size=2x1 mat_slot=glass"]),
        [],
    );
    assert_eq!(
        ell_with(&["  window side=left offset=2 y=1 size=2x1 mat_slot=glass"]),
        [open("window", 2)],
    );
    assert_eq!(
        ell_with(&["  window side=left offset=4 y=1 size=1x1 sym=true mat_slot=glass"]),
        [open("window", 2)],
    );
}

#[test]
fn a_beam_lies_over_an_opening_of_any_level_and_where_its_wall_stands() {
    let beam = ["  beam kind=pillar at=front.top"];
    let window = [
        "  window id=pane side=front offset=1 y=1 size=1x1 mat_slot=glass",
        "beam kind=pillar at=pane.top",
    ];
    let array = built(&body(
        "7x7",
        &[&ELL[..4], &beam, &ELL[4..], &window].concat(),
    ));
    assert_eq!(
        plan(&array, 2),
        [
            "#######", "#.....#", "#.....#", "#===..#", "...#..#", "...#..#", "...#==#",
        ],
    );
}

#[test]
fn a_beam_along_a_wall_that_stands_nowhere_is_refused() {
    let source = body(
        "7x9",
        &[
            "level at=0,0,0 size=7x5",
            "  walls mat_slot=wall height=3",
            "  roof kind=flat mat_slot=floor",
            "level at=1,0,3 size=5x6",
            "  walls mat_slot=wall height=3",
            "  roof kind=flat mat_slot=floor",
            "  beam kind=pillar at=back.top",
        ],
    );
    let out = lowered(&source);
    let [found] = &out.diagnostics[..] else {
        panic!("{:?}", out.diagnostics);
    };
    assert_eq!(
        found.primary,
        "beam lies on row 3 of the back wall, and none of that row is built",
    );
    assert_eq!(
        notes(found),
        [
            "footprints that overlap open into one room, so no wall of one stands inside another; \
             lay the beam along a wall that stands, or drop it"
        ],
    );
}

#[test]
fn a_flight_keeps_clear_of_the_doors_and_flights_of_every_level() {
    let refusals = |members: &[&str]| {
        let out = lowered(&body("9x7", members));
        primaries(&out.diagnostics)
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let walls = "  walls mat_slot=wall height=3";
    assert_eq!(
        refusals(&[
            "level at=0,0,0 size=5x5",
            walls,
            "  door id=between side=right at=center",
            "level at=4,0,0 size=5x5",
            walls,
            "  staircase mat_slot=roof at=inside.left offset=1",
            "level at=4,3,0 size=5x5",
            walls,
        ]),
        ["staircase stands at 5,2,2, a cell the `door id=between` opens onto"],
    );
    assert_eq!(
        refusals(&[
            "level at=0,0,0 size=7x4",
            walls,
            "  staircase mat_slot=roof at=inside.back offset=1",
            "level at=3,0,0 size=4x7",
            walls,
            "  ladder at=inside.back offset=1",
            "level at=0,3,0 size=7x7",
            walls,
        ]),
        [
            "staircase stands at 5,1,1, where the `ladder` stands",
            "ladder stands at 5,1,1, where the `staircase` stands",
        ],
    );
}

#[test]
fn an_eave_stair_lies_only_where_no_other_level_reaches() {
    let house = |side: &str| {
        let eave = format!("  stair kind=stairs mat_slot=roof side={side} half=top facing=out y=2");
        body(
            "7x7",
            &[
                "level id=main at=0,0,0 size=7x4",
                "  walls mat_slot=wall height=2",
                "  roof kind=gable mat_slot=roof",
                "level at=3,0,0 size=4x7",
                "  walls mat_slot=wall height=2",
                "  roof kind=gable mat_slot=roof overhang=1",
                &eave,
            ],
        )
    };
    let array = built(&house("left"));
    let stairs: Vec<(u32, u32)> = (0..array.dims.z)
        .flat_map(|z| (0..array.dims.x).map(move |x| (x, z)))
        .filter(|&(x, z)| state_at(&array, x, 2, z).id == "minecraft:spruce_stairs")
        .collect();
    assert_eq!(stairs, [(3, 5), (3, 6), (3, 7)]);
}

#[test]
fn a_port_opens_from_a_wall_of_the_level_that_holds_it() {
    let source = format!(
        "{THEME}def ell size=9x8:\n  \
         level at=0,0,0 size=9x4\n    \
         walls mat_slot=wall height=3\n  \
         level at=5,0,0 size=4x8\n    \
         walls mat_slot=wall height=3\n    \
         door id=porch side=left offset=5\n\n\
         def hut size=3x3:\n  \
         walls mat_slot=wall height=3\n  \
         door id=e side=back at=center\n\n\
         site s:\n  \
         place id=b use=hut theme=t at=origin\n  \
         place id=a use=ell theme=t north_of=b gap=3\n  \
         connect a.porch to b.e path=@cobblestone\n"
    );
    let out = lowered(&source);
    assert_eq!(primaries(&out.diagnostics), Vec::<&str>::new());
    let walkway = out.walkways.values().next().expect("one walkway");
    // The door's own front is the notch of the L, four columns east of the body's corner.
    assert_eq!(walkway.origin, (1, 0, -6));
    assert_eq!(walkway.footprint, Footprint { x: 4, z: 6 });
}

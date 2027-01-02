//! A `staircase` and a `ladder` climb a wall to the `level` above, and cut the floors they pass
//! (`spec/blockstate` "Derive by default, promote on override").

use cairn_lang_core::DiagnosticCode;
use cairn_lang_core::block_array::BlockArrayIr;

use crate::common::{Finding, blocks_where, findings, lowered, only_structure};

const THEME: &str = "theme t:\n  slot wall -> @stone\n  slot floor -> @oak_planks\n  \
                     slot step -> @spruce_stairs\n  slot post -> @spruce_log\n\n";

/// The note on an `at=` that names no inside of a wall.
const INSIDE: &str = "write `at=inside.<side>` to climb along the inside of a wall, where \
                      `<side>` is front, back, left or right";

type Cells = Vec<((u32, u32, u32), String)>;

/// A 9x7 struct with a floor, 4-row walls and `members`, and under `level id=upper y=4` another
/// floor, 4-row walls and `above`.
fn house(members: &str, above: &str) -> String {
    format!(
        "{THEME}struct s size=9x7\n  floor mat_slot=floor\n  walls mat_slot=wall height=4\n  \
         {members}\n  level id=upper y=4\n    floor mat_slot=floor\n    \
         walls mat_slot=wall height=4\n    {above}\n"
    )
}

/// The cells of `out`'s one structure whose block's id ends in `id`, without the id.
fn cells_of(out: &BlockArrayIr, id: &str) -> Cells {
    blocks_where(only_structure(out), |block| {
        block
            .split('[')
            .next()
            .is_some_and(|name| name.ends_with(id))
    })
}

/// The cells `src` builds `id` in, each with the `facing` it holds there, in build order; nothing
/// may be reported on `src`.
fn facings(src: &str, id: &str) -> Cells {
    let out = lowered(src);
    assert_eq!(findings(src, &out), Vec::<Finding<'_>>::new(), "{src}");
    cells_of(&out, id)
        .into_iter()
        .map(|(cell, state)| {
            let (_, rest) = state.split_once("facing=").expect("a facing");
            let facing = rest.split([',', ']']).next().unwrap_or_default();
            (cell, facing.to_owned())
        })
        .collect()
}

/// `cells`, lowest first, each facing `facing`.
fn facing(facing: &str, cells: &[(u32, u32, u32)]) -> Cells {
    cells
        .iter()
        .map(|&cell| (cell, facing.to_owned()))
        .collect()
}

/// The cells of row `y` inside the walls of `src` that hold air, in build order.
fn holes(src: &str, y: u32) -> Vec<(u32, u32)> {
    let array = only_structure(&lowered(src)).clone();
    let (w, h) = (array.dims.x, array.dims.z);
    (1..h - 1)
        .flat_map(|z| (1..w - 1).map(move |x| (x, z)))
        .filter(|&(x, z)| crate::common::state_at(&array, x, y, z).id == "minecraft:air")
        .collect()
}

/// Assert that `line` of `src`, which it ends with its newline, draws one finding, with `primary`
/// and `notes`, and builds no stair or ladder.
fn assert_refused(src: &str, line: &str, primary: &str, notes: &[&str]) {
    let out = lowered(src);
    assert_eq!(
        findings(src, &out),
        [(DiagnosticCode::InvalidMember, line, primary, notes.to_vec(),)],
        "{src}",
    );
    assert_eq!(cells_of(&out, "ladder"), [], "{src}");
}

#[test]
fn a_staircase_lays_one_stair_a_row_toward_the_right_end_of_its_wall_or_with_facing_left_the_other()
{
    for (line, built) in [
        (
            "at=inside.back offset=2",
            facing("west", &[(6, 1, 1), (5, 2, 1), (4, 3, 1), (3, 4, 1)]),
        ),
        (
            "at=inside.front offset=2",
            facing("east", &[(2, 1, 5), (3, 2, 5), (4, 3, 5), (5, 4, 5)]),
        ),
        (
            "at=inside.left offset=1",
            facing("south", &[(1, 1, 1), (1, 2, 2), (1, 3, 3), (1, 4, 4)]),
        ),
        (
            "at=inside.right offset=2",
            facing("north", &[(7, 1, 4), (7, 2, 3), (7, 3, 2), (7, 4, 1)]),
        ),
        (
            "at=inside.back offset=6 facing=left",
            facing("east", &[(2, 1, 1), (3, 2, 1), (4, 3, 1), (5, 4, 1)]),
        ),
        (
            "at=inside.back offset=2 facing=right",
            facing("west", &[(6, 1, 1), (5, 2, 1), (4, 3, 1), (3, 4, 1)]),
        ),
    ] {
        let src = house(&format!("staircase {line} mat_slot=step"), "");
        let mut stairs = facings(&src, "spruce_stairs");
        stairs.sort_by_key(|((_, y, _), _)| *y);
        assert_eq!(stairs, built, "{line}");
    }
}

#[test]
fn a_staircase_cuts_the_floor_over_each_step_with_less_than_three_rows_under_it() {
    let src = house("staircase at=inside.back offset=2 mat_slot=step", "");
    assert_eq!(holes(&src, 4), [(4, 1), (5, 1), (6, 1)]);
    // A `fill` laid as the floor is cut as a `floor` is.
    let filled = src.replace(
        "level id=upper y=4\n    floor mat_slot=floor",
        "level id=upper y=4\n    fill mat_slot=floor from=1,0,1 to=7,0,5",
    );
    assert_eq!(holes(&filled, 4), [(4, 1), (5, 1), (6, 1)]);
    assert_eq!(findings(&filled, &lowered(&filled)), []);
}

#[test]
fn a_low_storey_has_its_floor_cut_over_the_cell_the_climb_starts_from_too() {
    let low = |line: &str| {
        let src = house(line, "").replace("height=4\n  staircase", "height=3\n  staircase");
        let src = src.replace("level id=upper y=4", "level id=upper y=3");
        assert_eq!(findings(&src, &lowered(&src)), [], "{src}");
        holes(&src, 3)
    };
    assert_eq!(
        low("staircase at=inside.back offset=2"),
        [(5, 1), (6, 1), (7, 1)],
        "in front of the first step",
    );
    assert_eq!(
        low("staircase at=inside.back offset=4 facing=left"),
        [(3, 1), (4, 1), (5, 1)],
    );
    assert_eq!(
        low("staircase at=inside.back offset=1"),
        [(6, 1), (7, 1), (7, 2)],
        "beside the first step, the corner being in front of it",
    );
}

#[test]
fn a_ladder_hangs_one_column_facing_away_from_its_wall_and_through_the_floor() {
    for (line, built) in [
        (
            "at=inside.left offset=3",
            facing("east", &[(1, 1, 3), (1, 2, 3), (1, 3, 3), (1, 4, 3)]),
        ),
        (
            "at=inside.back offset=1",
            facing("south", &[(7, 1, 1), (7, 2, 1), (7, 3, 1), (7, 4, 1)]),
        ),
    ] {
        let src = house(&format!("ladder {line}"), "");
        assert_eq!(facings(&src, "ladder"), built, "{line}");
        assert_eq!(holes(&src, 4), [], "{line}");
    }
}

/// [`house`] with a third storey, `level id=loft y=8`, whose floor is laid too.
fn three_storeys(members: &str, above: &str) -> String {
    format!(
        "{}  level id=loft y=8\n    floor mat_slot=floor\n    walls mat_slot=wall height=3\n",
        house(members, above),
    )
}

#[test]
fn a_flight_climbs_from_its_own_storey_to_the_next_one_up_or_to_the_level_it_names() {
    let rows = |src: &str| -> Vec<u32> {
        facings(src, "ladder")
            .iter()
            .map(|((_, y, _), _)| *y)
            .collect()
    };
    let src = three_storeys("ladder at=inside.left offset=3", "");
    assert_eq!(rows(&src), [1, 2, 3, 4]);
    let src = three_storeys("", "ladder at=inside.left offset=3");
    assert_eq!(rows(&src), [5, 6, 7, 8]);
    let src = three_storeys("ladder at=inside.left offset=3 to_level=loft", "");
    assert_eq!(rows(&src), [1, 2, 3, 4, 5, 6, 7, 8]);
}

#[test]
fn flights_stacked_over_one_another_leave_each_other_room() {
    let line = "staircase at=inside.back offset=2";
    let src = three_storeys(line, line);
    assert_eq!(facings(&src, "oak_stairs").len(), 8);
}

#[test]
fn a_staircase_of_no_stair_is_refused_and_built_from_its_default() {
    let src = house("staircase at=inside.back offset=2 mat_slot=wall", "");
    let out = lowered(&src);
    assert_eq!(
        findings(&src, &out),
        [(
            DiagnosticCode::IncompatibleMaterial,
            "@stone",
            "staircase derives `facing` / `half` / `shape` from the way it climbs and \
             `minecraft:stone` is not a stair, so those states have nowhere to go",
            vec![
                "bind the slot to a `*_stairs` material — the registry pack's `roof.dark_wood`, \
                 `roof.light_wood`, `roof.warm_wood`, `roof.cool_wood` and `arch.default` all \
                 resolve to one",
                "reached through `mat_slot=wall`, so every member reading that slot has it too",
            ],
        )],
    );
    assert_eq!(cells_of(&out, "oak_stairs").len(), 4);
}

#[test]
fn a_struct_rises_to_the_last_step_of_a_flight() {
    let src = format!(
        "{THEME}struct s size=5x5\n  floor mat_slot=floor\n  ladder at=inside.back offset=2\n  \
         level y=6\n"
    );
    assert_eq!(only_structure(&lowered(&src)).dims.y, 7);
}

#[test]
fn a_facing_that_is_no_word_is_ignored() {
    let src = house("staircase at=inside.back offset=2 facing=3", "");
    let out = lowered(&src);
    assert_eq!(
        findings(&src, &out),
        [(
            DiagnosticCode::IgnoredArgument,
            "3",
            "`facing=` must be `left` or `right`, not integer `3`; the value was ignored",
            vec!["the staircase climbs toward the right end of its wall, as with `facing=right`"],
        )],
    );
    assert_eq!(cells_of(&out, "oak_stairs").len(), 4);
}

#[test]
fn a_line_that_names_no_way_up_is_refused() {
    const UPPER: &str = "`to_level=` takes the `id=` of a `level` above this one, and with none the \
                         next one up: `level id=upper y=4`";
    let refused: [(&str, &str, &[&str]); 11] = [
        (
            "staircase offset=2",
            "staircase has no `at=`, so nothing says which wall it sits by",
            &[INSIDE],
        ),
        (
            "ladder at=back.outside offset=2",
            "ladder stands outside its wall, where no `level` has a floor",
            &[INSIDE],
        ),
        (
            "staircase at=inside.bak offset=2",
            "staircase `at=inside.bak`: `bak` is not a wall side",
            &[
                "a side is one of front, back, left, right, as in `at=inside.front`",
                "did you mean `at=inside.back`?",
            ],
        ),
        (
            "ladder at=inside.back",
            "ladder has no `offset=`, so nothing says where along the wall it starts",
            &[
                "a ladder up to `level id=upper y=4` fits the back wall from `offset=1` to `offset=7`",
            ],
        ),
        (
            "staircase at=inside.back offset=0",
            "staircase `offset=0` is no cell inside the back wall",
            &[
                "a staircase up to `level id=upper y=4` fits the back wall from `offset=1` to \
               `offset=4`",
            ],
        ),
        (
            "staircase at=inside.back offset=6",
            "staircase climbs 4 rows to `level id=upper y=4`, a cell of the back wall for each, \
             and from `offset=6` it has 2 cells",
            &[
                "a staircase up to `level id=upper y=4` fits the back wall from `offset=1` to \
               `offset=4`",
            ],
        ),
        (
            "staircase at=inside.back offset=1 facing=left",
            "staircase climbs 4 rows to `level id=upper y=4`, a cell of the back wall for each, \
             and from `offset=1` it has 1 cell",
            &[
                "a staircase up to `level id=upper y=4` fits the back wall from `offset=4` to \
               `offset=7`",
            ],
        ),
        (
            "staircase at=inside.back offset=2 facing=west",
            "unknown staircase `facing=west`",
            &[
                "`facing=` takes one of right, left",
                "`facing=` names a way from the wall the staircase stands by, and `west` from the \
                 back wall is `facing=right`",
            ],
        ),
        (
            "ladder at=inside.back offset=2 to_level=uper",
            "ladder `to_level=uper`: no `level` of this body has `id=uper`",
            &["did you mean `to_level=upper`?", UPPER],
        ),
        (
            "ladder at=inside.back offset=2 to_level=4",
            "ladder `to_level=` must be the `id=` of a `level`, not integer `4`",
            &[UPPER],
        ),
        (
            "staircase at=inside.back offset=x",
            "staircase `offset=` must be a non-negative integer that fits in u32, not identifier \
             `x`",
            &["`offset=` counts cells along the wall from 0, its left end seen from outside"],
        ),
    ];
    for (line, primary, notes) in refused {
        assert_refused(&house(line, ""), line, primary, notes);
    }
}

#[test]
fn a_flight_with_no_level_above_it_is_refused() {
    const WRITE: &str = "a ladder climbs from the storey it is written in to a `level` above it: \
                         write that storey as `level id=upper y=N`, with `N` over 4";
    for (line, primary) in [
        (
            "ladder at=inside.back offset=2",
            "ladder has no `level` above it to climb to",
        ),
        (
            "ladder at=inside.back offset=2 to_level=upper",
            "ladder `to_level=upper` names `level id=upper y=4`, which is not above row 4, the \
             base row of the storey it stands on",
        ),
    ] {
        assert_refused(&house("", line), line, primary, &[WRITE]);
    }
}

#[test]
fn a_staircase_longer_than_its_wall_is_told_the_length_it_needs() {
    let tall = |size: &str, line: &str| {
        house(line, "")
            .replace("size=9x7", size)
            .replace("y=4", "y=6")
            .replace("height=4\n  staircase", "height=6\n  staircase")
    };
    let line = "staircase at=inside.left offset=1";
    assert_refused(
        &tall("size=9x7", line),
        line,
        "staircase climbs 6 rows to `level id=upper y=6`, a cell of the left wall for each, and \
         from `offset=1` it has 5 cells",
        &[
            "6 steps with a corner at each end need a wall 8 long, and the left wall is 7: grow \
           `size.h` to 8, lay it along the `front` or `back` wall, 9 long, or write a `ladder`, \
           which takes one cell of the wall",
        ],
    );
    let line = "staircase at=inside.back offset=1";
    assert_refused(
        &tall("size=7x7", line),
        line,
        "staircase climbs 6 rows to `level id=upper y=6`, a cell of the back wall for each, and \
         from `offset=1` it has 5 cells",
        &[
            "6 steps with a corner at each end need a wall 8 long, and the back wall is 7: grow \
           `size.w` to 8, or write a `ladder`, which takes one cell of the wall",
        ],
    );
}

#[test]
fn a_struct_with_no_interior_holds_no_flight() {
    let line = "ladder at=inside.back offset=1";
    let src = format!(
        "{THEME}struct s size=9x2\n  walls mat_slot=wall height=4\n  {line}\n  \
         level id=upper y=4\n    walls mat_slot=wall height=4\n"
    );
    assert_refused(
        &src,
        line,
        "ladder has no interior to stand in: the struct's size.h is 2",
        &[
            "an interior needs a size of at least 3 on both axes",
            "grow `size.h` to at least 3",
        ],
    );
}

#[test]
fn a_flight_in_a_cell_a_door_opens_onto_is_refused_with_the_nearest_clear_offset() {
    let src = |line: &str| house(&format!("door id=main side=front at=center\n  {line}"), "");
    for (line, primary, fix) in [
        (
            "staircase at=inside.front offset=3",
            "staircase stands at 4,2,5, a cell the `door id=main` opens onto",
            "from `offset=2` it keeps every door clear",
        ),
        (
            "ladder at=inside.front offset=4",
            "ladder stands at 4,1,5, a cell the `door id=main` opens onto",
            "from `offset=3` it keeps every door clear",
        ),
    ] {
        assert_refused(&src(line), line, primary, &["the door is cut here", fix]);
    }
    let over = src("staircase at=inside.front offset=2");
    assert_eq!(
        facings(&over, "oak_stairs").len(),
        4,
        "its third step stands over the door's two rows",
    );
}

#[test]
fn a_wall_with_a_door_in_the_way_of_every_offset_is_told_so() {
    let line = "staircase at=inside.front offset=1";
    let src =
        house(&format!("door side=front offset=2\n  {line}"), "").replace("size=9x7", "size=6x7");
    assert_refused(
        &src,
        line,
        "staircase stands at 2,2,5, a cell the `door` opens onto",
        &[
            "the door is cut here",
            "no `offset=` along the front wall keeps every door clear: lay the staircase along \
             another wall, or move the door",
        ],
    );
}

#[test]
fn a_flight_through_the_door_of_an_inner_wall_is_refused() {
    let line = "staircase at=inside.back offset=3";
    let src = house(
        &format!(
            "fill id=mid from=4,1,1 to=4,3,5 mat_slot=wall\n  door id=way side=mid offset=0\n  \
             {line}"
        ),
        "",
    );
    assert_refused(
        &src,
        line,
        "staircase stands at 5,1,1, a cell the `door id=way` opens onto",
        &[
            "the door is cut here",
            "from `offset=1` it keeps every door clear",
        ],
    );
}

#[test]
fn a_flight_that_climbs_into_what_it_does_not_cut_is_refused() {
    const STAIRCASE: &str = "a staircase needs the three rows over each step free, and the two \
                             over its last: move the staircase along its wall or to another one";
    const LADDER: &str = "a ladder needs the two rows over its top rung free: move the ladder \
                          along its wall or to another one";
    let staircase = "staircase id=up at=inside.back offset=2";
    let ladder = "ladder at=inside.back offset=5";
    for (src, line, primary, blocker, note) in [
        (
            house(&format!("column at=5,1,1 height=2\n  {staircase}"), ""),
            staircase,
            "staircase stands at 5,2,1, where the `column` stands",
            "the `column` in the way",
            STAIRCASE,
        ),
        (
            house(staircase, "fill id=store from=3,1,1 to=3,1,4 mat_slot=wall"),
            staircase,
            "staircase climbs into the `fill id=store` at 3,5,1, over its step at 3,4,1",
            "the `fill` in the way",
            STAIRCASE,
        ),
        (
            house(
                staircase,
                "staircase id=on at=inside.back offset=5 facing=left",
            ) + "  level id=loft y=8\n    floor mat_slot=floor\n",
            staircase,
            "staircase climbs into the `staircase id=on` at 4,6,1, over its step at 4,3,1",
            "the `staircase` in the way",
            STAIRCASE,
        ),
        (
            house(&format!("{staircase}\n  {ladder}"), ""),
            staircase,
            "staircase stands at 3,4,1, where the `ladder` stands",
            "the `ladder` in the way",
            STAIRCASE,
        ),
        (
            house(ladder, "").replace("walls mat_slot=wall height=4\n    \n", "roof kind=flat\n"),
            ladder,
            "ladder climbs into the `roof` at 3,5,1, over its top rung at 3,4,1",
            "the `roof` in the way",
            LADDER,
        ),
    ] {
        let out = lowered(&src);
        let found = findings(&src, &out);
        assert_eq!(
            found.first(),
            Some(&(
                DiagnosticCode::InvalidMember,
                line,
                primary,
                vec![blocker, note],
            )),
            "{src}",
        );
    }
}

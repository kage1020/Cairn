//! The `side=` of a `door` or `window` names an inner wall, a `fill` one cell thick, and a door's
//! `facing=` turns it through its wall (`spec/syntax` "Selectors").

use cairn_lang_core::DiagnosticCode;
use cairn_lang_core::block_array::BlockArrayIr;

use crate::common::{Finding, blocks_where, findings, lowered, only_structure};

const THEME: &str =
    "theme t:\n  slot wall -> @stone\n  slot glass -> @glass\n  slot post -> @spruce_log\n\n";

/// The note on a `side=` that names no wall.
const WALLS: &str = "`side=` takes front, back, left or right, or the `id=` of an inner wall, a \
                     `fill` one cell thick along x or z";

/// The note naming the inner walls of [`rooms`].
const HERE: &str = "the inner walls here are `side=mid` and `side=half`";

/// An inner wall across [`rooms`] between its side walls, 7 cells long.
const MID: &str = "fill id=mid from=1,1,3 to=7,4,3 mat_slot=wall";

/// A 9x7 struct with 4-row walls and two inner walls, `mid` along x and `half` along z, `members`
/// after them.
fn rooms(members: &str) -> String {
    format!(
        "{THEME}struct s size=9x7\n  walls mat_slot=wall height=4\n  {MID}\n  \
         fill id=half from=4,1,4 to=4,4,5 mat_slot=wall\n  {members}\n"
    )
}

/// The cells of `id` in `out`'s one structure, with the states they hold.
fn cells_of(out: &BlockArrayIr, id: &str) -> Vec<((u32, u32, u32), String)> {
    blocks_where(only_structure(out), |block| block.ends_with(id))
}

/// The doors `src` stands, each as its lower cell, its `facing` and its `hinge`.
fn doors(src: &str) -> Vec<((u32, u32, u32), String, String)> {
    let out = lowered(src);
    assert_eq!(findings(src, &out), Vec::<Finding<'_>>::new(), "{src}");
    let state = |text: &str, key: &str| {
        let (_, rest) = text.split_once(&format!("{key}=")).expect("a door state");
        rest.split([',', ']']).next().unwrap_or_default().to_owned()
    };
    cells_of(&out, "_door")
        .into_iter()
        .filter(|(_, text)| text.contains("half=lower"))
        .map(|(cell, text)| (cell, state(&text, "facing"), state(&text, "hinge")))
        .collect()
}

/// A door as [`doors`] gives it.
fn door(cell: (u32, u32, u32), facing: &str, hinge: &str) -> ((u32, u32, u32), String, String) {
    (cell, facing.to_owned(), hinge.to_owned())
}

/// The one finding `line` draws as the last member of [`rooms`], which builds no door or glass.
fn refused(line: &str) -> (DiagnosticCode, String, Vec<String>) {
    let src = rooms(line);
    let out = lowered(&src);
    let found = findings(&src, &out);
    assert_eq!(found.len(), 1, "{line}: {found:#?}");
    let (code, at, primary, notes) = &found[0];
    assert_eq!(*at, line.lines().last().unwrap_or_default().trim_start());
    assert_eq!(cells_of(&out, "_door"), [], "{line}");
    assert_eq!(cells_of(&out, "glass"), [], "{line}");
    (
        *code,
        (*primary).to_owned(),
        notes.iter().map(|note| (*note).to_owned()).collect(),
    )
}

/// Assert that `line` is refused with `primary` and `notes`.
fn assert_refused(line: &str, primary: &str, notes: &[&str]) {
    let notes = notes.iter().map(|note| (*note).to_owned()).collect();
    assert_eq!(
        refused(line),
        (DiagnosticCode::InvalidMember, primary.to_owned(), notes),
        "{line}",
    );
}

#[test]
fn a_door_in_an_inner_wall_counts_from_its_low_end_and_faces_as_the_front_or_left_wall() {
    for (line, cell, facing) in [
        ("door side=mid at=left", (1, 1, 3), "north"),
        ("door side=mid at=center", (4, 1, 3), "north"),
        ("door side=mid at=right", (7, 1, 3), "north"),
        ("door side=mid offset=2", (3, 1, 3), "north"),
        ("door side=half at=left", (4, 1, 4), "east"),
        ("door side=half offset=1", (4, 1, 5), "east"),
    ] {
        assert_eq!(doors(&rooms(line)), [door(cell, facing, "left")], "{line}");
    }
}

#[test]
fn a_door_cuts_only_its_two_cells_out_of_the_inner_wall() {
    let bare = cells_of(&lowered(&rooms("")), ":stone").len();
    let cut = cells_of(&lowered(&rooms("door side=mid at=center")), ":stone").len();
    assert_eq!(bare - cut, 2);
}

#[test]
fn an_inner_wall_running_into_the_outer_walls_keeps_its_openings_out_of_them() {
    const LONG: &str = "fill id=long from=0,1,1 to=8,4,1 mat_slot=wall";
    let through = |opening: &str| rooms(&format!("{LONG}\n  {opening}"));
    for (line, x) in [
        ("door side=long at=left", 1),
        ("door side=long at=right", 7),
    ] {
        assert_eq!(
            doors(&through(line)),
            [door((x, 1, 1), "north", "left")],
            "{line}",
        );
    }
    for (line, column) in [
        ("door side=long offset=0", 0),
        ("window side=long offset=0 y=2 size=1x1", 0),
        ("window side=long offset=7 y=2 size=2x1", 8),
        ("window side=long offset=2 y=2 size=1x1 repeat=3 step=3", 8),
    ] {
        let keyword = line.split(' ').next().unwrap_or_default();
        assert_refused(
            &format!("{LONG}\n  {line}"),
            &format!(
                "{keyword} is cut in column {column}, where the `long` wall meets an outer wall"
            ),
            &[&format!(
                "`offset=` counts from 0 at the wall's low x end, and a {keyword} is cut in \
                 columns 1 to 7 of the `long` wall"
            )],
        );
    }
    let src = through("window side=long offset=1 y=2 size=7x1 mat_slot=glass");
    let out = lowered(&src);
    assert_eq!(findings(&src, &out), []);
    assert_eq!(cells_of(&out, "glass").len(), 7);
}

#[test]
fn an_inner_wall_on_rows_with_no_outer_walls_takes_a_door_in_every_column() {
    let src = format!(
        "{THEME}struct s size=5x5\n  fill id=mid from=0,1,2 to=4,3,2 mat_slot=wall\n  \
         door side=mid at=left\n  door side=mid at=right\n  level y=3\n    \
         walls mat_slot=wall height=3\n"
    );
    assert_eq!(
        doors(&src),
        [
            door((0, 1, 2), "north", "right"),
            door((4, 1, 2), "north", "left"),
        ],
    );
}

#[test]
fn a_written_facing_turns_a_door_through_its_wall() {
    for (line, cell, facing) in [
        ("door side=mid at=center facing=south", (4, 1, 3), "south"),
        ("door side=mid at=center facing=north", (4, 1, 3), "north"),
        ("door side=half at=left facing=west", (4, 1, 4), "west"),
        ("door side=front at=center facing=south", (4, 1, 6), "south"),
        ("door side=right offset=2 facing=east", (8, 1, 4), "east"),
    ] {
        assert_eq!(doors(&rooms(line)), [door(cell, facing, "left")], "{line}");
    }
}

#[test]
fn a_pair_of_doors_hinges_on_its_outer_jambs_whichever_way_it_faces() {
    for (facing, hinges) in [("north", ["left", "right"]), ("south", ["right", "left"])] {
        let pair = rooms(&format!(
            "door side=mid offset=2 facing={facing}\n  door side=mid offset=3 facing={facing}"
        ));
        assert_eq!(
            doors(&pair),
            [
                door((3, 1, 3), facing, hinges[0]),
                door((4, 1, 3), facing, hinges[1]),
            ],
            "{facing}",
        );
    }
}

#[test]
fn a_facing_that_does_not_look_through_the_wall_is_refused() {
    assert_refused(
        "door side=mid at=center facing=east",
        "door `facing=east` looks along the wall the door is cut in",
        &["a door faces through its wall: write `facing=north` or `facing=south`, or drop it"],
    );
    assert_refused(
        "door side=left offset=2 facing=north",
        "door `facing=north` looks along the wall the door is cut in",
        &["a door faces through its wall: write `facing=east` or `facing=west`, or drop it"],
    );
    assert_refused(
        "door side=mid at=center facing=nort",
        "unknown door `facing=nort`",
        &[
            "`facing=` takes north or south",
            "did you mean `facing=north`?",
        ],
    );
}

#[test]
fn a_facing_that_is_no_word_leaves_the_door_as_its_wall_turns_it() {
    let src = rooms("door side=mid at=center facing=2");
    let out = lowered(&src);
    assert_eq!(
        findings(&src, &out),
        [(
            DiagnosticCode::IgnoredArgument,
            "2",
            "`facing=` must be `north`, `south`, `east` or `west`, not integer `2`; the value was \
             ignored",
            vec!["the door is built with the `facing` its wall gives"],
        )],
    );
    assert_eq!(cells_of(&out, "_door").len(), 2);
}

#[test]
fn a_window_in_an_inner_wall_cuts_its_series_or_its_mirrored_pair() {
    for (line, cells) in [
        (
            "window side=mid offset=1 y=2 size=1x1 repeat=3 step=2 mat_slot=glass",
            vec![(2, 2, 3), (4, 2, 3), (6, 2, 3)],
        ),
        (
            "window side=mid offset=0 y=3 size=2x1 sym=true mat_slot=glass",
            vec![(1, 3, 3), (2, 3, 3), (6, 3, 3), (7, 3, 3)],
        ),
        (
            "window side=half y=1 size=2x2 mat_slot=glass",
            vec![(4, 1, 4), (4, 1, 5), (4, 2, 4), (4, 2, 5)],
        ),
    ] {
        let src = rooms(line);
        let out = lowered(&src);
        assert_eq!(findings(&src, &out), [], "{line}");
        let glass: Vec<_> = cells_of(&out, "glass")
            .into_iter()
            .map(|(cell, _)| cell)
            .collect();
        assert_eq!(glass, cells, "{line}");
    }
}

#[test]
fn an_opening_under_a_level_is_cut_in_the_inner_wall_that_holds_its_rows() {
    let src = rooms(
        "level y=5\n    walls mat_slot=wall height=3\n    \
         fill id=upper from=1,1,2 to=7,3,2 mat_slot=wall\n    door side=upper at=center",
    );
    assert_eq!(doors(&src), [door((4, 6, 2), "north", "left")]);
    assert_refused(
        "level y=5\n    walls mat_slot=wall height=3\n    door side=mid at=center",
        "door stands at y=6..=7, and the `mid` wall it is cut in holds y=1..=4",
        &[
            "a door opens one row above the base of its `level`, or of the body outside one; \
             build the `fill` over that row and the one above, or move the door under the \
             `level` the `fill` stands on",
        ],
    );
}

#[test]
fn a_frame_rings_an_opening_in_an_inner_wall_on_that_wall_alone() {
    let src = rooms("window id=pane side=mid y=3 size=1x1 mat_slot=glass").replacen(
        "\n\n",
        "\n  window[id=pane] -> frame=@spruce_wood\n\n",
        1,
    );
    let out = lowered(&src);
    assert_eq!(findings(&src, &out), []);
    let frame: Vec<_> = cells_of(&out, "spruce_wood")
        .into_iter()
        .map(|(cell, _)| cell)
        .collect();
    assert_eq!(
        frame,
        [(1, 2, 3), (1, 4, 3), (2, 2, 3), (2, 3, 3), (2, 4, 3)],
    );
}

#[test]
fn a_beam_lies_over_a_door_in_an_inner_wall_along_that_wall() {
    let src = rooms("door id=pass side=half at=left\n  beam kind=pillar at=pass.top mat_slot=post");
    let out = lowered(&src);
    assert_eq!(findings(&src, &out), []);
    assert_eq!(
        cells_of(&out, "_log"),
        [(4, 3, 4), (4, 3, 5)].map(|cell| (cell, "minecraft:spruce_log[axis=z]".to_owned())),
    );

    let low = rooms(
        "fill id=low from=1,1,1 to=7,2,1 mat_slot=wall\n  door id=pass side=low at=center\n  \
         beam kind=pillar at=pass.top mat_slot=post",
    );
    let out = lowered(&low);
    assert_eq!(
        findings(&low, &out),
        [(
            DiagnosticCode::InvalidMember,
            "beam kind=pillar at=pass.top mat_slot=post",
            "beam `at=pass.top` would lie on row 3, above the door, and the `low` wall does not \
             reach that row",
            vec!["raise the `fill` with `id=low` to reach row 3, or lower the door"],
        )],
    );
    assert_eq!(cells_of(&out, "_log"), []);
}

#[test]
fn a_side_naming_no_wall_is_refused_with_the_inner_walls_there_are() {
    assert_refused(
        "door side=mit at=center",
        "unknown `side=mit`",
        &[WALLS, HERE, "did you mean `side=mid`?"],
    );
    assert_refused(
        "window y=1 size=1x1 mat_slot=glass",
        "window has no `side=`, so nothing says which wall it is cut in",
        &[WALLS, HERE],
    );
}

#[test]
fn an_id_that_names_no_wall_one_cell_thick_is_refused_with_what_it_names() {
    for (named, line, what) in [
        (
            "arch id=way from=1,1,1 to=3,3,1",
            "door side=way at=center",
            "the `arch` with that `id=`, not a wall",
        ),
        (
            "fill id=pool from=1,1,1 to=3,2,1 fluid=water",
            "door side=pool at=center",
            "a `fill` that pours water, not a wall",
        ),
        (
            "fill id=block from=1,1,1 to=3,3,2 mat_slot=wall",
            "door side=block at=center",
            "a `fill` 3x2 cells across, and a wall is 1 cell thick along x or z and longer than \
             that the other way",
        ),
        (
            "fill id=post from=1,1,1 to=1,3,1 mat_slot=wall",
            "door side=post at=center",
            "a `fill` 1x1 cells across, and a wall is 1 cell thick along x or z and longer than \
             that the other way",
        ),
        (
            "fill id=face from=1,1,6 to=7,4,6 mat_slot=wall",
            "window side=face y=1 size=1x1 mat_slot=glass",
            "a `fill` that lies in the struct's own walls, not an inner wall",
        ),
    ] {
        let name = named.split(['=', ' ']).nth(2).unwrap_or_default();
        assert_refused(
            &format!("{named}\n  {line}"),
            &format!("`side={name}` names {what}"),
            &[WALLS],
        );
    }
}

#[test]
fn a_wall_word_names_the_outer_wall_over_an_inner_wall_with_that_id() {
    let src = rooms("fill id=front from=1,1,1 to=7,4,1 mat_slot=wall\n  door side=front at=center");
    assert_eq!(doors(&src), [door((4, 1, 6), "north", "left")]);
}

#[test]
fn an_opening_off_its_inner_wall_is_refused_with_the_cells_the_wall_holds() {
    let columns = "`offset=` counts from 0 at the wall's low x end, and a door is cut in columns \
                   0 to 6 of the `mid` wall";
    assert_refused(
        "door side=mid offset=7",
        "door has `offset=7`, past the end of the `mid` wall (length 7)",
        &[columns],
    );
    assert_refused(
        "door side=mid at=middle",
        "door has `at=middle`, which is not one of center, left, right",
        &[&format!(
            "name the door's column once, with `at=center`, `at=left` or `at=right`, or with \
             `offset=N`; {columns}"
        )],
    );
    assert_refused(
        "window side=mid offset=6 y=1 size=2x1 mat_slot=glass",
        "window extends beyond the `mid` wall (offset=6 size=2x1 repeat=1 step=0, wall length=7)",
        &[
            "the window ends at `offset + size.w`, which must be at most 7; lower `offset=` or \
             narrow `size=`",
        ],
    );
    assert_refused(
        "window side=mid y=4 size=1x2 mat_slot=glass",
        "window rows y=4..=5 are not all inside the `mid` wall, which holds y=1..=4",
        &[
            "move the window with `y=`, shorten it with `size=`, or raise the `fill`, so that it \
             holds every row the window cuts",
        ],
    );
}

#[test]
fn an_opening_in_a_fill_that_is_not_built_waits_for_it() {
    let src =
        rooms("fill id=gone from=1,1,1 to=7,4,1 mat_slot=nowhere\n  door side=gone at=center");
    let out = lowered(&src);
    let found: Vec<_> = findings(&src, &out)
        .into_iter()
        .filter(|(_, at, ..)| at.starts_with("door"))
        .collect();
    assert_eq!(
        found,
        [(
            DiagnosticCode::DeferredMember,
            "door side=gone at=center",
            "door is cut in the `gone` wall, a `fill` that is not built",
            vec!["the door is cut once the `fill` is built; see the finding on its line"],
        )],
    );
    assert_eq!(cells_of(&out, "_door"), []);
}

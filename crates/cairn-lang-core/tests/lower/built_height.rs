//! A struct is as tall as what its members build, and a roof with no walls under it seats on the
//! columns (`spec/compilation` "Level grouping and volume derivation").

use cairn_lang_core::DiagnosticCode;
use cairn_lang_core::block_array::Dims;

use crate::common::{findings, layer, lowered, notes, only_structure, slice};

const THEME: &str = "theme t:\n  slot wall -> @cobblestone\n  slot post -> @stone\n  \
                     slot roof -> @oak_planks\n\n";

/// A 5x3 struct under [`THEME`] holding `members`.
fn held(members: &str) -> String {
    format!("{THEME}struct s size=5x3\n  {members}\n")
}

/// The height `members` give a 5x3 struct, with no finding.
fn height(members: &str) -> u32 {
    let src = held(members);
    let out = lowered(&src);
    assert_eq!(findings(&src, &out), [], "{src}");
    let Dims { x, y, z } = only_structure(&out).dims;
    assert_eq!((x, z), (5, 3), "{src}");
    y
}

#[test]
fn each_member_that_names_its_own_rows_raises_the_struct_to_the_highest() {
    for (members, rows) in [
        ("fill from=0,7,0 to=4,2,0 mat_slot=wall", 8),
        ("fill fluid=water from=0,0,0 to=0,3,0", 4),
        ("column at=1,2,1 height=4 mat_slot=post", 6),
        (
            "column at=0,0,0 height=2 repeat=3 step=1,2,0 mat_slot=post",
            6,
        ),
        ("raw_block mat=minecraft:stone at=1,4,1", 5),
        ("raw_fill mat=minecraft:stone from=0,0,0 to=0,6,2", 7),
        (
            "raw_repeat count=3 step=0,2,0\n    raw_fill mat=minecraft:stone from=0,0,0 to=1,1,0",
            6,
        ),
        (
            "fill from=0,0,0 to=4,0,2 mat_slot=wall\n  place use=table at=1,1,1",
            3,
        ),
        (
            "fill from=0,0,0 to=4,0,2 mat_slot=wall\n  place use=bookcase at=inside.back offset=2",
            3,
        ),
        ("level y=5\n    fill from=0,1,0 to=4,1,0 mat_slot=wall", 7),
        ("raw_block mat=minecraft:stone at=1,4,1 origin=imported", 5),
    ] {
        assert_eq!(height(members), rows, "{members}");
    }
}

#[test]
fn a_member_that_hangs_on_a_wall_or_cuts_one_raises_nothing() {
    for (line, primary) in [
        (
            "pressure_plate at=inside.front offset=2 y=6",
            "pressure_plate y=6 does not fit in the struct (dims.y=3)",
        ),
        (
            "arch from=1,5,0 to=3,6,0",
            "arch `to=3,6,0` does not fit in the struct (dims.y=3)",
        ),
    ] {
        let src = held(&format!("walls mat_slot=wall height=2\n  {line}"));
        let out = lowered(&src);
        let found: Vec<_> = findings(&src, &out)
            .into_iter()
            .map(|(code, at, said, _)| (code, at, said))
            .collect();
        assert_eq!(found, [(DiagnosticCode::InvalidMember, line, primary)]);
        assert_eq!(only_structure(&out).dims.y, 3);
    }
}

#[test]
fn every_member_that_stands_at_a_triple_raises_the_struct_to_its_row() {
    for line in [
        "repeater at=1,4,1 facing=north",
        "comparator at=1,4,1 facing=north",
        "redstone_torch at=1,4,1",
        "redstone_dust at=1,4,1",
        "trapdoor at=1,4,1 facing=north",
        "note_block at=1,4,1",
        "sign at=1,4,1 text=\"up\"",
        "bed at=1,4,1 facing=east",
        "painting at=1,4,1 facing=north variant=kebab",
        "item_frame at=1,4,1 facing=north",
        "armor_stand at=1,4,1",
        "villager at=1,4,1",
        "text_display at=1,4,1 text=\"up\"",
        "block_display at=1,4,1 mat_slot=wall",
        "item_display at=1,4,1 item=apple",
        "hologram at=1,4,1 mat_slot=label text=\"up\"",
        "spawn at=1,4,1 type=cat",
    ] {
        let src = held(line).replace("\n\n", "\n  slot label -> text_display\n\n");
        let out = lowered(&src);
        assert_eq!(findings(&src, &out), [], "{line}");
        assert_eq!(only_structure(&out).dims.y, 5, "{line}");
    }
}

/// The height of a 7x5 struct under `theme` holding `walls` three rows high and `line`, and every
/// finding on `line`, then every one on the plate beside it on row 6, told by `true`.
fn beside_a_plate(theme: &str, line: &str) -> (u32, Vec<(DiagnosticCode, bool)>) {
    let src = format!(
        "{theme}def post size=1x1:\n  fill mat_slot=post from=0,0,0 to=0,5,0\n\n\
         struct s size=7x5\n  walls mat_slot=wall height=3\n  \
         pressure_plate at=inside.front offset=2 y=6\n  {line}\n",
    );
    let out = lowered(&src);
    let mut found: Vec<_> = out
        .diagnostics
        .iter()
        .filter(|d| d.code != DiagnosticCode::NoThemeBound)
        .map(|d| (d.code, slice(&src, d).starts_with("pressure_plate")))
        .collect();
    found.sort_by_key(|&(_, plate)| plate);
    (only_structure(&out).dims.y, found)
}

#[test]
fn a_refused_member_raises_nothing() {
    for line in [
        "fill from=0,0,0 to=9,8,2 mat_slot=wall",
        "fill fluid=lava from=1,0,1 to=1,9,1",
        "raw_block mat=@stone at=1,9,1",
        "note_block at=1,9,1 note=99",
        "item_frame at=1,9,1",
        "chest at=1,9,1",
        "button at=1,9,1",
        "place use=table at=9,9,9",
        "place use=table at=1,9,1 facing=up",
        "place use=table at=inside.back offset=0 y=9",
        "place use=table at=front.outside offset=2 y=9",
    ] {
        assert_eq!(
            beside_a_plate(THEME, line),
            (
                4,
                vec![
                    (DiagnosticCode::InvalidMember, false),
                    (DiagnosticCode::InvalidMember, true),
                ],
            ),
            "{line}",
        );
    }
}

#[test]
fn a_member_that_waits_on_a_slot_raises_nothing() {
    for (theme, line, rows) in [
        (THEME, "fill from=1,0,1 to=1,9,1 mat_slot=nothing", 4),
        ("", "hologram at=1,9,1 mat_slot=label text=\"up\"", 1),
        ("", "place use=post at=1,9,1", 1),
        ("", "place use=post at=inside.back offset=2 y=9", 1),
        ("", "block_display at=1,5000000000,1 mat_slot=post", 1),
    ] {
        assert_eq!(
            beside_a_plate(theme, line),
            (rows, vec![(DiagnosticCode::DeferredMember, true)]),
            "{line}",
        );
    }
}

#[test]
fn every_refused_member_leaves_the_struct_at_the_height_of_the_ones_that_build() {
    let src = held(
        "note_block at=1,9,1 note=99\n  raw_block mat=minecraft:stone at=1,4,1\n  \
         place use=table at=9,7,9",
    );
    let out = lowered(&src);
    let found: Vec<_> = findings(&src, &out)
        .into_iter()
        .map(|(code, at, ..)| (code, at))
        .collect();
    assert_eq!(
        found,
        [
            (DiagnosticCode::InvalidMember, "note_block at=1,9,1 note=99"),
            (DiagnosticCode::InvalidMember, "place use=table at=9,7,9"),
        ],
    );
    assert_eq!(only_structure(&out).dims.y, 5);
}

#[test]
fn a_chimney_and_a_parapet_stand_above_the_roof_that_seats_on_the_walls() {
    let src = held(
        "walls mat_slot=wall height=1\n  roof kind=flat mat_slot=roof\n  \
         fill from=0,3,0 to=4,3,0 mat_slot=wall\n  column at=2,3,2 height=2 mat_slot=post",
    );
    let out = lowered(&src);
    assert_eq!(findings(&src, &out), []);
    let array = only_structure(&out);
    assert_eq!(array.dims.y, 5);
    assert_eq!(layer(array, 2), ["+++++"; 3]);
    assert_eq!(layer(array, 3), ["#####", ".....", "..=.."]);
    assert_eq!(layer(array, 4), [".....", ".....", "..=.."]);
}

#[test]
fn a_roof_with_no_walls_under_it_seats_on_the_tallest_column() {
    let posts = "column at=0,1,0 height=3 repeat=2 step=4,0,0 mat_slot=post\n  \
                 column at=0,1,2 height=2 repeat=2 step=4,0,0 mat_slot=post";
    let src = held(&format!("{posts}\n  roof kind=flat mat_slot=roof"));
    let out = lowered(&src);
    assert_eq!(findings(&src, &out), []);
    let array = only_structure(&out);
    assert_eq!(array.dims.y, 5);
    assert_eq!(layer(array, 3), ["=...=", ".....", "....."]);
    assert_eq!(layer(array, 4), ["+++++"; 3]);
}

#[test]
fn a_roof_over_walls_and_columns_seats_on_the_walls() {
    let src = held(
        "walls mat_slot=wall height=2\n  column at=2,1,1 height=5 mat_slot=post\n  \
         roof kind=flat mat_slot=roof",
    );
    let out = lowered(&src);
    let array = only_structure(&out);
    assert_eq!(layer(array, 3), ["+++++"; 3]);
    assert_eq!(array.dims.y, 6);
}

#[test]
fn a_roof_with_neither_walls_nor_columns_lies_on_the_floor() {
    let src = held("fill from=0,0,0 to=4,0,2 mat_slot=wall\n  roof kind=flat mat_slot=roof");
    let out = lowered(&src);
    assert_eq!(layer(only_structure(&out), 1), ["+++++"; 3]);
}

#[test]
fn a_refusal_above_a_struct_with_no_walls_does_not_ask_for_them() {
    let line = "stair kind=stairs side=front y=9 mat_slot=post";
    let src = held(&format!(
        "column at=1,1,1 height=2 mat_slot=post\n  \
         roof kind=flat mat_slot=roof overhang=1\n  {line}"
    ));
    let out = lowered(&src);
    let [found] = &out.diagnostics[..] else {
        panic!("{:#?}", out.diagnostics);
    };
    assert_eq!(slice(&src, found), line);
    assert_eq!(
        notes(found),
        [
            "the struct's top row is 3",
            "lower the stair or its `level`, or stand a `column` or a `fill` to reach its row",
        ],
    );
}

#[test]
fn a_member_above_a_fill_that_paints_nothing_waits_on_that_fill() {
    let plate = "pressure_plate at=inside.front offset=2 y=6";
    let src = held(&format!(
        "walls mat_slot=wall height=2\n  fill from=1,0,1 to=1,8,1 mat_slot=nothing\n  {plate}"
    ));
    let out = lowered(&src);
    let found: Vec<_> = findings(&src, &out)
        .into_iter()
        .filter(|(_, at, ..)| *at == plate)
        .collect();
    assert_eq!(
        found,
        [(
            DiagnosticCode::DeferredMember,
            plate,
            "pressure_plate y=6 does not fit in the struct (dims.y=3)",
            vec![
                "a `fill` that would reach this row builds nothing; the plate fits once every slot \
                 it reads resolves",
            ],
        )],
    );
}

#[test]
fn a_member_above_unpainted_walls_waits_on_them_and_not_on_a_floor_below_it() {
    let plate = "pressure_plate at=inside.front offset=2 y=2";
    let src =
        format!("struct s size=7x5\n  floor mat_slot=f\n  walls mat_slot=w height=3\n  {plate}\n");
    let out = lowered(&src);
    let found: Vec<_> = findings(&src, &out)
        .into_iter()
        .filter(|(_, at, ..)| *at == plate)
        .map(|(.., notes)| notes)
        .collect();
    assert_eq!(
        found,
        [vec![
            "a `walls` member that would reach this row paints nothing; the plate fits once that \
             member's material resolves to a block",
        ]],
    );
}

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
fn a_member_that_builds_nothing_raises_nothing() {
    let unbound = "fill from=0,0,0 to=4,8,2 mat_slot=nothing";
    let outside = "fill from=0,0,0 to=9,8,2 mat_slot=wall";
    for line in [unbound, outside] {
        let src = held(&format!("walls mat_slot=wall height=2\n  {line}"));
        assert_eq!(only_structure(&lowered(&src)).dims.y, 3, "{line}");
    }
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
                "a `floor` or `fill` that would reach this row paints nothing; the plate fits once \
                 that member's material resolves to a block",
            ],
        )],
    );
}

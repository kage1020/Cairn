//! Transliterating hand-built grids.

use indexmap::IndexMap;

use super::{
    AirChunk, BlockGrid, BlockGridError, GridEntry, GridUnit, Stamp, TransliterateError,
    Transliteration, UnspellablePart, WrittenBody, transliterate, unit_names,
};
use crate::CAIRN_VERSION;
use crate::block_array::{
    BlockIdSet, BlockState, Dims, DomainFault, Faces, JoinKind, Joins, OutOfDomain, PaletteIndex,
    StateDomain, TargetRegistry,
};
use crate::edition::Edition;

/// A target that declares a few blocks, joins panes to stone and builds no log on a `w` axis.
struct Panes {
    ids: Vec<String>,
}

impl Panes {
    fn new() -> Self {
        let ids = ["air", "glass_pane", "oak_log", "stone"];
        Self {
            ids: ids.iter().map(|id| format!("minecraft:{id}")).collect(),
        }
    }
}

impl TargetRegistry for Panes {
    fn lookup(&self, _token: &str) -> Option<BlockState> {
        None
    }

    fn known_tokens(&self) -> Vec<String> {
        Vec::new()
    }

    fn block_ids(&self) -> Option<BlockIdSet<'_>> {
        Some(BlockIdSet::new("test 1.0", &self.ids))
    }

    fn state_domain(&self, state: &BlockState) -> StateDomain {
        let axis = state.properties.get("axis").filter(|axis| *axis == "w");
        StateDomain::Checked(
            axis.map(|axis| OutOfDomain {
                key: "axis".to_owned(),
                value: axis.clone(),
                fault: DomainFault::ValueOutside {
                    values: ["x", "y", "z"].map(str::to_owned).to_vec(),
                },
                valid_at: Vec::new(),
            })
            .into_iter()
            .collect(),
        )
    }

    fn joins(&self, state: &BlockState) -> Option<Joins> {
        Some(match state.id.as_str() {
            "minecraft:glass_pane" => Joins {
                kind: Some(JoinKind::Pane),
                ..Joins::default()
            },
            "minecraft:stone" => Joins {
                sturdy: Faces::ALL,
                ..Joins::default()
            },
            _ => Joins::default(),
        })
    }
}

/// `id[key=value,...]` as a state.
fn state(spelled: &str) -> BlockState {
    let (id, rest) = spelled.split_once('[').unwrap_or((spelled, ""));
    let mut out = BlockState::bare(id);
    for pair in rest
        .trim_end_matches(']')
        .split(',')
        .filter(|p| !p.is_empty())
    {
        let (key, value) = pair.split_once('=').expect("key=value");
        out.properties.insert(key.to_owned(), value.to_owned());
    }
    out
}

/// A grid of `dims` from one character per cell, `x` fastest then `z` then `y`, each character's
/// block given by `legend`; `.` is air.
fn grid(dims: Dims, cells: &str, legend: &[(char, GridEntry)]) -> BlockGrid {
    let mut palette = vec![GridEntry::exact(BlockState::air())];
    palette.extend(legend.iter().map(|(_, entry)| entry.clone()));
    let voxels: Vec<PaletteIndex> = cells
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| {
            let slot = legend
                .iter()
                .position(|(mark, _)| *mark == c)
                .map_or(0, |i| i + 1);
            PaletteIndex(u16::try_from(slot).expect("a small legend"))
        })
        .collect();
    BlockGrid::new(dims, palette, voxels).expect("the picture covers the grid")
}

fn stone() -> (char, GridEntry) {
    ('s', GridEntry::exact(state("minecraft:stone")))
}

fn pane(mark: char, sides: &str) -> (char, GridEntry) {
    let spelled = format!("minecraft:glass_pane[{sides},waterlogged=false]");
    (mark, GridEntry::exact(state(&spelled)))
}

fn java() -> Stamp {
    Stamp {
        edition: Edition::Java,
        mc_version: "1.21.4".to_owned(),
        saved_there: true,
        comment: vec!["from a test".to_owned()],
    }
}

fn unit(name: &str, grid: BlockGrid) -> GridUnit {
    GridUnit {
        name: name.to_owned(),
        grid,
        corner: (0, 0, 0),
        comment: Vec::new(),
    }
}

fn written(units: &[GridUnit]) -> Transliteration {
    transliterate(units, &java(), &Panes::new()).unwrap_or_else(|e| panic!("{e}"))
}

fn refused(units: &[GridUnit]) -> TransliterateError {
    refused_at(&java(), units)
}

fn refused_at(stamp: &Stamp, units: &[GridUnit]) -> TransliterateError {
    match transliterate(units, stamp, &Panes::new()) {
        Ok(out) => panic!("expected a refusal, wrote:\n{}", out.source),
        Err(error) => error,
    }
}

/// The source after its header.
fn body(out: &Transliteration) -> &str {
    let start = out.source.find("\n\n").expect("a header and a body");
    &out.source[start + 2..]
}

#[test]
fn a_box_repeated_at_a_step_folds_into_a_raw_repeat_and_an_air_block_sizes_the_empty_top() {
    let mut row = unit(
        "row",
        grid(Dims { x: 7, y: 2, z: 1 }, "s.s.s.s .......", &[stone()]),
    );
    row.comment = vec!["region `Row`\nat 0,0,0".to_owned()];
    let out = written(&[row]);
    assert_eq!(
        out.source,
        format!(
            "# from a test\n\
             @cairn {CAIRN_VERSION}\n\
             @requires java version>=1.21.4\n\
             @intended_targets [\"1.21.4\"]\n\
             \n\
             # region `Row` at 0,0,0\n\
             struct row size=7x1\n  \
               raw_repeat count=4 step=2,0,0\n    \
                 raw_block mat=minecraft:stone at=0,0,0 origin=imported\n  \
               raw_block mat=minecraft:air at=0,1,0 origin=imported\n"
        )
    );
    assert_eq!(
        out.bodies,
        [WrittenBody {
            name: "row".to_owned(),
            chunks: Vec::new(),
            lines: 3,
        }]
    );
    assert_eq!(out.warnings, []);
}

#[test]
fn a_box_grows_along_x_then_z_then_y() {
    let out = written(&[unit(
        "slab",
        grid(Dims { x: 2, y: 2, z: 2 }, "ss ss s. ..", &[stone()]),
    )]);
    assert_eq!(
        body(&out),
        "struct slab size=2x2\n  \
           raw_fill mat=minecraft:stone from=0,0,0 to=1,0,1 origin=imported\n  \
           raw_block mat=minecraft:stone at=0,1,0 origin=imported\n"
    );
}

#[test]
fn a_connection_state_the_compile_derives_back_is_left_out() {
    let out = written(&[unit(
        "pane",
        grid(
            Dims { x: 3, y: 1, z: 2 },
            "sps s.s",
            &[
                stone(),
                pane('p', "east=true,north=false,south=false,west=true"),
            ],
        ),
    )]);
    assert_eq!(
        body(&out),
        "struct pane size=3x2\n  \
           raw_repeat count=2 step=2,0,0\n    \
             raw_fill mat=minecraft:stone from=0,0,0 to=0,0,1 origin=imported\n  \
           raw_block mat=minecraft:glass_pane[waterlogged=false] at=1,0,0 origin=imported\n"
    );
}

#[test]
fn a_cell_whose_stored_connections_the_compile_would_not_derive_writes_them_all() {
    let out = written(&[unit(
        "panes",
        grid(
            Dims { x: 4, y: 1, z: 1 },
            "sp.p",
            &[
                stone(),
                pane('p', "east=false,north=false,south=false,west=true"),
            ],
        ),
    )]);
    assert_eq!(
        body(&out),
        "struct panes size=4x1\n  \
           raw_block mat=minecraft:stone at=0,0,0 origin=imported\n  \
           raw_block mat=minecraft:glass_pane[waterlogged=false] at=1,0,0 origin=imported\n  \
           raw_block mat=minecraft:glass_pane[east=false,north=false,south=false,\
           waterlogged=false,west=true] at=3,0,0 origin=imported\n"
    );
}

#[test]
fn a_connection_state_the_grid_leaves_out_is_written_at_its_default_where_the_compile_derives_another()
 {
    let bare = GridEntry {
        defaults: ["east", "north", "south", "west"]
            .map(|side| (side.to_owned(), "false".to_owned()))
            .into(),
        ..GridEntry::exact(state("minecraft:glass_pane[waterlogged=false]"))
    };
    let out = written(&[unit(
        "panes",
        grid(Dims { x: 4, y: 1, z: 1 }, "sp.p", &[stone(), ('p', bare)]),
    )]);
    assert_eq!(
        body(&out),
        "struct panes size=4x1\n  \
           raw_block mat=minecraft:stone at=0,0,0 origin=imported\n  \
           raw_block mat=minecraft:glass_pane[east=false,north=false,south=false,\
           waterlogged=false,west=false] at=1,0,0 origin=imported\n  \
           raw_block mat=minecraft:glass_pane[waterlogged=false] at=3,0,0 origin=imported\n"
    );
}

#[test]
fn a_state_at_its_default_or_one_the_target_does_not_read_is_left_out() {
    let log = GridEntry {
        state: state("minecraft:oak_log[axis=y,lit=false]"),
        defaults: IndexMap::from([("axis".to_owned(), "y".to_owned())]),
        unread: vec!["lit".to_owned()],
        needed: Vec::new(),
    };
    let tilted = GridEntry {
        state: state("minecraft:oak_log[axis=x,lit=true]"),
        ..log.clone()
    };
    let out = written(&[unit(
        "logs",
        grid(
            Dims { x: 2, y: 1, z: 1 },
            "lt",
            &[('l', log), ('t', tilted)],
        ),
    )]);
    assert_eq!(
        body(&out),
        "struct logs size=2x1\n  \
           raw_block mat=minecraft:oak_log at=0,0,0 origin=imported\n  \
           raw_block mat=minecraft:oak_log[axis=x] at=1,0,0 origin=imported\n"
    );
}

#[test]
fn a_state_the_target_needs_is_written_at_its_default() {
    let log = GridEntry {
        state: state("minecraft:oak_log[axis=y,lit=false]"),
        defaults: IndexMap::from([
            ("axis".to_owned(), "y".to_owned()),
            ("lit".to_owned(), "false".to_owned()),
        ]),
        unread: Vec::new(),
        needed: vec!["axis".to_owned()],
    };
    let out = written(&[unit(
        "log",
        grid(Dims { x: 1, y: 1, z: 1 }, "l", &[('l', log)]),
    )]);
    assert_eq!(
        body(&out),
        "struct log size=1x1\n  \
           raw_block mat=minecraft:oak_log[axis=y] at=0,0,0 origin=imported\n"
    );
}

#[test]
fn a_grid_past_the_chunk_footprint_is_written_as_a_site_of_full_height_columns() {
    let cells = format!("{}{}", "s".repeat(49 * 49), ".".repeat(49 * 49));
    let out = written(&[unit(
        "big",
        grid(Dims { x: 49, y: 2, z: 49 }, &cells, &[stone()]),
    )]);
    assert_eq!(
        body(&out),
        "theme imported\n\
         \n\
         def big_x0_z0 size=48x48\n  \
           raw_fill mat=minecraft:stone from=0,0,0 to=47,0,47 origin=imported\n  \
           raw_block mat=minecraft:air at=0,1,0 origin=imported\n\
         \n\
         def big_x0_z1 size=48x1\n  \
           raw_fill mat=minecraft:stone from=0,0,0 to=47,0,0 origin=imported\n  \
           raw_block mat=minecraft:air at=0,1,0 origin=imported\n\
         \n\
         def big_x1_z0 size=1x48\n  \
           raw_fill mat=minecraft:stone from=0,0,0 to=0,0,47 origin=imported\n  \
           raw_block mat=minecraft:air at=0,1,0 origin=imported\n\
         \n\
         def big_x1_z1 size=1x1\n  \
           raw_block mat=minecraft:stone at=0,0,0 origin=imported\n  \
           raw_block mat=minecraft:air at=0,1,0 origin=imported\n\
         \n\
         site big\n  \
           place id=big_x0_z1 use=big_x0_z1 theme=imported at=origin\n  \
           place id=big_x0_z0 use=big_x0_z0 theme=imported north_of=big_x0_z1 gap=0\n  \
           place id=big_x1_z0 use=big_x1_z0 theme=imported east_of=big_x0_z0 gap=0\n  \
           place id=big_x1_z1 use=big_x1_z1 theme=imported east_of=big_x0_z1 gap=0\n"
    );
    let chunks = ["big_x0_z0", "big_x0_z1", "big_x1_z0", "big_x1_z1"];
    assert_eq!(
        out.bodies,
        [WrittenBody {
            name: "big".to_owned(),
            chunks: chunks.map(str::to_owned).to_vec(),
            lines: 8,
        }]
    );
}

/// One character per cell of a grid of `dims` one block high, as [`grid`] reads them: stone at each
/// of `stones`, given as `(x, z)`, and air elsewhere.
fn flat(dims: Dims, stones: &[(u32, u32)]) -> String {
    (0..dims.z)
        .flat_map(|z| (0..dims.x).map(move |x| (x, z)))
        .map(|cell| if stones.contains(&cell) { 's' } else { '.' })
        .collect()
}

/// The names of the chunks of `unit` a transliteration leaves out.
fn air_names(unit: &GridUnit) -> Vec<String> {
    unit.air_chunks()
        .into_iter()
        .map(|chunk| chunk.name)
        .collect()
}

#[test]
fn a_chunk_of_air_alone_between_two_written_is_left_out_and_the_one_past_it_placed_at_its_gap() {
    let dims = Dims { x: 97, y: 1, z: 1 };
    let wide = unit(
        "wide",
        grid(dims, &flat(dims, &[(0, 0), (96, 0)]), &[stone()]),
    );
    let out = written(std::slice::from_ref(&wide));
    assert_eq!(
        body(&out),
        "theme imported\n\
         \n\
         def wide_x0_z0 size=48x1\n  \
           raw_block mat=minecraft:stone at=0,0,0 origin=imported\n\
         \n\
         def wide_x2_z0 size=1x1\n  \
           raw_block mat=minecraft:stone at=0,0,0 origin=imported\n\
         \n\
         site wide\n  \
           place id=wide_x0_z0 use=wide_x0_z0 theme=imported at=origin\n  \
           place id=wide_x2_z0 use=wide_x2_z0 theme=imported east_of=wide_x0_z0 gap=48\n"
    );
    assert_eq!(
        out.bodies,
        [WrittenBody {
            name: "wide".to_owned(),
            chunks: vec!["wide_x0_z0".to_owned(), "wide_x2_z0".to_owned()],
            lines: 2,
        }]
    );
    assert_eq!(
        wide.air_chunks(),
        [AirChunk {
            name: "wide_x1_z0".to_owned(),
            origin: (48, 0, 0),
            dims: Dims { x: 48, y: 1, z: 1 },
        }]
    );
}

#[test]
fn the_first_column_and_row_holding_a_block_reach_back_over_the_air_before_them() {
    let late = Dims { x: 49, y: 1, z: 1 };
    let dims = Dims { x: 97, y: 1, z: 97 };
    let units = [
        unit("late", grid(late, &flat(late, &[(48, 0)]), &[stone()])),
        unit(
            "big",
            grid(
                dims,
                &flat(dims, &[(50, 50), (96, 60), (60, 96)]),
                &[stone()],
            ),
        ),
    ];
    let out = written(&units);
    assert_eq!(
        body(&out),
        "theme imported\n\
         \n\
         def late_x1_z0 size=49x1\n  \
           raw_block mat=minecraft:stone at=48,0,0 origin=imported\n\
         \n\
         site late\n  \
           place id=late_x1_z0 use=late_x1_z0 theme=imported at=origin\n\
         \n\
         def big_x1_z1 size=96x96\n  \
           raw_block mat=minecraft:stone at=50,0,50 origin=imported\n\
         \n\
         def big_x1_z2 size=96x1\n  \
           raw_block mat=minecraft:stone at=60,0,0 origin=imported\n\
         \n\
         def big_x2_z1 size=1x96\n  \
           raw_block mat=minecraft:stone at=0,0,60 origin=imported\n\
         \n\
         site big\n  \
           place id=big_x1_z2 use=big_x1_z2 theme=imported at=origin\n  \
           place id=big_x1_z1 use=big_x1_z1 theme=imported north_of=big_x1_z2 gap=0\n  \
           place id=big_x2_z1 use=big_x2_z1 theme=imported east_of=big_x1_z1 gap=0\n"
    );
    assert_eq!(
        units.each_ref().map(air_names),
        [Vec::new(), vec!["big_x2_z2".to_owned()]]
    );
}

#[test]
fn a_chunk_is_placed_from_the_nearest_written_west_of_it_else_the_nearest_south_of_it() {
    let row = Dims { x: 193, y: 1, z: 1 };
    let column = Dims { x: 1, y: 1, z: 193 };
    let units = [
        unit(
            "row",
            grid(row, &flat(row, &[(0, 0), (48, 0), (192, 0)]), &[stone()]),
        ),
        unit(
            "column",
            grid(
                column,
                &flat(column, &[(0, 0), (0, 48), (0, 192)]),
                &[stone()],
            ),
        ),
    ];
    let site = |out: &Transliteration, name: &str| -> Vec<String> {
        let start = out.source.find(&format!("site {name}\n")).expect("a site");
        out.source[start..]
            .lines()
            .skip(1)
            .take_while(|line| line.starts_with("  "))
            .map(str::to_owned)
            .collect()
    };
    let out = written(&units);
    assert_eq!(
        [site(&out, "row"), site(&out, "column")],
        [
            [
                "  place id=row_x0_z0 use=row_x0_z0 theme=imported at=origin",
                "  place id=row_x1_z0 use=row_x1_z0 theme=imported east_of=row_x0_z0 gap=0",
                "  place id=row_x4_z0 use=row_x4_z0 theme=imported east_of=row_x1_z0 gap=96",
            ],
            [
                "  place id=column_x0_z4 use=column_x0_z4 theme=imported at=origin",
                "  place id=column_x0_z1 use=column_x0_z1 theme=imported north_of=column_x0_z4 \
                 gap=96",
                "  place id=column_x0_z0 use=column_x0_z0 theme=imported north_of=column_x0_z1 \
                 gap=0",
            ],
        ]
        .map(|lines| lines.map(str::to_owned).to_vec()),
    );
}

#[test]
fn a_site_whose_bottom_row_holding_a_block_is_not_the_grid_s_last_is_placed_from_that_row() {
    let dims = Dims { x: 97, y: 1, z: 97 };
    let big = unit(
        "big",
        grid(dims, &flat(dims, &[(0, 0), (96, 0)]), &[stone()]),
    );
    let out = written(std::slice::from_ref(&big));
    assert_eq!(
        out.bodies,
        [WrittenBody {
            name: "big".to_owned(),
            chunks: vec!["big_x0_z0".to_owned(), "big_x2_z0".to_owned()],
            lines: 2,
        }]
    );
    let air = [
        "x0_z1", "x0_z2", "x1_z0", "x1_z1", "x1_z2", "x2_z1", "x2_z2",
    ];
    assert_eq!(air_names(&big), air.map(|chunk| format!("big_{chunk}")));
}

#[test]
fn a_chunk_with_no_chunk_written_west_of_it_is_placed_north_of_the_nearest_south_of_it() {
    let dims = Dims { x: 97, y: 1, z: 97 };
    let stones = [(0, 96), (96, 0), (96, 96)];
    let big = unit("big", grid(dims, &flat(dims, &stones), &[stone()]));
    let out = written(std::slice::from_ref(&big));
    assert_eq!(
        body(&out),
        "theme imported\n\
         \n\
         def big_x0_z2 size=48x1\n  \
           raw_block mat=minecraft:stone at=0,0,0 origin=imported\n\
         \n\
         def big_x2_z0 size=1x48\n  \
           raw_block mat=minecraft:stone at=0,0,0 origin=imported\n\
         \n\
         def big_x2_z2 size=1x1\n  \
           raw_block mat=minecraft:stone at=0,0,0 origin=imported\n\
         \n\
         site big\n  \
           place id=big_x0_z2 use=big_x0_z2 theme=imported at=origin\n  \
           place id=big_x2_z2 use=big_x2_z2 theme=imported east_of=big_x0_z2 gap=48\n  \
           place id=big_x2_z0 use=big_x2_z0 theme=imported north_of=big_x2_z2 gap=48\n"
    );
    let air = ["x0_z0", "x0_z1", "x1_z0", "x1_z1", "x1_z2", "x2_z1"];
    assert_eq!(air_names(&big), air.map(|chunk| format!("big_{chunk}")));
}

#[test]
fn a_chunk_no_chunk_written_in_its_row_or_column_reaches_from_the_origin_is_refused() {
    let dims = Dims { x: 97, y: 1, z: 97 };
    let names = |chunks: &[&str]| -> Box<[String]> {
        chunks.iter().map(|chunk| format!("big_{chunk}")).collect()
    };
    let corners = unit(
        "big",
        grid(dims, &flat(dims, &[(0, 0), (96, 96)]), &[stone()]),
    );
    let refusal = refused(&[corners]);
    assert_eq!(
        refusal,
        TransliterateError::Unplaced {
            unit: "big".to_owned(),
            air: names(&[
                "x0_z1", "x0_z2", "x1_z0", "x1_z1", "x1_z2", "x2_z0", "x2_z1"
            ]),
            origin: "big_x0_z0".to_owned(),
            unplaced: names(&["x2_z2"]),
        }
    );
    assert_eq!(
        refusal.to_string(),
        "`big` is wider or deeper than 48 blocks, so it is written as a `site` of chunks, and its \
         chunks `big_x0_z1`, `big_x0_z2`, `big_x1_z0`, `big_x1_z1`, `big_x1_z2`, `big_x2_z0`, and \
         `big_x2_z1` hold no block other than `minecraft:air` and `minecraft:structure_void`, so \
         they are not written, since a scope that lowers to those alone does not build \
         (`E_PARTIAL_BUILD`). That leaves `big_x2_z2` with no chunk west of it in its row or south of it in its column for an \
         `east_of=` or `north_of=` to place it from, and `big_x0_z0` takes `at=origin`, so no \
         `site` stands both where they stand. Fix: save the structure as parts no wider or \
         deeper than 48 blocks, a file each, and import each"
    );
    let scattered = unit(
        "big",
        grid(dims, &flat(dims, &[(0, 0), (60, 60), (96, 96)]), &[stone()]),
    );
    let refusal = refused(&[scattered]);
    assert_eq!(
        refusal,
        TransliterateError::Unplaced {
            unit: "big".to_owned(),
            air: names(&["x0_z1", "x0_z2", "x1_z0", "x1_z2", "x2_z0", "x2_z1"]),
            origin: "big_x0_z0".to_owned(),
            unplaced: names(&["x1_z1", "x2_z2"]),
        }
    );
    assert_eq!(
        refusal.to_string(),
        "`big` is wider or deeper than 48 blocks, so it is written as a `site` of chunks, and its \
         chunks `big_x0_z1`, `big_x0_z2`, `big_x1_z0`, `big_x1_z2`, `big_x2_z0`, and `big_x2_z1` \
         hold no block other than `minecraft:air` and `minecraft:structure_void`, so they are not \
         written, since a scope that lowers to those alone does not build (`E_PARTIAL_BUILD`). \
         That leaves `big_x1_z1` and \
         `big_x2_z2` each with no chunk west of it in its row or south of it in its column for an \
         `east_of=` or `north_of=` to place it from, and `big_x0_z0` takes `at=origin`, so no \
         `site` stands them all where they stand. Fix: save the structure as parts no wider or \
         deeper than 48 blocks, a file each, and import each"
    );
}

#[test]
fn each_unit_is_written_as_its_own_body_in_the_order_given() {
    let out = written(&[
        unit("first", grid(Dims { x: 1, y: 1, z: 1 }, "s", &[stone()])),
        unit(
            "second",
            grid(
                Dims { x: 1, y: 1, z: 1 },
                "p",
                &[pane('p', "east=false,north=false,south=false,west=false")],
            ),
        ),
    ]);
    assert_eq!(
        body(&out),
        "struct first size=1x1\n  \
           raw_block mat=minecraft:stone at=0,0,0 origin=imported\n\
         \n\
         struct second size=1x1\n  \
           raw_block mat=minecraft:glass_pane[waterlogged=false] at=0,0,0 origin=imported\n"
    );
}

#[test]
fn a_grid_of_only_air_and_structure_voids_is_refused() {
    let void = ('v', GridEntry::exact(state(BlockState::STRUCTURE_VOID_ID)));
    let error = refused(&[unit(
        "hollow",
        grid(Dims { x: 2, y: 1, z: 1 }, ".v", &[void]),
    )]);
    assert_eq!(
        error,
        TransliterateError::Empty {
            unit: "hollow".to_owned()
        }
    );
    assert_eq!(
        error.to_string(),
        "`hollow` holds no block other than `minecraft:air` and `minecraft:structure_void`, and a \
         scope that lowers to those alone does not build (`E_PARTIAL_BUILD`), so there is nothing \
         to write"
    );
}

#[test]
fn a_block_whose_id_or_state_no_mat_spells_is_refused() {
    let cases = [
        ("create:andesite-casing", UnspellablePart::Id),
        ("minecraft:2x2", UnspellablePart::Id),
        ("stone", UnspellablePart::Id),
        (
            "minecraft:stone[note-id=1]",
            UnspellablePart::Property("note-id".to_owned()),
        ),
        (
            "minecraft:stone[a=b,note=#1]",
            UnspellablePart::Value("note".to_owned()),
        ),
        (
            "minecraft:stone[note=1.5]",
            UnspellablePart::Value("note".to_owned()),
        ),
    ];
    for (spelled, part) in cases {
        let odd = ('o', GridEntry::exact(state(spelled)));
        let units = [unit(
            "odd",
            grid(Dims { x: 2, y: 1, z: 1 }, "so", &[stone(), odd]),
        )];
        assert_eq!(
            refused(&units),
            TransliterateError::Unspellable {
                unit: "odd".to_owned(),
                block: spelled.to_owned(),
                part,
            },
            "{spelled}"
        );
    }
    let odd = ('o', GridEntry::exact(state("minecraft:stone[note=#1]")));
    let units = [unit("odd", grid(Dims { x: 1, y: 1, z: 1 }, "o", &[odd]))];
    assert_eq!(
        refused(&units).to_string(),
        "`odd` holds `minecraft:stone[note=#1]`, whose value of `note` no `mat=` can spell: a \
         block is `namespace:path[property=value]`, each name ASCII letters, digits and `_` that \
         does not start with a digit, and a value such a name or digits alone. Fix: replace the \
         block in the structure with one the target declares, and save the file again"
    );
}

#[test]
fn a_value_of_digits_or_a_boolean_is_spelled_and_a_block_no_cell_holds_is_not_read() {
    let lit = (
        'l',
        GridEntry::exact(state("minecraft:stone[level=15,lit=true]")),
    );
    let unheld = ('u', GridEntry::exact(state("create:andesite-casing")));
    let out = written(&[unit(
        "lit",
        grid(Dims { x: 1, y: 1, z: 1 }, "l", &[lit, unheld]),
    )]);
    assert_eq!(
        body(&out),
        "struct lit size=1x1\n  raw_block mat=minecraft:stone[level=15,lit=true] at=0,0,0 \
         origin=imported\n"
    );
}

#[test]
fn a_grid_whose_voxels_do_not_fill_its_extents_or_index_its_palette_is_not_made() {
    let dims = Dims { x: 2, y: 1, z: 1 };
    let made = |voxels: &[u16]| {
        let palette = vec![GridEntry::exact(state("minecraft:stone"))];
        BlockGrid::new(
            dims,
            palette,
            voxels.iter().copied().map(PaletteIndex).collect(),
        )
    };
    let error = made(&[0, 0, 0]).expect_err("three voxels for two cells");
    assert_eq!(error, BlockGridError::VoxelCount { dims, voxels: 3 });
    assert_eq!(error.to_string(), "3 voxels are given for 2x1x1 cells");
    let error = made(&[0, 5]).expect_err("a voxel past the palette");
    assert_eq!(error, BlockGridError::PastPalette { index: 5, len: 1 });
    assert_eq!(error.to_string(), "a voxel names palette entry 5 of 1");
}

#[test]
fn a_grid_with_no_cell_is_refused_as_holding_nothing() {
    let palette = vec![GridEntry::exact(state("minecraft:stone"))];
    let grid = BlockGrid::new(Dims { x: 0, y: 1, z: 1 }, palette, Vec::new())
        .expect("no voxel fills no cell");
    assert_eq!(
        refused(&[unit("flat", grid)]),
        TransliterateError::Empty {
            unit: "flat".to_owned()
        }
    );
}

/// The written line parses, so the compile, not the spelling, is what refuses the block.
#[test]
fn a_block_id_whose_path_is_a_boolean_word_is_written() {
    let error = refused(&[unit(
        "odd",
        grid(
            Dims { x: 1, y: 1, z: 1 },
            "t",
            &[('t', GridEntry::exact(state("minecraft:true")))],
        ),
    )]);
    let TransliterateError::Refused { source, errors, .. } = &error else {
        panic!("expected the compile's refusal, got {error:?}");
    };
    let found: Vec<(&str, &str)> = errors
        .iter()
        .map(|e| (e.code.as_str(), &source[e.span.clone()]))
        .collect();
    assert_eq!(found, [("E_UNKNOWN_ID", "minecraft:true")]);
}

#[test]
fn a_block_the_target_does_not_declare_is_refused_with_the_compile_errors() {
    let error = refused(&[unit(
        "odd",
        grid(
            Dims { x: 1, y: 1, z: 1 },
            "d",
            &[('d', GridEntry::exact(state("minecraft:dirt")))],
        ),
    )]);
    let TransliterateError::Refused { source, errors, .. } = &error else {
        panic!("expected the compile's refusal, got {error:?}");
    };
    let found: Vec<(&str, &str)> = errors
        .iter()
        .map(|e| (e.code.as_str(), &source[e.span.clone()]))
        .collect();
    assert_eq!(found, [("E_UNKNOWN_ID", "minecraft:dirt")]);
    assert_eq!(
        error.to_string(),
        "the written source does not compile at the stamped target, java 1.21.4:\n  \
         error[E_UNKNOWN_ID]: `minecraft:dirt` is not a block in `test 1.0` (at `raw_block \
         mat=minecraft:dirt at=0,0,0 origin=imported`)\nFix: replace each block java 1.21.4 does \
         not declare"
    );
}

#[test]
fn unit_names_are_identifiers_no_body_name_rule_refuses_and_no_two_alike() {
    let one = Dims { x: 1, y: 1, z: 1 };
    assert_eq!(
        unit_names(
            [
                "Main Region",
                "main-region",
                "CON",
                "3d",
                "",
                "struct",
                "--a--b--"
            ]
            .map(|name| (name, one))
        ),
        [
            "main_region",
            "main_region_2",
            "con_structure",
            "structure_3d",
            "structure",
            "struct_structure",
            "a_b",
        ]
    );
}

#[test]
fn a_unit_name_never_takes_a_chunk_name_of_a_unit_past_the_footprint() {
    let one = Dims { x: 1, y: 1, z: 1 };
    let wide = Dims { x: 49, y: 2, z: 49 };
    let edge = Dims { x: 48, y: 1, z: 48 };
    assert_eq!(
        unit_names([("Big", wide), ("big_x0_z0", one)]),
        ["big", "big_x0_z0_2"]
    );
    assert_eq!(
        unit_names([("big_x1_z0", one), ("Big", wide)]),
        ["big_x1_z0", "big_2"]
    );
    assert_eq!(
        unit_names([("edge", edge), ("edge_x0_z0", one)]),
        ["edge", "edge_x0_z0"]
    );
}

#[test]
fn a_unit_name_is_cut_so_it_and_its_chunks_names_fit_an_artifacts_file_name() {
    let one = Dims { x: 1, y: 1, z: 1 };
    let wide = Dims {
        x: 100,
        y: 1,
        z: 100,
    };
    let long = "a".repeat(300);
    let split = format!("{}-{}", "b".repeat(238), "c".repeat(10));
    assert_eq!(
        unit_names([
            (long.as_str(), one),
            (long.as_str(), one),
            (split.as_str(), one),
            (long.as_str(), wide),
        ]),
        [
            "a".repeat(239),
            format!("{}_2", "a".repeat(237)),
            "b".repeat(238),
            "a".repeat(233),
        ]
    );
}

/// The written source is checked as it is written, so it compiles only if every name fits.
#[test]
fn a_unit_named_past_what_a_file_name_holds_writes_a_source_whose_artifacts_fit() {
    let dims = Dims { x: 49, y: 2, z: 49 };
    let cells = format!("{}{}", "s".repeat(49 * 49), ".".repeat(49 * 49));
    let name = unit_names([("a".repeat(300).as_str(), dims)]).remove(0);
    assert_eq!(name, "a".repeat(233));

    let out = written(&[unit(&name, grid(dims, &cells, &[stone()]))]);

    assert_eq!(
        out.bodies,
        [WrittenBody {
            name: name.clone(),
            chunks: ["x0_z0", "x0_z1", "x1_z0", "x1_z1"]
                .map(|chunk| format!("{name}_{chunk}"))
                .to_vec(),
            lines: 8,
        }]
    );
}

#[test]
fn a_grid_holds_a_block_where_a_voxel_names_any_but_minecraft_air_at_whichever_slot() {
    let dims = Dims { x: 2, y: 1, z: 1 };
    let legend = [
        stone(),
        ('a', GridEntry::exact(BlockState::air())),
        ('c', GridEntry::exact(state("minecraft:cave_air"))),
    ];
    let holds = |cells: &str| grid(dims, cells, &legend).holds_block();
    assert_eq!(
        [holds(".."), holds("a."), holds(".s"), holds("c.")],
        [false, false, true, true]
    );
}

#[test]
fn a_grid_as_wide_and_deep_as_the_chunk_footprint_is_written_as_one_struct() {
    let out = written(&[unit(
        "edge",
        grid(
            Dims { x: 48, y: 1, z: 48 },
            &"s".repeat(48 * 48),
            &[stone()],
        ),
    )]);
    assert_eq!(
        body(&out),
        "struct edge size=48x48\n  \
           raw_fill mat=minecraft:stone from=0,0,0 to=47,0,47 origin=imported\n"
    );
}

#[test]
fn a_cell_no_raw_member_writes_as_the_grid_holds_it_is_refused() {
    let bare = ('p', GridEntry::exact(state("minecraft:glass_pane")));
    let error = refused(&[unit(
        "p",
        grid(Dims { x: 2, y: 1, z: 1 }, "ps", &[bare, stone()]),
    )]);
    assert_eq!(
        error,
        TransliterateError::Unmatched {
            unit: "p".to_owned(),
            cell: (0, 0, 0),
            expected: "minecraft:glass_pane".to_owned(),
            built: "minecraft:glass_pane[east=true,north=false,south=false,west=false]".to_owned(),
        }
    );
    assert_eq!(
        error.to_string(),
        "`p` cell 0,0,0 holds `minecraft:glass_pane`, and the written raw members build \
         `minecraft:glass_pane[east=true,north=false,south=false,west=false]` there, so no raw \
         member writes it; the transliteration is refused rather than written wrong, and the \
         file is worth reporting"
    );
}

#[test]
fn a_refusal_offers_the_resave_only_for_a_block_of_the_games_own_namespace() {
    let elsewhere = Stamp {
        saved_there: false,
        ..java()
    };
    let resave = "Fix: open and save the file in java 1.21.4, which renames a block an older \
                  release spelled otherwise, or replace each block java 1.21.4 does not declare";
    let replace = "Fix: replace each block java 1.21.4 does not declare";
    for (first, second, fix) in [
        ("mymod:thing", "mymod:other", replace),
        ("mymod:thing", "minecraft:dirt", resave),
    ] {
        let units = [unit(
            "odd",
            grid(
                Dims { x: 2, y: 1, z: 1 },
                "ab",
                &[
                    ('a', GridEntry::exact(state(first))),
                    ('b', GridEntry::exact(state(second))),
                ],
            ),
        )];
        let error = refused_at(&elsewhere, &units).to_string();
        assert_eq!(error.lines().last(), Some(fix), "{first} and {second}");
    }
}

#[test]
fn a_refusal_gives_one_fix_for_each_kind_of_error_with_the_resave_a_file_saved_elsewhere_needs() {
    let units = [unit(
        "odd",
        grid(
            Dims { x: 3, y: 1, z: 1 },
            "dlt",
            &[
                ('d', GridEntry::exact(state("minecraft:dirt"))),
                ('l', GridEntry::exact(state("minecraft:oak_log[axis=w]"))),
                ('t', GridEntry::exact(state("minecraft:oak_log[axis=x]"))),
            ],
        ),
    )];
    let error = refused(&units);
    let TransliterateError::Refused { source, errors, .. } = &error else {
        panic!("expected the compile's refusal, got {error:?}");
    };
    let found: Vec<(&str, &str)> = errors
        .iter()
        .map(|e| (e.code.as_str(), &source[e.span.clone()]))
        .collect();
    assert_eq!(
        found,
        [
            ("E_UNKNOWN_ID", "minecraft:dirt"),
            ("E_STATE_DOMAIN", "minecraft:oak_log[axis=w]")
        ]
    );
    let raised = "the written source does not compile at the stamped target, java 1.21.4:\n  \
         error[E_UNKNOWN_ID]: `minecraft:dirt` is not a block in `test 1.0` (at `raw_block \
         mat=minecraft:dirt at=0,0,0 origin=imported`)\n  error[E_STATE_DOMAIN]: \
         `minecraft:oak_log` takes no `axis=w` at test 1.0; `axis` takes x, y, z (at `raw_block \
         mat=minecraft:oak_log[axis=w] at=1,0,0 origin=imported`)\n";
    assert_eq!(
        error.to_string(),
        format!(
            "{raised}Fix: replace each block java 1.21.4 does not declare\nFix: replace each \
             state java 1.21.4 does not build"
        )
    );
    let elsewhere = Stamp {
        saved_there: false,
        ..java()
    };
    assert_eq!(
        refused_at(&elsewhere, &units).to_string(),
        format!(
            "{raised}Fix: open and save the file in java 1.21.4, which renames a block an older \
             release spelled otherwise, or replace each block java 1.21.4 does not declare\nFix: \
             open and save the file in java 1.21.4, which rewrites a state an older release \
             stored otherwise, or replace each state java 1.21.4 does not build"
        )
    );
}

#[test]
fn a_refusal_no_block_of_the_file_causes_is_worth_reporting() {
    let cells = format!("{}{}", "s".repeat(49 * 49), ".".repeat(49 * 49));
    let error = refused(&[
        unit("big", grid(Dims { x: 49, y: 2, z: 49 }, &cells, &[stone()])),
        unit(
            "big_x0_z0",
            grid(Dims { x: 1, y: 1, z: 1 }, "s", &[stone()]),
        ),
    ]);
    let TransliterateError::Refused { source, errors, .. } = &error else {
        panic!("expected the compile's refusal, got {error:?}");
    };
    let found: Vec<(&str, &str)> = errors
        .iter()
        .map(|e| (e.code.as_str(), &source[e.span.clone()]))
        .collect();
    assert_eq!(
        found,
        [(
            "E_OUTPUT_NAME_COLLISION",
            "place id=big_x0_z0 use=big_x0_z0 theme=imported north_of=big_x0_z1 gap=0"
        )]
    );
    assert_eq!(
        error.to_string(),
        "the written source does not compile at the stamped target, java 1.21.4:\n  \
         error[E_OUTPUT_NAME_COLLISION]: `place id=big_x0_z0` in site `big` would be written to \
         the same file as `struct big_x0_z0` (at `place id=big_x0_z0 use=big_x0_z0 \
         theme=imported north_of=big_x0_z1 gap=0`)\nFix: none; a source the transliteration \
         writes compiles at any target that builds its blocks, so the file is worth reporting"
    );
}

fn log() -> (char, GridEntry) {
    ('l', GridEntry::exact(state("minecraft:oak_log")))
}

#[test]
fn a_box_folds_with_the_partner_that_makes_the_longest_run() {
    let out = written(&[unit(
        "runs",
        grid(Dims { x: 3, y: 1, z: 5 }, "s.s ... s.. ... s..", &[stone()]),
    )]);
    assert_eq!(
        body(&out),
        "struct runs size=3x5\n  \
           raw_repeat count=3 step=0,0,2\n    \
             raw_block mat=minecraft:stone at=0,0,0 origin=imported\n  \
           raw_block mat=minecraft:stone at=2,0,0 origin=imported\n"
    );
}

#[test]
fn boxes_repeated_the_same_number_of_times_at_one_step_share_a_raw_repeat() {
    let out = written(&[unit(
        "rows",
        grid(Dims { x: 3, y: 1, z: 3 }, "s.s ... l.l", &[stone(), log()]),
    )]);
    assert_eq!(
        body(&out),
        "struct rows size=3x3\n  \
           raw_repeat count=2 step=2,0,0\n    \
             raw_block mat=minecraft:stone at=0,0,0 origin=imported\n    \
             raw_block mat=minecraft:oak_log at=0,0,2 origin=imported\n"
    );
}

#[test]
fn a_box_tries_only_the_next_32_boxes_of_its_kind_as_partners() {
    let gap = ".".repeat(41);
    let cells = [
        format!("{}s", ".".repeat(40)),
        gap.clone(),
        format!("{}.", "s.".repeat(20)),
        gap.clone(),
        format!("{}{}", "s.".repeat(12), ".".repeat(17)),
        gap,
        format!("{}s", ".".repeat(40)),
    ]
    .join(" ");
    let out = written(&[unit(
        "window",
        grid(Dims { x: 41, y: 1, z: 7 }, &cells, &[stone()]),
    )]);
    assert_eq!(
        body(&out),
        "struct window size=41x7\n  \
           raw_block mat=minecraft:stone at=40,0,0 origin=imported\n  \
           raw_repeat count=20 step=2,0,0\n    \
             raw_block mat=minecraft:stone at=0,0,2 origin=imported\n  \
           raw_repeat count=12 step=2,0,0\n    \
             raw_block mat=minecraft:stone at=0,0,4 origin=imported\n  \
           raw_block mat=minecraft:stone at=40,0,6 origin=imported\n"
    );
}

#[test]
fn a_pane_across_a_chunk_edge_writes_the_side_the_next_chunk_holds() {
    let cells = format!("{}spps", ".".repeat(46));
    let out = written(&[unit(
        "edge",
        grid(
            Dims { x: 50, y: 1, z: 1 },
            &cells,
            &[
                stone(),
                pane('p', "east=true,north=false,south=false,west=true"),
            ],
        ),
    )]);
    assert_eq!(
        body(&out),
        "theme imported\n\
         \n\
         def edge_x0_z0 size=48x1\n  \
           raw_block mat=minecraft:stone at=46,0,0 origin=imported\n  \
           raw_block mat=minecraft:glass_pane[east=true,north=false,south=false,\
           waterlogged=false,west=true] at=47,0,0 origin=imported\n\
         \n\
         def edge_x1_z0 size=2x1\n  \
           raw_block mat=minecraft:glass_pane[east=true,north=false,south=false,\
           waterlogged=false,west=true] at=0,0,0 origin=imported\n  \
           raw_block mat=minecraft:stone at=1,0,0 origin=imported\n\
         \n\
         site edge\n  \
           place id=edge_x0_z0 use=edge_x0_z0 theme=imported at=origin\n  \
           place id=edge_x1_z0 use=edge_x1_z0 theme=imported east_of=edge_x0_z0 gap=0\n"
    );
}

//! The derived-extent bound sits exactly where it is documented, and a source
//! that crosses it is reported rather than silently absorbed.

use cairn_lang_core::DiagnosticCode;
use cairn_lang_core::block_array::{Dims, MAX_STRUCTURE_VOLUME};

use crate::common::{lowered, slice};

/// Exactly the bound: a 256-cube.
const EDGE: u32 = 256;

#[test]
fn an_extent_at_the_bound_is_accepted() {
    let dims = Dims {
        x: EDGE,
        y: EDGE,
        z: EDGE,
    };
    assert_eq!(dims.checked_volume(), Some(MAX_STRUCTURE_VOLUME));
    assert!(
        dims.fits_volume_budget(),
        "the bound is the largest legal extent, not the first illegal one",
    );
}

#[test]
fn one_voxel_past_the_bound_is_refused() {
    let dims = Dims {
        x: EDGE,
        y: EDGE,
        z: EDGE + 1,
    };
    assert!(dims.checked_volume().unwrap() > MAX_STRUCTURE_VOLUME);
    assert!(!dims.fits_volume_budget());
}

#[test]
fn an_extent_whose_product_overflows_is_refused_rather_than_wrapping() {
    let dims = Dims {
        x: u32::MAX,
        y: u32::MAX,
        z: u32::MAX,
    };
    assert_eq!(dims.checked_volume(), None);
    assert!(!dims.fits_volume_budget());
    assert_eq!(
        dims.volume(),
        usize::MAX,
        "the saturating reader must not wrap either",
    );
}

const THEME: &str = "theme t:\n  slot wall -> @cobblestone\n\n";

/// A `W_STRUCTURE_TOO_LARGE` as the text it spans, its primary, and each note with the text its
/// span covers.
type TooLarge<'a> = (&'a str, String, Vec<(Option<&'a str>, String)>);

/// Every `W_STRUCTURE_TOO_LARGE` lowering `source` raises, and that it builds nothing.
fn too_large(source: &str) -> Vec<TooLarge<'_>> {
    let out = lowered(source);
    assert!(out.structures.is_empty(), "{:?}", out.structures.keys());
    assert!(out.placements.is_empty(), "{:?}", out.placements.keys());
    out.diagnostics
        .iter()
        .filter(|d| d.code == DiagnosticCode::StructureTooLarge)
        .map(|d| {
            let notes = d
                .notes
                .iter()
                .map(|note| {
                    let at = note.span.clone().map(|span| &source[span]);
                    (at, note.message.clone())
                })
                .collect();
            (slice(source, d), d.primary.clone(), notes)
        })
        .collect()
}

/// The note that ends a finding whose footprint fits under the maximum.
const OUT_OF_SCALE: &str = "reduce whichever of these is out of scale";

/// The primary of a finding on `s` whose footprint fits under the maximum, for an `extent` such as
/// `100x2001x100`.
fn extent_of(extent: &str) -> String {
    format!(
        "`s` derives an extent of {extent} voxels, past the 16777216-voxel maximum; block-array \
         lowering skipped it"
    )
}

#[test]
fn a_scope_past_the_bound_is_skipped_and_named() {
    // Each key is an ordinary `u32`; only their product is out of reach.
    let source = format!("{THEME}struct huge size=100000x100000\n  walls mat_slot=wall height=3\n");
    assert_eq!(
        too_large(&source),
        [(
            "struct huge size=100000x100000\n  walls mat_slot=wall height=3",
            "`huge` derives a footprint of 100000x100000 voxels, whose base row alone is past \
             the 16777216-voxel maximum; block-array lowering skipped it"
                .to_owned(),
            vec![
                (None, "X and Z are `size=100000x100000`".to_owned()),
                (None, "shrink `size=`".to_owned()),
            ],
        )],
    );
}

#[test]
fn a_place_past_the_bound_is_skipped_and_named() {
    let source = format!(
        "{THEME}def huge size=100000x100000:\n  walls mat_slot=wall height=3\n\n\
         site s:\n  place id=a use=huge theme=t at=origin\n"
    );
    assert_eq!(
        too_large(&source),
        [(
            "place id=a use=huge theme=t at=origin",
            "`a` derives a footprint of 100000x100000 voxels, whose base row alone is past the \
             16777216-voxel maximum; block-array lowering skipped it"
                .to_owned(),
            vec![
                (None, "X and Z are `size=100000x100000`".to_owned()),
                (None, "shrink `size=`".to_owned()),
            ],
        )],
    );
}

#[test]
fn walls_under_a_level_are_named_with_the_level_as_what_raises_y() {
    let source = format!(
        "{THEME}struct s size=100x100\n  walls mat_slot=wall height=3\n  level y=2000\n    \
         walls mat_slot=wall height=1\n"
    );
    assert_eq!(
        too_large(&source),
        [(
            source[THEME.len()..].trim_end(),
            "`s` derives an extent of 100x2002x100 voxels, past the 16777216-voxel maximum; \
             block-array lowering skipped it"
                .to_owned(),
            vec![
                (None, "X and Z are `size=100x100`".to_owned()),
                (
                    Some("walls mat_slot=wall height=1"),
                    "Y is 2002: the base row, `level y=2000`, and these walls' `height=1`"
                        .to_owned(),
                ),
                (None, OUT_OF_SCALE.to_owned()),
            ],
        )],
    );
}

#[test]
fn a_roof_is_named_with_the_rows_it_rises_over_the_walls_and_the_footprint_it_widens() {
    let source = format!(
        "{THEME}struct s size=300x300\n  walls mat_slot=wall height=200\n  \
         roof kind=gable mat_slot=wall overhang=1\n"
    );
    assert_eq!(
        too_large(&source),
        [(
            source[THEME.len()..].trim_end(),
            "`s` derives an extent of 302x352x302 voxels, past the 16777216-voxel maximum; \
             block-array lowering skipped it"
                .to_owned(),
            vec![
                (
                    Some("roof kind=gable mat_slot=wall overhang=1"),
                    "X and Z are `size=300x300` and twice this roof's `overhang=1`".to_owned(),
                ),
                (
                    Some("walls mat_slot=wall height=200"),
                    "Y is 352: the base row, these walls' `height=200`, and the 151 rows the \
                     roof over them rises"
                        .to_owned(),
                ),
                (
                    Some("roof kind=gable mat_slot=wall overhang=1"),
                    "this roof rises 151 rows over the walls".to_owned(),
                ),
                (None, OUT_OF_SCALE.to_owned()),
            ],
        )],
    );
}

#[test]
fn of_two_roofs_the_widest_is_named_for_x_and_z_and_the_tallest_for_its_rise() {
    let source = format!(
        "{THEME}struct s size=300x300\n  walls mat_slot=wall height=200\n  \
         roof kind=flat mat_slot=wall overhang=10\n  roof kind=gable mat_slot=wall overhang=0\n"
    );
    assert_eq!(
        too_large(&source),
        [(
            source[THEME.len()..].trim_end(),
            "`s` derives an extent of 320x361x320 voxels, past the 16777216-voxel maximum; \
             block-array lowering skipped it"
                .to_owned(),
            vec![
                (
                    Some("roof kind=flat mat_slot=wall overhang=10"),
                    "X and Z are `size=300x300` and twice this roof's `overhang=10`".to_owned(),
                ),
                (
                    Some("walls mat_slot=wall height=200"),
                    "Y is 361: the base row, these walls' `height=200`, and the 160 rows the \
                     roof over them rises"
                        .to_owned(),
                ),
                (
                    Some("roof kind=gable mat_slot=wall overhang=0"),
                    "this roof rises 160 rows over the walls".to_owned(),
                ),
                (None, OUT_OF_SCALE.to_owned()),
            ],
        )],
    );
    let source = format!(
        "{THEME}struct s size=300x300\n  walls mat_slot=wall height=200\n  \
         roof kind=flat mat_slot=wall overhang=1\n  roof kind=gable mat_slot=wall overhang=3\n"
    );
    assert_eq!(
        too_large(&source),
        [(
            source[THEME.len()..].trim_end(),
            "`s` derives an extent of 306x354x306 voxels, past the 16777216-voxel maximum; \
             block-array lowering skipped it"
                .to_owned(),
            vec![
                (
                    Some("roof kind=gable mat_slot=wall overhang=3"),
                    "X and Z are `size=300x300` and twice this roof's `overhang=3`".to_owned(),
                ),
                (
                    Some("walls mat_slot=wall height=200"),
                    "Y is 354: the base row, these walls' `height=200`, and the 153 rows the \
                     roof over them rises"
                        .to_owned(),
                ),
                (
                    Some("roof kind=gable mat_slot=wall overhang=3"),
                    "this roof rises 153 rows over the walls".to_owned(),
                ),
                (None, OUT_OF_SCALE.to_owned()),
            ],
        )],
    );
}

#[test]
fn of_two_roofs_alike_the_first_is_named_for_each_axis() {
    let source = format!(
        "{THEME}struct s size=300x300\n  walls mat_slot=wall height=200\n  \
         roof kind=gable mat_slot=wall overhang=1\n  roof kind=hip mat_slot=wall overhang=1\n"
    );
    assert_eq!(
        too_large(&source),
        [(
            source[THEME.len()..].trim_end(),
            extent_of("302x352x302"),
            vec![
                (
                    Some("roof kind=gable mat_slot=wall overhang=1"),
                    "X and Z are `size=300x300` and twice this roof's `overhang=1`".to_owned(),
                ),
                (
                    Some("walls mat_slot=wall height=200"),
                    "Y is 352: the base row, these walls' `height=200`, and the 151 rows the \
                     roof over them rises"
                        .to_owned(),
                ),
                (
                    Some("roof kind=gable mat_slot=wall overhang=1"),
                    "this roof rises 151 rows over the walls".to_owned(),
                ),
                (None, OUT_OF_SCALE.to_owned()),
            ],
        )],
    );
}

#[test]
fn a_lone_roof_is_named_for_y_with_the_rows_it_rises() {
    let source = format!("{THEME}struct s size=400x400\n  roof kind=gable mat_slot=wall\n");
    assert_eq!(
        too_large(&source),
        [(
            source[THEME.len()..].trim_end(),
            "`s` derives an extent of 400x201x400 voxels, past the 16777216-voxel maximum; \
             block-array lowering skipped it"
                .to_owned(),
            vec![
                (None, "X and Z are `size=400x400`".to_owned()),
                (
                    Some("roof kind=gable mat_slot=wall"),
                    "Y is 201: the base row and the 200 rows this roof rises".to_owned(),
                ),
                (None, OUT_OF_SCALE.to_owned()),
            ],
        )],
    );
}

#[test]
fn a_roof_rising_one_row_is_named_and_a_roof_with_no_overhang_widens_nothing() {
    let source = format!(
        "{THEME}struct s size=4000x4000\n  walls mat_slot=wall height=1\n  \
         roof kind=flat mat_slot=wall overhang=0\n"
    );
    assert_eq!(
        too_large(&source),
        [(
            source[THEME.len()..].trim_end(),
            "`s` derives an extent of 4000x3x4000 voxels, past the 16777216-voxel maximum; \
             block-array lowering skipped it"
                .to_owned(),
            vec![
                (None, "X and Z are `size=4000x4000`".to_owned()),
                (
                    Some("walls mat_slot=wall height=1"),
                    "Y is 3: the base row, these walls' `height=1`, and the 1 row the roof over \
                     them rises"
                        .to_owned(),
                ),
                (
                    Some("roof kind=flat mat_slot=wall overhang=0"),
                    "this roof rises 1 row over the walls".to_owned(),
                ),
                (None, OUT_OF_SCALE.to_owned()),
            ],
        )],
    );
}

#[test]
fn the_footprint_alone_is_given_only_once_its_base_row_is_past_the_maximum() {
    let source = format!("{THEME}struct s size=4096x4096\n  walls mat_slot=wall height=1\n");
    assert_eq!(
        too_large(&source),
        [(
            source[THEME.len()..].trim_end(),
            "`s` derives an extent of 4096x2x4096 voxels, past the 16777216-voxel maximum; \
             block-array lowering skipped it"
                .to_owned(),
            vec![
                (None, "X and Z are `size=4096x4096`".to_owned()),
                (
                    Some("walls mat_slot=wall height=1"),
                    "Y is 2: the base row and these walls' `height=1`".to_owned(),
                ),
                (None, OUT_OF_SCALE.to_owned()),
            ],
        )],
    );
    let source = format!("{THEME}struct s size=4097x4096\n  walls mat_slot=wall height=1\n");
    assert_eq!(
        too_large(&source),
        [(
            source[THEME.len()..].trim_end(),
            "`s` derives a footprint of 4097x4096 voxels, whose base row alone is past the \
             16777216-voxel maximum; block-array lowering skipped it"
                .to_owned(),
            vec![
                (None, "X and Z are `size=4097x4096`".to_owned()),
                (None, "shrink `size=`".to_owned()),
            ],
        )],
    );
}

#[test]
fn an_imported_raw_member_is_named_as_what_raises_y_with_its_last_copy_and_level() {
    let source = "@cairn 2026.06\nstruct s size=100x100\n  \
                  raw_block mat=minecraft:stone at=1,2000,1 origin=imported\n";
    assert_eq!(
        too_large(source),
        [(
            "struct s size=100x100\n  raw_block mat=minecraft:stone at=1,2000,1 origin=imported",
            extent_of("100x2001x100"),
            vec![
                (None, "X and Z are `size=100x100`".to_owned()),
                (
                    Some("raw_block mat=minecraft:stone at=1,2000,1 origin=imported"),
                    "Y is 2001, as this imported raw member names row 2000".to_owned(),
                ),
                (None, OUT_OF_SCALE.to_owned()),
            ],
        )],
    );
    let source = "@cairn 2026.06\nstruct s size=100x100\n  level y=5\n    \
                  raw_repeat count=1000 step=0,3,0\n      \
                  raw_block mat=minecraft:stone at=1,2,1 origin=imported\n";
    assert_eq!(
        too_large(source),
        [(
            source["@cairn 2026.06\n".len()..].trim_end(),
            extent_of("100x3005x100"),
            vec![
                (None, "X and Z are `size=100x100`".to_owned()),
                (
                    Some("raw_block mat=minecraft:stone at=1,2,1 origin=imported"),
                    "Y is 3005, as the last of this imported raw member's 1000 `raw_repeat` \
                     copies lands on row 3004, counting `level y=5`"
                        .to_owned(),
                ),
                (None, OUT_OF_SCALE.to_owned()),
            ],
        )],
    );
}

#[test]
fn copies_that_do_not_step_up_leave_the_raw_member_named_by_its_own_row() {
    let source = "@cairn 2026.06\nstruct s size=100x100\n  raw_repeat count=50 step=0,0,1\n    \
                  raw_block mat=minecraft:stone at=1,20000,1 origin=imported\n";
    assert_eq!(
        too_large(source),
        [(
            source["@cairn 2026.06\n".len()..].trim_end(),
            extent_of("100x20001x100"),
            vec![
                (None, "X and Z are `size=100x100`".to_owned()),
                (
                    Some("raw_block mat=minecraft:stone at=1,20000,1 origin=imported"),
                    "Y is 20001, as this imported raw member names row 20000".to_owned(),
                ),
                (None, OUT_OF_SCALE.to_owned()),
            ],
        )],
    );
}

/// A 100x100 struct of `walls` and an imported `raw_block` at `at`.
fn walls_beside_a_raw_member(walls: &str, at: &str) -> String {
    format!(
        "@cairn 2026.06\n{THEME}struct s size=100x100\n  {walls}\n  \
         raw_block mat=minecraft:stone at={at} origin=imported\n"
    )
}

/// The one finding on a 100x100 `source` 3001 rows tall, with `note` at `member` for Y.
fn raised_to_3001_by<'a>(source: &'a str, member: &'a str, note: &str) -> Vec<TooLarge<'a>> {
    let scope = source[source.find("struct s").expect("a struct")..].trim_end();
    vec![(
        scope,
        extent_of("100x3001x100"),
        vec![
            (None, "X and Z are `size=100x100`".to_owned()),
            (Some(member), note.to_owned()),
            (None, OUT_OF_SCALE.to_owned()),
        ],
    )]
}

#[test]
fn walls_or_an_imported_raw_member_is_named_for_y_whichever_reaches_higher_and_the_first_of_a_tie()
{
    let (walls, by_walls) = (
        "walls mat_slot=wall height=3000",
        "Y is 3001: the base row and these walls' `height=3000`",
    );
    let higher_walls = walls_beside_a_raw_member(walls, "1,5,1");
    assert_eq!(
        too_large(&higher_walls),
        raised_to_3001_by(&higher_walls, walls, by_walls),
    );
    let higher_raw = walls_beside_a_raw_member("walls mat_slot=wall height=5", "1,3000,1");
    assert_eq!(
        too_large(&higher_raw),
        raised_to_3001_by(
            &higher_raw,
            "raw_block mat=minecraft:stone at=1,3000,1 origin=imported",
            "Y is 3001, as this imported raw member names row 3000",
        ),
    );
    let tied = walls_beside_a_raw_member(walls, "1,3000,1");
    assert_eq!(too_large(&tied), raised_to_3001_by(&tied, walls, by_walls));
    let tied_walls = format!(
        "{THEME}struct s size=100x100\n  {walls}\n  level y=1000\n    \
         walls mat_slot=wall height=2000\n"
    );
    assert_eq!(
        too_large(&tied_walls),
        raised_to_3001_by(&tied_walls, walls, by_walls),
    );
}

#[test]
fn an_extent_past_u32_is_given_exactly_rather_than_clamped() {
    let source = format!("{THEME}struct s size=3x3\n  walls mat_slot=wall height=4294967295\n");
    assert_eq!(
        too_large(&source),
        [(
            source[THEME.len()..].trim_end(),
            "`s` derives an extent of 3x4294967296x3 voxels, past the 16777216-voxel maximum; \
             block-array lowering skipped it"
                .to_owned(),
            vec![
                (None, "X and Z are `size=3x3`".to_owned()),
                (
                    Some("walls mat_slot=wall height=4294967295"),
                    "Y is 4294967296: the base row and these walls' `height=4294967295`".to_owned(),
                ),
                (None, OUT_OF_SCALE.to_owned()),
            ],
        )],
    );
    let source =
        format!("{THEME}struct s size=3x3\n  roof kind=gable mat_slot=wall overhang=4294967295\n");
    assert_eq!(
        too_large(&source),
        [(
            source[THEME.len()..].trim_end(),
            "`s` derives a footprint of 8589934593x8589934593 voxels, whose base row alone is \
             past the 16777216-voxel maximum; block-array lowering skipped it"
                .to_owned(),
            vec![
                (
                    Some("roof kind=gable mat_slot=wall overhang=4294967295"),
                    "X and Z are `size=3x3` and twice this roof's `overhang=4294967295`".to_owned(),
                ),
                (None, "shrink `size=` or the roof's `overhang=`".to_owned()),
            ],
        )],
    );
    let source = "@cairn 2026.06\nstruct s size=3x3\n  \
                  raw_block mat=minecraft:stone at=1,5000000000,1 origin=imported\n";
    assert_eq!(
        too_large(source),
        [(
            source["@cairn 2026.06\n".len()..].trim_end(),
            "`s` derives an extent of 3x5000000001x3 voxels, past the 16777216-voxel maximum; \
             block-array lowering skipped it"
                .to_owned(),
            vec![
                (None, "X and Z are `size=3x3`".to_owned()),
                (
                    Some("raw_block mat=minecraft:stone at=1,5000000000,1 origin=imported"),
                    "Y is 5000000001, as this imported raw member names row 5000000000".to_owned(),
                ),
                (None, OUT_OF_SCALE.to_owned()),
            ],
        )],
    );
}

#[test]
fn an_ordinary_scope_is_untouched_by_the_bound() {
    let source = format!("{THEME}struct roomy size=64x64\n  walls mat_slot=wall height=64\n");
    let out = lowered(&source);
    let built = out
        .structures
        .get("struct::roomy")
        .expect("an ordinary struct still lowers");
    assert!(built.dims.fits_volume_budget());
    assert!(
        !out.diagnostics
            .iter()
            .any(|d| d.code == DiagnosticCode::StructureTooLarge),
    );
}

#[test]
fn an_out_of_range_overhang_is_reported_rather_than_shrinking_the_roof() {
    let source = format!(
        "{THEME}struct t size=9x7\n  walls mat_slot=wall height=3\n\
         \x20\x20roof kind=flat mat_slot=wall overhang=4294967296\n"
    );
    let out = lowered(&source);
    assert!(
        out.diagnostics.iter().any(|d| {
            d.code == DiagnosticCode::IgnoredArgument && d.primary.contains("overhang=")
        }),
        "an unusable `overhang=` must be named; got {:?}",
        out.diagnostics
            .iter()
            .map(|d| (d.code.as_str(), d.primary.as_str()))
            .collect::<Vec<_>>(),
    );
}

#[test]
fn an_out_of_range_height_is_reported_rather_than_saturating() {
    let source = format!("{THEME}struct t size=3x3\n  walls mat_slot=wall height=5000000000\n");
    let out = lowered(&source);
    assert!(
        out.diagnostics
            .iter()
            .any(|d| d.code == DiagnosticCode::InvalidMember),
        "an unusable `height=` must be named; got {:?}",
        out.diagnostics
            .iter()
            .map(|d| d.code.as_str())
            .collect::<Vec<_>>(),
    );
    let built = out
        .structures
        .get("struct::t")
        .expect("the struct itself still lowers, just without the wall");
    assert!(
        built.dims.y < 10,
        "the unusable height must not reach the extent; got {:?}",
        built.dims,
    );
}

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

/// The note that ends a finding whose base row fits, before the rows on it.
const OUT_OF_SCALE: &str = "reduce whichever of these is out of scale";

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
                (None, OUT_OF_SCALE.to_owned()),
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
            "`s` derives an extent of 100x2001x100 voxels, past the 16777216-voxel maximum; \
             block-array lowering skipped it"
                .to_owned(),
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
        too_large(source)[0].2[1],
        (
            Some("raw_block mat=minecraft:stone at=1,2,1 origin=imported"),
            "Y is 3005, as the last of this imported raw member's 1000 `raw_repeat` copies \
             lands on row 3004, counting `level y=5`"
                .to_owned(),
        ),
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

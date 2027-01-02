//! Where a `level` stands: the row, and the columns, its members are measured from
//! (`spec/compilation` "Level grouping and volume derivation").

use crate::ast::ValueKind;
use crate::diagnostic::Diagnostic;
use crate::intent::Member;

use super::args::diag_invalid_member;
use super::geometry::Plot;

/// Where a `level` stands in its body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct LevelPlace {
    /// Its base row.
    pub(super) y: u32,
    /// The footprint its `size=` gives it, from the low corner of the body's, or `None` for a level
    /// that stands on the whole of the body's.
    pub(super) footprint: Option<Plot>,
}

/// The note on a `level` no offset places, saying what does.
const PLACES: &str = "write `level y=N`, where `N` is a non-negative integer, to stand its members \
                      `N` rows over the body's base row, or `level at=x,y,z size=WxH` to stand \
                      them on a footprint of their own";

/// Where `level` stands in a body of `size`, or the `E_INVALID_MEMBER` that leaves its members
/// unbuilt.
pub(super) fn level_place(level: &Member, size: (u32, u32)) -> Result<LevelPlace, Box<Diagnostic>> {
    let refuse = |primary: String, note: &str| {
        Err(Box::new(diag_invalid_member(
            level,
            primary,
            vec![note.to_owned()],
        )))
    };
    let Some(at) = level.written("at") else {
        if level.written("size").is_some() {
            return refuse(
                "level has a `size=` and no `at=`, so nothing says where that footprint lies"
                    .to_owned(),
                "write `at=x,y,z`, the low corner of the footprint and the row it stands on, in \
                 place of `y=`",
            );
        }
        return match (level.nonneg_u32("y"), level.written("y")) {
            (Some(y), _) => Ok(LevelPlace { y, footprint: None }),
            (None, Some(raw)) => refuse(
                format!(
                    "level `y=` must be a non-negative integer that fits in u32, not {}",
                    raw.value.describe(),
                ),
                PLACES,
            ),
            (None, None) => refuse(
                "level has no `y=` or `at=`, so nothing says which row its members stand on"
                    .to_owned(),
                PLACES,
            ),
        };
    };
    if level.written("y").is_some() {
        return refuse(
            "level writes both `at=` and `y=`, and each says which row its members stand on"
                .to_owned(),
            "the `y` of `at=x,y,z` is that row: remove the `y=`",
        );
    }
    let ValueKind::Coord { x, y, z } = at.value.kind else {
        return refuse(
            format!(
                "level `at=` must be a coordinate triple, not {}",
                at.value.describe(),
            ),
            PLACES,
        );
    };
    let Ok(row) = u32::try_from(y) else {
        return refuse(
            format!("level `at={x},{y},{z}` stands past the highest row a build can address"),
            PLACES,
        );
    };
    let Some(written) = level.written("size") else {
        if (x, z) == (0, 0) {
            return Ok(LevelPlace {
                y: row,
                footprint: None,
            });
        }
        return refuse(
            format!("level `at={x},{y},{z}` has no `size=`, so nothing says how far it reaches"),
            "write `size=WxH`, its footprint's width along x and depth along z",
        );
    };
    let ValueKind::Size { w, h } = written.value.kind else {
        return refuse(
            format!(
                "level `size=` must be a footprint, not {}",
                written.value.describe(),
            ),
            "write `size=WxH`, its footprint's width along x and depth along z",
        );
    };
    let (w, h) = (w.get(), h.get());
    let reaches = |low: u64, length: u32, extent: u32| {
        let low = u32::try_from(low).ok()?;
        (low.checked_add(length)? <= extent).then_some(low)
    };
    let Some(low) = reaches(x, w, size.0).zip(reaches(z, h, size.1)) else {
        return refuse(
            format!(
                "level `at={x},{y},{z} size={w}x{h}` reaches past the struct's `size={}x{}` \
                 footprint",
                size.0, size.1,
            ),
            "its columns run from `x` to `x + W - 1` and from `z` to `z + H - 1`, and lie inside \
             the struct's: grow the struct's `size=`, or shrink or move the level",
        );
    };
    Ok(LevelPlace {
        y: row,
        footprint: Some(Plot { low, w, h }),
    })
}

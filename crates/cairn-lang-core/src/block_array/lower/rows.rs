//! The rows a member's own line names, which size a body's volume where they pass its walls and its
//! roof (`spec/compilation` "Level grouping and volume derivation").

use crate::block_array::geometry::Plot;
use crate::intent::{DefIr, Member, MemberRole};

use super::cell_box::{Shape, named_top};
use super::paint_set::Section;
use super::place::def_top;
use super::repeat::{Repeat, Repeats, read_series};
use super::storey::{Storey, climbed_to};

/// The section of a body a member's cells are named in.
#[derive(Clone, Copy)]
pub(super) struct Ground<'a> {
    /// The columns of the section the members stand in, from the low corner of the body's `size=`.
    pub(super) footprint: Plot,
    /// The copies of each raw member a `raw_repeat` holds.
    pub(super) repeats: &'a Repeats,
    /// The file's defs, which a `place` names one of.
    pub(super) defs: &'a [DefIr],
    /// The body's `level`s, one of which a `staircase` or `ladder` climbs to.
    pub(super) storeys: &'a [Storey<'a>],
}

impl<'a> Ground<'a> {
    /// The ground of `section`, in a body holding `repeats` and `storeys` of a file with `defs`.
    pub(super) fn of(
        section: &Section<'_>,
        repeats: &'a Repeats,
        defs: &'a [DefIr],
        storeys: &'a [Storey<'a>],
    ) -> Self {
        Self {
            footprint: section.footprint,
            repeats,
            defs,
            storeys,
        }
    }
}

/// A member with the highest row its line names.
#[derive(Clone, Copy)]
pub(super) struct Reach<'a> {
    pub(super) member: &'a Member,
    /// The offset of the `level` it is written under, `0` in the body.
    pub(super) y_offset: u32,
    /// One more than the highest row it names with every copy, counting its `level`.
    pub(super) rows: u128,
    pub(super) repeat: Repeat,
}

impl Reach<'_> {
    /// The `y` extent it reaches, saturating at `u32::MAX`.
    pub(super) fn extent(self) -> u32 {
        u32::try_from(self.rows).unwrap_or(u32::MAX)
    }
}

/// The member of `flattened` that `builds` and whose own rows reach highest, the first of a tie, or
/// `None` when no such member names a row.
pub(super) fn highest_reach<'a>(
    flattened: &[(u32, &'a Member)],
    ground: Ground<'_>,
    builds: impl Fn(&Member) -> bool,
) -> Option<Reach<'a>> {
    flattened
        .iter()
        .filter_map(|&(y_offset, member)| {
            let (top, repeat) = own_top(member, y_offset, ground)?;
            builds(member).then(|| Reach {
                member,
                y_offset,
                // A row and its copies' reach can pass `u64`.
                rows: u128::from(top) + u128::from(repeat.reach().1) + u128::from(y_offset) + 1,
                repeat,
            })
        })
        .reduce(|highest, next| {
            if next.rows > highest.rows {
                next
            } else {
                highest
            }
        })
}

/// The highest row the first copy of `member` takes above its `level`, and its copies; `None` for
/// a member that hangs on a wall, seats on one or cuts one, and for a line that names no cell of
/// the footprint.
fn own_top(member: &Member, y_offset: u32, ground: Ground<'_>) -> Option<(u64, Repeat)> {
    let (shape, repeat) = match member.role {
        MemberRole::Floor => return Some((0, Repeat::ONCE)),
        MemberRole::Place => return Some((def_top(member, ground.defs)?, Repeat::ONCE)),
        MemberRole::Staircase | MemberRole::Ladder => {
            let top = climbed_to(member, y_offset, ground.storeys, ground.footprint)
                .ok()?
                .base;
            return Some((u64::from(top - y_offset), Repeat::ONCE));
        }
        MemberRole::Walls | MemberRole::Roof | MemberRole::Arch | MemberRole::Other(_) => {
            return None;
        }
        MemberRole::Fill => (Shape::Box, Repeat::ONCE),
        MemberRole::RawFill => (Shape::Box, held(member, ground.repeats)),
        MemberRole::RawBlock => (Shape::Cell, held(member, ground.repeats)),
        MemberRole::Column => (Shape::column(member)?, read_series(member).ok()?),
        _ => (Shape::Cell, Repeat::ONCE),
    };
    Some((named_top(member, shape, repeat, ground.footprint)?, repeat))
}

/// The copies the `raw_repeat` over `member` writes of it, once with none.
fn held(member: &Member, repeats: &Repeats) -> Repeat {
    repeats
        .get(&member.span.start)
        .copied()
        .unwrap_or(Repeat::ONCE)
}

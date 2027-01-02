//! The struct as written: every member at the size its line asks for, whether or not it builds
//! (`spec/lint` "Lowering").

use crate::ast::ValueKind;
use crate::intent::{Member, MemberRole};

use crate::block_array::Dims;
use crate::block_array::level::level_place;
use crate::block_array::wall_column::WallColumn;

use super::paint_set::Section;
use super::roof_kind::{shape_rise, tallest_rise};

/// Every member a body of `size` writes, by section as a [`PaintSet`] numbers them, each with its
/// level's `y` offset, or `None` under a `level` that is not placed: one whose line places no
/// members, or one inside another `level`.
///
/// [`PaintSet`]: super::paint_set::PaintSet
pub(super) fn written_members(
    members: &[Member],
    size: (u32, u32),
) -> Vec<Vec<(Option<u32>, &Member)>> {
    let mut sections = vec![Vec::new()];
    for member in members {
        if !matches!(member.role, MemberRole::Level) {
            sections[0].push((Some(0), member));
            continue;
        }
        let place = level_place(member, size).ok();
        let under = &member.children.members;
        if place.is_some_and(|place| place.footprint.is_some()) {
            sections.push(Vec::new());
            let own = sections.len() - 1;
            under_level(under, place.map(|place| place.y), &mut sections[own]);
        } else {
            under_level(under, place.map(|place| place.y), &mut sections[0]);
        }
    }
    sections
}

/// The members under a level placed at `y`, a nested level placing none of its own.
fn under_level<'a>(
    members: &'a [Member],
    y: Option<u32>,
    out: &mut Vec<(Option<u32>, &'a Member)>,
) {
    for member in members {
        if matches!(member.role, MemberRole::Level) {
            under_level(&member.children.members, None, out);
        } else {
            out.push((y, member));
        }
    }
}

/// What a section's walls and roofs ask for as written, whether or not they paint or draw.
#[derive(Debug)]
pub(super) struct Written {
    /// Every row the placed `walls` members are written to.
    pub(super) walls: WallColumn,
    /// The `(level y, height)` of each placed `walls` member written with a positive `height=`.
    pub(super) placed_walls: Vec<(u32, u32)>,
    /// The row a roof would seat on: the highest of those rows, or with none the columns'.
    pub(super) seat: u32,
    /// The `y` extent the members' own rows reach.
    pub(super) own_rows: u32,
    /// The tallest rise of a roof whose line says its shape.
    pub(super) rise: u32,
    /// The `y` extent of the body with every placed `walls` member painted and every roof drawn.
    pub(super) height: u32,
    /// The `y` extent [`Self::height`] could grow to once a roof whose line does not say its shape
    /// draws.
    pub(super) reach: u32,
    /// How many columns the roofs reach past the body's `size=`, at the largest `overhang=` one is
    /// written with; an unreadable one counts as none, the default its `W_IGNORED_ARGUMENT` puts in
    /// its place.
    pub(super) ring: u32,
    /// Whether a `walls` member is written with no positive `height=`.
    pub(super) unsized_walls: bool,
    /// Whether a `walls` member sits under a `level` that is not placed.
    pub(super) unplaced_walls: bool,
    /// Whether a `floor` is written on row 0.
    pub(super) floor: bool,
    /// How many `roof` members are written, drawn or not.
    pub(super) roofs: usize,
}

/// The rows a section's members name themselves, painted or not.
#[derive(Debug, Clone, Copy)]
pub(super) struct OwnRows {
    /// The `y` extent they reach, `0` with none.
    pub(super) extent: u32,
    /// The highest row a `column` takes, `None` with none.
    pub(super) columns: Option<u32>,
}

impl Written {
    /// What `members` write in `section` of a body of `size`, `own` being the rows they name
    /// themselves.
    pub(super) fn of(
        members: &[(Option<u32>, &Member)],
        section: &Section<'_>,
        size: (u32, u32),
        own: OwnRows,
    ) -> Self {
        let Section {
            base, footprint, ..
        } = *section;
        let walls = || {
            members
                .iter()
                .filter(|(_, m)| matches!(m.role, MemberRole::Walls))
        };
        let roofs = || {
            members
                .iter()
                .map(|(_, m)| *m)
                .filter(|m| matches!(m.role, MemberRole::Roof))
        };
        let placed: Vec<(u32, u32)> = walls()
            .filter_map(|(y_offset, m)| y_offset.zip(height_value(m)))
            .collect();
        let held_up = placed
            .iter()
            .map(|(y_offset, h)| y_offset.saturating_add(*h))
            .max()
            .or(own.columns);
        let seat = held_up.unwrap_or(base);
        let overhang = roofs()
            .filter_map(|m| m.nonneg_u32("overhang"))
            .max()
            .unwrap_or(0);
        let roof_w = footprint.w.saturating_add(overhang.saturating_mul(2));
        let roof_h = footprint.h.saturating_add(overhang.saturating_mul(2));
        let rises: Vec<Option<u32>> = roofs().map(|m| shape_rise(m, roof_w, roof_h)).collect();
        let rise = rises.iter().flatten().copied().max().unwrap_or(0);
        let reach_rise = if rises.contains(&None) {
            rise.max(tallest_rise(roof_w, roof_h))
        } else {
            rise
        };
        let height_with = |rise: u32| {
            let built = match (held_up, rise) {
                (None, 0) => 1,
                _ => 1u32.saturating_add(seat).saturating_add(rise),
            };
            built.max(own.extent)
        };
        Self {
            walls: WallColumn::from_walls(placed.iter().copied()),
            placed_walls: placed,
            seat,
            own_rows: own.extent,
            rise,
            height: height_with(rise),
            reach: height_with(reach_rise),
            ring: footprint.ring(overhang, size),
            unsized_walls: walls().any(|(_, m)| height_value(m).is_none()),
            unplaced_walls: walls()
                .any(|(y_offset, m)| y_offset.is_none() && height_value(m).is_some()),
            floor: members
                .iter()
                .any(|(y_offset, m)| *y_offset == Some(0) && matches!(m.role, MemberRole::Floor)),
            roofs: roofs().count(),
        }
    }
}

/// `sections`, the sections of one body, each holding the height, reach and ring the body has with
/// all of them, at least the `dims` it is built with: a roof can seat on columns over walls that
/// paint nothing.
pub(super) fn joined(sections: Vec<Written>, dims: Dims) -> Vec<Written> {
    let largest = |of: fn(&Written) -> u32| sections.iter().map(of).max().unwrap_or(0);
    let (height, reach) = (largest(|s| s.height), largest(|s| s.reach));
    let ring = largest(|s| s.ring);
    let unplaced_walls = sections.iter().any(|section| section.unplaced_walls);
    sections
        .into_iter()
        .map(|section| Written {
            height: height.max(dims.y),
            reach: reach.max(dims.y),
            ring,
            unplaced_walls,
            ..section
        })
        .collect()
}

/// A positive `height=` that fits `u32`, else `None` rather than a saturated height.
pub(super) fn height_value(member: &Member) -> Option<u32> {
    let raw = member.arguments.get("height")?;
    match &raw.value.kind {
        ValueKind::Int(v) if *v > 0 => u32::try_from(*v).ok(),
        _ => None,
    }
}

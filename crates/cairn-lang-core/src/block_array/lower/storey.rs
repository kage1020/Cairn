//! The `level`s of a body, and the one a `staircase` or `ladder` climbs to (`spec/blockstate`
//! "Derive by default, promote on override").

use crate::ast::ValueKind;
use crate::diagnostic::Diagnostic;
use crate::ids::shown_text;
use crate::intent::{Member, MemberRole};
use crate::prose::or_list;
use crate::suggest::{did_you_mean, nearest_match};

use crate::block_array::args::diag_invalid_member;
use crate::block_array::geometry::Plot;
use crate::block_array::level::level_place;
use crate::block_array::openings::WallSide;

/// A `level` of a body.
#[derive(Clone, Copy)]
pub(super) struct Storey<'a> {
    /// The row its members are measured from.
    pub(super) base: u32,
    /// The columns it stands on, from the low corner of the body's `size=`.
    pub(super) footprint: Plot,
    level: &'a Member,
}

impl<'a> Storey<'a> {
    /// The level as a message names it: `` `level id=upper y=4` ``.
    pub(super) fn named(self) -> String {
        level_line(self.level)
    }

    fn id(self) -> Option<&'a str> {
        self.level.id.as_deref()
    }
}

/// `level` as a message names it: `` `level id=upper y=4` ``.
pub(super) fn level_line(level: &Member) -> String {
    let placing = level.level_placing();
    match level.id.as_deref() {
        Some(id) => format!("`level id={} {placing}`", shown_text(id)),
        None => format!("`level {placing}`"),
    }
}

/// Every `level` of `members` that its line places in a body of `size`, in source order.
pub(super) fn storeys_of(members: &[Member], size: (u32, u32)) -> Vec<Storey<'_>> {
    members
        .iter()
        .filter(|member| matches!(member.role, MemberRole::Level))
        .filter_map(|level| {
            let place = level_place(level, size).ok()?;
            Some(Storey {
                base: place.y,
                footprint: place.footprint.unwrap_or(Plot::of_size(size)),
                level,
            })
        })
        .collect()
}

/// The `(x, z)` columns of the first and the last of the `rows` steps `member` takes up the wall its
/// `at=` names of the section on `footprint`, or `None` for a line that leaves those walls.
fn ends(member: &Member, rows: u32, footprint: Plot) -> Option<[(u32, u32); 2]> {
    let ValueKind::DotRef(at) = &member.written("at")?.value.kind else {
        return None;
    };
    let side = WallSide::from_ident(at.tail().first()?)?;
    let first = member.nonneg_u32("offset")?;
    let last = match (&member.role, rows.checked_sub(1)?) {
        (MemberRole::Ladder, _) => first,
        (_, along) if member.ident_value("facing") == Some("left") => first.checked_sub(along)?,
        (_, along) => first.checked_add(along)?,
    };
    let (dx, dz) = side.outward_normal();
    let inside = |offset: u32| {
        let (x, z) = footprint.wall_column(side, offset)?;
        let column = (x.checked_add_signed(-dx)?, z.checked_add_signed(-dz)?);
        footprint.holds(column, 1).then_some(column)
    };
    Some([inside(first)?, inside(last)?])
}

/// The level of `storeys` that `member`, standing on the storey with base row `base` of the section
/// on `footprint`, climbs to: the one its `to_level=` names, or the lowest above it; or the refusal
/// of a line with none. A level whose footprint it would come up outside is none it can climb to.
pub(super) fn climbed_to<'a>(
    member: &Member,
    base: u32,
    storeys: &[Storey<'a>],
    footprint: Plot,
) -> Result<Storey<'a>, Box<Diagnostic>> {
    let keyword = member.role.keyword();
    let top = match member.role {
        MemberRole::Ladder => "top rung",
        _ => "last step",
    };
    let missed = |storey: &Storey<'_>| {
        let [_, last] = ends(member, storey.base.checked_sub(base)?, footprint)?;
        (!storey.footprint.holds(last, 0)).then_some(last)
    };
    let over_it = |storey: &Storey<'_>| missed(storey).is_none();
    let refuse = |primary: String, mut notes: Vec<String>| {
        let reached: Vec<Storey<'_>> = storeys.iter().copied().filter(over_it).collect();
        notes.push(levels_above(keyword, base, &reached));
        Err(Box::new(diag_invalid_member(member, primary, notes)))
    };
    let Some(written) = member.written("to_level") else {
        let next = storeys
            .iter()
            .filter(|storey| storey.base > base && over_it(storey))
            .min_by_key(|storey| storey.base);
        if let Some(next) = next {
            return Ok(*next);
        }
        let above = storeys.iter().filter(|storey| storey.base > base);
        let beside: Vec<String> = above.map(|storey| storey.named()).collect();
        return match ends(member, 1, footprint).zip(or_list(&beside)) {
            Some(([(x, z), _], beside)) => Err(Box::new(diag_invalid_member(
                member,
                format!(
                    "{keyword} starts at x={x}, z={z}, and its {top} comes up in the footprint of \
                     no `level` above it"
                ),
                vec![come_up_in(&beside)],
            ))),
            None => refuse(
                format!("{keyword} has no `level` above it to climb to"),
                Vec::new(),
            ),
        };
    };
    let ValueKind::Ident(name) = &written.value.kind else {
        return refuse(
            format!(
                "{keyword} `to_level=` must be the `id=` of a `level`, not {}",
                written.value.describe(),
            ),
            Vec::new(),
        );
    };
    let shown = shown_text(name);
    let Some(named) = storeys
        .iter()
        .find(|storey| storey.id() == Some(name.as_str()))
    else {
        let ids = storeys.iter().filter_map(|storey| storey.id());
        return refuse(
            format!("{keyword} `to_level={shown}`: no `level` of this body has `id={shown}`"),
            nearest_match(name, ids)
                .map(|near| did_you_mean(&format!("to_level={}", shown_text(near))))
                .into_iter()
                .collect(),
        );
    };
    if named.base <= base {
        return refuse(
            format!(
                "{keyword} `to_level={shown}` names {}, which is not above row {base}, the base \
                 row of the storey it stands on",
                named.named(),
            ),
            Vec::new(),
        );
    }
    if let Some((x, z)) = missed(named) {
        return Err(Box::new(diag_invalid_member(
            member,
            format!(
                "{keyword} `to_level={shown}` names {}, whose footprint does not hold its {top}, \
                 at x={x}, z={z}",
                named.named(),
            ),
            vec![come_up_in(&named.named())],
        )));
    }
    Ok(*named)
}

/// The note on a flight that comes up outside every one of `levels`.
fn come_up_in(levels: &str) -> String {
    format!("move it with `offset=`, or to another wall, so that it comes up in {levels}")
}

/// The note listing the levels of `storeys` a `keyword` line can climb to from row `base`.
fn levels_above(keyword: &str, base: u32, storeys: &[Storey<'_>]) -> String {
    let mut above: Vec<Storey<'_>> = storeys
        .iter()
        .copied()
        .filter(|storey| storey.base > base)
        .collect();
    above.sort_by_key(|storey| storey.base);
    if above.is_empty() {
        return format!(
            "a {keyword} climbs from the storey it is written in to a `level` above it: write that \
             storey as `level id=upper y=N`, with `N` over {base}"
        );
    }
    let named: Vec<String> = above.into_iter().map(Storey::named).collect();
    format!(
        "`to_level=` takes the `id=` of a `level` above this one, and with none the next one up: \
         {}",
        named.join(", "),
    )
}

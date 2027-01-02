//! How the members of a paint set size its volume (`spec/compilation` "Level grouping and volume
//! derivation").

use crate::ast::ValueKind;
use crate::diagnostic::Diagnostic;
use crate::intent::{DefIr, Member, MemberRole};
use crate::resolve::ScopeResolution;

use crate::block_array::Dims;
use crate::block_array::args::{diag_invalid_member, nonneg_int_or_ignore};
use crate::block_array::material::TargetRegistry;

use super::members::member_will_paint;
use super::place::reads_a_slot;
use super::roof_kind::{roof_draws, roof_rise};
use super::rows::{Ground, Reach, highest, reaches};
use super::written::height_value;

/// The roofs, and the member whose own rows reach highest, that widen or raise a body's extent past
/// its `size=` and the row a roof seats on.
pub(super) struct Raisers<'a> {
    /// The roof with the largest `overhang=`, and that overhang, `None` when no roof overhangs.
    pub(super) widest: Option<(&'a Member, u32)>,
    /// The roof that rises most over the walls, and its rise, `None` when no roof rises.
    pub(super) tallest: Option<(&'a Member, u32)>,
    /// Every member that names rows of its own and waits on no slot.
    pub(super) named: Vec<Reach<'a>>,
}

impl<'a> Raisers<'a> {
    /// The raisers of `flattened` on `ground`, `waits` saying which members build nothing until a
    /// slot they read resolves, reporting an unreadable `overhang=` on every roof.
    fn of(
        flattened: &[(u32, &'a Member)],
        ground: Ground<'_>,
        waits: impl Fn(&Member) -> bool,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Self {
        let (interior_w, interior_h) = ground.footprint;
        let widest = widest_roof(flattened, diagnostics);
        let overhang = widest.map_or(0, |(_, overhang)| overhang);
        Self {
            widest: widest.filter(|&(_, overhang)| overhang > 0),
            tallest: tallest_roof(flattened, interior_w, interior_h, overhang)
                .filter(|&(_, rise)| rise > 0),
            named: reaches(flattened, ground)
                .filter(|reach| !waits(reach.member))
                .collect(),
        }
    }

    /// The largest `overhang=` of a roof that draws, `0` with none.
    pub(super) fn overhang(&self) -> u32 {
        self.widest.map_or(0, |(_, overhang)| overhang)
    }

    /// The tallest rise of a roof that draws, `0` with none.
    pub(super) fn rise(&self) -> u32 {
        self.tallest.map_or(0, |(_, rise)| rise)
    }

    /// The member whose own rows reach highest.
    pub(super) fn highest(&self) -> Option<Reach<'a>> {
        highest(self.named.iter().copied())
    }

    /// The `y` extent the members' own rows reach, saturating at `u32::MAX`, `0` with none.
    pub(super) fn own_rows(&self) -> u32 {
        self.highest().map_or(0, Reach::extent)
    }
}

/// Whether `member` builds nothing until a slot it reads resolves, where others take a block of
/// their own.
fn waits_on_a_slot(
    member: &Member,
    defs: &[DefIr],
    scope: Option<&ScopeResolution>,
    registry: Option<&dyn TargetRegistry>,
    theme_missing: bool,
) -> bool {
    match member.role {
        MemberRole::Fill if member.pours_fluid() => false,
        MemberRole::Floor | MemberRole::Fill | MemberRole::BlockDisplay => {
            !member_will_paint(member, scope, registry, theme_missing)
        }
        MemberRole::Hologram | MemberRole::Place => theme_missing && reads_a_slot(member, defs),
        _ => false,
    }
}

/// The member a body's roofs seat on, and its top row.
#[derive(Clone, Copy)]
pub(super) struct Seat<'a> {
    pub(super) member: &'a Member,
    /// The offset of the `level` it is written under, `0` in the body.
    pub(super) y_offset: u32,
    /// The last row it reaches, counting its `level`.
    pub(super) top: u128,
}

impl<'a> Seat<'a> {
    /// The `walls` of `flattened` that paint and reach highest, or with none the `column` that does,
    /// the first of a tie; `None` with neither.
    pub(super) fn of(
        flattened: &'a [(u32, &'a Member)],
        ground: Ground<'_>,
        scope: Option<&'a ScopeResolution>,
        registry: Option<&'a dyn TargetRegistry>,
        theme_missing: bool,
    ) -> Option<Self> {
        let walls = painting_wall_members(flattened, scope, registry, theme_missing)
            .map(|(member, y_offset, h)| Self {
                member,
                y_offset,
                top: u128::from(y_offset) + u128::from(h),
            })
            .reduce(|tallest, next| {
                if next.top > tallest.top {
                    next
                } else {
                    tallest
                }
            });
        walls.or_else(|| {
            highest(columns(flattened, ground)).map(|column| Self {
                member: column.member,
                y_offset: column.y_offset,
                top: column.rows - 1,
            })
        })
    }

    /// The row a roof seats on, saturating at `u32::MAX`.
    pub(super) fn row(self) -> u32 {
        u32::try_from(self.top).unwrap_or(u32::MAX)
    }
}

/// The volume a body derives, and the members that set it.
pub(super) struct Volume<'a> {
    pub(super) raisers: Raisers<'a>,
    /// What a roof seats on, `None` when it lies on the base row.
    pub(super) seat: Option<Seat<'a>>,
    pub(super) dims: Dims,
}

impl<'a> Volume<'a> {
    /// The volume of `flattened` on `ground`, its materials resolved by the scope, the target and
    /// whether the theme is missing, reporting an unreadable `overhang=` on every roof.
    pub(super) fn of(
        flattened: &'a [(u32, &'a Member)],
        ground: Ground<'_>,
        (scope, registry, theme_missing): (
            Option<&'a ScopeResolution>,
            Option<&'a dyn TargetRegistry>,
            bool,
        ),
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Self {
        let waits =
            |member: &Member| waits_on_a_slot(member, ground.defs, scope, registry, theme_missing);
        let raisers = Raisers::of(flattened, ground, waits, diagnostics);
        let seat = Seat::of(flattened, ground, scope, registry, theme_missing);
        let (width, depth) = ground.footprint;
        let widened = |side: u32| side.saturating_add(raisers.overhang().saturating_mul(2));
        let dims = Dims {
            x: widened(width),
            y: 1u32
                .saturating_add(seat.map_or(0, Seat::row))
                .saturating_add(raisers.rise())
                .max(raisers.own_rows()),
            z: widened(depth),
        };
        Self {
            raisers,
            seat,
            dims,
        }
    }

    /// The row a roof seats on, `0` with nothing to hold it up.
    pub(super) fn seat_row(&self) -> u32 {
        self.seat.map_or(0, Seat::row)
    }
}

/// The reach of each `column` of `flattened`.
pub(super) fn columns<'a>(
    flattened: &[(u32, &'a Member)],
    ground: Ground<'_>,
) -> impl Iterator<Item = Reach<'a>> {
    reaches(flattened, ground).filter(|reach| matches!(reach.member.role, MemberRole::Column))
}

/// The first of `terms` with the largest value, or `None` with none.
fn largest<'a>(terms: impl Iterator<Item = (&'a Member, u32)>) -> Option<(&'a Member, u32)> {
    terms.reduce(|largest, next| if next.1 > largest.1 { next } else { largest })
}

/// The `(y_offset, height)` pairs of every walls member that will stand and paint.
///
/// The volume and the [`WallColumn`] both read this one list (`spec/compilation` "Level grouping
/// and volume derivation").
///
/// [`WallColumn`]: crate::block_array::wall_column::WallColumn
pub(super) fn painting_walls<'a>(
    flattened: &'a [(u32, &'a Member)],
    scope: Option<&'a ScopeResolution>,
    registry: Option<&'a dyn TargetRegistry>,
    theme_missing: bool,
) -> impl Iterator<Item = (u32, u32)> + 'a {
    painting_wall_members(flattened, scope, registry, theme_missing)
        .map(|(_, y_offset, h)| (y_offset, h))
}

/// Whether walls of `flattened` that end at row `wall_top` carry on up to the roof.
pub(super) fn walls_rise_to_roof<'a>(
    flattened: &'a [(u32, &'a Member)],
    scope: Option<&'a ScopeResolution>,
    registry: Option<&'a dyn TargetRegistry>,
    theme_missing: bool,
    wall_top: u32,
) -> bool {
    painting_wall_members(flattened, scope, registry, theme_missing).any(|(member, y_offset, h)| {
        y_offset.saturating_add(h) == wall_top
            && !matches!(
                member.arguments.get("to_roof").map(|raw| &raw.value.kind),
                Some(ValueKind::Bool(false))
            )
    })
}

/// Every walls member of `flattened` that will stand and paint, with its level offset and
/// `height=`.
fn painting_wall_members<'a>(
    flattened: &'a [(u32, &'a Member)],
    scope: Option<&'a ScopeResolution>,
    registry: Option<&'a dyn TargetRegistry>,
    theme_missing: bool,
) -> impl Iterator<Item = (&'a Member, u32, u32)> + 'a {
    flattened
        .iter()
        .filter(|(_, m)| matches!(m.role, MemberRole::Walls))
        .filter(move |(_, m)| member_will_paint(m, scope, registry, theme_missing))
        .filter_map(|&(y_offset, m)| height_value(m).map(|h| (m, y_offset, h)))
}

/// The roof that draws with the largest `overhang=`, the first of a tie, and that overhang,
/// reporting an unreadable one on every roof.
///
/// The one reader that reports `overhang=`, so a value not checked here is reported nowhere.
fn widest_roof<'a>(
    flattened: &[(u32, &'a Member)],
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<(&'a Member, u32)> {
    largest(
        flattened
            .iter()
            .map(|(_, m)| *m)
            .filter(|m| matches!(m.role, MemberRole::Roof))
            .filter_map(|m| {
                let draws = roof_draws(m);
                let consequence = if draws.is_some() {
                    "the roof is drawn flush with the wall line"
                } else {
                    "this roof draws nothing either way — see the finding on the same line"
                };
                let read = nonneg_int_or_ignore(m, "overhang", consequence, diagnostics);
                draws.and(read).map(|overhang| (m, overhang))
            }),
    )
}

/// The roof that draws with the tallest rise, the first of a tie, and that rise, measured on the
/// overhang-inflated box.
fn tallest_roof<'a>(
    flattened: &[(u32, &'a Member)],
    interior_w: u32,
    interior_h: u32,
    overhang: u32,
) -> Option<(&'a Member, u32)> {
    let roof_w = interior_w.saturating_add(overhang.saturating_mul(2));
    let roof_h = interior_h.saturating_add(overhang.saturating_mul(2));
    largest(
        flattened
            .iter()
            .map(|(_, m)| *m)
            .filter(|m| matches!(m.role, MemberRole::Roof))
            .filter_map(|m| roof_rise(m, roof_w, roof_h).map(|rise| (m, rise))),
    )
}

/// The note on a `walls` refused for its `height=`, saying what one is.
const WALLS_HEIGHT_FORM: &str = "write `height=N`, where `N` is a positive integer: the walls fill \
                                 the `N` rows above the base row";

/// The walls member's positive `height=`, or `None` after the `E_INVALID_MEMBER` refusing it.
pub(super) fn wall_height(member: &Member, diagnostics: &mut Vec<Diagnostic>) -> Option<u32> {
    if let Some(h) = height_value(member) {
        return Some(h);
    }
    let primary = match member.arguments.get("height") {
        Some(raw) => format!(
            "walls `height=` must be a positive integer that fits in u32, not {}",
            raw.value.describe(),
        ),
        None => "walls has no `height=`, so nothing says how many rows it rises".to_owned(),
    };
    diagnostics.push(diag_invalid_member(
        member,
        primary,
        vec![WALLS_HEIGHT_FORM.to_owned()],
    ));
    None
}

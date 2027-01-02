//! How the `walls`, `roof`, `floor` and imported raw members of a paint set size its volume.

use crate::ast::ValueKind;
use crate::diagnostic::Diagnostic;
use crate::intent::{Member, MemberRole};
use crate::resolve::ScopeResolution;

use crate::block_array::args::{diag_invalid_member, nonneg_int_or_ignore};
use crate::block_array::material::TargetRegistry;

use super::members::member_will_paint;
use super::repeat::{HighestMember, Repeats, highest_member};
use super::roof_kind::{roof_draws, roof_rise};
use super::written::height_value;

/// The roofs, and the floor or imported raw member, that widen or raise a body's extent past its
/// `size=` and walls (`spec/compilation` "Level grouping and volume derivation").
pub(super) struct Raisers<'a> {
    /// The roof with the largest `overhang=`, and that overhang, `None` when no roof overhangs.
    pub(super) widest: Option<(&'a Member, u32)>,
    /// The roof that rises most over the walls, and its rise, `None` when no roof rises.
    pub(super) tallest: Option<(&'a Member, u32)>,
    /// The floor or imported raw member whose rows reach highest.
    pub(super) highest: Option<HighestMember<'a>>,
}

impl<'a> Raisers<'a> {
    /// The raisers of `flattened` on an `interior_w` by `interior_h` interior, `paints` saying which
    /// members' material resolves, reporting an unreadable `overhang=` on every roof.
    pub(super) fn of(
        flattened: &[(u32, &'a Member)],
        repeats: &Repeats,
        (interior_w, interior_h): (u32, u32),
        paints: impl Fn(&Member) -> bool,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Self {
        let widest = widest_roof(flattened, diagnostics);
        let overhang = widest.map_or(0, |(_, overhang)| overhang);
        Self {
            widest: widest.filter(|&(_, overhang)| overhang > 0),
            tallest: tallest_roof(flattened, interior_w, interior_h, overhang)
                .filter(|&(_, rise)| rise > 0),
            highest: highest_member(flattened, repeats, paints),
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

    /// The `y` extent the floors and imported raw members reach, saturating at `u32::MAX`, `0` with
    /// none.
    pub(super) fn built(&self) -> u32 {
        self.highest.map_or(0, HighestMember::extent)
    }
}

/// The first of `terms` with the largest value, or `None` with none.
fn largest<'a>(terms: impl Iterator<Item = (&'a Member, u32)>) -> Option<(&'a Member, u32)> {
    terms.reduce(|largest, next| if next.1 > largest.1 { next } else { largest })
}

/// Highest wall row across `(y_offset, height)` pairs, `0` with none.
pub(super) fn max_wall_top(walls: &[(u32, u32)]) -> u32 {
    walls
        .iter()
        .map(|(y_offset, h)| y_offset.saturating_add(*h))
        .max()
        .unwrap_or(0)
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

/// The [`painting_walls`] member whose top row is highest, the first of a tie, with its level
/// offset and `height=`.
pub(super) fn tallest_walls<'a>(
    flattened: &'a [(u32, &'a Member)],
    scope: Option<&'a ScopeResolution>,
    registry: Option<&'a dyn TargetRegistry>,
    theme_missing: bool,
) -> Option<(&'a Member, u32, u32)> {
    let top = |(_, y_offset, h): (&Member, u32, u32)| u64::from(y_offset) + u64::from(h);
    painting_wall_members(flattened, scope, registry, theme_missing).reduce(|tallest, next| {
        if top(next) > top(tallest) {
            next
        } else {
            tallest
        }
    })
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
            && matches!(
                member.arguments.get("to_roof").map(|raw| &raw.value.kind),
                Some(ValueKind::Bool(true))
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

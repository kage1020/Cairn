//! Where a `place` row lands relative to the rows placed before it.

use crate::ast::ValueKind;
use crate::diagnostic::{Diagnostic, DiagnosticCode, DiagnosticNote};
use crate::intent::{Member, MemberRole, SiteIr};
use crate::resolve::place_scope_key;

use crate::block_array::args::{UnreadArgument, read_or_ignore};
use crate::block_array::{Dims, Placement};

/// Where one `place` line lands relative to prior placements, finished by [`PlaceAnchor::origin`]
/// once the new body's dims are known.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PlaceAnchor {
    /// `at=origin`.
    WorldOrigin,
    /// `east_of=ID gap=N`: the prior placement's origin and inflated `dims.x`.
    EastOf {
        prior_origin: (i32, i32, i32),
        prior_dims_x: u32,
        gap: i64,
    },
    /// `north_of=ID gap=N`: the prior placement's origin; the step back is the new body's depth.
    NorthOf {
        prior_origin: (i32, i32, i32),
        gap: i64,
    },
}

/// A placement [`PlaceAnchor::origin`] works out lies partly outside the `i32` range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct PlacementOutOfRange {
    pub(super) corner: PlacementCorner,
    pub(super) axis: char,
    pub(super) coord: i128,
}

/// Which end of a placement's box left the range, and so what `coord` holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PlacementCorner {
    /// The low-`x`, low-`z` origin the placement records.
    Origin,
    /// The body's far edge, `origin + dims − 1`, on the first of `x` and `z` that leaves the range.
    FarEdge,
}

impl PlacementOutOfRange {
    /// `coord` as the `i32` it has to fit in, or the refusal.
    fn fit(corner: PlacementCorner, axis: char, coord: i128) -> Result<i32, Self> {
        i32::try_from(coord).map_err(|_| Self {
            corner,
            axis,
            coord,
        })
    }

    /// The primary and the note of the `W_DEFERRED_MEMBER` on the row this refuses.
    pub(super) fn deferral(self) -> (String, &'static str) {
        let Self {
            corner,
            axis,
            coord,
        } = self;
        let (what, recorded, repair) = match corner {
            PlacementCorner::Origin => (
                "origin works out to",
                "a placement's origin is recorded in",
                "shorten the `gap=` on this row or on a row it is placed relative to",
            ),
            PlacementCorner::FarEdge => (
                "body reaches",
                "a placement's cells are addressed in",
                "shrink the body with its `def`'s `size=` or a roof's `overhang=`, or shorten \
                 the `gap=` on this row or on a row it is placed relative to",
            ),
        };
        (
            format!(
                "this placement's {what} {axis}={coord}, past the {} to {} range {recorded}",
                i32::MIN,
                i32::MAX,
            ),
            repair,
        )
    }
}

impl PlaceAnchor {
    /// The world origin of a placement whose body has `dims` (`spec/components-editing-sites`
    /// "Origin selectors"), or which end of it leaves `i32`.
    ///
    /// `y` is unchecked: no selector moves it, and one that does has to join the check.
    pub(super) fn origin(self, dims: Dims) -> Result<(i32, i32, i32), PlacementOutOfRange> {
        use PlacementCorner::{FarEdge, Origin};
        let fit = PlacementOutOfRange::fit;
        // The low corner first: the far edge is measured from it.
        let (x, y, z) = match self {
            Self::WorldOrigin => (0, 0, 0),
            Self::EastOf {
                prior_origin: (x, y, z),
                prior_dims_x,
                gap,
            } => {
                let next_x = i128::from(x) + i128::from(prior_dims_x) + i128::from(gap);
                (fit(Origin, 'x', next_x)?, y, z)
            }
            Self::NorthOf {
                prior_origin: (x, y, z),
                gap,
            } => {
                let next_z = i128::from(z) - i128::from(dims.z) - i128::from(gap);
                (x, y, fit(Origin, 'z', next_z)?)
            }
        };
        // INVARIANT: `size=` is non-zero, so `origin + dims − 1` is the last cell.
        debug_assert!(
            dims.x > 0 && dims.z > 0,
            "a placed body has a zero extent: {dims:?}",
        );
        for (axis, low, extent) in [('x', x, dims.x), ('z', z, dims.z)] {
            fit(FarEdge, axis, i128::from(low) + i128::from(extent) - 1)?;
        }
        Ok((x, y, z))
    }
}

/// Read a `place` line's `at=origin` / `east_of=` / `north_of=` selector into a [`PlaceAnchor`].
///
/// `placed` finds a prior placement by its `site::SITE::PLACE_ID` key. The anchor is `None` when
/// the prior place did not lower. An unreadable `gap=` reads as `0`, and its [`UnreadArgument`]
/// comes back for the caller to report.
pub(super) fn resolve_place_anchor<'p>(
    member: &Member,
    placed: impl Fn(&str) -> Option<&'p Placement>,
    site_name: &str,
) -> (Option<PlaceAnchor>, Option<UnreadArgument>) {
    if let Some(value) = member.arguments.get("at")
        && matches!(&value.value.kind, ValueKind::Ident(s) if s == "origin")
    {
        return (Some(PlaceAnchor::WorldOrigin), None);
    }
    let (gap, gap_unread) = match read_or_ignore(
        member,
        "gap",
        |kind| match kind {
            ValueKind::Int(n) => Some(*n),
            _ => None,
        },
        "a non-negative integer",
    ) {
        Ok(gap) => (gap.unwrap_or(0), None),
        Err(unread) => (0, Some(unread)),
    };
    let prior = |key: &str| {
        member
            .arguments
            .get(key)
            .and_then(|v| v.value.as_label_str())
            .and_then(|target| placed(&place_scope_key(site_name, target)))
            .map(|placement| (placement.origin, placement.dims.x))
    };
    let anchor = if let Some((prior_origin, prior_dims_x)) = prior("east_of") {
        Some(PlaceAnchor::EastOf {
            prior_origin,
            prior_dims_x,
            gap,
        })
    } else {
        prior("north_of").map(|(prior_origin, _)| PlaceAnchor::NorthOf { prior_origin, gap })
    };
    (anchor, gap_unread)
}

/// The `W_DEFERRED_MEMBER` on a row of `site` whose `east_of=` or `north_of=` names a row that did
/// not lower, with a note on that row.
pub(super) fn prior_not_lowered(member: &Member, site: &SiteIr) -> Diagnostic {
    let written = ["east_of", "north_of"].into_iter().find_map(|key| {
        let target = member.arguments.get(key)?.value.as_label_str()?;
        Some((key, target))
    });
    let prior = written.and_then(|(_, target)| {
        site.placements
            .iter()
            .find(|row| matches!(row.role, MemberRole::Place) && row.id.as_deref() == Some(target))
    });
    Diagnostic {
        code: DiagnosticCode::DeferredMember,
        span: member.span.clone(),
        primary: format!(
            "{} names a place that did not lower, so this placement's origin cannot be resolved",
            written.map_or_else(
                || "`east_of=` / `north_of=`".to_owned(),
                |(key, target)| format!("`{key}={target}`"),
            ),
        ),
        notes: vec![DiagnosticNote {
            span: prior.map(|row| row.span.clone()),
            message: written.map_or_else(
                || {
                    "the row it names did not lower, and that row's own finding says why; this \
                     row is placed once that row lowers"
                        .to_owned()
                },
                |(_, target)| {
                    format!(
                        "`{target}` did not lower, and its own finding says why; this row is \
                         placed once `{target}` lowers"
                    )
                },
            ),
        }],
        data: None,
    }
}

/// Where a `place` row with an unreadable `gap=` ended up, which picks its finding's note.
#[derive(Clone, Copy)]
pub(super) enum GapOutcome {
    /// Placed at the `gap=0` the unreadable value falls back to.
    Placed,
    /// Refused for a reason no `gap=` reaches, a placement past the `i32` range included: a
    /// larger gap only moves the row further out.
    NotPlaced,
}

/// Report a `place` row's unreadable `gap=`, if any, with the note for where the row ended up.
pub(super) fn report_unread_gap(
    unread: Option<UnreadArgument>,
    outcome: GapOutcome,
    diagnostics: &mut Vec<Diagnostic>,
) {
    diagnostics.extend(unread.map(|unread| {
        unread.report(match outcome {
            GapOutcome::Placed => {
                "the row is placed as `gap=0` places it, edge to edge with the place it is \
                 relative to"
            }
            GapOutcome::NotPlaced => {
                "this row is not placed either way — see the finding on the same line"
            }
        })
    }));
}

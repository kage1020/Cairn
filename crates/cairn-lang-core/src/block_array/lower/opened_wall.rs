//! The wall a `door` or `window` is cut in: one of the struct's four, or a `fill` one cell thick
//! that its `side=` names (`spec/syntax` "Selectors").

use std::ops::RangeInclusive;

use crate::diagnostic::Diagnostic;
use crate::ids::shown_text;
use crate::intent::{Member, MemberRole};
use crate::prose::and_list;
use crate::suggest::{did_you_mean, nearest_match};

use crate::block_array::args::{diag_deferred_member_noted, diag_invalid_member};
use crate::block_array::openings::{
    DOOR_HEIGHT, DoorColumn, WallSide, WindowArgs, wall_length, wall_local_to_grid, written_column,
};

use super::cell_box::{Cell, CellBox, Shape, written_cells};
use super::fixture::Refusal;
use super::members::{StructCtx, member_will_paint, side_name};

/// The note on a `side=` that names no wall, saying what does.
const WALLS: &str = "`side=` takes front, back, left or right, or the `id=` of an inner wall, a \
                     `fill` one cell thick along x or z";

/// The members walls are built of, as indices of the flattened paint list.
pub(super) struct Masonry {
    walls: Vec<u32>,
    fills: Vec<u32>,
}

impl Masonry {
    /// The `walls` and the `fill`s of `massing`, the members of the phase that paints them.
    pub(super) fn of(massing: &[(u32, u32, &Member)]) -> Self {
        let indices = |is: fn(&MemberRole) -> bool| {
            massing
                .iter()
                .filter(|(_, _, member)| is(&member.role))
                .map(|&(index, _, _)| index)
                .collect()
        };
        Self {
            walls: indices(|role| matches!(role, MemberRole::Walls)),
            fills: indices(|role| matches!(role, MemberRole::Fill)),
        }
    }
}

/// The wall an opening is cut in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum OpenedWall {
    /// One of the struct's four walls.
    Outer(WallSide),
    /// A wall inside the struct.
    Inner(InnerWall),
}

/// A `fill` one cell thick, standing as a wall inside the struct.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct InnerWall {
    /// The fill's index in the flattened paint list.
    fill: u32,
    /// The outer wall its columns are counted as: `Front` along x, `Left` along z.
    seen_as: WallSide,
    low: Cell,
    high: Cell,
    /// The first and last column that stands in none of the struct's own walls.
    own: (u32, u32),
}

impl OpenedWall {
    /// The outer wall whose columns, left end and outer face this one shares.
    pub(super) fn seen_as(self) -> WallSide {
        match self {
            Self::Outer(side) => side,
            Self::Inner(wall) => wall.seen_as,
        }
    }

    /// The name a `side=` gives the wall.
    pub(super) fn name<'a>(self, ctx: &StructCtx<'a>) -> &'a str {
        match self {
            Self::Outer(side) => side_name(side),
            Self::Inner(wall) => wall.name(ctx),
        }
    }

    /// How many columns the wall is long.
    pub(super) fn length(self, ctx: &StructCtx<'_>) -> u32 {
        match self {
            Self::Outer(side) => wall_length(side, ctx.interior_w, ctx.interior_h),
            Self::Inner(wall) => wall.length(),
        }
    }

    /// The cell at column `u` on row `y`, or `None` past the wall's end or the block array's top.
    pub(super) fn cell(self, u: u32, y: u32, ctx: &StructCtx<'_>) -> Option<Cell> {
        match self {
            Self::Outer(side) => wall_local_to_grid(
                side,
                u,
                y,
                ctx.overhang,
                ctx.interior_w,
                ctx.interior_h,
                ctx.dims,
            ),
            Self::Inner(wall) => (u < wall.length() && y < ctx.dims.y).then(|| wall.cell(u, y)),
        }
    }

    /// The lowest and highest row of the masonry holding row `y`.
    pub(super) fn course_at(self, y: u32, ctx: &StructCtx<'_>) -> Option<(u32, u32)> {
        match self {
            Self::Outer(_) => ctx.wall_column.course_at(y),
            Self::Inner(wall) => wall.holds_rows(y, 1).then(|| wall.rows()),
        }
    }

    /// Whether the member at `owner` of the flattened paint list builds the wall.
    pub(super) fn is_built_by(self, owner: u32, masonry: &Masonry) -> bool {
        match self {
            Self::Outer(_) => masonry.walls.contains(&owner),
            Self::Inner(wall) => wall.fill == owner,
        }
    }

    /// Whether a cell of the member at `owner` of the flattened paint list is wall to the hinge of
    /// a door in this one.
    pub(super) fn reads_as_wall(self, owner: u32, masonry: &Masonry) -> bool {
        masonry.walls.contains(&owner)
            || matches!(self, Self::Inner(_)) && masonry.fills.contains(&owner)
    }

    /// The columns the wall shares with none of the struct's other walls.
    pub(super) fn own_columns(self, ctx: &StructCtx<'_>) -> RangeInclusive<u32> {
        match self {
            Self::Outer(_) => 1..=self.length(ctx).saturating_sub(2),
            Self::Inner(wall) => wall.own.0..=wall.own.1,
        }
    }
}

impl InnerWall {
    fn length(self) -> u32 {
        let (low, high) = (self.low, self.high);
        high.0.abs_diff(low.0).max(high.2.abs_diff(low.2)) + 1
    }

    fn cell(self, u: u32, y: u32) -> Cell {
        let (dx, dz) = self.seen_as.along();
        (
            self.low.0 + u * dx.unsigned_abs(),
            y,
            self.low.2 + u * dz.unsigned_abs(),
        )
    }

    /// The fill's lowest and highest row.
    fn rows(self) -> (u32, u32) {
        (self.low.1, self.high.1)
    }

    fn name<'a>(self, ctx: &StructCtx<'a>) -> &'a str {
        ctx.paint_set[self.fill as usize]
            .1
            .id
            .as_deref()
            .unwrap_or_default()
    }

    /// Whether the fill holds `height` rows from row `y`.
    fn holds_rows(self, y: u32, height: u32) -> bool {
        let (bottom, top) = self.rows();
        y >= bottom && y.saturating_add(height.saturating_sub(1)) <= top
    }

    /// The note on the columns the `door` or `window` `member` can be cut in.
    fn columns_note(self, member: &Member, ctx: &StructCtx<'_>) -> String {
        let (first, last) = self.own;
        format!(
            "`offset=` counts from 0 at the wall's low {} end, and a {} is cut in columns {first} \
             to {last} of the `{}` wall",
            match self.seen_as {
                WallSide::Front | WallSide::Back => "x",
                WallSide::Left | WallSide::Right => "z",
            },
            member.role.keyword(),
            self.name(ctx),
        )
    }

    /// The finding that refuses `member`, cut at the `(offset, width)` rectangles `stamps`, where one
    /// of them takes a column of an outer wall, or `None`.
    pub(super) fn outer_column_refusal(
        self,
        member: &Member,
        stamps: &[(u32, u32)],
        ctx: &StructCtx<'_>,
    ) -> Option<Diagnostic> {
        let (first, last) = self.own;
        let u = stamps
            .iter()
            .flat_map(|&(offset, width)| offset..offset.saturating_add(width))
            .find(|u| !(first..=last).contains(u))?;
        Some(diag_invalid_member(
            member,
            format!(
                "{} is cut in column {u}, where the `{}` wall meets an outer wall",
                member.role.keyword(),
                self.name(ctx),
            ),
            vec![self.columns_note(member, ctx)],
        ))
    }

    /// The column a door's `at=` or `offset=` names, or the refusal of a line that names none the
    /// door can stand in.
    pub(super) fn door_column(self, member: &Member, ctx: &StructCtx<'_>) -> Result<u32, Refusal> {
        let (name, length, (first, last)) = (self.name(ctx), self.length(), self.own);
        let refuse = |primary: String, fix: String| {
            Err(Box::new(diag_invalid_member(member, primary, vec![fix])))
        };
        let stands = self.columns_note(member, ctx);
        let u = match written_column(member) {
            Ok(DoorColumn::Left) => first,
            Ok(DoorColumn::Center) => length / 2,
            Ok(DoorColumn::Right) => last,
            Ok(DoorColumn::Offset(offset)) => offset,
            Err(fault) => {
                return refuse(
                    fault.refusal(),
                    format!(
                        "name the door's column once, with `at=center`, `at=left` or `at=right`, \
                         or with `offset=N`; {stands}"
                    ),
                );
            }
        };
        if u >= length {
            return refuse(
                format!(
                    "door has `offset={u}`, past the end of the `{name}` wall (length {length})"
                ),
                stands,
            );
        }
        match self.outer_column_refusal(member, &[(u, 1)], ctx) {
            Some(refusal) => Err(Box::new(refusal)),
            None => Ok(u),
        }
    }

    /// The finding that refuses a door opening at `base_row`, `None` past the highest row a build
    /// can address, whose two rows the fill does not hold.
    pub(super) fn door_rows_refusal(
        self,
        member: &Member,
        base_row: Option<u32>,
        ctx: &StructCtx<'_>,
    ) -> Option<Diagnostic> {
        let (name, (bottom, top)) = (self.name(ctx), self.rows());
        let stands = match base_row {
            Some(row) if self.holds_rows(row, DOOR_HEIGHT) => return None,
            Some(row) => format!("door stands at y={row}..={}", row.saturating_add(1)),
            None => "door opens past the highest row a build can address".to_owned(),
        };
        Some(diag_invalid_member(
            member,
            format!("{stands}, and the `{name}` wall it is cut in holds y={bottom}..={top}"),
            vec![
                "a door opens one row above the base of its `level`, or of the body outside one; \
                 build the `fill` over that row and the one above, or move the door under the \
                 `level` the `fill` stands on"
                    .to_owned(),
            ],
        ))
    }

    /// The finding that refuses a window, `args` with its lowest row at `y`, that the fill does
    /// not hold.
    pub(super) fn window_rows_refusal(
        self,
        member: &Member,
        args: WindowArgs,
        y: Option<u32>,
        ctx: &StructCtx<'_>,
    ) -> Option<Diagnostic> {
        let (name, (bottom, top)) = (self.name(ctx), self.rows());
        let rows = match y {
            Some(y) if self.holds_rows(y, args.height) => return None,
            Some(y) => format!(
                "window rows y={y}..={}",
                u64::from(y) + u64::from(args.height).saturating_sub(1)
            ),
            None => format!("window rows from y={}", args.row),
        };
        Some(diag_invalid_member(
            member,
            format!("{rows} are not all inside the `{name}` wall, which holds y={bottom}..={top}"),
            vec![
                "move the window with `y=`, shorten it with `size=`, or raise the `fill`, so that \
                 it holds every row the window cuts"
                    .to_owned(),
            ],
        ))
    }
}

/// The wall the `side=` of the `door` or `window` `member` names, or the finding that leaves the
/// opening uncut.
pub(super) fn opened_wall(member: &Member, ctx: &StructCtx<'_>) -> Result<OpenedWall, Refusal> {
    let Some(name) = member.ident_value("side") else {
        let primary = member.written("side").map_or_else(
            || {
                let keyword = member.role.keyword();
                format!("{keyword} has no `side=`, so nothing says which wall it is cut in")
            },
            |written| {
                let written = written.value.describe();
                format!("`side=` must name a wall, not {written}")
            },
        );
        return Err(no_wall(member, primary, None, ctx));
    };
    if let Some(side) = WallSide::from_ident(name) {
        return Ok(OpenedWall::Outer(side));
    }
    let named = (0..)
        .zip(&ctx.paint_set)
        .find(|(_, (_, other))| other.id.as_deref() == Some(name));
    let Some((fill, &(level, wall))) = named else {
        let near = nearest_match(
            name,
            ["front", "back", "left", "right"]
                .into_iter()
                .chain(inner_walls(ctx)),
        );
        return Err(no_wall(member, format!("unknown `side={name}`"), near, ctx));
    };
    inner_wall(member, name, fill, wall, level, ctx).map(OpenedWall::Inner)
}

/// The refusal `primary` of an opening whose `side=` names no wall, listing the inner walls that
/// one could and the spelling `near` it.
fn no_wall(member: &Member, primary: String, near: Option<&str>, ctx: &StructCtx<'_>) -> Refusal {
    let mut notes = vec![WALLS.to_owned()];
    let inner: Vec<String> = inner_walls(ctx)
        .into_iter()
        .map(|id| format!("`side={}`", shown_text(id)))
        .collect();
    notes.extend(and_list(&inner).map(|inner| format!("the inner walls here are {inner}")));
    notes.extend(near.map(|near| did_you_mean(&format!("side={}", shown_text(near)))));
    Box::new(diag_invalid_member(member, primary, notes))
}

/// The `id=` of every `fill` of the paint set an opening can be cut in.
fn inner_walls<'a>(ctx: &StructCtx<'a>) -> Vec<&'a str> {
    (0..)
        .zip(&ctx.paint_set)
        .filter_map(|(index, &(level, fill))| {
            let id = fill.id.as_deref()?;
            inner_wall(fill, id, index, fill, level, ctx).ok()?;
            Some(id)
        })
        .collect()
}

/// The member `wall` at `index` of the flattened paint list, under `level y=level`, as the wall
/// the `side=` of `opening` names `name`, or the finding that leaves the opening uncut.
fn inner_wall(
    opening: &Member,
    name: &str,
    index: u32,
    wall: &Member,
    level: u32,
    ctx: &StructCtx<'_>,
) -> Result<InnerWall, Refusal> {
    let refuse = |what: String| {
        Err(Box::new(diag_invalid_member(
            opening,
            format!("`side={name}` names {what}"),
            vec![WALLS.to_owned()],
        )))
    };
    if !matches!(wall.role, MemberRole::Fill) {
        return refuse(format!(
            "the `{}` with that `id=`, not a wall",
            wall.role.keyword()
        ));
    }
    if wall.pours_fluid() {
        return refuse("a `fill` that pours water, not a wall".to_owned());
    }
    let cells = written_cells(wall, Shape::Box, level, ctx).ok();
    let paints = member_will_paint(wall, ctx.scope, ctx.registry, ctx.theme_missing);
    let Some((low, high)) = cells.filter(|_| paints).map(CellBox::corners) else {
        let keyword = opening.role.keyword();
        return Err(Box::new(diag_deferred_member_noted(
            opening,
            &format!("{keyword} is cut in the `{name}` wall, a `fill` that is not built"),
            &format!("the {keyword} is cut once the `fill` is built; see the finding on its line"),
        )));
    };
    let (w, h) = (high.0 - low.0 + 1, high.2 - low.2 + 1);
    let seen_as = match (w, h) {
        (2.., 1) => WallSide::Front,
        (1, 2..) => WallSide::Left,
        _ => {
            return refuse(format!(
                "a `fill` {w}x{h} cells across, and a wall is 1 cell thick along x or z and \
                 longer than that the other way"
            ));
        }
    };
    let wall = InnerWall {
        fill: index,
        seen_as,
        low,
        high,
        own: (0, 0),
    };
    let beside_walls = (low.1..=high.1).any(|y| ctx.written.walls.course_at(y).is_some());
    let mut own = (0..wall.length())
        .filter(|&u| !(beside_walls && on_footprint_edge(wall.cell(u, low.1), ctx)));
    let Some(first) = own.next() else {
        return refuse(
            "a `fill` that lies in the struct's own walls, not an inner wall".to_owned(),
        );
    };
    let last = own.last().unwrap_or(first);
    Ok(InnerWall {
        own: (first, last),
        ..wall
    })
}

/// Whether `cell` is over the edge of the `size=` footprint, where the struct's walls stand.
fn on_footprint_edge((x, _, z): Cell, ctx: &StructCtx<'_>) -> bool {
    let on_edge = |at: u32, size: u32| {
        at == ctx.overhang || at == ctx.overhang.saturating_add(size).saturating_sub(1)
    };
    on_edge(x, ctx.interior_w) || on_edge(z, ctx.interior_h)
}

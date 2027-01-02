//! Wall-local coordinates for doors and windows, and the arguments that place them on a wall.

use crate::ast::ValueKind;
use crate::intent::Member;

use super::Dims;
use super::args::size_value;

/// Rows a door block stands, from the row it opens at.
pub(super) const DOOR_HEIGHT: u32 = 2;

/// The row a door under `level y=level_y` opens at, one above that level's base row, or `None`
/// past the highest row a build can address.
pub(super) const fn door_base_row(level_y: u32) -> Option<u32> {
    level_y.checked_add(1)
}

/// A struct wall, named as seen from outside (`spec/syntax` "Selectors").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WallSide {
    /// `+z` face of the struct.
    Front,
    /// `-z` face of the struct.
    Back,
    /// `-x` face of the struct.
    Left,
    /// `+x` face of the struct.
    Right,
}

impl WallSide {
    /// The [`WallSide`] a `side=` identifier names, or `None`.
    #[must_use]
    pub fn from_ident(name: &str) -> Option<Self> {
        match name {
            "front" => Some(Self::Front),
            "back" => Some(Self::Back),
            "left" => Some(Self::Left),
            "right" => Some(Self::Right),
            _ => None,
        }
    }

    /// The wall across the struct from this one.
    pub(super) const fn opposite(self) -> Self {
        match self {
            Self::Front => Self::Back,
            Self::Back => Self::Front,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }

    /// Unit step `(dx, dz)` from the wall toward the outside of the struct.
    #[must_use]
    pub fn outward_normal(self) -> (i32, i32) {
        match self {
            Self::Front => (0, 1),
            Self::Back => (0, -1),
            Self::Left => (-1, 0),
            Self::Right => (1, 0),
        }
    }

    /// Unit step `(dx, dz)` along the wall toward its right end as seen from outside, the way
    /// [`wall_local_to_grid`]'s `u` grows.
    #[must_use]
    pub fn along(self) -> (i32, i32) {
        match self {
            Self::Front => (1, 0),
            Self::Back => (-1, 0),
            Self::Left => (0, 1),
            Self::Right => (0, -1),
        }
    }
}

/// The name a `side=` gives `side`.
pub(super) fn side_name(side: WallSide) -> &'static str {
    match side {
        WallSide::Front => "front",
        WallSide::Back => "back",
        WallSide::Left => "left",
        WallSide::Right => "right",
    }
}

/// The wall meeting `side` at its `offset=0` end, or at its far end.
fn corner_wall(side: WallSide, at_offset_zero: bool) -> WallSide {
    match (side, at_offset_zero) {
        (WallSide::Front, true) | (WallSide::Back, false) => WallSide::Left,
        (WallSide::Front, false) | (WallSide::Back, true) => WallSide::Right,
        (WallSide::Left, true) | (WallSide::Right, false) => WallSide::Back,
        (WallSide::Left, false) | (WallSide::Right, true) => WallSide::Front,
    }
}

/// Length of the wall along its `offset` axis, given the authored `size=WxH`.
#[must_use]
pub fn wall_length(side: WallSide, interior_w: u32, interior_h: u32) -> u32 {
    match side {
        WallSide::Front | WallSide::Back => interior_w,
        WallSide::Left | WallSide::Right => interior_h,
    }
}

/// Convert a wall-local `(u, v)` into a struct-grid `(x, y, z)`, or `None` outside the wall.
///
/// `u` runs from the wall's left end as seen from outside, so `sym=true` mirrors about its middle.
#[must_use]
pub fn wall_local_to_grid(
    side: WallSide,
    u: u32,
    v: u32,
    overhang: u32,
    interior_w: u32,
    interior_h: u32,
    dims: Dims,
) -> Option<(u32, u32, u32)> {
    if v >= dims.y {
        return None;
    }
    let (x, z) = wall_cell(side, u, interior_w, interior_h)?;
    Some((overhang.saturating_add(x), v, overhang.saturating_add(z)))
}

/// The `(x, z)` of the wall cell `u` along `side`, measured from the low corner of the `size=`
/// footprint, or `None` past the wall's end.
pub(super) fn wall_cell(
    side: WallSide,
    u: u32,
    interior_w: u32,
    interior_h: u32,
) -> Option<(u32, u32)> {
    if u >= wall_length(side, interior_w, interior_h) {
        return None;
    }
    let (last_x, last_z) = (interior_w.saturating_sub(1), interior_h.saturating_sub(1));
    Some(match side {
        WallSide::Front => (u, last_z),
        WallSide::Back => (last_x - u, 0),
        WallSide::Left => (0, u),
        WallSide::Right => (last_x, last_z - u),
    })
}

/// How an argument its reader cannot use was written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Written {
    /// The key is not on the line.
    Absent,
    /// The key carries an identifier its reader does not accept.
    Ident(String),
    /// The key carries an integer, which its reader does not accept.
    Int(i64),
    /// The key carries a value of some other shape, worded as [`crate::ast::Value::describe`] does.
    OtherShape(String),
}

impl Written {
    pub(super) fn of_ident(member: &Member, key: &str) -> Self {
        let Some(raw) = member.written(key) else {
            return Self::Absent;
        };
        match &raw.value.kind {
            ValueKind::Ident(s) => Self::Ident(s.clone()),
            ValueKind::Int(n) => Self::Int(*n),
            _ => Self::OtherShape(raw.value.describe()),
        }
    }
}

/// The end of a wall, as seen from outside, that a door's `at=` names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum End {
    Left,
    Right,
}

/// Why a door's line names no column of its wall that [`door_column`] can stand it in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum DoorColumnFault {
    /// No `offset=`, and an `at=` that names no anchor, as written: `Absent` when neither is there.
    At(Written),
    /// Both `at=` and `offset=`.
    Both,
    /// An `offset=` that is not a non-negative `u32`, worded as [`crate::ast::Value::describe`]
    /// does.
    OffsetMalformed(String),
    /// An `at=` naming the `end` column between the corners of the `side` wall, whose `length`
    /// leaves none.
    NoColumnBetween {
        end: End,
        side: WallSide,
        length: u32,
    },
    /// An `offset=` naming a corner column of the `side` wall.
    Corner { offset: u32, side: WallSide },
    /// An `offset=` of `length` or more, past the far end of the `side` wall.
    PastTheWall {
        offset: u32,
        side: WallSide,
        length: u32,
    },
}

impl DoorColumnFault {
    /// What is wrong, as the rest of a sentence whose subject is the door.
    pub(super) fn clause(&self) -> String {
        match self {
            Self::At(Written::Absent) => "has no `at=` or `offset=`".to_owned(),
            Self::At(Written::Ident(s)) => {
                format!("has `at={s}`, which is not one of center, left, right")
            }
            Self::At(Written::Int(n)) => {
                format!("has `at={n}`, which is not one of center, left, right")
            }
            Self::At(Written::OtherShape(described)) => {
                format!("has an `at=` that is {described}, not one of center, left, right")
            }
            Self::Both => "names its column twice, with `at=` and with `offset=`".to_owned(),
            Self::OffsetMalformed(described) => format!(
                "has an `offset=` that is {described}, not a non-negative integer that fits in u32"
            ),
            Self::NoColumnBetween { end, side, length } => {
                let (anchor, which) = match end {
                    End::Left => ("left", "first"),
                    End::Right => ("right", "last"),
                };
                format!(
                    "has `at={anchor}`, the {which} column between the {} wall's corners, and the \
                     wall has none (length {length})",
                    side_name(*side),
                )
            }
            Self::Corner { offset, side } => format!(
                "has `offset={offset}`, the {} wall's corner with the {} wall",
                side_name(*side),
                side_name(corner_wall(*side, *offset == 0)),
            ),
            Self::PastTheWall {
                offset,
                side,
                length,
            } => format!(
                "has `offset={offset}`, past the end of the {} wall (length {length})",
                side_name(*side),
            ),
        }
    }

    /// The primary of the `E_INVALID_MEMBER` that refuses the door.
    pub(super) fn refusal(&self) -> String {
        format!("door {}", self.clause())
    }

    /// The note on that refusal, saying what names a column the door can stand in.
    pub(super) fn fix(&self, length: u32) -> String {
        match self {
            Self::At(Written::Int(n)) => numbered_at(*n, length),
            Self::At(_) => format!(
                "name the door's column with `at=center`, `at=left` or `at=right`, or with \
                 `offset=N` counted from 0 at the wall's left end seen from outside; {}",
                between_the_corners(length),
            ),
            Self::Both => format!(
                "keep one of `at=` and `offset=`: `at=` takes `center`, `left` or `right`, and \
                 `offset=N` counts from 0 at the wall's left end seen from outside; {}",
                between_the_corners(length),
            ),
            Self::NoColumnBetween { .. } => "stand the door in a wall at least 3 long, which has \
                                             a column between its corners"
                .to_owned(),
            Self::OffsetMalformed(_) | Self::PastTheWall { .. } | Self::Corner { .. } => {
                between_the_corners(length)
            }
        }
    }
}

/// The note on `at={n}` for a wall `length` long: the key that names column `n`, when one does.
fn numbered_at(n: i64, length: u32) -> String {
    const ANCHORS: &str = "`at=` takes `center`, `left` or `right`";
    let last = i64::from(length) - 1;
    match n {
        n if (1..last).contains(&n) => format!(
            "a column by number is `offset={n}`, counted from 0 at the wall's left end seen from \
             outside; {ANCHORS}"
        ),
        _ => format!("{ANCHORS}; {}", between_the_corners(length)),
    }
}

/// The columns an `offset=` takes on a wall `length` long, as a clause.
fn between_the_corners(length: u32) -> String {
    match length {
        0..=2 => format!("the wall is {length} long, so no column lies between its corners"),
        3 => "`offset=` takes the one column between the wall's corners, 1".to_owned(),
        _ => format!(
            "`offset=` takes a column between the wall's corners, from 1 to {}",
            length - 2
        ),
    }
}

/// One of a window's three columns or rows an `anchor=` can name: its first, its middle or its last.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Third {
    Start,
    Middle,
    End,
}

impl Third {
    /// How far this third lies from the first of `span` cells; the middle of an even span is the
    /// later of its two middle cells, as a door's `at=center` is.
    const fn shift(self, span: u32) -> u32 {
        match self {
            Self::Start => 0,
            Self::Middle => span / 2,
            Self::End => span.saturating_sub(1),
        }
    }
}

/// Every `anchor=` a window takes: its name, the column it names and the row.
const WINDOW_ANCHORS: [(&str, Third, Third); 9] = [
    ("bottom_left", Third::Start, Third::Start),
    ("bottom_center", Third::Middle, Third::Start),
    ("bottom_right", Third::End, Third::Start),
    ("middle_left", Third::Start, Third::Middle),
    ("center", Third::Middle, Third::Middle),
    ("middle_right", Third::End, Third::Middle),
    ("top_left", Third::Start, Third::End),
    ("top_center", Third::Middle, Third::End),
    ("top_right", Third::End, Third::End),
];

/// The names [`WINDOW_ANCHORS`] lists, for a message.
fn window_anchor_names() -> String {
    WINDOW_ANCHORS.map(|(name, _, _)| name).join(", ")
}

/// The cell of a window its `offset=` and `y=` place, seen from outside (`spec/entities` "Anchor
/// conventions").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct WindowAnchor {
    name: &'static str,
    along: Third,
    up: Third,
}

impl WindowAnchor {
    /// The anchor a window with no `anchor=` takes.
    const BOTTOM_LEFT: Self = Self {
        name: "bottom_left",
        along: Third::Start,
        up: Third::Start,
    };

    /// The anchor `name` names, or `None` for a name [`WINDOW_ANCHORS`] does not list.
    pub(super) fn from_ident(name: &str) -> Option<Self> {
        WINDOW_ANCHORS
            .into_iter()
            .find(|(n, _, _)| *n == name)
            .map(|(name, along, up)| Self { name, along, up })
    }
}

/// The first window argument [`read_window_args`] could not use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum WindowArgFault {
    /// `offset=` is present and not a non-negative integer.
    OffsetMalformed,
    /// No `y=`.
    YAbsent,
    /// `y=` is present and not a non-negative integer.
    YMalformed,
    /// No `size=`.
    SizeAbsent,
    /// `size=` is present and not a `WxH`.
    SizeMalformed,
    /// `anchor=` is present and names no anchor, so never [`Written::Absent`].
    AnchorUnknown(Written),
    /// The anchor puts the window's first column `before` columns left of its wall's left end.
    BeforeWallStart {
        anchor: &'static str,
        offset: u32,
        before: u32,
    },
    /// The anchor puts the window's lowest row `below` rows under the base row.
    BelowBaseRow {
        anchor: &'static str,
        y: u32,
        below: u32,
    },
}

impl WindowArgFault {
    /// What is wrong, as the rest of a sentence whose subject is the window.
    pub(super) fn clause(&self) -> String {
        match self {
            Self::OffsetMalformed => {
                "has an `offset=` that is not a non-negative integer that fits in u32".to_owned()
            }
            Self::YAbsent => "has no `y=`".to_owned(),
            Self::YMalformed => {
                "has a `y=` that is not a non-negative integer that fits in u32".to_owned()
            }
            Self::SizeAbsent => "has no `size=WxH`".to_owned(),
            Self::SizeMalformed => {
                "has a `size=` that is not a `WxH` of two positive integers".to_owned()
            }
            Self::AnchorUnknown(written) => {
                let names = window_anchor_names();
                match written {
                    Written::Ident(s) => format!("has `anchor={s}`, which is not one of {names}"),
                    Written::Int(n) => format!("has `anchor={n}`, which is not one of {names}"),
                    Written::OtherShape(described) => {
                        format!("has an `anchor=` that is {described}, not one of {names}")
                    }
                    Written::Absent => unreachable!("a window with no `anchor=` is `bottom_left`"),
                }
            }
            Self::BeforeWallStart {
                anchor,
                offset,
                before,
            } => format!(
                "has `offset={offset}` at `anchor={anchor}`, which puts its first column at \
                 `offset - {}` = -{before}, before the left end of its wall",
                offset + before,
            ),
            Self::BelowBaseRow { anchor, y, below } => format!(
                "has `y={y}` at `anchor={anchor}`, which puts its lowest row at `y - {}` = \
                 -{below}, below the base row",
                y + below,
            ),
        }
    }

    /// The primary of the `E_INVALID_MEMBER` that refuses the window.
    pub(super) fn refusal(&self) -> String {
        format!("window {}", self.clause())
    }

    /// The note on that refusal, saying what the argument takes.
    pub(super) fn fix(&self) -> String {
        match self {
            Self::OffsetMalformed => "write `offset=N`, where `N` is a non-negative integer: the \
                                      window's first column along the wall, counted from 0 at \
                                      its left end seen from outside or an inner wall's low x \
                                      or z end, or the column of the cell its `anchor=` names"
                .to_owned(),
            Self::YAbsent | Self::YMalformed => "write `y=N`, where `N` is a non-negative \
                                                 integer: the window's lowest row, counted up \
                                                 from 0, the base row of the struct or of the \
                                                 window's `level`, or the row of the cell its \
                                                 `anchor=` names"
                .to_owned(),
            Self::SizeAbsent | Self::SizeMalformed => "write `size=WxH`, where `W` and `H` are \
                                                       positive integers: the window's width \
                                                       along the wall and its height in rows"
                .to_owned(),
            Self::AnchorUnknown(_) => format!(
                "write `anchor=` as one of {}: the cell of the window, seen from outside, that \
                 `offset=` and `y=` place; without `anchor=` they place its bottom-left cell",
                window_anchor_names(),
            ),
            Self::BeforeWallStart {
                anchor,
                offset,
                before,
            } => {
                let shift = offset + before;
                format!(
                    "`anchor={anchor}` names the cell {shift} along from the window's first \
                     column, so `offset=` must be at least {shift}; raise `offset=`, or choose an \
                     `anchor=` further left",
                )
            }
            Self::BelowBaseRow { anchor, y, below } => {
                let shift = y + below;
                format!(
                    "`anchor={anchor}` names the cell {shift} up from the window's lowest row, so \
                     `y=` must be at least {shift}; raise `y=`, or choose an `anchor=` further \
                     down",
                )
            }
        }
    }
}

/// The window arguments a port and a cut both need, read once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct WindowArgs {
    /// The window's first column along the wall.
    pub(super) column: u32,
    /// The window's lowest row, relative to the member's own level.
    pub(super) row: u32,
    /// `size=`'s `W`.
    pub(super) width: u32,
    /// `size=`'s `H`.
    pub(super) height: u32,
    /// `anchor=`, or `None` when absent, which places the bottom-left cell.
    pub(super) anchor: Option<WindowAnchor>,
}

impl WindowArgs {
    fn anchor_or_default(self) -> WindowAnchor {
        self.anchor.unwrap_or(WindowAnchor::BOTTOM_LEFT)
    }

    /// Columns from the window's first column to its anchor's.
    fn column_shift(self) -> u32 {
        self.anchor_or_default().along.shift(self.width)
    }

    /// The `offset=` the line writes, `0` when absent: the column of the window's anchor.
    pub(super) fn offset(self) -> u32 {
        self.column.saturating_add(self.column_shift())
    }

    /// The window's lowest row under `level y=level_y`, or `None` past the highest row a build
    /// can address.
    pub(super) const fn row_under(self, level_y: u32) -> Option<u32> {
        self.row.checked_add(level_y)
    }

    /// The `y=` the line writes, relative to the member's own level: the row of its anchor.
    pub(super) fn y(self) -> u32 {
        self.row
            .saturating_add(self.anchor_or_default().up.shift(self.height))
    }

    /// The window's first column as a formula in `offset`, such as `offset - 1`.
    pub(super) fn column_term(self) -> String {
        match self.column_shift() {
            0 => "offset".to_owned(),
            shift => format!("offset - {shift}"),
        }
    }

    /// ` anchor=NAME` when the line writes one, to follow its `offset=` in a message.
    pub(super) fn anchor_written(self) -> String {
        self.anchor
            .map(|anchor| format!(" anchor={}", anchor.name))
            .unwrap_or_default()
    }
}

/// Read a window's `offset=`, `y=`, `size=` and `anchor=`, in that order.
///
/// # Errors
///
/// The [`WindowArgFault`] for the first argument that cannot be used.
pub(super) fn read_window_args(member: &Member) -> Result<WindowArgs, WindowArgFault> {
    let offset = if member.written("offset").is_some() {
        member
            .nonneg_u32("offset")
            .ok_or(WindowArgFault::OffsetMalformed)?
    } else {
        0
    };
    let y = match (member.written("y").is_some(), member.nonneg_u32("y")) {
        (_, Some(y)) => y,
        (false, None) => return Err(WindowArgFault::YAbsent),
        (true, None) => return Err(WindowArgFault::YMalformed),
    };
    let (width, height) = match (member.written("size").is_some(), size_value(member, "size")) {
        (_, Some(size)) => size,
        (false, None) => return Err(WindowArgFault::SizeAbsent),
        (true, None) => return Err(WindowArgFault::SizeMalformed),
    };
    let anchor = match Written::of_ident(member, "anchor") {
        Written::Absent => None,
        Written::Ident(name) => match WindowAnchor::from_ident(&name) {
            Some(anchor) => Some(anchor),
            None => return Err(WindowArgFault::AnchorUnknown(Written::Ident(name))),
        },
        other => return Err(WindowArgFault::AnchorUnknown(other)),
    };
    let at = anchor.unwrap_or(WindowAnchor::BOTTOM_LEFT);
    let shift = at.along.shift(width);
    let column = offset
        .checked_sub(shift)
        .ok_or_else(|| WindowArgFault::BeforeWallStart {
            anchor: at.name,
            offset,
            before: shift - offset,
        })?;
    let shift = at.up.shift(height);
    let row = y
        .checked_sub(shift)
        .ok_or_else(|| WindowArgFault::BelowBaseRow {
            anchor: at.name,
            y,
            below: shift - y,
        })?;
    Ok(WindowArgs {
        column,
        row,
        width,
        height,
        anchor,
    })
}

/// How a door's line names its column: by an `at=` anchor, or by number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum DoorColumn {
    Left,
    Center,
    Right,
    Offset(u32),
}

/// The column a door's `at=` or `offset=` names, whatever wall it is on.
///
/// # Errors
///
/// The [`DoorColumnFault`] when the line names none.
pub(super) fn written_column(member: &Member) -> Result<DoorColumn, DoorColumnFault> {
    let Some(written) = member.written("offset") else {
        return match member.ident_value("at") {
            Some("center") => Ok(DoorColumn::Center),
            Some("left") => Ok(DoorColumn::Left),
            Some("right") => Ok(DoorColumn::Right),
            _ => Err(DoorColumnFault::At(Written::of_ident(member, "at"))),
        };
    };
    if member.written("at").is_some() {
        return Err(DoorColumnFault::Both);
    }
    member
        .nonneg_u32("offset")
        .map(DoorColumn::Offset)
        .ok_or_else(|| DoorColumnFault::OffsetMalformed(written.value.describe()))
}

/// Wall-local `u` of the column a door's `at=` anchor or `offset=` names on its `side` wall,
/// `length` long (`spec/syntax` "Selectors").
///
/// # Errors
///
/// The [`DoorColumnFault`] when the line names no column a door can stand in.
pub(super) fn door_column(
    member: &Member,
    side: WallSide,
    length: u32,
) -> Result<u32, DoorColumnFault> {
    let offset = match written_column(member)? {
        DoorColumn::Left => return end_column(End::Left, side, length),
        DoorColumn::Center => return Ok(length / 2),
        DoorColumn::Right => return end_column(End::Right, side, length),
        DoorColumn::Offset(offset) => offset,
    };
    if offset >= length {
        Err(DoorColumnFault::PastTheWall {
            offset,
            side,
            length,
        })
    } else if offset == 0 || offset == length - 1 {
        Err(DoorColumnFault::Corner { offset, side })
    } else {
        Ok(offset)
    }
}

/// The `end` column between the corners of a `side` wall `length` long.
fn end_column(end: End, side: WallSide, length: u32) -> Result<u32, DoorColumnFault> {
    match end {
        _ if length < 3 => Err(DoorColumnFault::NoColumnBetween { end, side, length }),
        End::Left => Ok(1),
        End::Right => Ok(length - 2),
    }
}

#[cfg(test)]
mod tests;

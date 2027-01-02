//! Where a `connect` row's ports sit in world space, or why one cannot be placed.
//!
//! Ports take the [`WallColumn`] the body was lowered against, so they cannot disagree with the
//! cut.

use std::collections::HashSet;
use std::hash::BuildHasher;

use crate::diagnostic::DiagnosticNote;
use crate::error::Span;
use crate::ids::PortId;
use crate::intent::{DefIr, Member, MemberRole};

use super::Dims;
use super::geometry::Plot;
use super::level::{LevelPlace, level_place};
use super::openings::{
    DOOR_HEIGHT, DoorColumnFault, WallSide, WindowArgFault, WindowArgs, Written, door_base_row,
    door_column, read_window_args,
};
use super::wall_column::{SectionWalls, WallColumn};

/// Why [`port_world_position`] placed no port, one variant per refusal in the order it asks.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum PortRejection {
    /// No door or window of the `def` body, or of a `level` in it, carries the port's `id=`.
    UnknownMember,
    /// The member is under a `level` whose line places no members, so nothing of it is built.
    LevelUnread { level: Span },
    /// `side=` is missing or does not name a cardinal wall.
    Side { written: Written, member: Span },
    /// `side=` names a `fill` of the `def`, a wall inside it that no strip reaches.
    InnerWall { wall: String, member: Span },
    /// The `def` has no `size=`, so its walls have no length.
    Sizeless,
    /// A door's `at=` or `offset=` names no column it can stand in.
    DoorColumn {
        fault: DoorColumnFault,
        member: Span,
    },
    /// The row a door under the `level` placed by `level` opens at is past the highest a build can
    /// address.
    DoorPastTopRow {
        level: String,
        walls: WallColumn,
        member: Span,
    },
    /// No `walls` member of the body paints.
    DoorNoWalls { member: Span },
    /// The walls paint, but not the row a door opens at, one above its `level`'s base row or, when
    /// `under_level` is false, the floor slab.
    DoorOutsideCourse {
        base: u32,
        under_level: bool,
        walls: WallColumn,
        member: Span,
    },
    /// The course holding the row a door opens at ends there, leaving no row for its upper half.
    DoorShortCourse {
        base: u32,
        walls: WallColumn,
        member: Span,
    },
    /// A window's `offset=` / `y=` / `size=` / `anchor=` cannot be used.
    WindowArgument { fault: WindowArgFault, member: Span },
    /// A window's rectangle runs past the far end of its wall.
    WindowPastWall {
        args: WindowArgs,
        wall_length: u32,
        member: Span,
    },
    /// A window's rows, from its lowest `row` under the `level` placed by `level` on `level_y`, run
    /// past the highest row a build can address.
    WindowPastTopRow {
        row: u32,
        level: String,
        level_y: u32,
        height: u32,
        walls: WallColumn,
        member: Span,
    },
    /// No `walls` member of the body paints.
    WindowNoWalls { member: Span },
    /// The walls paint, but not every row of the window, all of which a build can address.
    WindowOutsideCourse {
        y: u32,
        height: u32,
        walls: WallColumn,
        member: Span,
    },
    /// Every rule above held and the openings pass still did not cut the opening.
    NotCut { role: &'static str, member: Span },
    /// The port's world coordinate does not fit an `i32`.
    OutOfRange,
}

impl PortRejection {
    /// The note the `connect` row carries for the endpoint `port` (`place.port`).
    pub(super) fn note(&self, port: &str) -> DiagnosticNote {
        let (member, own_line) = self.anchor();
        let own_line = if own_line {
            "; the member says so on its own line too"
        } else {
            ""
        };
        DiagnosticNote {
            span: member.cloned(),
            message: format!("`{port}` {}{own_line}", self.fault()),
        }
    }

    /// The member the refusal is about, and whether its own line reports the same fault.
    fn anchor(&self) -> (Option<&Span>, bool) {
        match self {
            Self::Side { member, .. }
            | Self::DoorColumn { member, .. }
            | Self::DoorPastTopRow { member, .. }
            | Self::DoorNoWalls { member }
            | Self::DoorOutsideCourse { member, .. }
            | Self::DoorShortCourse { member, .. }
            | Self::WindowArgument { member, .. }
            | Self::WindowPastWall { member, .. }
            | Self::WindowPastTopRow { member, .. }
            | Self::WindowNoWalls { member }
            | Self::WindowOutsideCourse { member, .. } => (Some(member), true),
            Self::NotCut { member, .. } | Self::InnerWall { member, .. } => (Some(member), false),
            Self::LevelUnread { level } => (Some(level), false),
            Self::UnknownMember | Self::Sizeless | Self::OutOfRange => (None, false),
        }
    }

    /// What is wrong, as the predicate of a sentence whose subject is the port.
    fn fault(&self) -> String {
        const NO_WALLS: &str = "its `def` has no `walls` that paints — a positive `height=` and a `mat_slot=` that resolves";
        match self {
            Self::UnknownMember => {
                "names no door or window of its `def` body or of a `level` directly in it"
                    .to_owned()
            }
            Self::LevelUnread { .. } => "is under a `level` whose line does not say where it \
                                          stands, so none of its members is built — the finding on \
                                          that `level`, or on its members, says why"
                .to_owned(),
            Self::Side { written, .. } => side_fault(written),
            Self::InnerWall { wall, .. } => format!(
                "opens the inner wall `{wall}`, and a walkway ends at an opening in one of the \
                 four outer walls"
            ),
            Self::Sizeless => {
                "belongs to a `def` with no `size=`, so its walls have no length".to_owned()
            }
            Self::DoorColumn { fault, .. } => format!("is a door that {}", fault.clause()),
            Self::DoorPastTopRow { level, walls, .. } => format!(
                "is a door under `level {level}`, which opens past the highest row a build can \
                 address (the walls occupy {walls})",
            ),
            Self::DoorNoWalls { .. } => format!("is a door with no wall to open: {NO_WALLS}"),
            Self::DoorOutsideCourse {
                base,
                under_level,
                walls,
                ..
            } => format!(
                "is a door that opens at y={base}, the row above {}, which is not inside any wall \
                 course (the walls occupy {walls})",
                if *under_level {
                    "the base row of its `level`"
                } else {
                    "the floor slab"
                },
            ),
            Self::DoorShortCourse { base, walls, .. } => format!(
                "is a door that stands at y={base}..={}, and the wall course holding y={base} \
                 ends there (the walls occupy {walls})",
                base.saturating_add(DOOR_HEIGHT - 1),
            ),
            Self::WindowArgument { fault, .. } => format!("is a window that {}", fault.clause()),
            Self::WindowPastWall {
                args, wall_length, ..
            } => format!(
                "is a window that runs past the end of its wall (`{} + size.w` = {} + {}, wall \
                 length {wall_length})",
                args.column_term(),
                args.column,
                args.width,
            ),
            Self::WindowPastTopRow {
                row,
                level,
                level_y,
                height,
                walls,
                ..
            } => match row.checked_add(*level_y) {
                Some(y) => format!(
                    "is a window whose {height} rows from y={y} run past the highest row a build \
                     can address (the walls occupy {walls})",
                ),
                None => format!(
                    "is a window under `level {level}` whose rows from y={row} run past the \
                     highest row a build can address (the walls occupy {walls})",
                ),
            },
            Self::WindowNoWalls { .. } => {
                format!("is a window with no wall to cut into: {NO_WALLS}")
            }
            Self::WindowOutsideCourse {
                y, height, walls, ..
            } => format!(
                "is a window whose rows y={y}..={} are not all inside one wall course (the walls \
                 occupy {walls})",
                y.saturating_add(height.saturating_sub(1)),
            ),
            Self::NotCut { role, .. } => format!(
                "is a {role} the openings pass did not cut, so a strip would end against the \
                 wall — the finding on its own line, or on the material its `mat_slot=` names, \
                 says why",
            ),
            Self::OutOfRange => "would sit outside the coordinate range a build can address — \
                                 bring its `place` closer to the origin"
                .to_owned(),
        }
    }
}

/// What is wrong with a port's `side=` as `written`, as the predicate of a sentence.
fn side_fault(written: &Written) -> String {
    const SIDES: &str = "front, back, left, right";
    match written {
        Written::Absent => format!("has no `side=` (expected one of {SIDES})"),
        Written::Ident(s) => format!("has `side={s}`, which is not one of {SIDES}"),
        Written::Int(n) => format!("has `side={n}`, which is not one of {SIDES}"),
        Written::OtherShape(described) => {
            format!("has a `side=` that is {described}, not one of {SIDES}")
        }
    }
}

/// The world cell one block outside `port_id`'s wall, on the base row of the `level` it stands
/// under, or the placement's ground row for a member of the body itself.
///
/// # Errors
///
/// The first [`PortRejection`], in the order the member's own line reports its faults.
pub(super) fn port_world_position<S: BuildHasher>(
    place_origin: (i32, i32, i32),
    place_dims: Dims,
    def: &DefIr,
    port_id: &PortId,
    walls: &SectionWalls,
    cut: &HashSet<Span, S>,
) -> Result<(i32, i32, i32), PortRejection> {
    let (level, member) = port_member(def, port_id)?;
    let def_size = def.size.as_ref().map(|size| (size.w.get(), size.h.get()));
    let place = level.map(|level| level_of(level, def_size)).transpose()?;
    let (level_y, walls) = (place.map_or(0, |place| place.y), walls.under(level));
    let side = member
        .ident_value("side")
        .and_then(WallSide::from_ident)
        .ok_or_else(|| side_rejection(def, member))?;
    let def_size = def_size.ok_or(PortRejection::Sizeless)?;
    let footprint = place
        .and_then(|place| place.footprint)
        .unwrap_or(Plot::of_size(def_size));
    let ring = (
        place_dims.x.saturating_sub(def_size.0) / 2,
        place_dims.z.saturating_sub(def_size.1) / 2,
    );
    let len = footprint.wall_length(side);
    let u = if matches!(member.role, MemberRole::Door) {
        let u = door_column(member, side, len).map_err(|fault| PortRejection::DoorColumn {
            fault,
            member: member.span.clone(),
        })?;
        let base = door_base_row(level_y).ok_or_else(|| PortRejection::DoorPastTopRow {
            level: level.map_or_else(String::new, Member::level_placing),
            walls: walls.clone(),
            member: member.span.clone(),
        })?;
        if walls.is_empty() {
            return Err(PortRejection::DoorNoWalls {
                member: member.span.clone(),
            });
        }
        if walls.course_top_at(base).is_none() {
            return Err(PortRejection::DoorOutsideCourse {
                base,
                under_level: level.is_some(),
                walls: walls.clone(),
                member: member.span.clone(),
            });
        }
        if !walls.contains_rows(base, DOOR_HEIGHT) {
            return Err(PortRejection::DoorShortCourse {
                base,
                walls: walls.clone(),
                member: member.span.clone(),
            });
        }
        opening_was_cut(member, "door", cut)?;
        u
    } else {
        let u = window_center_offset(member, (level, level_y), len, walls)?;
        opening_was_cut(member, "window", cut)?;
        u
    };
    let (x, z) = footprint
        .wall_column(side, u)
        .and_then(|column| in_world(column, ring, place_origin))
        .and_then(|(x, z)| {
            let (out_x, out_z) = side.outward_normal();
            Some((x.checked_add(out_x)?, z.checked_add(out_z)?))
        })
        .ok_or(PortRejection::OutOfRange)?;
    let y = i32::try_from(level_y)
        .ok()
        .and_then(|level_y| place_origin.1.checked_add(level_y))
        .ok_or(PortRejection::OutOfRange)?;
    Ok((x, y, z))
}

/// Why the `side=` of the port `member` of `def` names none of the four outer walls.
fn side_rejection(def: &DefIr, member: &Member) -> PortRejection {
    let span = member.span.clone();
    match Written::of_ident(member, "side") {
        Written::Ident(wall) if has_fill(def, &wall) => {
            PortRejection::InnerWall { wall, member: span }
        }
        written => PortRejection::Side {
            written,
            member: span,
        },
    }
}

/// Whether a `fill` of `def`, in its body or directly under one of its `level`s, has `id=name`.
fn has_fill(def: &DefIr, name: &str) -> bool {
    def.port_places().any(|(_, member)| {
        matches!(member.role, MemberRole::Fill) && member.id.as_deref() == Some(name)
    })
}

/// The door or window of `def` carrying `port_id`, with the `level` it is written directly under,
/// `None` in the body.
fn port_member<'d>(
    def: &'d DefIr,
    port_id: &PortId,
) -> Result<(Option<&'d Member>, &'d Member), PortRejection> {
    def.port_candidates()
        .find(|(_, m)| m.id.as_deref() == Some(port_id.as_str()))
        .ok_or(PortRejection::UnknownMember)
}

/// Where `level` stands in a `def` of `size`, a footprint of its own read only with one.
fn level_of(level: &Member, size: Option<(u32, u32)>) -> Result<LevelPlace, PortRejection> {
    level_place(level, size.unwrap_or((u32::MAX, u32::MAX))).map_err(|_| {
        PortRejection::LevelUnread {
            level: level.span.clone(),
        }
    })
}

/// Refuse a port on an opening the openings pass did not cut.
fn opening_was_cut<S: BuildHasher>(
    member: &Member,
    role: &'static str,
    cut: &HashSet<Span, S>,
) -> Result<(), PortRejection> {
    if cut.contains(&member.span) {
        Ok(())
    } else {
        Err(PortRejection::NotCut {
            role,
            member: member.span.clone(),
        })
    }
}

/// A window port's wall-local `u`, its rectangle's centre: its first column plus `size.w / 2`,
/// for a window under a `level` whose base row is `level_y`.
///
/// Bounds are checked in the cut's order, so a window wrong both ways gets its own line's reason.
fn window_center_offset(
    member: &Member,
    (level, level_y): (Option<&Member>, u32),
    len: u32,
    wall_column: &WallColumn,
) -> Result<u32, PortRejection> {
    let args = read_window_args(member).map_err(|fault| PortRejection::WindowArgument {
        fault,
        member: member.span.clone(),
    })?;
    let (offset, sw, sh) = (args.column, args.width, args.height);
    match offset.checked_add(sw) {
        Some(end) if end <= len => {}
        _ => {
            return Err(PortRejection::WindowPastWall {
                args,
                wall_length: len,
                member: member.span.clone(),
            });
        }
    }
    let y = args
        .row_under(level_y)
        .filter(|y| y.checked_add(sh.saturating_sub(1)).is_some())
        .ok_or_else(|| PortRejection::WindowPastTopRow {
            row: args.row,
            level: level.map_or_else(String::new, Member::level_placing),
            level_y,
            height: sh,
            walls: wall_column.clone(),
            member: member.span.clone(),
        })?;
    if wall_column.is_empty() {
        return Err(PortRejection::WindowNoWalls {
            member: member.span.clone(),
        });
    }
    if !wall_column.contains_rows(y, sh) {
        return Err(PortRejection::WindowOutsideCourse {
            y,
            height: sh,
            walls: wall_column.clone(),
            member: member.span.clone(),
        });
    }
    Ok(offset + sw / 2)
}

/// The world `(x, z)` of a `column` of a placement at `origin` whose footprint lies `ring` columns
/// into its block array, or `None` on overflow.
fn in_world(column: (u32, u32), ring: (u32, u32), origin: (i32, i32, i32)) -> Option<(i32, i32)> {
    let world = |origin: i32, ring: u32, at: u32| {
        origin.checked_add(i32::try_from(ring.checked_add(at)?).ok()?)
    };
    Some((
        world(origin.0, ring.0, column.0)?,
        world(origin.2, ring.1, column.1)?,
    ))
}

#[cfg(test)]
mod tests;

//! The rows a member's own line names, which size a body's volume where they pass its walls and its
//! roof (`spec/compilation` "Level grouping and volume derivation").

use std::collections::{HashMap, HashSet};

use crate::diagnostic::Diagnostic;
use crate::intent::{DefIr, Member, MemberRole};

use super::cell_box::{Shape, named_top};
use super::place::def_top;
use super::repeat::{Repeat, Repeats, read_series};

/// Which members' own rows raise a body's volume, settled by painting it: one that builds nothing
/// in a struct that holds its rows raises nothing (`spec/compilation` "Level grouping and volume
/// derivation").
#[derive(Default)]
pub(super) struct Raising {
    /// The start of the line of each member the volume counts.
    counted: HashSet<usize>,
    /// The findings on each member that built nothing, by the start of its line.
    refused: HashMap<usize, Vec<Diagnostic>>,
}

impl Raising {
    /// Record that the volume counts the rows of `named`.
    pub(super) fn count(&mut self, named: &[Reach<'_>]) {
        self.counted = named.iter().map(|reach| reach.member.span.start).collect();
    }

    /// Whether `member` was found to build nothing, its findings then added to `diagnostics`.
    pub(super) fn refuses(&self, member: &Member, diagnostics: &mut Vec<Diagnostic>) -> bool {
        let Some(findings) = self.refused.get(&member.span.start) else {
            return false;
        };
        diagnostics.extend(findings.iter().cloned());
        true
    }

    /// Record that `member` built nothing and drew `findings`, where the volume counts it.
    pub(super) fn built_nothing(&mut self, member: &Member, findings: &[Diagnostic]) {
        let line = member.span.start;
        if self.counted.contains(&line) {
            self.refused.insert(line, findings.to_vec());
        }
    }

    /// Whether the volume counts a member that built nothing.
    pub(super) fn overcounts(&self) -> bool {
        self.counted
            .iter()
            .any(|line| self.refused.contains_key(line))
    }
}

/// The body a member's cells are named in.
#[derive(Clone, Copy)]
pub(super) struct Ground<'a> {
    /// The body's `size=`.
    pub(super) footprint: (u32, u32),
    /// The copies of each raw member a `raw_repeat` holds.
    pub(super) repeats: &'a Repeats,
    /// The file's defs, which a `place` names one of.
    pub(super) defs: &'a [DefIr],
    /// The members found to build nothing, whose rows do not count.
    pub(super) raising: &'a Raising,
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

/// How high the own rows of each member of `flattened` that names any reach.
pub(super) fn reaches<'a>(
    flattened: &[(u32, &'a Member)],
    ground: Ground<'_>,
) -> impl Iterator<Item = Reach<'a>> {
    flattened.iter().filter_map(move |&(y_offset, member)| {
        if ground.raising.refused.contains_key(&member.span.start) {
            return None;
        }
        let (top, repeat) = own_top(member, ground)?;
        Some(Reach {
            member,
            y_offset,
            // A row and its copies' reach can pass `u64`.
            rows: u128::from(top) + u128::from(repeat.reach().1) + u128::from(y_offset) + 1,
            repeat,
        })
    })
}

/// The highest of `reaches`, the first of a tie, or `None` with none.
pub(super) fn highest<'a>(reaches: impl Iterator<Item = Reach<'a>>) -> Option<Reach<'a>> {
    reaches.reduce(|highest, next| {
        if next.rows > highest.rows {
            next
        } else {
            highest
        }
    })
}

/// The highest row the first copy of `member` takes above its `level`, and its copies; `None` for
/// a role that names no row of its own, and for a line that names no cell of the footprint.
fn own_top(member: &Member, ground: Ground<'_>) -> Option<(u64, Repeat)> {
    let (shape, repeat) = match member.role {
        MemberRole::Floor => return Some((0, Repeat::ONCE)),
        MemberRole::Place => return Some((def_top(member, ground.defs)?, Repeat::ONCE)),
        MemberRole::Fill => (Shape::Box, Repeat::ONCE),
        MemberRole::RawFill => (Shape::Box, held(member, ground.repeats)),
        MemberRole::RawBlock => (Shape::Cell, held(member, ground.repeats)),
        MemberRole::Column => (Shape::column(member)?, read_series(member).ok()?),
        MemberRole::NoteBlock
        | MemberRole::Sign
        | MemberRole::Bed
        | MemberRole::Trapdoor
        | MemberRole::Repeater
        | MemberRole::Comparator
        | MemberRole::RedstoneTorch
        | MemberRole::RedstoneDust
        | MemberRole::Painting
        | MemberRole::ItemFrame
        | MemberRole::ArmorStand
        | MemberRole::Villager
        | MemberRole::TextDisplay
        | MemberRole::BlockDisplay
        | MemberRole::ItemDisplay
        | MemberRole::Hologram
        | MemberRole::Spawn => (Shape::Cell, Repeat::ONCE),
        MemberRole::Walls
        | MemberRole::Roof
        | MemberRole::Stair
        | MemberRole::Beam
        | MemberRole::Door
        | MemberRole::Window
        | MemberRole::Arch
        | MemberRole::PressurePlate
        | MemberRole::Lever
        | MemberRole::Button
        | MemberRole::Daylight
        | MemberRole::Observer
        | MemberRole::Lamp
        | MemberRole::Piston
        | MemberRole::Dispenser
        | MemberRole::Chest
        | MemberRole::Trade
        | MemberRole::Level
        | MemberRole::RawRepeat
        | MemberRole::Circuit
        | MemberRole::Connect
        | MemberRole::Other(_) => return None,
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

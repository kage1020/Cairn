//! Which section of a body keeps each cell that the walls, floors and roofs of several reach
//! (`spec/compilation` "Overlapping footprints").

use std::collections::{BTreeMap, HashMap};

use crate::intent::Member;

use crate::block_array::BlockState;
use crate::block_array::geometry::{Cell, Plot};
use crate::block_array::roof::RoofBlock;
use crate::block_array::wall_column::WallColumn;

use super::roof_cells::{RoofSeat, roof_cells};
use super::roof_join::join;

/// An `(x, z)` column of the block array.
type Column = (u32, u32);

/// The walls, floors and roofs of one section, as they are built where no other section reaches.
pub(super) struct Hull {
    /// The section as a message names it.
    name: String,
    /// The columns its walls stand round, in the block array.
    footprint: Plot,
    /// The row it is measured from.
    base: u32,
    /// The row its roofs seat on.
    seat: u32,
    /// The rows its walls hold.
    courses: WallColumn,
    /// Whether the walls that end at the seat carry on up to the roof.
    rises: bool,
    /// The rows its floors lie on, lowest first.
    floors: Vec<u32>,
    /// The block its walls are built of, `None` with none.
    masonry: Option<BlockState>,
    /// Each cell its roofs draw, with the block it holds; left empty for the one section of a body.
    roof: HashMap<Cell, RoofBlock>,
    /// The lowest row its roofs draw on over each column.
    undersides: HashMap<Column, u32>,
    /// The highest row its roofs draw on, its seat with none.
    ridge: u32,
    /// The row that closes its room over each column inside its walls, the room taking the rows
    /// from the one above its base up to the one below.
    covers: HashMap<Column, u32>,
}

/// What a [`Hull`] is made of.
pub(super) struct Parts<'a> {
    /// The section as a message names it: "the struct", or `` `level id=wing at=5,0,2` ``.
    pub(super) name: String,
    pub(super) base: u32,
    pub(super) seat: RoofSeat,
    pub(super) courses: WallColumn,
    pub(super) rises: bool,
    /// The row of each of its floors that paints.
    pub(super) floors: Vec<u32>,
    pub(super) masonry: Option<BlockState>,
    /// Its roofs whose material the target takes.
    pub(super) roofs: Vec<&'a Member>,
}

impl Hull {
    fn of(parts: Parts<'_>, alone: bool) -> Self {
        let drawn: Vec<(Cell, RoofBlock)> = parts
            .roofs
            .into_iter()
            .filter_map(|roof| roof_cells(roof, parts.seat))
            .flatten()
            .collect();
        let mut undersides = HashMap::new();
        let mut ridge = parts.seat.row;
        for &((x, y, z), _) in &drawn {
            undersides
                .entry((x, z))
                .and_modify(|row: &mut u32| *row = y.min(*row))
                .or_insert(y);
            ridge = ridge.max(y);
        }
        let roof = if alone {
            HashMap::new()
        } else {
            drawn.into_iter().collect()
        };
        let mut floors = parts.floors;
        floors.sort_unstable();
        Self {
            name: parts.name,
            footprint: parts.seat.footprint,
            base: parts.base,
            seat: parts.seat.row,
            courses: parts.courses,
            rises: parts.rises,
            floors,
            masonry: parts.masonry,
            roof,
            undersides,
            ridge,
            covers: HashMap::new(),
        }
    }

    /// The highest row such that its walls or a floor close every row from the one above its base
    /// up to it.
    fn closed_to(&self) -> u32 {
        let mut row = self.base;
        loop {
            let next = row.saturating_add(1);
            row = match self.courses.course_top_at(next) {
                Some(top) => top,
                None if self.floors.binary_search(&next).is_ok() => next,
                None => return row,
            };
        }
    }

    /// Whether it stands on `under` over `column`, its base on the row `under` ends at or the one
    /// above.
    fn stands_on(&self, under: &Self, column: Column) -> bool {
        let on_its_top = self.base > under.base && self.base <= under.seat.saturating_add(1);
        on_its_top && self.footprint.holds(column, 0)
    }

    /// The row that closes its room over `column`, `others` being the hulls round it, or `None`
    /// where it is open to the sky.
    fn cover(&self, column: Column, closed_to: u32, others: &[&Self]) -> Option<u32> {
        let ceiling = || {
            let over_the_base = self.floors.iter().copied().filter(|&row| row > self.base);
            over_the_base.filter(|&row| row <= closed_to).max()
        };
        if closed_to < self.seat {
            return ceiling();
        }
        let stood_on_by = |lowest: fn(&Self) -> Option<u32>| {
            let above = others.iter().filter(|other| other.stands_on(self, column));
            let row = above.filter_map(|other| lowest(other)).min()?;
            Some(row.min(self.seat.saturating_add(1)))
        };
        stood_on_by(|above| above.courses.lowest())
            .or_else(|| self.undersides.get(&column).copied())
            .or_else(ceiling)
            .or_else(|| stood_on_by(|above| above.floors.first().copied()))
    }

    /// Whether its walls reach `cell` with no other section there.
    fn raises(&self, (x, y, z): Cell) -> bool {
        let risen = || {
            let underside = self.undersides.get(&(x, z));
            self.rises && y > self.seat && underside.is_some_and(|underside| y < *underside)
        };
        self.footprint.on_edge((x, z)) && (self.courses.contains_rows(y, 1) || risen())
    }

    /// Whether `cell` lies in the room its walls and its roof close.
    fn encloses(&self, (x, y, z): Cell) -> bool {
        let cover = self.covers.get(&(x, z));
        y > self.base && cover.is_some_and(|cover| y < *cover)
    }

    /// Whether `cell` lies between its seat and its roof, inside its walls.
    fn shelters(&self, (x, y, z): Cell) -> bool {
        let underside = self.undersides.get(&(x, z));
        y > self.seat
            && underside.is_some_and(|underside| y < *underside)
            && !self.courses.is_empty()
            && self.footprint.holds((x, z), 1)
    }

    /// Whether its floors reach `cell` with no other section there.
    fn floors_over(&self, (x, y, z): Cell) -> bool {
        self.floors.binary_search(&y).is_ok()
            && self.footprint.holds((x, z), 0)
            && !self.in_or_over_the_roof((x, y, z))
    }

    /// Whether `cell` lies in its roof or over the slope of it, no higher than its ridge.
    fn in_or_over_the_roof(&self, (x, y, z): Cell) -> bool {
        let underside = self.undersides.get(&(x, z));
        y > self.seat && y <= self.ridge && underside.is_some_and(|underside| y >= *underside)
    }
}

/// The hulls of a body's sections, the body's own first.
pub(super) struct Hulls {
    sections: Vec<Hull>,
    /// The block each cell of their roofs holds, with the section whose roof lays it; left empty
    /// for the one section of a body.
    roof: HashMap<Cell, (usize, RoofBlock)>,
}

impl Hulls {
    /// The hulls `sections` build together.
    pub(super) fn of(sections: Vec<Parts<'_>>) -> Self {
        let alone = sections.len() == 1;
        let mut hulls: Vec<Hull> = sections
            .into_iter()
            .map(|parts| Hull::of(parts, alone))
            .collect();
        if !alone {
            let covers: Vec<HashMap<Column, u32>> = (0..hulls.len())
                .map(|section| Self::covers(&hulls, section))
                .collect();
            for (hull, covers) in hulls.iter_mut().zip(covers) {
                hull.covers = covers;
            }
        }
        let mut hulls = Self {
            sections: hulls,
            roof: HashMap::new(),
        };
        if !alone {
            hulls.roof = hulls.joined_roof();
        }
        hulls
    }

    /// The [`Self::roof`] the roofs of its sections join into.
    fn joined_roof(&self) -> HashMap<Cell, (usize, RoofBlock)> {
        let mut drawn: BTreeMap<Cell, Vec<(usize, RoofBlock)>> = BTreeMap::new();
        for (section, hull) in self.sections.iter().enumerate() {
            let kept = hull.roof.iter();
            for (&cell, &block) in kept.filter(|&(&cell, _)| self.keeps_roof(section, cell)) {
                drawn.entry(cell).or_default().push((section, block));
            }
        }
        join(&drawn, |cell| {
            let sections = || self.sections.iter();
            sections().any(|hull| hull.encloses(cell) || hull.shelters(cell))
                && !sections().any(|hull| hull.floors_over(cell))
                && self.walled_by(cell).is_none()
        })
    }

    /// The [`Hull::covers`] of the hull at `section` of `hulls`.
    fn covers(hulls: &[Hull], section: usize) -> HashMap<Column, u32> {
        let hull = &hulls[section];
        if hull.courses.is_empty() {
            return HashMap::new();
        }
        let others: Vec<&Hull> = others(hulls, section).collect();
        let closed_to = hull.closed_to();
        hull.footprint
            .columns()
            .filter(|&column| hull.footprint.holds(column, 1))
            .filter_map(|column| Some((column, hull.cover(column, closed_to, &others)?)))
            .collect()
    }

    /// The lowest row the roofs of `section` draw on over each column.
    pub(super) fn undersides(&self, section: usize) -> &HashMap<Column, u32> {
        &self.sections[section].undersides
    }

    /// `section` as a message names it.
    pub(super) fn name(&self, section: usize) -> &str {
        &self.sections[section].name
    }

    /// The section other than `section` whose room holds `cell`, as a message names it.
    pub(super) fn room_over(&self, section: usize, cell: Cell) -> Option<&str> {
        let mut rooms = others(&self.sections, section).filter(|hull| hull.encloses(cell));
        rooms.next().map(|hull| hull.name.as_str())
    }

    /// Whether `cell` lies in the room of a section other than `section`.
    fn opens(&self, section: usize, cell: Cell) -> bool {
        others(&self.sections, section).any(|hull| hull.encloses(cell))
    }

    /// Whether no section other than `section` reaches `cell` with its room, its walls, its floors
    /// or its roof.
    pub(super) fn leaves_clear(&self, section: usize, cell: Cell) -> bool {
        self.keeps_roof(section, cell)
            && !others(&self.sections, section).any(|hull| hull.roof.contains_key(&cell))
    }

    /// The section whose walls hold `cell`: the first of those that reach it, unless it lies in the
    /// room of another.
    pub(super) fn walled_by(&self, cell: Cell) -> Option<usize> {
        let first = self.sections.iter().position(|hull| hull.raises(cell))?;
        (!self.opens(first, cell)).then_some(first)
    }

    /// Whether a floor of `section` is laid at `cell` of its footprint: no wall holds it, and it
    /// does not lie in or over the section's own roof.
    pub(super) fn lays_floor(&self, section: usize, cell: Cell) -> bool {
        self.walled_by(cell).is_none() && !self.sections[section].in_or_over_the_roof(cell)
    }

    /// The block a roof of `section` lays at `cell`, where it draws `block`, or `None` where it
    /// leaves the cell to another section.
    pub(super) fn roofed_with(
        &self,
        section: usize,
        cell: Cell,
        block: RoofBlock,
    ) -> Option<RoofBlock> {
        if self.sections.len() == 1 {
            return Some(block);
        }
        let &(owner, laid) = self.roof.get(&cell)?;
        (owner == section).then_some(laid)
    }

    /// Whether the roof `section` draws at `cell` stays there: in no other section's room, on no
    /// wall, and on no other section's floor.
    pub(super) fn keeps_roof(&self, section: usize, cell: Cell) -> bool {
        !self.opens(section, cell)
            && self.walled_by(cell).is_none()
            && !others(&self.sections, section).any(|hull| hull.floors_over(cell))
    }

    /// The block the walls of `section` are built of, or with none, those of the first section
    /// that has walls.
    pub(super) fn masonry(&self, section: usize) -> Option<&BlockState> {
        let own = self.sections[section].masonry.as_ref();
        own.or_else(|| self.sections.iter().find_map(|hull| hull.masonry.as_ref()))
    }
}

/// Each of `hulls` but the one at `section`.
fn others(hulls: &[Hull], section: usize) -> impl Iterator<Item = &Hull> {
    hulls
        .iter()
        .enumerate()
        .filter(move |&(index, _)| index != section)
        .map(|(_, hull)| hull)
}

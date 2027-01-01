//! What each cell of a unit is written as, and the `.crn` text that writes it.

use std::collections::HashMap;
use std::fmt::Write as _;

use crate::CAIRN_VERSION;
use crate::block_array::{BlockArrayIr, BlockState, Dims, IMPORTED_ORIGIN, TargetRegistry};
use crate::lex::{is_ident, is_word};
use crate::resolve::place_scope_key;

use super::boxes::{Cell, Folded, cut, fold};
use super::names::{chunk_counts, chunk_name};
use super::{
    AirChunk, BlockGrid, CHUNK_FOOTPRINT, GridEntry, GridUnit, Stamp, TransliterateError,
    UnspellablePart, WrittenBody,
};

/// The theme a chunked unit's `place` rows name; it binds nothing, as no raw member reads a slot.
const CHUNK_THEME: &str = "imported";

/// How one grid entry is written: with the connection states the compile derives left out, and
/// with every one of them.
#[derive(Debug, Clone)]
struct Spellings {
    derived: BlockState,
    written: BlockState,
}

/// One body of a unit: the whole grid, or one chunk of it.
#[derive(Debug, Clone)]
struct Chunk {
    /// The `def`'s name, or the unit's for a `struct`.
    name: String,
    /// Its column along `x` and its row along `z`, `(0, 0)` for the whole grid.
    grid_index: (u32, u32),
    /// Where its `(0, 0, 0)` cell lies in the unit's grid.
    origin: Cell,
    dims: Dims,
    /// Per cell, whether its line writes its connection states out.
    written: Vec<bool>,
}

/// One `place` row of the `site` a chunked unit is written as.
#[derive(Debug, Clone, Copy)]
struct Placed {
    /// The chunk placed, an index into [`UnitPlan::chunks`].
    chunk: usize,
    selector: OriginSelector,
}

/// Where a `place` row stands its chunk (`spec/components-editing-sites` "Origin selectors"), each
/// other chunk named by its index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OriginSelector {
    /// `at=origin`.
    Origin,
    /// `east_of=` the chunk, `gap=` cells from it.
    EastOf { chunk: usize, gap: u32 },
    /// `north_of=` the chunk, `gap=` cells from it.
    NorthOf { chunk: usize, gap: u32 },
}

/// A unit, with what each of its cells is written as so far.
#[derive(Debug)]
pub(super) struct UnitPlan<'a> {
    unit: &'a GridUnit,
    /// Per grid entry, `None` for air.
    spellings: Vec<Option<Spellings>>,
    /// The bodies written: the whole grid, or each chunk that holds a block other than air.
    chunks: Vec<Chunk>,
    /// The rows of the `site` placing [`Self::chunks`], in order; none for a unit written whole.
    site: Vec<Placed>,
}

impl<'a> UnitPlan<'a> {
    /// The plan that first writes every cell with its connection states derived.
    pub(super) fn new(
        unit: &'a GridUnit,
        registry: &dyn TargetRegistry,
    ) -> Result<Self, TransliterateError> {
        let grid = &unit.grid;
        let mut used = vec![false; grid.palette().len()];
        for slot in grid.voxels() {
            used[usize::from(slot.0)] = true;
        }
        let spellings: Vec<Option<Spellings>> = grid
            .palette()
            .iter()
            .map(|entry| spellings(entry, registry))
            .collect();
        let written = || {
            grid.palette()
                .iter()
                .zip(&spellings)
                .zip(&used)
                .filter(|((_, spelling), used)| **used && spelling.is_some())
                .map(|((entry, _), _)| entry)
        };
        if !grid.holds_block() {
            return Err(TransliterateError::Empty {
                unit: unit.name.clone(),
            });
        }
        if let Some((entry, part)) =
            written().find_map(|entry| unspellable(&entry.state).map(|part| (entry, part)))
        {
            return Err(TransliterateError::Unspellable {
                unit: unit.name.clone(),
                block: spelled(&entry.state),
                part,
            });
        }
        let (chunks, left_out) = bodies(&unit.name, grid);
        let mut site = Vec::new();
        if chunk_counts(grid.dims()).is_some() {
            site = layout(&chunks).map_err(|(root, unplaced)| TransliterateError::Unplaced {
                unit: unit.name.clone(),
                air: left_out.into_iter().map(|chunk| chunk.name).collect(),
                origin: chunks[root].name.clone(),
                unplaced: unplaced
                    .into_iter()
                    .map(|chunk| chunks[chunk].name.clone())
                    .collect(),
            })?;
        }
        Ok(Self {
            unit,
            spellings,
            chunks,
            site,
        })
    }

    /// Whether the unit is written as a `site` of chunks.
    fn chunked(&self) -> bool {
        !self.site.is_empty()
    }

    /// Where the compile places `chunk` of the `site`: its origin in the unit's grid, less that of
    /// the chunk at `at=origin`.
    fn placed_origin(&self, chunk: &Chunk) -> (i32, i32, i32) {
        let root = &self.chunks[self.site[0].chunk];
        let to_i32 = |v: u32| i32::try_from(v).unwrap_or(i32::MAX);
        (
            to_i32(chunk.origin.0) - to_i32(root.origin.0),
            0,
            to_i32(chunk.origin.2) - to_i32(root.origin.2),
        )
    }

    /// The grid entry at `cell` of `chunk`.
    fn entry_at(&self, chunk: &Chunk, cell: Cell) -> usize {
        let grid = &self.unit.grid;
        let (x, y, z) = (
            chunk.origin.0 + cell.0,
            chunk.origin.1 + cell.1,
            chunk.origin.2 + cell.2,
        );
        let index = grid
            .dims()
            .index(x, y, z)
            .expect("a chunk lies inside its grid");
        usize::from(grid.voxels()[index].0)
    }

    /// What each cell of `chunk` is written as: `2 * entry`, or that plus one with its connection
    /// states written where they differ from the derived spelling; `None` for air.
    fn slots(&self, chunk: &Chunk) -> Vec<Option<u32>> {
        (0..chunk.dims.volume())
            .map(|i| {
                let cell = chunk.dims.position(i).expect("a chunk's index");
                let entry = self.entry_at(chunk, cell);
                let spelling = self.spellings[entry].as_ref()?;
                let entry = u32::try_from(entry).expect("a palette is indexed by u16");
                let written = chunk.written[i] && spelling.written != spelling.derived;
                Some(2 * entry + u32::from(written))
            })
            .collect()
    }

    /// The state `slot` writes.
    fn state(&self, slot: u32) -> &BlockState {
        let spelling = self.spellings[slot as usize / 2]
            .as_ref()
            .expect("an air cell has no slot");
        if slot % 2 == 1 {
            &spelling.written
        } else {
            &spelling.derived
        }
    }

    /// Each cell the compile built as another block than the grid holds, with its chunk and the
    /// block built.
    ///
    /// # Errors
    ///
    /// [`TransliterateError::Miswritten`] when the compile builds no body of the size written, or
    /// places a chunk elsewhere than the grid holds it.
    pub(super) fn unmatched(
        &self,
        ir: &BlockArrayIr,
    ) -> Result<Vec<(usize, Cell, BlockState)>, TransliterateError> {
        let mut out = Vec::new();
        for (c, chunk) in self.chunks.iter().enumerate() {
            let key = self.scope_key(chunk);
            let array = ir
                .structures
                .get(&key)
                .filter(|array| array.dims == chunk.dims)
                .ok_or_else(|| TransliterateError::Miswritten {
                    reason: format!(
                        "builds no `{key}` of {}x{}x{} cells",
                        chunk.dims.x, chunk.dims.y, chunk.dims.z
                    ),
                })?;
            if self.chunked() {
                let expected = self.placed_origin(chunk);
                let placed = ir.placements.get(&key).map(|placement| placement.origin);
                if placed != Some(expected) {
                    return Err(TransliterateError::Miswritten {
                        reason: format!(
                            "places `{}` at {placed:?}, not at {expected:?}",
                            chunk.name
                        ),
                    });
                }
            }
            for (i, slot) in array.voxels.iter().enumerate() {
                let cell = chunk.dims.position(i).expect("a chunk's index");
                let built = &array.palette.entries[usize::from(slot.0)];
                let entry = &self.unit.grid.palette()[self.entry_at(chunk, cell)];
                if !entry.is_built_as(built) {
                    out.push((c, cell, built.clone()));
                }
            }
        }
        Ok(out)
    }

    /// The finding that a cell is built otherwise with every state written.
    pub(super) fn mismatch(
        &self,
        chunk: usize,
        cell: Cell,
        built: &BlockState,
    ) -> TransliterateError {
        let chunk = &self.chunks[chunk];
        let entry = &self.unit.grid.palette()[self.entry_at(chunk, cell)];
        TransliterateError::Unmatched {
            unit: self.unit.name.clone(),
            cell: (
                chunk.origin.0 + cell.0,
                chunk.origin.1 + cell.1,
                chunk.origin.2 + cell.2,
            ),
            expected: spelled(&entry.state),
            built: spelled(built),
        }
    }

    /// Write the connection states of each of `cells`.
    pub(super) fn write_connections(&mut self, cells: impl Iterator<Item = (usize, Cell)>) {
        for (chunk, cell) in cells {
            let chunk = &mut self.chunks[chunk];
            let index = chunk
                .dims
                .index(cell.0, cell.1, cell.2)
                .expect("a chunk's cell");
            chunk.written[index] = true;
        }
    }

    /// Write the connection states of every cell.
    pub(super) fn write_every_connection(&mut self) {
        for chunk in &mut self.chunks {
            chunk.written.fill(true);
        }
    }

    /// The key the compile files `chunk`'s array under.
    fn scope_key(&self, chunk: &Chunk) -> String {
        if self.chunked() {
            place_scope_key(&self.unit.name, &chunk.name)
        } else {
            format!("struct::{}", self.unit.name)
        }
    }
}

/// How `entry` is written, or `None` for air: every state it says but those the target reads the
/// same at any value and those at the target's default, which no rule but the connections sets,
/// each needed one kept but in the derived spelling's connection states, and the connection states
/// left out or written.
fn spellings(entry: &GridEntry, registry: &dyn TargetRegistry) -> Option<Spellings> {
    if entry.state.id == BlockState::AIR_ID {
        return None;
    }
    let connections = registry
        .joins(&entry.state)
        .and_then(|joins| joins.kind)
        .map_or(&[][..], |kind| kind.connection_keys());
    let mut written = BlockState::bare(entry.state.id.clone());
    for (key, value) in &entry.state.properties {
        let connection = connections.contains(&key.as_str());
        let unread = entry.unread.contains(key);
        let defaulted = entry.defaults.get(key) == Some(value);
        if !entry.needed.contains(key) && (unread || (defaulted && !connection)) {
            continue;
        }
        written.properties.insert(key.clone(), value.clone());
    }
    // The target builds a connection state left out at its default, where the compile derives it.
    for key in connections.iter().map(|key| (*key).to_owned()) {
        let said = entry.state.properties.contains_key(&key)
            || entry.unread.contains(&key)
            || entry.needed.contains(&key);
        if let Some(default) = entry.defaults.get(&key).filter(|_| !said) {
            written.properties.insert(key, default.clone());
        }
    }
    written.properties.sort_keys();
    let mut derived = written.clone();
    derived
        .properties
        .retain(|key, _| !connections.contains(&key.as_str()));
    Some(Spellings { derived, written })
}

/// The chunks `name`'s grid of `dims` is cut into: itself, or columns of at most
/// [`CHUNK_FOOTPRINT`] each way, the whole height.
fn chunks(name: &str, dims: Dims) -> Vec<Chunk> {
    let Some((columns, rows)) = chunk_counts(dims) else {
        return vec![Chunk {
            name: name.to_owned(),
            grid_index: (0, 0),
            origin: (0, 0, 0),
            dims,
            written: vec![false; dims.volume()],
        }];
    };
    let mut out = Vec::new();
    for i in 0..columns {
        for j in 0..rows {
            let origin = (i * CHUNK_FOOTPRINT, 0, j * CHUNK_FOOTPRINT);
            let dims = Dims {
                x: CHUNK_FOOTPRINT.min(dims.x - origin.0),
                y: dims.y,
                z: CHUNK_FOOTPRINT.min(dims.z - origin.2),
            };
            out.push(Chunk {
                name: chunk_name(name, i, j),
                grid_index: (i, j),
                origin,
                dims,
                written: vec![false; dims.volume()],
            });
        }
    }
    out
}

/// The first part of `state`, its id then each property by name, that no `mat=` value can spell.
fn unspellable(state: &BlockState) -> Option<UnspellablePart> {
    let (id, properties) = state.canonical_key();
    let id = id.split_once(':');
    if !id.is_some_and(|(namespace, path)| is_word(namespace) && is_word(path)) {
        return Some(UnspellablePart::Id);
    }
    properties.into_iter().find_map(|(key, value)| {
        let digits = !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit());
        if !is_ident(key) {
            Some(UnspellablePart::Property(key.to_owned()))
        } else if is_word(value) || digits {
            None
        } else {
            Some(UnspellablePart::Value(key.to_owned()))
        }
    })
}

/// `state` as a `mat=` writes it: the id, and its properties sorted by name in brackets.
pub(crate) fn spelled(state: &BlockState) -> String {
    let (id, properties) = state.canonical_key();
    if properties.is_empty() {
        return id.to_owned();
    }
    let joined: Vec<String> = properties
        .iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect();
    format!("{id}[{}]", joined.join(","))
}

/// The `.crn` source writing every unit of `plans` for `stamp`, and how each was written.
pub(super) fn source(plans: &[UnitPlan<'_>], stamp: &Stamp) -> (String, Vec<WrittenBody>) {
    let mut out = String::new();
    for line in &stamp.comment {
        comment(&mut out, line);
    }
    let edition = stamp.edition.as_str();
    let mc = &stamp.mc_version;
    let _ = writeln!(out, "@cairn {CAIRN_VERSION}");
    let _ = writeln!(out, "@requires {edition} version>={mc}");
    let _ = writeln!(out, "@intended_targets [\"{mc}\"]");
    if plans.iter().any(UnitPlan::chunked) {
        let _ = write!(out, "\ntheme {CHUNK_THEME}\n");
    }
    let mut bodies = Vec::with_capacity(plans.len());
    for plan in plans {
        out.push('\n');
        for line in &plan.unit.comment {
            comment(&mut out, line);
        }
        let mut lines = 0;
        let keyword = if plan.chunked() { "def" } else { "struct" };
        for (c, chunk) in plan.chunks.iter().enumerate() {
            if c > 0 {
                out.push('\n');
            }
            let _ = writeln!(
                out,
                "{keyword} {} size={}x{}",
                chunk.name, chunk.dims.x, chunk.dims.z
            );
            lines += members(&mut out, plan, chunk);
        }
        if plan.chunked() {
            out.push('\n');
            site(&mut out, plan);
        }
        bodies.push(WrittenBody {
            name: plan.unit.name.clone(),
            chunks: if plan.chunked() {
                plan.chunks.iter().map(|chunk| chunk.name.clone()).collect()
            } else {
                Vec::new()
            },
            lines,
        });
    }
    (out, bodies)
}

/// A `#` comment line holding `text`.
fn comment(out: &mut String, text: &str) {
    let _ = writeln!(out, "# {}", text.replace(['\n', '\r'], " "));
}

/// The member lines of one body, and how many were written.
fn members(out: &mut String, plan: &UnitPlan<'_>, chunk: &Chunk) -> usize {
    let folded = fold(cut(chunk.dims, &plan.slots(chunk)));
    let mut lines = 0;
    let mut done = vec![false; folded.len()];
    for (i, item) in folded.iter().enumerate() {
        if done[i] {
            continue;
        }
        if item.count == 1 {
            raw_line(out, "  ", plan, item);
            lines += 1;
            continue;
        }
        let (dx, dy, dz) = item.step;
        let _ = writeln!(out, "  raw_repeat count={} step={dx},{dy},{dz}", item.count);
        lines += 1;
        for (j, other) in folded.iter().enumerate().skip(i) {
            if !done[j] && other.count == item.count && other.step == item.step {
                raw_line(out, "    ", plan, other);
                lines += 1;
                done[j] = true;
            }
        }
    }
    let top = chunk.dims.y - 1;
    if folded.iter().all(|item| item.top() < top) {
        let _ = writeln!(
            out,
            "  raw_block mat={} at=0,{top},0 origin={IMPORTED_ORIGIN}",
            BlockState::AIR_ID
        );
        lines += 1;
    }
    lines
}

/// The `raw_block` or `raw_fill` writing `item`'s first copy.
fn raw_line(out: &mut String, indent: &str, plan: &UnitPlan<'_>, item: &Folded) {
    let cuboid = item.cuboid;
    let mat = spelled(plan.state(cuboid.slot));
    let (x, y, z) = cuboid.low;
    if cuboid.size == (1, 1, 1) {
        let _ = writeln!(
            out,
            "{indent}raw_block mat={mat} at={x},{y},{z} origin={IMPORTED_ORIGIN}"
        );
    } else {
        let (hx, hy, hz) = cuboid.high();
        let _ = writeln!(
            out,
            "{indent}raw_fill mat={mat} from={x},{y},{z} to={hx},{hy},{hz} origin={IMPORTED_ORIGIN}"
        );
    }
}

/// The bodies `name`'s `grid` is written as, and the chunks left out: the whole grid, or each
/// chunk that holds a block other than `minecraft:air` and `minecraft:structure_void`, those of the
/// first column and of the first row that hold one reaching back over the chunks before them to the
/// grid's west and north faces, and left out, each chunk without one that none of them reaches over.
fn bodies(name: &str, grid: &BlockGrid) -> (Vec<Chunk>, Vec<Chunk>) {
    let all = chunks(name, grid.dims());
    if all.len() < 2 {
        return (all, Vec::new());
    }
    let (mut written, air): (Vec<Chunk>, Vec<Chunk>) =
        all.into_iter().partition(|chunk| holds_block(grid, chunk));
    // Chunks that stop short of the grid's west or north face would put the site's lowest corner,
    // which a diff lays the site from, off the file's.
    let first_column = written.iter().map(|chunk| chunk.grid_index.0).min();
    let first_row = written.iter().map(|chunk| chunk.grid_index.1).min();
    for chunk in &mut written {
        if Some(chunk.grid_index.0) == first_column {
            chunk.dims.x += chunk.origin.0;
            chunk.origin.0 = 0;
        }
        if Some(chunk.grid_index.1) == first_row {
            chunk.dims.z += chunk.origin.2;
            chunk.origin.2 = 0;
        }
        chunk.written = vec![false; chunk.dims.volume()];
    }
    let left_out = air
        .into_iter()
        .filter(|chunk| !written.iter().any(|body| body.reaches_over(chunk)))
        .collect();
    (written, left_out)
}

/// The chunks of `unit` a transliteration leaves out, as they hold no block other than
/// `minecraft:air` and `minecraft:structure_void` and no body written reaches over them; none for
/// a unit written whole.
pub(super) fn air_chunks(unit: &GridUnit) -> Vec<AirChunk> {
    let (written, left_out) = bodies(&unit.name, &unit.grid);
    if written.is_empty() {
        return Vec::new();
    }
    left_out
        .into_iter()
        .map(|chunk| AirChunk {
            name: chunk.name,
            origin: chunk.origin,
            dims: chunk.dims,
        })
        .collect()
}

impl Chunk {
    /// Whether every cell of `other` lies in this chunk.
    fn reaches_over(&self, other: &Chunk) -> bool {
        let spans = |low: u32, len: u32, other_low: u32, other_len: u32| {
            low <= other_low && other_low + other_len <= low + len
        };
        spans(self.origin.0, self.dims.x, other.origin.0, other.dims.x)
            && spans(self.origin.2, self.dims.z, other.origin.2, other.dims.z)
    }
}

/// Whether a cell of `chunk` of `grid` holds a block other than `minecraft:air` and
/// `minecraft:structure_void`.
fn holds_block(grid: &BlockGrid, chunk: &Chunk) -> bool {
    let (x0, y0, z0) = chunk.origin;
    (0..chunk.dims.volume()).any(|i| {
        let (x, y, z) = chunk.dims.position(i).expect("a chunk's index");
        let index = grid
            .dims()
            .index(x0 + x, y0 + y, z0 + z)
            .expect("a chunk lies inside its grid");
        grid.palette()[usize::from(grid.voxels()[index].0)]
            .state
            .builds()
    })
}

/// The rows of the `site` placing `chunks`, each after the row it names: a chunk east of the
/// nearest chunk west of it in its row, else north of the nearest south of it in its column, at
/// the gap that keeps it where it stands, and the one with neither at `at=origin`.
///
/// # Errors
///
/// The chunk at `at=origin` and every other with neither, as indices into `chunks`.
fn layout(chunks: &[Chunk]) -> Result<Vec<Placed>, (usize, Vec<usize>)> {
    let at: HashMap<(u32, u32), usize> = chunks
        .iter()
        .enumerate()
        .map(|(c, chunk)| (chunk.grid_index, c))
        .collect();
    let rows = chunks
        .iter()
        .map(|chunk| chunk.grid_index.1)
        .max()
        .unwrap_or(0);
    let selectors: Vec<OriginSelector> = chunks
        .iter()
        .map(|chunk| {
            let (i, j) = chunk.grid_index;
            if let Some(&west) = (0..i).rev().find_map(|i| at.get(&(i, j))) {
                let prior = &chunks[west];
                let gap = chunk.origin.0 - (prior.origin.0 + prior.dims.x);
                return OriginSelector::EastOf { chunk: west, gap };
            }
            if let Some(&south) = (j + 1..=rows).find_map(|j| at.get(&(i, j))) {
                let prior = &chunks[south];
                let gap = prior.origin.2 - (chunk.origin.2 + chunk.dims.z);
                return OriginSelector::NorthOf { chunk: south, gap };
            }
            OriginSelector::Origin
        })
        .collect();
    let mut order: Vec<usize> = (0..chunks.len()).collect();
    order.sort_by_key(|&c| {
        let (i, j) = chunks[c].grid_index;
        match selectors[c] {
            OriginSelector::EastOf { .. } => (1, j, i),
            _ => (0, i, rows - j),
        }
    });
    let mut roots = order
        .iter()
        .copied()
        .filter(|&c| selectors[c] == OriginSelector::Origin);
    let root = roots
        .next()
        .expect("the westmost chunk, southmost in its column, has no selector");
    let unplaced: Vec<usize> = roots.collect();
    if !unplaced.is_empty() {
        return Err((root, unplaced));
    }
    let mut placed = vec![false; chunks.len()];
    let mut out = Vec::with_capacity(chunks.len());
    while out.len() < chunks.len() {
        for &c in &order {
            let ready = match selectors[c] {
                OriginSelector::Origin => true,
                OriginSelector::EastOf { chunk, .. } | OriginSelector::NorthOf { chunk, .. } => {
                    placed[chunk]
                }
            };
            if ready && !placed[c] {
                placed[c] = true;
                out.push(Placed {
                    chunk: c,
                    selector: selectors[c],
                });
            }
        }
    }
    Ok(out)
}

/// The `site` placing a chunked unit's chunks where they stand.
fn site(out: &mut String, plan: &UnitPlan<'_>) {
    let _ = writeln!(out, "site {}", plan.unit.name);
    for placed in &plan.site {
        let id = &plan.chunks[placed.chunk].name;
        let origin = match placed.selector {
            OriginSelector::Origin => "at=origin".to_owned(),
            OriginSelector::EastOf { chunk, gap } => {
                format!("east_of={} gap={gap}", plan.chunks[chunk].name)
            }
            OriginSelector::NorthOf { chunk, gap } => {
                format!("north_of={} gap={gap}", plan.chunks[chunk].name)
            }
        };
        let _ = writeln!(out, "  place id={id} use={id} theme={CHUNK_THEME} {origin}");
    }
}

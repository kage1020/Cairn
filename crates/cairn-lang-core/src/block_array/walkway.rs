//! Walkways for site `connect` rows: an L between two ports, or the shortest detour round
//! whatever it hits, one block wide at the ports' Y.

use std::collections::{BTreeMap, HashMap};

use crate::ids::WalkwayScopeKey;

use super::{BlockArray, BlockState, Dims, Palette};

/// Output of [`build_walkway_array`].
#[derive(Debug, Clone, PartialEq)]
pub struct WalkwayLayout {
    /// The voxelised walkway.
    pub array: BlockArray,
    /// World position of the array's `(0, 0, 0)` cell.
    pub origin: (i32, i32, i32),
    /// Number of cells skipped because a placement takes them up.
    pub blocked_count: usize,
}

/// Walk a Manhattan L between two world voxels at `from`'s Y, x first, each cell once.
#[must_use]
pub fn l_path(from: (i32, i32, i32), to: (i32, i32, i32)) -> Vec<(i32, i32, i32)> {
    debug_assert!(
        l_path_area(from, to) <= ROUTE_AREA_CAP,
        "l_path called past the cap; callers must ask `l_path_area` first",
    );
    let y = from.1;
    let len = u64::from(from.0.abs_diff(to.0)) + u64::from(from.2.abs_diff(to.2)) + 1;
    let mut voxels: Vec<(i32, i32, i32)> = Vec::with_capacity(usize::try_from(len).unwrap_or(0));
    let (x0, z0) = (from.0, from.2);
    let (x1, z1) = (to.0, to.2);

    let mut x = x0;
    voxels.push((x, y, z0));
    let step_x: i32 = match x1.cmp(&x0) {
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
        std::cmp::Ordering::Less => -1,
    };
    while x != x1 {
        x += step_x;
        voxels.push((x, y, z0));
    }

    // Stepping before pushing skips the corner the x leg laid.
    let mut z = z0;
    let step_z: i32 = match z1.cmp(&z0) {
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
        std::cmp::Ordering::Less => -1,
    };
    while z != z1 {
        z += step_z;
        voxels.push((x1, y, z));
    }
    voxels
}

/// Most cells a walkway's bounding box, or [`route_path`]'s search rectangle, may cover.
pub const ROUTE_AREA_CAP: u64 = 4_000_000;

/// Bounding-box area of the straight L between two ports, saturating at `u64::MAX`.
#[must_use]
pub fn l_path_area(from: (i32, i32, i32), to: (i32, i32, i32)) -> u64 {
    let dx = u128::from(from.0.abs_diff(to.0)) + 1;
    let dz = u128::from(from.2.abs_diff(to.2)) + 1;
    u64::try_from(dx * dz).unwrap_or(u64::MAX)
}

/// Direction of a step onto a cell; a search state holds its [`STEP_DIRS`] index to count turns.
#[derive(Debug, Clone, Copy)]
enum StepDir {
    PosX,
    NegX,
    PosZ,
    NegZ,
}

impl StepDir {
    /// The step that undoes this one.
    const fn reverse(self) -> Self {
        match self {
            Self::PosX => Self::NegX,
            Self::NegX => Self::PosX,
            Self::PosZ => Self::NegZ,
            Self::NegZ => Self::PosZ,
        }
    }

    /// The cell one step from `(x, z)` of `rect`, or `None` past its edge.
    fn step(self, (x, z): (usize, usize), rect: &RectCells) -> Option<(usize, usize)> {
        match self {
            Self::PosX => (x + 1 < rect.width).then_some((x + 1, z)),
            Self::NegX => Some((x.checked_sub(1)?, z)),
            Self::PosZ => (z + 1 < rect.depth).then_some((x, z + 1)),
            Self::NegZ => Some((x, z.checked_sub(1)?)),
        }
    }
}

/// Fixed neighbour expansion order: reordering it changes which equal-cost detour lockfiles pin.
const STEP_DIRS: [StepDir; 4] = [StepDir::PosX, StepDir::NegX, StepDir::PosZ, StepDir::NegZ];

/// The `parent` of a state one step off the port, which no state precedes: past every
/// [`STEP_DIRS`] index.
const FROM_PORT: u8 = u8::MAX;

/// The `best` of a state the search has not reached.
const UNREACHED: (u32, u32) = (u32::MAX, u32::MAX);

/// Most cells along each side of a tile a search lays its states in.
const TILE: usize = 32;

/// Why [`route_path`] found no detour, one variant per remedy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoutePathError {
    /// A port cell is one a placement takes up; the flags say which.
    EndpointBlocked {
        /// `from` is a blocked cell.
        from_blocked: bool,
        /// `to` is a blocked cell.
        to_blocked: bool,
    },
    /// The target is fully enclosed by blocked cells.
    TargetUnreachable,
    /// The search rectangle exceeds [`ROUTE_AREA_CAP`].
    AreaCapExceeded {
        /// Cells the rectangle would cover, saturating at `u64::MAX`.
        area: u64,
        /// The cap it exceeded.
        cap: u64,
        /// The rectangle `area` was measured on, margin included.
        rect: SearchRect,
    },
    /// Inflating the search rectangle stepped past `i32`.
    CoordinateOverflow,
}

/// An inclusive rectangle of cells on one plane, as [`route_path`] searches it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchRect {
    /// Lowest `x` in the rectangle.
    pub min_x: i32,
    /// Highest `x` in the rectangle.
    pub max_x: i32,
    /// Lowest `z` in the rectangle.
    pub min_z: i32,
    /// Highest `z` in the rectangle.
    pub max_z: i32,
}

/// Each plane's taken cells in rows, built once per site and plane.
pub struct TakenIndex {
    planes: HashMap<i32, TakenPlane>,
}

/// The taken cells of one plane.
struct TakenPlane {
    /// Bounds `(min_x, max_x, min_z, max_z)` of the cells.
    bounds: (i32, i32, i32, i32),
    /// Each cell as `(z, x)`, in order, with whether it is shut to every walkway.
    rows: Vec<((i32, i32), bool)>,
}

impl TakenIndex {
    /// Index `cells`, each given once with whether it is shut to every walkway, with a single
    /// linear scan and a sort per plane.
    #[must_use]
    pub fn new(cells: impl IntoIterator<Item = ((i32, i32, i32), bool)>) -> Self {
        let mut planes: HashMap<i32, TakenPlane> = HashMap::new();
        for ((x, y, z), shut) in cells {
            let plane = planes.entry(y).or_insert_with(|| TakenPlane {
                bounds: (x, x, z, z),
                rows: Vec::new(),
            });
            let (min_x, max_x, min_z, max_z) = &mut plane.bounds;
            *min_x = (*min_x).min(x);
            *max_x = (*max_x).max(x);
            *min_z = (*min_z).min(z);
            *max_z = (*max_z).max(z);
            plane.rows.push(((z, x), shut));
        }
        for plane in planes.values_mut() {
            plane.rows.sort_unstable();
        }
        Self { planes }
    }

    fn plane_bounds(&self, y: i32) -> Option<(i32, i32, i32, i32)> {
        self.planes.get(&y).map(|plane| plane.bounds)
    }

    /// The `x` of each taken cell on plane `y` in row `z` from `min_x` to `max_x`, in order, with
    /// whether it is shut to every walkway.
    fn in_row(
        &self,
        y: i32,
        z: i32,
        (min_x, max_x): (i32, i32),
    ) -> impl Iterator<Item = (i32, bool)> + '_ {
        let rows = self.planes.get(&y).map_or(&[][..], |plane| &plane.rows[..]);
        let first = rows.partition_point(|&(cell, _)| cell < (z, min_x));
        rows[first..]
            .iter()
            .take_while(move |&&(cell, _)| cell <= (z, max_x))
            .map(|&((_, x), shut)| (x, shut))
    }
}

/// The search rectangle: the walk plane's taken cells and both endpoints, one cell wider.
///
/// # Errors
///
/// When the inflation leaves `i32`, or the rectangle covers more than [`ROUTE_AREA_CAP`] cells.
fn search_rect(
    from: (i32, i32, i32),
    to: (i32, i32, i32),
    plane_bounds: Option<(i32, i32, i32, i32)>,
) -> Result<RectCells, RoutePathError> {
    let mut min_x = from.0.min(to.0);
    let mut max_x = from.0.max(to.0);
    let mut min_z = from.2.min(to.2);
    let mut max_z = from.2.max(to.2);
    if let Some((taken_min_x, taken_max_x, taken_min_z, taken_max_z)) = plane_bounds {
        min_x = min_x.min(taken_min_x);
        max_x = max_x.max(taken_max_x);
        min_z = min_z.min(taken_min_z);
        max_z = max_z.max(taken_max_z);
    }
    let (Some(min_x), Some(max_x), Some(min_z), Some(max_z)) = (
        min_x.checked_sub(1),
        max_x.checked_add(1),
        min_z.checked_sub(1),
        max_z.checked_add(1),
    ) else {
        return Err(RoutePathError::CoordinateOverflow);
    };
    let span_x = u64::try_from(i64::from(max_x) - i64::from(min_x) + 1)
        .expect("i32 bbox span is non-negative and fits u64");
    let span_z = u64::try_from(i64::from(max_z) - i64::from(min_z) + 1)
        .expect("i32 bbox span is non-negative and fits u64");
    let area = span_x.saturating_mul(span_z);
    let rect = SearchRect {
        min_x,
        max_x,
        min_z,
        max_z,
    };
    if area > ROUTE_AREA_CAP {
        return Err(RoutePathError::AreaCapExceeded {
            area,
            cap: ROUTE_AREA_CAP,
            rect,
        });
    }
    let capped = |span: u64| usize::try_from(span).expect("a span within the cap fits usize");
    Ok(RectCells {
        rect,
        width: capped(span_x),
        depth: capped(span_z),
    })
}

/// The cells of a search rectangle of at most [`ROUTE_AREA_CAP`] cells, each at its `(x, z)`
/// offset from the rectangle's lowest corner and numbered along `x`, then `z`.
struct RectCells {
    rect: SearchRect,
    /// Cells along `x`.
    width: usize,
    /// Cells along `z`.
    depth: usize,
}

impl RectCells {
    /// The offset of the world cell `(x, z)`, which lies in the rectangle.
    fn offset(&self, (x, z): (i32, i32)) -> (usize, usize) {
        debug_assert!(
            (self.rect.min_x..=self.rect.max_x).contains(&x)
                && (self.rect.min_z..=self.rect.max_z).contains(&z),
            "({x}, {z}) lies outside {:?}",
            self.rect,
        );
        let offset =
            |value: i32, min: i32| usize::try_from(value.abs_diff(min)).expect("u32 fits usize");
        (offset(x, self.rect.min_x), offset(z, self.rect.min_z))
    }

    /// The world `(x, z)` of the cell at `offset`, the inverse of [`Self::offset`].
    fn world(&self, (x, z): (usize, usize)) -> (i32, i32) {
        let at = |min: i32, offset: usize| {
            i32::try_from(i64::from(min) + i64::try_from(offset).expect("a capped offset fits i64"))
                .expect("a cell of the rectangle fits i32")
        };
        (at(self.rect.min_x, x), at(self.rect.min_z, z))
    }

    /// The number of the cell at `offset`.
    const fn number(&self, (x, z): (usize, usize)) -> usize {
        z * self.width + x
    }

    /// The offset of cell `number`, the inverse of [`Self::number`].
    const fn numbered(&self, number: usize) -> (usize, usize) {
        (number % self.width, number / self.width)
    }
}

/// Deterministic shortest detour between two voxels at one Y, over no `taken` cell not `open`.
///
/// Ties break on turn count, then `STEP_DIRS` order and queue order, never hash order.
///
/// # Errors
///
/// A [`RoutePathError`] naming why no detour exists.
///
/// # Panics
///
/// When a search invariant breaks, such as a cycle in the parent chain.
pub fn route_path(
    from: (i32, i32, i32),
    to: (i32, i32, i32),
    taken: &TakenIndex,
    open: impl Fn((i32, i32, i32)) -> bool,
) -> Result<Vec<(i32, i32, i32)>, RoutePathError> {
    let y = from.1;
    debug_assert_eq!(
        from.1, to.1,
        "walkway ports must share a Y; the router searches a single plane",
    );
    let from_blocked = !open(from);
    let to_blocked = !open(to);
    if from_blocked || to_blocked {
        return Err(RoutePathError::EndpointBlocked {
            from_blocked,
            to_blocked,
        });
    }
    if from == to {
        return Ok(vec![from]);
    }

    let rect = search_rect(from, to, taken.plane_bounds(y))?;
    // A state is a cell's number times four plus the `STEP_DIRS` index of the step onto it, and
    // costs `(steps, turns)`; every state number and count is under 4 × `ROUTE_AREA_CAP`.
    let state = |number: usize, dir: usize| number * 4 + dir;
    let state_count = rect.width * rect.depth * 4;
    let start = rect.offset((from.0, from.2));
    let goal = rect.offset((to.0, to.2));
    let mut cells = SearchCells::new(rect, taken, open, y);
    // Each step adds one to `steps`, so the states queued at the next step count wait in buckets
    // by turns, each in the order it was queued: the order of a queue on `(steps, turns, order)`.
    let mut queued: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    let queue = |queued: &mut BTreeMap<u32, Vec<u32>>, turns: u32, state: usize| {
        let state = u32::try_from(state).expect("a state of a capped rectangle fits u32");
        queued.entry(turns).or_default().push(state);
    };

    for (dir, step) in STEP_DIRS.into_iter().enumerate() {
        let Some(cell) = step.step(start, &cells.rect) else {
            continue;
        };
        let first = cells.at(cell);
        if !first.open {
            continue;
        }
        // First step off the port costs no turn regardless of heading.
        first.best[dir] = (1, 0);
        queue(&mut queued, 0, state(cells.rect.number(cell), dir));
    }

    let mut goal_state: Option<usize> = None;
    let mut len: u32 = 1;
    'search: while !queued.is_empty() {
        for (turns, states) in std::mem::take(&mut queued) {
            for popped in states {
                let popped = usize::try_from(popped).expect("u32 fits usize");
                let (cell, dir) = (cells.rect.numbered(popped / 4), popped % 4);
                // Stale: a cheaper cost for this state was queued since.
                if cells.at(cell).best[dir] != (len, turns) {
                    continue;
                }
                if cell == goal {
                    goal_state = Some(popped);
                    break 'search;
                }
                for (next_dir, step) in STEP_DIRS.into_iter().enumerate() {
                    let Some(next) = step.step(cell, &cells.rect) else {
                        continue;
                    };
                    let reached = cells.at(next);
                    if !reached.open {
                        continue;
                    }
                    let next_cost = (len + 1, turns + u32::from(next_dir != dir));
                    // Strict `<`: on equality a later candidate would re-parent the state by
                    // queue timing.
                    if next_cost < reached.best[next_dir] {
                        reached.best[next_dir] = next_cost;
                        reached.parent[next_dir] = u8::try_from(dir).expect("a step index fits u8");
                        queue(
                            &mut queued,
                            next_cost.1,
                            state(cells.rect.number(next), next_dir),
                        );
                    }
                }
            }
        }
        len += 1;
    }

    let Some(mut at) = goal_state else {
        return Err(RoutePathError::TargetUnreachable);
    };
    let mut path = vec![(to.0, y, to.2)];
    loop {
        let (cell, dir) = (cells.rect.numbered(at / 4), at % 4);
        let parent = cells.at(cell).parent[dir];
        if parent == FROM_PORT {
            break;
        }
        assert!(
            path.len() <= state_count,
            "walkway route reconstruction exceeded the state count — parent chain has a cycle",
        );
        let prev = STEP_DIRS[dir]
            .reverse()
            .step(cell, &cells.rect)
            .expect("a state's step was taken from a cell of the rectangle");
        let (x, z) = cells.rect.world(prev);
        path.push((x, y, z));
        at = state(cells.rect.number(prev), usize::from(parent));
    }
    path.push(from);
    path.reverse();
    Ok(path)
}

/// What a search knows of one cell of its rectangle.
#[derive(Clone, Copy)]
struct CellSearch {
    /// Whether a strip may cross the cell.
    open: bool,
    /// Per [`STEP_DIRS`] index of the step onto the cell, the cheapest `(steps, turns)` found.
    best: [(u32, u32); 4],
    /// Per [`STEP_DIRS`] index of the step onto the cell, that index of the step before it.
    parent: [u8; 4],
}

/// The [`CellSearch`] of each cell of a search rectangle, in [`TILE`]-wide tiles laid as the
/// search first reaches them, so a search holds memory for what it explores.
struct SearchCells<'a, O: Fn((i32, i32, i32)) -> bool> {
    rect: RectCells,
    /// Tiles along `x`.
    across: usize,
    tiles: Vec<Option<Box<[CellSearch]>>>,
    taken: &'a TakenIndex,
    /// Whether the strip may cross a cell of `taken`.
    open: O,
    y: i32,
}

impl<'a, O: Fn((i32, i32, i32)) -> bool> SearchCells<'a, O> {
    /// No tile of `rect`, on plane `y` with its `taken` cells, laid yet.
    fn new(rect: RectCells, taken: &'a TakenIndex, open: O, y: i32) -> Self {
        let across = rect.width.div_ceil(TILE);
        let tiles = std::iter::repeat_with(|| None)
            .take(across * rect.depth.div_ceil(TILE))
            .collect();
        Self {
            rect,
            across,
            tiles,
            taken,
            open,
            y,
        }
    }

    /// The [`CellSearch`] of the cell at offset `(x, z)`, laying its tile first when the search
    /// has not.
    #[inline]
    fn at(&mut self, (x, z): (usize, usize)) -> &mut CellSearch {
        let (tile_x, tile_z) = (x / TILE, z / TILE);
        let wide = TILE.min(self.rect.width - tile_x * TILE);
        let (rect, taken, open, y) = (&self.rect, self.taken, &self.open, self.y);
        let tile = self.tiles[tile_z * self.across + tile_x]
            .get_or_insert_with(|| lay_tile(rect, taken, open, y, (tile_x, tile_z)));
        &mut tile[(z % TILE) * wide + x % TILE]
    }
}

/// The cells of tile `(tile_x, tile_z)` of `rect` on plane `y`, row by row, none reached yet.
#[cold]
#[inline(never)]
fn lay_tile(
    rect: &RectCells,
    taken: &TakenIndex,
    open: impl Fn((i32, i32, i32)) -> bool,
    y: i32,
    (tile_x, tile_z): (usize, usize),
) -> Box<[CellSearch]> {
    let (x0, z0) = (tile_x * TILE, tile_z * TILE);
    let (wide, deep) = (TILE.min(rect.width - x0), TILE.min(rect.depth - z0));
    let unreached = CellSearch {
        open: true,
        best: [UNREACHED; 4],
        parent: [FROM_PORT; 4],
    };
    let mut tile = vec![unreached; wide * deep].into_boxed_slice();
    let (min_x, _) = rect.world((x0, z0));
    let (max_x, _) = rect.world((x0 + wide - 1, z0));
    for row in 0..deep {
        let (_, z) = rect.world((x0, z0 + row));
        for (x, shut) in taken.in_row(y, z, (min_x, max_x)) {
            let column = usize::try_from(x.abs_diff(min_x)).expect("u32 fits usize");
            tile[row * wide + column].open = !shut && open((x, y, z));
        }
    }
    tile
}

/// Lay `material` along the `open` cells of `voxel_world` in an array over its bounding box, every
/// other cell of which is a structure void.
///
/// # Panics
///
/// When `voxel_world` is empty or its bounding box spans every `i32` on an axis.
#[must_use]
pub fn build_walkway_array(
    voxel_world: &[(i32, i32, i32)],
    material: BlockState,
    open: impl Fn((i32, i32, i32)) -> bool,
    scope_key: &WalkwayScopeKey,
) -> WalkwayLayout {
    let first = voxel_world
        .first()
        .copied()
        .unwrap_or_else(|| panic!("walkway voxel_world is empty for scope `{scope_key}`"));
    let mut min_x = first.0;
    let mut max_x = first.0;
    let mut min_z = first.2;
    let mut max_z = first.2;
    for &(x, _, z) in voxel_world {
        min_x = min_x.min(x);
        max_x = max_x.max(x);
        min_z = min_z.min(z);
        max_z = max_z.max(z);
    }
    let dx = max_x
        .abs_diff(min_x)
        .checked_add(1)
        .unwrap_or_else(|| panic!("walkway `{scope_key}` x span exceeds u32 ({min_x}..={max_x})"));
    let dz = max_z
        .abs_diff(min_z)
        .checked_add(1)
        .unwrap_or_else(|| panic!("walkway `{scope_key}` z span exceeds u32 ({min_z}..={max_z})"));
    let dims = Dims { x: dx, y: 1, z: dz };
    let origin = (min_x, first.1, min_z);

    let mut palette = Palette::new_with_air();
    let mat_idx = palette.intern(material);
    let mut laid = vec![false; dims.volume()];
    let mut blocked_count: usize = 0;
    for &(wx, wy, wz) in voxel_world {
        if !open((wx, wy, wz)) {
            blocked_count += 1;
            continue;
        }
        if let Some(i) = dims.index(wx.abs_diff(min_x), 0, wz.abs_diff(min_z)) {
            laid[i] = true;
        }
    }
    let void_idx = laid
        .contains(&false)
        .then(|| palette.intern(BlockState::bare(BlockState::STRUCTURE_VOID_ID)));
    let voxels = laid
        .into_iter()
        .map(|laid| match (laid, void_idx) {
            (false, Some(void_idx)) => void_idx,
            _ => mat_idx,
        })
        .collect();
    let mut array = BlockArray {
        dims,
        palette,
        voxels,
        block_entities: Vec::new(),
        entities: Vec::new(),
        source_scope: scope_key.as_str().to_owned(),
        at_origin: (0, 0, 0),
        derived: Vec::new(),
    };
    array.canonicalize_palette();
    WalkwayLayout {
        array,
        origin,
        blocked_count,
    }
}

#[cfg(test)]
mod tests;

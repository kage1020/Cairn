//! Sections of one body whose walls and roofs meet enclose one room, closed to the sky and to the
//! ground round it: `spec/compilation` "Overlapping footprints".

use std::fmt::Write as _;

use cairn_lang_core::block_array::{BlockArray, BlockState};

use crate::common::{lowered, only_structure, primaries, state_at};

const THEME: &str = "theme t:\n  \
                     slot floor -> @oak_planks\n  \
                     slot wall  -> @cobblestone\n  \
                     slot roof  -> @spruce_stairs\n  \
                     slot deck  -> @spruce_planks\n\n";

/// Numbers in a fixed order that looks shuffled.
struct Dice(u32);

impl Dice {
    /// A number from `low` to `high`.
    fn roll(&mut self, low: u32, high: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        low + (self.0 >> 16) % (high - low + 1)
    }

    /// One of `choices`.
    fn pick<'a, T>(&mut self, choices: &'a [T]) -> &'a T {
        let last = u32::try_from(choices.len() - 1).expect("a handful of choices");
        &choices[self.roll(0, last) as usize]
    }
}

/// A `level` with a floor, walls that rise to its roof, and that roof.
#[derive(Debug, Clone, Copy)]
struct Tract {
    at: (u32, u32, u32),
    size: (u32, u32),
    height: u32,
    roof: &'static str,
    overhang: u32,
}

const ROOFS: [&str; 7] = [
    "kind=gable",
    "kind=hip",
    "kind=flat",
    "kind=shed slope_to=front",
    "kind=shed slope_to=back",
    "kind=shed slope_to=left",
    "kind=shed slope_to=right",
];

/// The side of the square body every [`Tract`] stands in.
const SIDE: u32 = 14;

impl Tract {
    fn rolled(dice: &mut Dice, bases: &[u32]) -> Self {
        let (w, h) = (dice.roll(3, 9), dice.roll(3, 9));
        Self {
            at: (
                dice.roll(0, SIDE - w),
                *dice.pick(bases),
                dice.roll(0, SIDE - h),
            ),
            size: (w, h),
            height: dice.roll(2, 5),
            roof: dice.pick(&ROOFS),
            overhang: dice.roll(0, 2),
        }
    }

    fn write(self, source: &mut String) {
        let ((x, y, z), (wide, deep)) = (self.at, self.size);
        let slot = if self.roof == "kind=flat" {
            "deck"
        } else {
            "roof"
        };
        let Self {
            height,
            roof,
            overhang,
            ..
        } = self;
        write!(
            source,
            "  level at={x},{y},{z} size={wide}x{deep}\n    floor mat_slot=floor\n    \
             walls mat_slot=wall height={height}\n    \
             roof {roof} mat_slot={slot} overhang={overhang}\n"
        )
        .expect("a string takes every write");
    }

    /// The cells inside its walls, from the low corner of the body, up to the base of each of
    /// `tracts` that stands on it.
    fn room(self, tracts: &[Self]) -> impl Iterator<Item = (u32, u32, u32)> {
        let ((low_x, base, low_z), (wide, deep)) = (self.at, self.size);
        (base + 1..=base + self.height)
            .flat_map(move |y| {
                (low_z + 1..low_z + deep - 1)
                    .flat_map(move |z| (low_x + 1..low_x + wide - 1).map(move |x| (x, y, z)))
            })
            .filter(move |&cell| !tracts.iter().any(|tract| tract.takes(cell, base)))
    }

    /// Whether `cell` lies over its base, it standing on a footprint based on row `under`.
    fn takes(self, (x, y, z): (u32, u32, u32), under: u32) -> bool {
        let ((low_x, base, low_z), (wide, deep)) = (self.at, self.size);
        under < base
            && base < y
            && (low_x..low_x + wide).contains(&x)
            && (low_z..low_z + deep).contains(&z)
    }
}

/// The source of a body of `tracts`.
fn source(tracts: &[Tract]) -> String {
    let mut source = format!("{THEME}struct s size={SIDE}x{SIDE}\n");
    for &tract in tracts {
        tract.write(&mut source);
    }
    source
}

/// The air of `array` at eight points a cell, one cell wider than it on every side.
struct Air {
    extent: [usize; 3],
    open: Vec<bool>,
}

impl Air {
    fn of(array: &BlockArray) -> Self {
        let dims = array.dims;
        let extent = [dims.x, dims.y, dims.z].map(|side| 2 * (side as usize + 2));
        let mut air = Self {
            extent,
            open: vec![true; extent.iter().product()],
        };
        for (index, slot) in array.voxels.iter().enumerate() {
            let state = &array.palette.entries[usize::from(slot.0)];
            let (x, y, z) = dims.position(index).expect("a voxel of the array");
            for point in 0..8 {
                let half = [point & 1, point >> 1 & 1, point >> 2 & 1];
                if fills(state, half) {
                    let at = air.index(half, [x, y, z]);
                    air.open[at] = false;
                }
            }
        }
        air
    }

    /// The point `half` of the array's `cell`.
    fn index(&self, half: [usize; 3], cell: [u32; 3]) -> usize {
        let [x, y, z] = std::array::from_fn(|axis| 2 * (cell[axis] as usize + 1) + half[axis]);
        (y * self.extent[2] + z) * self.extent[0] + x
    }

    /// The points air reaches from the point at `start`.
    fn reached_from(&self, start: usize) -> Vec<bool> {
        let [wide, high, deep] = self.extent;
        let mut reached = vec![false; self.open.len()];
        let mut next = vec![start];
        reached[start] = true;
        while let Some(at) = next.pop() {
            let (x, z, y) = (at % wide, at / wide % deep, at / wide / deep);
            let beside = [
                (x > 0).then(|| at - 1),
                (x + 1 < wide).then(|| at + 1),
                (z > 0).then(|| at - wide),
                (z + 1 < deep).then(|| at + wide),
                (y > 0).then(|| at - wide * deep),
                (y + 1 < high).then(|| at + wide * deep),
            ];
            for at in beside.into_iter().flatten() {
                if self.open[at] && !reached[at] {
                    reached[at] = true;
                    next.push(at);
                }
            }
        }
        reached
    }
}

/// Whether `state` fills the `half` of its cell that is on the high side of each axis marked `1`.
pub(super) fn fills(state: &BlockState, [x, y, z]: [usize; 3]) -> bool {
    let property = |key: &str| state.properties.get(key).map(String::as_str);
    let Some(facing) = property("facing") else {
        return state.builds();
    };
    if y == 0 {
        return true;
    }
    // How far the point is toward the side the stair climbs to, and toward the left of it.
    let (ahead, left) = match facing {
        "north" => (1 - z, 1 - x),
        "south" => (z, x),
        "west" => (1 - x, z),
        _ => (x, 1 - z),
    };
    match property("shape") {
        Some("outer_left") => ahead == 1 && left == 1,
        Some("outer_right") => ahead == 1 && left == 0,
        Some("inner_left") => ahead == 1 || left == 1,
        Some("inner_right") => ahead == 1 || left == 0,
        _ => ahead == 1,
    }
}

/// The shape the game gives the stair at `cell` of `array`: its corner turns with the stair ahead of
/// it or behind it, unless a stair of its own row stands where the corner would reach.
fn shape_beside_neighbours(array: &BlockArray, [x, y, z]: [u32; 3]) -> &'static str {
    const TURNS: [&str; 4] = ["north", "east", "south", "west"];
    let quarter = |x: u32, z: u32| {
        let inside = x < array.dims.x && z < array.dims.z;
        let facing = inside.then(|| state_at(array, x, y, z).properties.get("facing"))??;
        TURNS.iter().position(|turn| turn == facing)
    };
    let beside = |turn: usize| match turn % 4 {
        0 => quarter(x, z.wrapping_sub(1)),
        1 => quarter(x + 1, z),
        2 => quarter(x, z + 1),
        _ => quarter(x.wrapping_sub(1), z),
    };
    let own = quarter(x, z).expect("a stair");
    let corner = |turn: usize, reaches: usize| {
        let turned = beside(turn).filter(|other| (own + other) % 2 == 1)?;
        (beside(turned + reaches) != Some(own)).then_some(turned == (own + 3) % 4)
    };
    match (corner(own, 2), corner(own + 2, 0)) {
        (Some(true), _) => "outer_left",
        (Some(false), _) => "outer_right",
        (None, Some(true)) => "inner_left",
        (None, Some(false)) => "inner_right",
        (None, None) => "straight",
    }
}

/// Assert that every stair of `array` is in the shape the game would turn it to.
fn assert_stairs_stay(array: &BlockArray, source: &str) {
    for (index, slot) in array.voxels.iter().enumerate() {
        let properties = &array.palette.entries[usize::from(slot.0)].properties;
        if properties.contains_key("facing") {
            let cell = array.dims.position(index).expect("a voxel of the array");
            let (x, y, z) = cell;
            let shape = properties.get("shape").map_or("straight", String::as_str);
            let turned = shape_beside_neighbours(array, [x, y, z]);
            assert_eq!(shape, turned, "the stair at {cell:?}:\n{source}");
        }
    }
}

/// Assert that no cell of a room of `tracts` is reached by the air outside, and that each holds air,
/// or a floor.
fn assert_rooms(tracts: &[Tract]) {
    let source = source(tracts);
    let ir = lowered(&source);
    // Walls and roofs another room takes whole.
    let swallowed = |primary: &&str| primary.starts_with("none of th");
    let raised = primaries(&ir.diagnostics);
    assert!(raised.iter().all(swallowed), "{raised:?}\n{source}");
    let array = only_structure(&ir);
    assert_stairs_stay(array, &source);
    let air = Air::of(array);
    let outside = air.reached_from(0);
    let (ring_x, _, ring_z) = array.at_origin;
    for (x, y, z) in tracts.iter().flat_map(|tract| tract.room(tracts)) {
        let cell = [x + ring_x, y, z + ring_z];
        let held = state_at(array, cell[0], y, cell[2]).id.as_str();
        assert!(
            matches!(held, "minecraft:air" | "minecraft:oak_planks"),
            "{held} stands in a room at {x},{y},{z}:\n{source}",
        );
        assert!(
            !outside[air.index([0, 0, 0], cell)],
            "the room at {x},{y},{z} is open to the sky:\n{source}",
        );
    }
}

/// `count` bodies of two to four tracts based on one of `bases`.
fn bodies(seed: u32, count: u32, bases: &[u32]) -> Vec<Vec<Tract>> {
    let mut dice = Dice(seed);
    (0..count)
        .map(|_| {
            let tracts = dice.roll(2, 4);
            (0..tracts)
                .map(|_| Tract::rolled(&mut dice, bases))
                .collect()
        })
        .collect()
}

#[test]
fn rooms_on_the_ground_open_into_one_another_and_nowhere_else() {
    for tracts in bodies(7, 200, &[0]) {
        assert_rooms(&tracts);
    }
}

#[test]
fn rooms_stacked_at_any_height_are_closed() {
    for tracts in bodies(11, 200, &[0, 0, 2, 3, 4, 5, 6]) {
        assert_rooms(&tracts);
    }
}

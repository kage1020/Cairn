//! `spec/redstone` "Place-and-route": where a block that gives power sends it, to the blocks beside
//! it and through the blocks it powers.

use cairn_lang_core::Edition;
use cairn_lang_core::block_array::{
    BlockArray, BlockState, Dims, Face, Faces, TargetRegistry, Wire, spread_wires, wire_toward,
};

/// A cell of a built struct, `(x, y, z)`, its `y = 0` the base plane.
pub(crate) type Cell = (u32, u32, u32);

/// Every face of a cell.
const ALL: [Face; 6] = [
    Face::Down,
    Face::Up,
    Face::North,
    Face::South,
    Face::West,
    Face::East,
];

/// Where a block that gives power sends it, by the faces of its cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Spread {
    /// The blocks beside it that it gives power to.
    pub(crate) gives: Faces,
    /// The blocks among [`Self::gives`] that it powers through, which pass that power to the
    /// blocks beside them.
    pub(crate) through: Faces,
    /// Whether it powers those blocks whole, so that dust beside them reads that power too.
    pub(crate) whole: bool,
}

impl Spread {
    /// Whether it powers the block under it whole.
    pub(crate) const fn powers_under(self) -> bool {
        self.whole && self.through.contains(Face::Down)
    }
}

/// A block that gives power, by what settles where it sends it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Giver {
    /// A block whose own state settles it.
    Settled(Spread),
    /// Redstone dust, which the blocks around it settle; `dot` whether its state is a dot, all four
    /// sides `none`.
    Dust { dot: bool },
}

/// Where the sensor written with `keyword` sends power from its block `state`, or `None` for a
/// keyword that names no sensor.
pub(crate) fn of_sensor(keyword: &str, state: &BlockState) -> Option<Spread> {
    let name = match keyword {
        "pressure_plate" => "stone_pressure_plate",
        "button" => "stone_button",
        "daylight" => "daylight_detector",
        "lever" | "observer" => keyword,
        _ => return None,
    };
    settled(name, state)
}

/// What the block `state` is as a block that gives power at `edition`, or `None` when it gives
/// none.
pub(crate) fn of_block(edition: Edition, state: &BlockState) -> Option<Giver> {
    let name = state.id.strip_prefix("minecraft:")?;
    let name = match (edition, name) {
        (Edition::Bedrock, "unpowered_repeater" | "powered_repeater") => "repeater",
        (Edition::Bedrock, "unpowered_comparator" | "powered_comparator") => "comparator",
        (Edition::Bedrock, "unlit_redstone_torch") => "redstone_torch",
        (Edition::Bedrock, "daylight_detector_inverted") => "daylight_detector",
        _ => name,
    };
    if name == "redstone_wire" {
        let dot = Face::SIDES.iter().all(|side| {
            state
                .properties
                .get(side.as_str())
                .is_none_or(|value| value == "none")
        });
        return Some(Giver::Dust { dot });
    }
    settled(name, state).map(Giver::Settled)
}

/// Where dust at `cell` of `array` sends power at `edition`: to the block under it and into each
/// side the game joins it toward, `registry` saying what the blocks around it are to that rule,
/// though Java keeps a `dot` one a dot while nothing joins it. Where `registry` does not settle
/// what conducts, only into the sides it joins either way.
pub(crate) fn of_dust(
    array: &BlockArray,
    cell: Cell,
    edition: Edition,
    dot: bool,
    registry: Option<&dyn TargetRegistry>,
) -> Spread {
    let block = |(dx, dy, dz): (i32, i32, i32)| {
        let at = (
            cell.0.checked_add_signed(dx)?,
            cell.1.checked_add_signed(dy)?,
            cell.2.checked_add_signed(dz)?,
        );
        state_at(array, at).filter(|state| !state.is_air())
    };
    let near = |step| {
        block(step)
            .and_then(|state| registry?.joins(state))
            .unwrap_or_default()
    };
    let conducts = |state| registry.and_then(|registry| registry.conducts(state));
    let mut unsettled: Vec<&BlockState> = Vec::new();
    for face in Face::SIDES.into_iter().chain([Face::Up]) {
        if let Some(state) = block(face.step())
            && conducts(state).is_none()
            && !unsettled.contains(&state)
        {
            unsettled.push(state);
        }
    }
    // `conducting` holds a bit per unsettled block, set when it is taken to conduct.
    let points = |conducting: u32| {
        let cuts = |step| {
            block(step).is_some_and(|state| {
                match unsettled.iter().position(|&other| other == state) {
                    Some(at) => conducting & (1 << at) != 0,
                    None => conducts(state) == Some(true),
                }
            })
        };
        let joined = Face::SIDES.map(|side| wire_toward(near, cuts, side));
        let lone = joined.iter().all(|&wire| wire == Wire::None);
        let wires = if dot && lone && edition == Edition::Java {
            joined
        } else {
            spread_wires(joined)
        };
        wires.map(|wire| wire != Wire::None)
    };
    let readings: Vec<[bool; 4]> = (0..1 << unsettled.len()).map(points).collect();
    let points: Faces = (Face::SIDES.into_iter().enumerate())
        .filter(|&(side, _)| readings.iter().all(|points| points[side]))
        .map(|(_, side)| side)
        .chain([Face::Down])
        .collect();
    Spread {
        gives: points,
        through: points,
        whole: false,
    }
}

/// Where the block the canonical id `name` spells sends power, in the state `state` writes, or
/// `None` when it gives none or is dust; a `facing` it cannot read sends it nowhere that way.
fn settled(name: &str, state: &BlockState) -> Option<Spread> {
    // An unwritten property holds the block's default value.
    let property = |key: &str, unwritten: &'static str| {
        state.properties.get(key).map_or(unwritten, String::as_str)
    };
    let behind = |unwritten| Face::from_name(property("facing", unwritten)).map(Face::opposite);
    let only = |face: Option<Face>| face.into_iter().collect::<Faces>();
    let around = |through: Option<Face>| Spread {
        gives: Faces::ALL,
        through: only(through),
        whole: true,
    };
    let toward = |face: Option<Face>| Spread {
        gives: only(face),
        through: only(face),
        whole: true,
    };
    Some(
        if name.ends_with("_pressure_plate")
            || matches!(
                name,
                "trapped_chest"
                    | "lectern"
                    | "detector_rail"
                    | "sculk_sensor"
                    | "calibrated_sculk_sensor"
            )
        {
            around(Some(Face::Down))
        } else if name == "lever" || name.ends_with("_button") {
            around(match property("face", "wall") {
                "floor" => Some(Face::Down),
                "ceiling" => Some(Face::Up),
                _ => behind("north"),
            })
        } else if name == "tripwire_hook" {
            around(behind("north"))
        } else if name.ends_with("lightning_rod") {
            around(behind("up"))
        } else if matches!(name, "redstone_block" | "daylight_detector" | "target") {
            around(None)
        } else if name == "observer" {
            toward(behind("south"))
        } else if matches!(name, "redstone_torch" | "redstone_wall_torch") {
            // A torch gives no power to the block it is attached to. Bedrock writes a wall torch
            // as a `redstone_torch` that keeps its `facing`.
            let hung = name == "redstone_wall_torch" || state.properties.contains_key("facing");
            let attached = if hung {
                behind("north").filter(|face| Face::SIDES.contains(face))
            } else {
                Some(Face::Down)
            };
            Spread {
                gives: ALL
                    .into_iter()
                    .filter(|&face| Some(face) != attached)
                    .collect(),
                through: only(Some(Face::Up)),
                whole: true,
            }
        } else if matches!(name, "repeater" | "comparator") {
            // A diode's `facing` is the side its input comes from.
            toward(behind("north"))
        } else {
            return None;
        },
    )
}

/// The cells beside `cell` toward `faces` that lie in `dims`.
pub(crate) fn toward(cell: Cell, faces: Faces, dims: Dims) -> impl Iterator<Item = Cell> {
    ALL.into_iter()
        .filter(move |&face| faces.contains(face))
        .filter_map(move |face| step(cell, face, dims))
}

/// The block at `cell` of `array`, or `None` for air and for a cell left as the world has it.
pub(crate) fn state_at(array: &BlockArray, (x, y, z): Cell) -> Option<&BlockState> {
    let slot = array
        .dims
        .index(x, y, z)
        .and_then(|index| array.voxels.get(index))
        .filter(|slot| slot.0 != 0)?;
    array
        .palette
        .entries
        .get(usize::from(slot.0))
        .filter(|state| !state.is_structure_void())
}

/// The cells beside `cell` that lie in `dims`.
pub(crate) fn beside(cell: Cell, dims: Dims) -> Vec<Cell> {
    toward(cell, Faces::ALL, dims).collect()
}

/// The cell beside `cell` toward `face`, if it lies in `dims`.
pub(crate) fn step(cell: Cell, face: Face, dims: Dims) -> Option<Cell> {
    let (x, y, z) = cell;
    let next = match face {
        Face::Down => (x, y.checked_sub(1)?, z),
        Face::Up => (x, y.checked_add(1)?, z),
        Face::North => (x, y, z.checked_sub(1)?),
        Face::South => (x, y, z.checked_add(1)?),
        Face::West => (x.checked_sub(1)?, y, z),
        Face::East => (x.checked_add(1)?, y, z),
    };
    (next.0 < dims.x && next.1 < dims.y && next.2 < dims.z).then_some(next)
}

#[cfg(test)]
mod tests;

//! `spec/redstone` "Place-and-route": where a block that gives power sends it, to the blocks beside
//! it and through the block it powers.

use std::iter;

use cairn_lang_core::Edition;
use cairn_lang_core::block_array::{BlockArray, BlockState, Dims, Face};

/// A cell of a built struct, `(x, y, z)`.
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
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Reach {
    /// The blocks beside it that it gives power to.
    pub(crate) into: Vec<Face>,
    /// The blocks it powers through, which pass that power to the blocks beside them, each with
    /// whether it powers that block whole.
    pub(crate) through: Vec<(Face, bool)>,
}

impl Reach {
    /// Whether it powers the block under it whole.
    pub(crate) fn powers_under(&self) -> bool {
        self.through.contains(&(Face::Down, true))
    }
}

/// Where the sensor written with `keyword` sends power from its block `state`, or `None` for a
/// keyword that names no sensor.
pub(crate) fn of_sensor(keyword: &str, state: &BlockState) -> Option<Reach> {
    let name = match keyword {
        "pressure_plate" => "stone_pressure_plate",
        "button" => "stone_button",
        "daylight" => "daylight_detector",
        "lever" | "observer" => keyword,
        _ => return None,
    };
    by_name(name, state)
}

/// Where the block `state` sends power at `edition`, or `None` when it gives none.
pub(crate) fn of_block(edition: Edition, state: &BlockState) -> Option<Reach> {
    let name = state.id.strip_prefix("minecraft:")?;
    let name = match (edition, name) {
        (Edition::Bedrock, "unpowered_repeater" | "powered_repeater") => "repeater",
        (Edition::Bedrock, "unpowered_comparator" | "powered_comparator") => "comparator",
        (Edition::Bedrock, "unlit_redstone_torch") => "redstone_torch",
        (Edition::Bedrock, "daylight_detector_inverted") => "daylight_detector",
        _ => name,
    };
    by_name(name, state)
}

/// Where the block the canonical id `name` spells sends power, in the state `state` writes.
fn by_name(name: &str, state: &BlockState) -> Option<Reach> {
    // An unwritten property is the game's default state, which the writers fill in.
    let property = |key: &str, unwritten: &'static str| {
        state.properties.get(key).map_or(unwritten, String::as_str)
    };
    let behind = |unwritten| Face::from_name(property("facing", unwritten)).map(Face::opposite);
    let whole = |face: Option<Face>| face.map(|face| (face, true)).into_iter().collect();
    let reach = if name.ends_with("_pressure_plate")
        || matches!(
            name,
            "trapped_chest"
                | "lectern"
                | "detector_rail"
                | "sculk_sensor"
                | "calibrated_sculk_sensor"
        ) {
        Reach {
            into: ALL.to_vec(),
            through: vec![(Face::Down, true)],
        }
    } else if name == "lever" || name.ends_with("_button") {
        let hangs_on = match property("face", "wall") {
            "floor" => Some(Face::Down),
            "ceiling" => Some(Face::Up),
            _ => behind("north"),
        };
        Reach {
            into: ALL.to_vec(),
            through: whole(hangs_on),
        }
    } else if name == "tripwire_hook" || name.ends_with("lightning_rod") {
        let unwritten = if name == "tripwire_hook" {
            "north"
        } else {
            "up"
        };
        Reach {
            into: ALL.to_vec(),
            through: whole(behind(unwritten)),
        }
    } else if matches!(name, "redstone_block" | "daylight_detector" | "target") {
        Reach {
            into: ALL.to_vec(),
            through: Vec::new(),
        }
    } else if name == "observer" {
        let back = behind("south");
        Reach {
            into: back.into_iter().collect(),
            through: whole(back),
        }
    } else if matches!(name, "redstone_torch" | "redstone_wall_torch") {
        Reach {
            into: ALL.to_vec(),
            through: vec![(Face::Up, true)],
        }
    } else if matches!(name, "repeater" | "comparator") {
        // A diode's `facing` is the side its input comes from.
        let front = behind("north");
        Reach {
            into: front.into_iter().collect(),
            through: whole(front),
        }
    } else if name == "redstone_wire" {
        let points: Vec<Face> = iter::once(Face::Down)
            .chain(
                Face::SIDES
                    .into_iter()
                    .filter(|side| matches!(property(side.as_str(), "none"), "side" | "up")),
            )
            .collect();
        Reach {
            through: points.iter().map(|&face| (face, false)).collect(),
            into: points,
        }
    } else {
        return None;
    };
    Some(reach)
}

/// The block at `cell` of `array`, or `None` for air.
pub(crate) fn state_at(array: &BlockArray, (x, y, z): Cell) -> Option<&BlockState> {
    let slot = array
        .dims
        .index(x, y, z)
        .and_then(|index| array.voxels.get(index))
        .filter(|slot| slot.0 != 0)?;
    array.palette.entries.get(usize::from(slot.0))
}

/// The cells beside `cell` that lie in `dims`.
pub(crate) fn beside(cell: Cell, dims: Dims) -> Vec<Cell> {
    ALL.into_iter()
        .filter_map(|face| step(cell, face, dims))
        .collect()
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

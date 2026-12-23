//! The blocks that power moves and the blocks that give power, by their canonical tokens' ids and
//! the ids Bedrock writes in their place, and the floor-row blocks that power the block under them
//! whole, by their ids and states (`spec/redstone` "Place-and-route").

use cairn_lang_core::Edition;
use cairn_lang_core::block_array::BlockState;

/// What power does with a block of the floor row or the row over it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Powered {
    /// Power moves it.
    Moves,
    /// It gives power.
    Gives,
    /// It gives power, and power moves it.
    Both,
}

/// What power does with the block `id` at `edition`, or `None` when power does not move it and it
/// gives none.
pub(super) fn powered(edition: Edition, id: &str) -> Option<Powered> {
    let name = id.strip_prefix("minecraft:")?;
    canonical(name).or_else(|| match edition {
        Edition::Java => None,
        Edition::Bedrock => bedrock(name),
    })
}

/// What power does with the block the canonical token `name` spells.
fn canonical(name: &str) -> Option<Powered> {
    if name.ends_with("_door")
        || name.ends_with("_trapdoor")
        || name.ends_with("_fence_gate")
        || name.ends_with("copper_bulb")
        || matches!(
            name,
            "note_block"
                | "redstone_lamp"
                | "piston"
                | "sticky_piston"
                | "dispenser"
                | "dropper"
                | "hopper"
                | "crafter"
                | "powered_rail"
                | "activator_rail"
                | "tnt"
                | "bell"
                | "command_block"
                | "chain_command_block"
                | "repeating_command_block"
                | "big_dripleaf"
                | "dragon_head"
                | "dragon_wall_head"
                | "piglin_head"
                | "piglin_wall_head"
        )
    {
        Some(Powered::Moves)
    } else if name.ends_with("_button")
        || name.ends_with("_pressure_plate")
        || name.ends_with("lightning_rod")
        || matches!(
            name,
            "redstone_block"
                | "lever"
                | "tripwire_hook"
                | "trapped_chest"
                | "daylight_detector"
                | "observer"
                | "target"
                | "lectern"
                | "detector_rail"
                | "sculk_sensor"
                | "calibrated_sculk_sensor"
        )
    {
        Some(Powered::Gives)
    } else if matches!(
        name,
        "redstone_wire" | "repeater" | "comparator" | "redstone_torch" | "redstone_wall_torch"
    ) {
        Some(Powered::Both)
    } else {
        None
    }
}

/// What power does with a block Bedrock writes under an id no canonical token spells.
fn bedrock(name: &str) -> Option<Powered> {
    match name {
        "noteblock" | "trapdoor" | "fence_gate" | "golden_rail" | "lit_redstone_lamp"
        | "underwater_tnt" => Some(Powered::Moves),
        "daylight_detector_inverted" => Some(Powered::Gives),
        "unpowered_repeater"
        | "powered_repeater"
        | "unpowered_comparator"
        | "powered_comparator"
        | "unlit_redstone_torch" => Some(Powered::Both),
        _ => None,
    }
}

/// Whether the block `state` of the floor row powers the block under it whole, matching the ids
/// either edition spells it with.
pub(super) fn powers_under(state: &BlockState) -> bool {
    let Some(name) = state.id.strip_prefix("minecraft:") else {
        return false;
    };
    // An unwritten property holds the block's default value.
    let property = |key: &str, unwritten: &'static str| {
        state.properties.get(key).map_or(unwritten, String::as_str)
    };
    if name == "lever" || name.ends_with("_button") {
        property("face", "wall") == "floor"
    } else if name == "observer" {
        property("facing", "south") == "up"
    } else if name.ends_with("lightning_rod") {
        property("facing", "up") == "up"
    } else {
        name.ends_with("_pressure_plate")
            || matches!(
                name,
                "trapped_chest"
                    | "lectern"
                    | "detector_rail"
                    | "sculk_sensor"
                    | "calibrated_sculk_sensor"
            )
    }
}

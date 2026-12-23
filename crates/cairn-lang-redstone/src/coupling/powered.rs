//! The blocks that power moves, by their canonical tokens' ids and the ids Bedrock writes in their
//! place (`spec/redstone` "Place-and-route").

use cairn_lang_core::Edition;

/// Whether power moves the block `id` at `edition`.
pub(super) fn moves(edition: Edition, id: &str) -> bool {
    let Some(name) = id.strip_prefix("minecraft:") else {
        return false;
    };
    canonical(name) || (edition == Edition::Bedrock && bedrock(name))
}

/// Whether power moves the block the canonical token `name` spells.
fn canonical(name: &str) -> bool {
    name.ends_with("_door")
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
                | "redstone_wire"
                | "repeater"
                | "comparator"
                | "redstone_torch"
                | "redstone_wall_torch"
        )
}

/// Whether power moves a block Bedrock writes under an id no canonical token spells.
fn bedrock(name: &str) -> bool {
    matches!(
        name,
        "noteblock"
            | "trapdoor"
            | "fence_gate"
            | "golden_rail"
            | "lit_redstone_lamp"
            | "underwater_tnt"
            | "unpowered_repeater"
            | "powered_repeater"
            | "unpowered_comparator"
            | "powered_comparator"
            | "unlit_redstone_torch"
    )
}

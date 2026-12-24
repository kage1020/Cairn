//! Retired spellings: ids releases older than any target used and no version of either edition
//! declares, such as `grass`, each with the ids the blocks it named go by since
//! (`spec/versioning-editions` "Which registry an unknown ID is unknown to"). They only answer a
//! refused id, so no pack carries them and no hash covers them.

use crate::block_id::namespaced;

/// Each family a spelling of [`RETIRED`] names in braces, standing for its members one by one.
const FAMILIES: [(&str, &[&str]); 3] = [
    (
        "{color}",
        &[
            "white",
            "orange",
            "magenta",
            "light_blue",
            "yellow",
            "lime",
            "pink",
            "gray",
            "light_gray",
            "cyan",
            "purple",
            "blue",
            "brown",
            "green",
            "red",
            "black",
        ],
    ),
    (
        "{wood}",
        &["oak", "spruce", "birch", "jungle", "acacia", "dark_oak"],
    ),
    ("{coral}", &["tube", "brain", "bubble", "fire", "horn"]),
];

/// Each retired id with the ids of the blocks it named, in either edition's spelling, all of the
/// `minecraft` namespace.
const RETIRED: [(&str, &[&str]); 44] = [
    ("carpet", &["{color}_carpet"]),
    ("concrete", &["{color}_concrete"]),
    ("concretePowder", &["{color}_concrete_powder"]),
    ("concrete_powder", &["{color}_concrete_powder"]),
    ("coral", &["{coral}_coral", "dead_{coral}_coral"]),
    (
        "coral_block",
        &["{coral}_coral_block", "dead_{coral}_coral_block"],
    ),
    ("coral_fan", &["{coral}_coral_fan"]),
    ("coral_fan_dead", &["dead_{coral}_coral_fan"]),
    (
        "double_plant",
        &[
            "sunflower",
            "lilac",
            "tall_grass",
            "large_fern",
            "rose_bush",
            "peony",
        ],
    ),
    (
        "double_stone_slab",
        &[
            "double_stone_block_slab",
            "smooth_stone_double_slab",
            "sandstone_double_slab",
            "petrified_oak_double_slab",
            "cobblestone_double_slab",
            "brick_double_slab",
            "stone_brick_double_slab",
            "quartz_double_slab",
            "nether_brick_double_slab",
        ],
    ),
    (
        "double_stone_slab2",
        &[
            "double_stone_block_slab2",
            "red_sandstone_double_slab",
            "purpur_double_slab",
            "prismarine_double_slab",
            "dark_prismarine_double_slab",
            "prismarine_brick_double_slab",
            "mossy_cobblestone_double_slab",
            "smooth_sandstone_double_slab",
            "red_nether_brick_double_slab",
        ],
    ),
    (
        "double_stone_slab3",
        &[
            "double_stone_block_slab3",
            "end_stone_brick_double_slab",
            "smooth_red_sandstone_double_slab",
            "polished_andesite_double_slab",
            "andesite_double_slab",
            "diorite_double_slab",
            "polished_diorite_double_slab",
            "granite_double_slab",
            "polished_granite_double_slab",
        ],
    ),
    (
        "double_stone_slab4",
        &[
            "double_stone_block_slab4",
            "mossy_stone_brick_double_slab",
            "smooth_quartz_double_slab",
            "normal_stone_double_slab",
            "cut_sandstone_double_slab",
            "cut_red_sandstone_double_slab",
        ],
    ),
    ("double_wooden_slab", &["{wood}_double_slab"]),
    ("fence", &["{wood}_fence"]),
    ("grass", &["grass_block", "short_grass"]),
    ("hard_stained_glass", &["hard_{color}_stained_glass"]),
    (
        "hard_stained_glass_pane",
        &["hard_{color}_stained_glass_pane"],
    ),
    ("invisibleBedrock", &["invisible_bedrock"]),
    (
        "leaves",
        &[
            "oak_leaves",
            "spruce_leaves",
            "birch_leaves",
            "jungle_leaves",
        ],
    ),
    ("leaves2", &["acacia_leaves", "dark_oak_leaves"]),
    (
        "log",
        &[
            "oak_log",
            "spruce_log",
            "birch_log",
            "jungle_log",
            "oak_wood",
            "spruce_wood",
            "birch_wood",
            "jungle_wood",
        ],
    ),
    (
        "log2",
        &["acacia_log", "dark_oak_log", "acacia_wood", "dark_oak_wood"],
    ),
    ("movingBlock", &["moving_piston", "moving_block"]),
    (
        "pistonArmCollision",
        &["piston_head", "piston_arm_collision"],
    ),
    ("piston_extension", &["moving_piston", "moving_block"]),
    ("planks", &["{wood}_planks"]),
    (
        "red_flower",
        &[
            "poppy",
            "blue_orchid",
            "allium",
            "azure_bluet",
            "red_tulip",
            "orange_tulip",
            "white_tulip",
            "pink_tulip",
            "oxeye_daisy",
            "cornflower",
            "lily_of_the_valley",
        ],
    ),
    ("sapling", &["{wood}_sapling"]),
    ("seaLantern", &["sea_lantern"]),
    ("sign", &["oak_sign", "standing_sign"]),
    ("stained_glass", &["{color}_stained_glass"]),
    ("stained_glass_pane", &["{color}_stained_glass_pane"]),
    ("stained_hardened_clay", &["{color}_terracotta"]),
    (
        "stickyPistonArmCollision",
        &["piston_head", "sticky_piston_arm_collision"],
    ),
    (
        "stone_block_slab",
        &[
            "smooth_stone_slab",
            "sandstone_slab",
            "petrified_oak_slab",
            "cobblestone_slab",
            "brick_slab",
            "stone_brick_slab",
            "quartz_slab",
            "nether_brick_slab",
        ],
    ),
    (
        "stone_slab2",
        &[
            "stone_block_slab2",
            "red_sandstone_slab",
            "purpur_slab",
            "prismarine_slab",
            "dark_prismarine_slab",
            "prismarine_brick_slab",
            "mossy_cobblestone_slab",
            "smooth_sandstone_slab",
            "red_nether_brick_slab",
        ],
    ),
    (
        "stone_slab3",
        &[
            "stone_block_slab3",
            "end_stone_brick_slab",
            "smooth_red_sandstone_slab",
            "polished_andesite_slab",
            "andesite_slab",
            "diorite_slab",
            "polished_diorite_slab",
            "granite_slab",
            "polished_granite_slab",
        ],
    ),
    (
        "stone_slab4",
        &[
            "stone_block_slab4",
            "mossy_stone_brick_slab",
            "smooth_quartz_slab",
            "stone_slab",
            "normal_stone_slab",
            "cut_sandstone_slab",
            "cut_red_sandstone_slab",
        ],
    ),
    ("tallgrass", &["short_grass", "fern", "dead_bush"]),
    ("tripWire", &["tripwire", "trip_wire"]),
    ("wood", &["{wood}_wood", "stripped_{wood}_wood"]),
    ("wooden_slab", &["{wood}_slab"]),
    ("wool", &["{color}_wool"]),
];

/// The ids of the blocks `id` named, in the table's order; `None` when `id` is not retired.
pub(crate) fn retired_spellings(id: &str) -> Option<Vec<String>> {
    let path = id.strip_prefix("minecraft:")?;
    let (_, spellings) = RETIRED.iter().find(|(retired, _)| *retired == path)?;
    Some(
        spellings
            .iter()
            .flat_map(|spelling| members(spelling))
            .collect(),
    )
}

/// The ids `spelling` stands for: one for each member of the family it names, or itself.
fn members(spelling: &str) -> Vec<String> {
    match FAMILIES
        .iter()
        .find(|(family, _)| spelling.contains(family))
    {
        Some((family, members)) => members
            .iter()
            .map(|member| namespaced("minecraft", &spelling.replace(family, member)))
            .collect(),
        None => vec![namespaced("minecraft", spelling)],
    }
}

#[cfg(test)]
mod tests;

//! How many of the scopes a source asks for a lowering built.

use cairn_lang_core::block_array::BlockArrayIr;

/// How many structures hold at least one block other than `minecraft:air` and a structure void.
#[must_use]
pub fn built_scopes(block_ir: &BlockArrayIr) -> usize {
    block_ir
        .structures
        .values()
        .filter(|array| array.holds_block())
        .count()
}

//! The volumes the readers return, built directly: what their constructors refuse.

use cairn_lang_core::block_array::{BlockState, Dims, PaletteIndex};
use cairn_lang_formats::bedrock_structure::{BedrockBlock, BedrockVolume};
use cairn_lang_formats::volume::{BlockVolume, StoredBlockEntity};
use cairn_lang_nbt::tag::Compound;

fn chest_at(pos: (u32, u32, u32)) -> StoredBlockEntity {
    StoredBlockEntity {
        pos,
        id: "minecraft:chest".to_owned(),
        data: Compound::new(),
    }
}

/// The refusals of a block entity at `pos` past a `dims` box, by [`BlockVolume::new`] and then
/// [`BedrockVolume::new`].
fn refused(dims: Dims, pos: (u32, u32, u32)) -> [String; 2] {
    let java = BlockVolume::new(
        dims,
        vec![BlockState::air()],
        vec![PaletteIndex(0); dims.volume()],
        vec![chest_at(pos)],
    )
    .expect_err("a block entity outside the box");
    let bedrock = BedrockVolume::new(
        dims,
        vec![BedrockBlock {
            name: "minecraft:air".to_owned(),
            states: Compound::new(),
            version: None,
        }],
        vec![Some(PaletteIndex(0)); dims.volume()],
        vec![None; dims.volume()],
        vec![chest_at(pos)],
    )
    .expect_err("a block entity outside the box");
    [java.to_string(), bedrock.to_string()]
}

#[test]
fn a_block_entity_outside_the_box_is_refused_naming_the_cells_there_are() {
    let cases = [
        (
            Dims { x: 1, y: 1, z: 1 },
            (5, 0, 0),
            "block entity 0 sits at (5, 0, 0), outside the 1x1x1 box; the box's cells run from \
             (0, 0, 0) to (0, 0, 0). Fix: move it onto one of those cells, or widen the box to hold \
             it",
        ),
        (
            Dims { x: 3, y: 2, z: 4 },
            (1, 2, 1),
            "block entity 0 sits at (1, 2, 1), outside the 3x2x4 box; the box's cells run from \
             (0, 0, 0) to (2, 1, 3). Fix: move it onto one of those cells, or widen the box to hold \
             it",
        ),
        (
            Dims { x: 0, y: 1, z: 1 },
            (0, 0, 0),
            "block entity 0 sits at (0, 0, 0), outside the 0x1x1 box; the box holds no cell. Fix: \
             widen the box to hold it",
        ),
    ];
    for (dims, pos, message) in cases {
        assert_eq!(refused(dims, pos), [message, message], "{dims:?}");
    }
}

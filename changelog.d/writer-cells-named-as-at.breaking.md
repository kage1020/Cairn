- *(core, formats)* `BlockArray` gains `at_origin`, the array cell `at=0,0,0` names, which a
  hand-built array sets, and `BlockArray::at_cell` names a cell as the new `AtCell`. The writer
  errors that name a cell carry it as `at: AtCell` in place of `pos: (u32, u32, u32)`:
  `JavaStructureError::{UnencodableSignText, UnencodableEntity, MalformedNbt}`,
  `BedrockStructureError::{UnmappedBlockEntity, UnencodableSignText, UnmappedEntity,
  UnspelledPainting, FrameCellTaken, FrameOutsideGrid, UnmappedEnchantment, UnencodableEntity,
  MalformedNbt}` and `SchemError::BlockEntityWithoutId`.

- *(core, formats)* `BlockArray` gains `at_origin`, the array cell `at=0,0,0` names, which a
  hand-built array sets, and `BlockArray::at_cell` names a cell as the new `AtCell`. The errors
  that name a cell carry it as `at: AtCell` in place of `at` or `pos: (u32, u32, u32)`:
  `AttachError::{OutOfBounds, Overlap, PositionedField}`,
  `JavaStructureError::{UnencodableSignText, UnencodableEntity, MalformedNbt}`,
  `BedrockStructureError::{UnmappedBlockEntity, UnencodableSignText, UnmappedEntity,
  UnspelledPainting, FrameCellTaken, UnmappedEnchantment, UnencodableEntity, MalformedNbt}` and
  `SchemError::BlockEntityWithoutId`.

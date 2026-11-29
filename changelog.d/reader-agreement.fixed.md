- *(formats)* The `.nbt` and `.litematic` readers kept a palette id without a namespace as stored,
  so `cairn import` refused a file whose palette spells `stone` as an id no `mat=` can spell, with
  a fix that could not help. The game loads that block as `minecraft:stone`, and the `.schem`
  reader already read it so. Every Java reader now reads such an id in `minecraft`, and the spec
  states the rule once for all three.
- *(formats)* The `.litematic` reader accepted two `TileEntities` entries at one voxel, and the
  `.mcstructure` reader kept one of two `block_position_data` entries stored under one key, where
  the `.nbt` and `.schem` readers refuse a second block entity at a voxel. Both now refuse it by
  its path, with the new `LitematicReadError::DuplicatePosition` and
  `McStructureReadError::StoredTwice`, so an import no longer counts a block entity the game would
  not load. NBT a `block_position_data` entry holds past what a reader holds of one file is now
  refused by that entry's path.

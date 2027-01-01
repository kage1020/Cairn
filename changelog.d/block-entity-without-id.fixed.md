- *(formats)* `cairn import`, `cairn diff-blocks` and the editor's diff-blocks command read a block
  entity of a `.nbt`, `.litematic` or `.mcstructure` that stores no string `id`, such as the one
  `raw_block … nbt={Items:[]}` writes, as named by the block at its cell, and the import counts it
  under that block's id where it reports block entity data lost. They refused such a file before,
  so none could read a file `cairn compile` had just written from a source the spec accepts.
  `StoredBlockEntity::id` holds that block's id for such an entry, and a non-string `id` stays in
  its `data`.

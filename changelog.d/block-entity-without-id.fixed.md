- *(formats)* `cairn import` and `cairn diff-blocks` read a block entity of a `.nbt`, `.litematic`
  or `.mcstructure` that stores no string `id`, such as the one `raw_block … nbt={Items:[]}` writes,
  as the block at its cell, and count it under that block's id where the import reports block
  entity data lost. They refused such a file before, so neither could read a file
  `cairn compile` had just written from a source the spec accepts.

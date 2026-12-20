- *(formats)* At bedrock 1.21.0, `@floor.stone.smooth`, `@wall.stone.smooth` and `@column.default`
  wrote a `minecraft:stonebrick` palette entry with no `stone_brick_type`, which that version's
  block table gives the block, and `cairn import` of Cairn's own file reported the 219 cells
  `examples/control-room.crn` builds of it as a loss. The built-in Bedrock pack now names
  `minecraft:stone_bricks` for them at every version, and the state map writes it as
  `stonebrick[stone_brick_type=default]`, the entry `@stone_bricks` writes there.
- *(core)* An abstract or catalog token whose block the pinned version does not declare resolves
  as a canonical token's block does, through the version's aliases and then its state map, so a
  registry pack need not carry an `overrides` entry for a version that predates the block.
- *(lsp)* Hover on an abstract token names the versions that declare its block when not all do,
  as it does for a canonical token.

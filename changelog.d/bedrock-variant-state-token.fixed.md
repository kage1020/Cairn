- *(core,formats)* A Bedrock state literal naming the pinned version's own state for a block, such
  as `stonebrick[stone_brick_type=mossy]` or `sand[sand_type=red]` at bedrock 1.21.0, was told the
  block "takes no state", and the only fix it offered, removing the key, built plain stone bricks
  or sand with no further finding. The `E_STATE_DOMAIN` now says the key is the target's own name
  for a state of the block, while a state literal names the block's canonical states. Where the
  pair says which block it is, the fix names the canonical token the target writes as that pair,
  `@mossy_stone_bricks` or `@red_sand`, to bind through a theme slot on a raw block or to write in
  place of a token; several such pairs name only the blocks that carry them all, and a byte state
  reads `1` and `0` as `true` and `false`. A pair the block is written with anyway, or one that says
  how it stands, such as a button's `facing_direction`, is still removed, and a value the target
  does not give the key is answered with the nearest one it does. The `E_UNKNOWN_ID` of a raw
  `minecraft:mossy_stone_bricks` there names the same token, and no longer offers the alias
  `stonebrick` or the nearest ID, either of which builds another block.

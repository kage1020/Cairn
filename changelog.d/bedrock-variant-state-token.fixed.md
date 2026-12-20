- *(core)* A raw Bedrock variant state such as `stonebrick[stone_brick_type=mossy]` or
  `sand[sand_type=red]` at bedrock 1.21.0 was told the block "takes no state", and the only fix
  it offered, removing the key, built plain stone bricks or sand with no further finding. The
  `E_STATE_DOMAIN` now says the key is the target's own name for a state of the block, while a
  state literal names the block's canonical states, and in place of removing it names the
  canonical token the target writes as that state, `@mossy_stone_bricks` or `@red_sand`, to bind
  through a theme slot. The `E_UNKNOWN_ID` of a raw `minecraft:mossy_stone_bricks` there names the
  same token.

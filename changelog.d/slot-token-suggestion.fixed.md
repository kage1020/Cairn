- *(core)* `E_UNKNOWN_SLOT_TARGET` offers a word as a token only when the built-in packs name it, as
  written or in lower case, so `Oak_Planks` is answered with `@oak_planks` instead of
  `@Oak_Planks`, which names no block. A Bedrock id is answered with the token of the block it
  names, `acacia_standing_sign` with `@acacia_sign` and `lit_furnace` with `@furnace[lit=true]`, and
  a Bedrock-only block with itself, `border_block` with `@border_block`. Past the member forms, only
  an abstract token is offered by distance: a word such as `grass` is no longer answered with a
  different block, `@glass`, that would build without a finding.
- *(core)* A slot row binding a block id offers the token each edition reads it as: its path where
  the Java pack has that block with the literal's states, else the block Bedrock writes as it, with
  the states that block pins, so `minecraft:darkoak_standing_sign` is answered with `@dark_oak_sign`
  and `minecraft:daylight_detector_inverted` with `@daylight_detector[inverted=true]`. An id the two
  editions read as different blocks names both, as `minecraft:snow` names `@snow` and
  `@snow_block`, and `minecraft:stone[stone_type=granite]` gets the general repair, not
  `@stone[stone_type=granite]`.

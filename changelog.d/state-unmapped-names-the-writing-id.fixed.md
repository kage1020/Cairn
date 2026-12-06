- *(formats)* On Bedrock, `raw_block mat=minecraft:redstone_torch[facing=north,lit=false]` is
  refused with an `E_STATE_UNMAPPED` that names the id writing those states, ``its state map there
  writes `minecraft:redstone_wall_torch` with these states as `minecraft:unlit_redstone_torch` ``,
  instead of claiming that every other target's map holds `lit=false`: each of them refused the
  line alike. A refusal names another version only where that version's map has a form for the
  whole state.

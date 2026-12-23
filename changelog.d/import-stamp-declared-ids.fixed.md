- *(formats)* A `.mcstructure` saved at a block version several shipped targets share is stamped
  with one that declares every block the file places, or, when none does, one that declares the
  most. Before, a file whose only block the later release declares was in a state no state map
  spells, such as `minecraft:lime_wool_double_slab` with `minecraft:vertical_half=top` at block
  version 1.21.60.33, tied on the blocks each state map spells and was stamped bedrock 1.21.60, a
  release that does not declare that block. `cairn import` and `cairn diff-blocks` then refused it
  with an `E_UNKNOWN_ID` and told the user to save the file in that release. It is now stamped
  bedrock 1.26.60, which builds it, and the block is written by its id alone with a
  `W_SEMANTIC_LOSS`.

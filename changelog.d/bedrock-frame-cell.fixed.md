- *(core)* A Bedrock build refuses an `item_frame` hung in a cell a member has built a block in,
  or another frame an earlier line hangs in, with the new `E_FRAME_CELL_TAKEN` at the frame's line
  and a note at the line that built the block or hung the first frame, and leaves the frame out.
  `cairn check --edition bedrock`, a language server pinned to Bedrock and `cairn info` refuse
  what `cairn compile` refuses.

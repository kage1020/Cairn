- *(formats)* On Bedrock, a block spelled by its Bedrock id is read as the canonical states its
  palette entry reads as, each state it leaves out filled in, by every constraint check (`spec/lint`
  "Constraint checks"), by the connection rules and by a water `fill`. A floor bound to
  `@oak_double_slab` holds a door and a lever as one bound to `@oak_slab[type=double]` does, with no
  `W_UNSUPPORTED_BLOCK` or `W_NO_ATTACHMENT_FACE`, keeps water in and entities out as a full block
  does, joins a fence beside it, and is not waterlogged by a water `fill`. Bedrock's
  `flowing_water` and `flowing_lava` are read at each `level` they may hold, so they pass no
  redstone power, as `water` and `lava` do.

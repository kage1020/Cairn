- *(redstone)* An actuator at `y=1` over a floor block that power moves, such as a `@note_block`
  or `@redstone_lamp` a `fill` lays, or over one a Tier 0 part or raw member lays, is refused with
  `E_ROUTE_UNREACHABLE_COMPONENT`, as one beside such a block already was, instead of being placed
  with a riser that also drove that block. When what stands beside that block is refused too, one
  finding names both, and its fix covers both.

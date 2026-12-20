- *(core)* A walkway's file leaves each cell of its box that its strip does not lay as a structure
  void, so placing it no longer writes air over the buildings and strips its box covers, as round a
  detour or where a `W_WALKWAY_BLOCKED` fallback skips a cell.
- *(core)* A scope that lowers to air and structure voids alone does not build, as one of air alone
  does not: a struct of `raw_block mat=minecraft:structure_void` alone is reported lost under
  `E_PARTIAL_BUILD`, and `cairn import` leaves a region or chunk of those alone out of the source it
  writes and reports it lost, so that source compiles.
- *(formats)* A `.nbt` leaves a `minecraft:structure_void` cell out of `blocks` and out of its
  palette, and a `.mcstructure` writes `-1` there, as the game's structure blocks save one. A `.nbt`
  lists the cell, with the void in its palette, only where a `raw_block`'s `nbt=` gives it a block
  entity, so the compound is written as given.

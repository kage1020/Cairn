- *(core)* A walkway's file leaves each cell of its box that its strip does not lay as a structure
  void, so placing it no longer writes air over the buildings and strips its box covers, as round a
  detour or where a `W_WALKWAY_BLOCKED` fallback skips a cell.
- *(formats)* A `.nbt` leaves a `minecraft:structure_void` cell out of `blocks` and out of its
  palette, and a `.mcstructure` writes `-1` there, as the game's structure blocks save one.

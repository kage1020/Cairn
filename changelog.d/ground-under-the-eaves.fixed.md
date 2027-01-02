- *(core)* The ring a roof's `overhang=` adds is left as the world has it on the floor's row, where no
  member builds in it, and was written as air. A house whose floor is level with the ground no longer
  digs a one-block trench round itself, and no longer clears the walkway that leads to its door. Nor
  does placing a rebuilt house clear a step or a pressure plate its source has since moved out of that
  ring: break the old one by hand.
- *(core)* A `connect` strip goes round a cell under the eaves that a `villager` or another entity of
  the placement stands in, and laid its path there. A door with an entity on its port draws
  `W_WALKWAY_BLOCKED`, which names the entity.
- *(formats)* `cairn import` writes the cells a `.nbt` or a `.mcstructure` leaves as the world has them
  as `minecraft:structure_void`, and wrote air there under a `W_SEMANTIC_LOSS`. The source builds
  those cells back, so placing it digs up no ground the file kept.

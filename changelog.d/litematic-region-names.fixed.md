- *(formats)* `prepare_litematic` accepted a `LitematicFile` whose regions shared a name, and the
  file it wrote held that name twice in `Regions`, which is malformed NBT and loads as one region
  in Litematica. It now refuses the second region with `LitematicError::DuplicateRegion`.
  `cairn compile` names each region after a distinct `.nbt` stem, so only a file built through the
  library could reach this.

- *(formats)* The `.litematic` and `.mcstructure` readers refuse, by its path, an entry stored
  twice, as the `.nbt` and `.schem` readers do: a field read of a `.litematic`'s root, `Metadata`
  or region, any name in its `Regions`, and a field read of a `.mcstructure`'s root, `structure`,
  `structure.palette` or `structure.palette.default`. A region whose name `Regions` stores twice
  imported as two structs, `home1` and `home1_2`, where Litematica loads one, and such a field was
  read as one of its copies without a word.
- *(formats)* The `.schem` reader refuses a block entity that stores its `Id` or `Pos`, or in
  version 3 its `Data`, twice, where it read the last copy.

- *(formats)* The `.litematic` and `.mcstructure` readers refuse, by its path, an entry stored
  twice, as the `.nbt` and `.schem` readers do. A `.litematic` region whose name `Regions` stores
  twice imported as two structs, `home1` and `home1_2`, where Litematica loads one, and a field
  either reader reads stored twice was read as one of its copies without a word.

- *(core)* `transliterate::TransliterateError` has a new variant, `Unplaced { unit, air, origin,
  unplaced }`, so a `match` over every variant no longer compiles. It refuses a unit cut into
  chunks whose chunks of air alone, left out, leave a chunk that no `place` row can stand where it
  stands, and names the chunks left out, the chunk at `at=origin` and each chunk no row places.
- *(formats)* `StoredStructure::void_cells`, a count, is replaced by `voids`, which marks each cell
  a `.nbt`'s `blocks` lists nothing at, in `Dims::index` order, and is empty when it lists every
  cell, so an import can tell the structure voids of a chunk it leaves out from those it writes as
  air.

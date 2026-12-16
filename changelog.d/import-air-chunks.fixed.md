- *(core)* `cairn import` no longer writes a chunk of a wide body that holds no block other than
  `minecraft:air` as a `def` of air alone, which `cairn compile` then refused with
  `E_PARTIAL_BUILD`. The chunk is left out and reported lost with `W_SEMANTIC_LOSS`, in place of
  its structure voids and the water over them, and the `site` places each other chunk where it
  stood, with the `gap=` of the cells between. The chunks of the westmost column and northmost row
  written reach back over the air before them to the body's west and north faces, so the `site`
  keeps the file's corner and `cairn diff-blocks` compares an untouched import with its file cell
  for cell. When the chunks left out leave one that no `east_of=` or `north_of=` stands where it
  stood, the import is refused, naming them, the chunk at `at=origin` and each such chunk, rather
  than writing a source that does not build. The import's own check refuses a scope that lowers to
  air alone, as `cairn compile` does.

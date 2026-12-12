- *(core)* `cairn import` no longer writes a chunk of a wide body that holds no block other than
  `minecraft:air` as a `def` of air alone, which `cairn compile` then refused with
  `E_PARTIAL_BUILD`. The chunk is left out and reported lost with `W_SEMANTIC_LOSS`, and the
  `site` places each other chunk where it stood, with the `gap=` of the cells between. When the
  chunks left out leave one that no `east_of=` or `north_of=` stands where it stood, the import is
  refused, naming it, rather than writing a source that does not build. The import's own check
  refuses a scope that lowers to air alone, as `cairn compile` does.

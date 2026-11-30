- *(core)* A size's height past 4294967295, as in `size=3x4294967296`, is refused at the height
  rather than at the width, and an integer past its ceiling now says what the ceiling is: a size's
  extent is a whole number from 1 to 4294967295, any other integer one up to 9223372036854775807.
- *(core)* `true` and `false` may be either half of a block id, as any other word may, so
  `mat=minecraft:true` and `mat=true:stone` are block ids, and a block id spelled with one is
  written out as one rather than refused as no `mat=` could spell it.
- *(tree-sitter)* A tab or a `#` inside a closed double-quoted string in an `@cairn` or `@requires`
  value, or in a part's `requires` line, is part of the value, as it is to the parser, and no
  longer breaks the line's highlighting.

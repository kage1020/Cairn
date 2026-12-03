- *(core)* A size's height past 4294967295, as in `size=3x4294967296`, is refused at the height
  rather than at the width. An extent past 4294967295, and a plain integer value or a coordinate's
  component past 9223372036854775807, now name that ceiling, as a bound, a stage count and an
  address step already did.
- *(core)* `true` and `false` may be either half of a block id, as any other word may, so
  `mat=minecraft:true` and `mat=true:stone` are block ids, and `cairn import` writes a block id
  spelled with one as a block id rather than refusing it as one no `mat=` could spell.
- *(tree-sitter)* Quotes in an `@cairn` or `@requires` value, or in a part's `requires` line, pair
  left to right as they do to the parser: a tab or a `#` between a pair is part of the value, a `#`
  after a last unpaired quote is too, and a quote inside a comment opens nothing. Whitespace other
  than a space is refused in such a value, as the parser refuses it.

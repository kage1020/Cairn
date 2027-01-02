- *(core)* `walls` with no `to_roof=` stop at their `height=` rows and leave the gap under a sloped
  roof open. From 2027.3.0 they are built up to the roof, as `to_roof=true` builds them. A line the
  change reaches draws `W_DEPRECATED`: write `to_roof=true` to close the gap now, or
  `to_roof=false` to keep it.
- *(core)* A door's `at=left` and `at=right` stand it in the corner column of its wall, where it opens
  onto the wall beside it. From 2027.3.0 they name the first and the last column between the
  corners. A door that uses either draws `W_DEPRECATED`, whose note gives the `offset=` that stands
  it there now.

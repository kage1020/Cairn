- *(core)* An `east_of=` / `north_of=` that names no prior place says to move a row up only when a
  row further down the site declares the id, and says it in a note at that row. One that names no
  row of the site is a misspelling and carries only the nearest-match suggestion, where every such
  reference was told to declare its target above the line.
- *(core)* The findings on a site `place` row's `use=` and `theme=` (`E_UNRESOLVED_PLACE_REF`,
  `E_UNRESOLVED_THEME_REF`, `W_THEME_VARIANT_REBOUND`) point at the value, as the `east_of=` and
  `north_of=` finding does, rather than at the start of the row.

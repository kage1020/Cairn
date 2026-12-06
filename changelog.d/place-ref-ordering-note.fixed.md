- *(core)* An `east_of=` / `north_of=` naming a row further down its site carries a note at that
  row saying to move it above the row that names it, and no nearest-match suggestion, since the
  id is spelled as that row writes it. One naming no row of the site, or closing a cycle
  (following each row's `east_of=` / `north_of=` on from the row it names comes back to it, as
  naming its own row does at once), carries only the nearest-match suggestion, when one fits.
  Every such reference was told to declare its target above the line, whether or not any row
  declared it.
- *(core)* The findings on a site `place` row's `use=` and `theme=` (`E_UNRESOLVED_PLACE_REF`,
  `E_UNRESOLVED_THEME_REF`, `E_THEME_VARIANT_MISSING`, `W_THEME_VARIANT_REBOUND`) point at the
  value, as the `east_of=` and `north_of=` finding does, rather than at the whole row.

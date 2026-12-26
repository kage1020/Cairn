- *(core)* A `site`'s `place` row whose `use=` names no def, is not a name or is left out also
  reports what is wrong with its `theme=`, such as `E_UNRESOLVED_THEME_REF`, which waited until the
  `use=` was fixed
- *(core)* A `connect` row is no longer warned of with `W_UNSUPPORTED_BLOCK` or `W_WATER_SPILL` for
  the cells a refused `place` row of its site leaves empty, where the row's error is on another
  site's: `E_THEME_VARIANT_MISSING` is reported once per theme

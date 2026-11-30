- *(core)* A finding on a member's line notes only the `edit` lines that set one of the member's
  keys, and so does `W_EDIT_RIPPLE` among the edits of its body. An edit whose every key is refused
  with `E_EDIT_UNKNOWN_KEY` sets nothing, and was named as changing each member it selected.
- *(core)* A body's `place use=` that names no def is `E_UNRESOLVED_PLACE_REF` at its value. One an
  edit writes is reported once at the edit's value, as a `mat_slot=` or a block id an edit writes
  is, rather than at the line of every `place` the edit selects. An `E_INVALID_MEMBER` an edit's
  value draws stays at the line of each member it refuses, with a note at the edit.
- *(core)* `E_EDIT_UNMATCHED` quotes every attribute the edit's selector writes, a repeated key
  each time, where it showed only the last value of a key written twice.
- *(core)* An edit that would select only a line refused under an `@edition` guard is not
  `E_EDIT_UNMATCHED`, whose note said no member of that keyword stood in any body. The line's
  `E_SEMANTIC_IN_EDITION_GUARD` carries a note at the edit instead.

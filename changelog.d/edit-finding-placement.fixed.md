- *(core)* A finding on a member's line notes only the `edit` lines that set one of the member's
  keys, saying the edit sets a key of the member, and so does `W_EDIT_RIPPLE` among the edits of
  its body. An edit whose every key is refused with `E_EDIT_UNKNOWN_KEY` sets nothing, and was
  named as changing each member it selected.
- *(core)* A body's `place use=` that names no def is `E_UNRESOLVED_PLACE_REF` at its value. One an
  edit writes is reported once at the edit's value, as a `mat_slot=` or a block id an edit writes
  is, rather than at the line of every `place` the edit selects.
- *(core)* `E_EDIT_UNMATCHED` quotes every attribute the edit's selector writes, a repeated key
  each time, where it showed only the last value of a key written twice.
- *(core)* An edit that would select only lines refused under an `@edition` guard, were every
  guard's lines written outside it, is not `E_EDIT_UNMATCHED`. The refused line's
  `E_SEMANTIC_IN_EDITION_GUARD` carries a note at the edit instead.
- *(core)* A guard indented under a line another guard does not refuse, such as a `raw_block` in
  a guarded `raw_repeat`, refuses its own semantic lines with `E_SEMANTIC_IN_EDITION_GUARD`, as a
  guard anywhere else does, where they drew no finding.

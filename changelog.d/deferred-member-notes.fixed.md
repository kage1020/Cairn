- *(core)* A `W_DEFERRED_MEMBER` whose note was the list of the roles lowering builds carries a
  note about its own case and how to repair it. A `place` row placed off a row that did not lower
  names that row (`` `east_of=b` names a place that did not lower ``), and its note says that row's
  own finding says why and that this row is placed once it lowers. A row whose origin or far edge
  leaves the 32-bit range gives the repair in a note of its own. A `floor` or `roof` under a raised
  `level`, and a `window` with `repeat=` above 1 and a `sym=` that is `true` or unreadable, say what
  to write instead. A `mat_slot=` binding whose bracketed states are not applied asks for the
  binding without them.
- *(core)* A `beam`, `door`, `window` or fixture whose cells leave the struct's block array gives
  the array's size in cells and asks for a move that keeps every cell inside.
- *(core)* A `painting` whose cells leave the struct's block array gives its variant's size, how
  many of its columns and rows leave, and the repair: a smaller `variant=`, or, where the variant
  fits the array, a move with `offset=` and `y=` by a wall or with `at=` at a coordinate triple.
- *(core)* A member built from its default block after its slot's own finding, or under the scope's
  `W_NO_THEME_BOUND`, draws no second finding. The `W_DEFERRED_MEMBER` that says it falls back is
  kept, for a `pressure_plate` too, where nothing else reports it: in `cairn info`, and in
  `cairn lower` with no `--edition`, on a slot only a sibling variant of the theme binds. Its note
  says to bind the slot in that theme or to pin the edition (`spec/lint` "Lowering").
- *(core)* With no `--edition`, `cairn check` and the language server report a `mat_slot=` that
  every edition's theme variant refuses even when another error is reported (`spec/lint` "Error vs
  warning").

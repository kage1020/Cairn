- *(core)* `W_EDIT_RIPPLE` names the first cell it changed as a member's `at=` writes it, `6,1,1`,
  counted from the corner of the struct's interior, as the constraint checks name theirs. It named
  the cell in the block array's own frame, `(8, 1, 3)`, which a roof's `overhang=` moves out by the
  ring it adds, so the cell it named read as one of another column.

- *(core)* A member of a later phase that takes one of the two cells of a `door` or a `bed`, such as
  a `sign` on a door's upper cell or a `bed` whose head lies in a doorway, is now `W_PHASE_CONFLICT`
  at its line, with a note at the member it splits. The game removes the half it leaves, so the
  structure held no door and nothing said so. A `raw_block` or `raw_fill` is still not reported,
  since its line asks for the block it writes.

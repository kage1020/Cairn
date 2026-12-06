- *(core)* A member of a later phase that takes one of the two cells of a `door`, such as a `sign`
  on its upper cell or a `bed` whose head lies in the doorway, is now `W_PHASE_CONFLICT` at its
  line, with a note at the `door`. The game removes the half it leaves, so the structure held no
  door and nothing said so. A member of the `raw` phase is still not reported, since its line asks
  for the block it writes.

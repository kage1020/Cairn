- *(core)* A `circuit` line whose `void=` is not a whole number from 1 to 4294967295 is refused
  with a message that names that range and what `void=` reserves, as is a line with no `void=`,
  and both carry a fix offering `void=3`, or `void=4` when the logic holds a `counter`. A decimal,
  a word or an integer past u32 was told that `void=` must be a non-negative integer that fits in
  u32, a range that admits the `0` another message refused, and no message offered a value that
  builds. A `def` no `place` reaches, whose line is read only when its circuit is laid, gets the
  same reason and fix, where its fix asked for an integer `>= 3` even for a `counter`.
- *(redstone)* A scope with logic and no `circuit` line is offered `void=4` when its logic holds a
  `counter` and `void=3` otherwise, where it was asked for an integer `void=` >= 3 and a `counter`
  given `void=3` was then refused for too few layers.

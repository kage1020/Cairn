- *(formats)* `PackFiles` gains `defaults`, so a struct literal of it no longer compiles. The
  built-in Java pack's hash moves with `defaults.json`, so a lock written for a Java target before
  records another `registry_pack_hash`.
- *(formats)* `cairn diff-blocks` on a Java structure can score a lift lower than before: a
  property the lift leaves out is read at its block's default state rather than left uncompared,
  so a lift that converged with a block turned another way than the file's no longer does.

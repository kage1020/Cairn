- *(core)* A `circuit` line whose `void=` is not a whole number from 1 to 4294967295, or that has
  no `void=`, is refused in one wording that names that range and what `void=` reserves, with a fix
  that offers `void=3`, or `void=4` when the logic holds a `counter`. A decimal or a word was told
  that `void=` must be a non-negative integer that fits in u32, which allowed the `0` refused with a
  message of its own, and none of these messages said what to write.

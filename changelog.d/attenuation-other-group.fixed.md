- *(redstone)* A `mux`, or another cell whose output two of its parts drive, is no longer refused
  with `E_ATTENUATION_LIMIT` saying the signal leaves a buffer repeater at 0. Delay insertion took
  a buffer repeater laid for one part's signal, which the other part's signal never reaches, as
  where that other signal was last restored: a `mux` driving a lamp was refused this way in a
  struct of 28x24 or more, and laid in a smaller one.

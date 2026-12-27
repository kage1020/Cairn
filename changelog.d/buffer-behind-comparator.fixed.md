- *(redstone)* On Java, a wire out of an `and` that is too weak for the input it feeds, with no spot
  for a buffer repeater, is lifted by a buffer in the wire into the comparator's rear, instead of
  being refused with `E_ATTENUATION_LIMIT`: `sig.a and sig.b` lighting a lamp in a 12x10 struct was
  refused at `void=5` and laid at `void=4`.

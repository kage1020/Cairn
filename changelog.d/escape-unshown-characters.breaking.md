- *(core)* A `place id=` holding a format character (Unicode's category `Cf`, such as U+200B ZERO
  WIDTH SPACE or U+202E RIGHT-TO-LEFT OVERRIDE) is `E_INVALID_PLACE_ID`, as one holding a control
  character already was (`spec/lint` "Sites and placements"), and a lock recording such a place,
  site or port id reads as recording an identifier this Cairn refuses. The category includes
  U+200C ZERO WIDTH NON-JOINER and U+200D ZERO WIDTH JOINER, which Persian and Indic spellings and
  emoji sequences use, U+00AD SOFT HYPHEN and the tag characters of subdivision flags, so a place
  id spelled with one of them needs a new spelling.

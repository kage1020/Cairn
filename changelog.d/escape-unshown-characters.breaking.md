- *(core)* A `place id=` holding a format character (Unicode's category `Cf`, such as U+200B ZERO
  WIDTH SPACE or U+202E RIGHT-TO-LEFT OVERRIDE) is `E_INVALID_PLACE_ID`, as one holding a control
  character already was (`spec/lint` "Sites and placements"), and a lock recording such a place,
  site or port id reads as recording an identifier this Cairn refuses.

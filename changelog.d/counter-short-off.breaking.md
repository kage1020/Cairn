- *(redstone)* `TilePort::Feedback` and `MIN_COUNTER_VOID` are gone, and `cairn synth`'s JSON lists
  no `feedback` input on a `counter`'s tile: the tile holds its own feedback, so no net of the
  circuit runs back to it and its reservation needs the layers any other does, `MIN_VOID`.
- *(core)* `intent::MIN_COUNTER_VOID` is gone. A reservation needs `intent::MIN_VOID` layers,
  whatever its logic holds.

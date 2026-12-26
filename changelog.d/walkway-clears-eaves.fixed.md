- *(core)* A walkway goes round the whole box of a placement it does not join, the ring under its
  eaves with it. The router left that ring open and laid the detour through it, which
  `E_PLACEMENT_OVERLAP` then refused although a clear route existed. Where none does, the strip
  skips those cells under `W_WALKWAY_BLOCKED`, so `E_PLACEMENT_OVERLAP` is now on `place` rows
  alone.

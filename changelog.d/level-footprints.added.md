- *(core)* `level at=X,Y,Z size=WxH` gives a `level` a footprint of its own in place of `y=N`, so an
  L-shaped house, a tower on a house, a storey set back or jutting out and a porch are each one
  struct. The members under it are measured from that footprint, and its `roof` covers it and seats
  on its own walls.
- *(core)* Footprints that overlap on one base row open into one room: no wall of one is built
  inside another. A level that stands on another, its base as high as the row above that one's walls
  or lower, keeps its own walls there. Where roofs meet, each stair is written in the shape the game
  turns it to, with a full block where that would leave the room open. A `door`, `window`, `walls`,
  `roof`, `beam` or eave `stair` that this leaves no place for is `E_INVALID_MEMBER`.
- *(core)* The base row outside every footprint is left as the world has it, as the ring under the
  eaves is, so the corner an L leaves keeps its ground.
- *(docs)* `examples/manor.crn`, a hall, a wing, a corner tower and a porch, and a tutorial
  section on it, More than one box.

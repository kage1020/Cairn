- *(core)* At a pinned target, the constraint checks now judge the strip each `connect` row lays,
  against the layout of its site, and report a failing block at the `connect` row with its world
  cell. A bridge of a block that falls, such as `path=@gravel`, laid over air between upper floors
  is `W_UNSUPPORTED_BLOCK`, where no check reported it and the block fell in the game. A strip on
  the ground row stands on the world below it, which is not judged.

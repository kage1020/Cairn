- *(core)* At a pinned target, the constraint checks now judge the strip each `connect` row lays,
  against the layout of its site, and report a failing block at the `connect` row with its world
  cell. A bridge between upper floors of a block that falls, such as `path=@gravel`, over air is
  `W_UNSUPPORTED_BLOCK`, where no command said so and the game dropped it. A strip on the ground row
  stands on the world below it, which is not judged.

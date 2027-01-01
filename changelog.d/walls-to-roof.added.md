- *(core)* `walls to_roof=true` carries each column of the wall ring up to the roof over it, with
  the walls' material and a theme's `trim=` on the corners. A `gable` and a `shed` leave their end
  walls open under the slope, and an `overhang=` past 1 leaves every wall open under its eave;
  with the key the struct is closed. The wall top stays the last of the `height=` rows, so the
  roof, a `beam` at `<side>.top`, the openings and the volume are where they are without it.
  Written where no roof is over the walls, the key is reported as `W_IGNORED_ARGUMENT`.

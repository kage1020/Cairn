- *(core)* A door's `at=left` and `at=right` name the first and the last column between its wall's
  corners, `u = 1` and `u = wall_length - 2`, and a `connect` port on that door moves with it. They
  named the corner columns, where the door of a room opened onto the wall beside it and nobody could
  walk through. A wall shorter than 3 refuses both, and a free-standing wall one block deep takes its
  door one column further in. The address of such a door, as `edit` names it, counts by the new
  column.

  The two anchors are a Stable surface, whose meaning must not change
  ([compatibility "Stable"](https://cairn.kage1020.com/spec/compatibility/#stable)). This is an
  exception, made without a release of `W_DEPRECATED`, since the words keep their sense and the doors
  they built into a room could not be used.

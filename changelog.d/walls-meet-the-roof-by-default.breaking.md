- *(core)* `walls` with no `to_roof=` are built up to the roof over them, as `to_roof=true` builds
  them, where they used to end at their `height=` rows. A build under a sloped roof, or under an
  eave that an `overhang=` carries past its walls, gains the blocks that close the gap; write
  `to_roof=false` on the `walls` to keep it open. `to_roof=true` builds what it did, and may be
  dropped.

  The key is a Stable surface, whose default changes only after a release of `W_DEPRECATED`
  ([compatibility "Stable"](https://cairn.kage1020.com/spec/compatibility/#stable)). This one
  changes without that release, as an exception: a roof that does not meet its walls is not what a
  source with no `to_roof=` asks for.

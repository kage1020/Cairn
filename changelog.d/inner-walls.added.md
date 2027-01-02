- *(core)* The `side=` of a `door` or `window` takes the `id=` of an inner wall, a `fill` one cell
  thick: `door side=mid at=center` cuts a door in `fill id=mid`, with its `facing` and `hinge`
  derived and with `opened_by=`, a theme's `frame=` and a `beam` over it as on an outer wall.
  `examples/bungalow.crn` and the tutorial's new section, Rooms, show one.
- *(core)* `facing=` on a `door` turns it through its wall, so `facing=south` hangs a front door to
  open outward.
- *(core)* `partition`, `room` and `wall` are answered with how an inner wall is written, in place of
  the nearest keyword, and a `side=` that names no wall lists the inner walls there are.

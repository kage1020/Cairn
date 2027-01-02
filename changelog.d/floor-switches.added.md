- *(core)* `facing=` on a `lever` or `button`, with the words an `observer` takes: `up` stands it on
  the block under it, `down` hangs it from the block over it, and a horizontal way hangs it on the
  block behind it.
- *(redstone)* A `lever` or `button` with `facing=up` reaches the circuit at `y=1` through the floor
  block it stands on, so an indoor switch leaves the floor whole. The fix on an
  `E_ROUTE_UNREACHABLE_COMPONENT` of either offers it.

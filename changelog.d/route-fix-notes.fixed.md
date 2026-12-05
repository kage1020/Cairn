- *(redstone)* `E_ROUTE_UNREACHABLE_COMPONENT` for a component under a `level` whose `y=` is above 0
  names that `level` beside the row it stands at. Where the `level` lifts the component above every
  row it reaches the circuit from, the fix moves it out of the `level` to the scope's top level: a
  lever written with `y=0` under `level y=2` was told to set `y=0` on it, which its line already
  said. Under `level y=1`, a plate, an observer or an actuator but a door standing at `y = 1` is
  offered first what that row needs, a floor block that passes power or `facing=up`.
- *(redstone)* `E_ROUTE_CONGESTION` for a cell whose tile has no room in the reservation names the
  columns the tile needs. A tile the region holds in no turn is offered only a wider struct, without
  a deeper `void` or a split of the logic. Any other is offered a deeper `void` only while `void` is
  under 5, the most layers a circuit lies in, and a split of the logic only where the scope's logic
  has more than one cell. A net that finds no way through the reservation, and an input that
  `E_ATTENUATION_LIMIT` refuses, are likewise offered a deeper `void` only while `void` is under 5.

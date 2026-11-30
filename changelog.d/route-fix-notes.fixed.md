- *(redstone)* `E_ROUTE_UNREACHABLE_COMPONENT` for a component under a `level` whose `y=` is above 0
  names that `level` beside the row it stands at, and its fix moves the component out of the
  `level` to the scope's top level: a lever written with `y=0` under `level y=2` was told to set
  `y=0` on it, which its line already said.
- *(redstone)* `E_ROUTE_CONGESTION` for a cell whose tile has no room in the reservation no longer
  offers a deeper `void`, since every tile stands in the one cells' layer, and its fix names the
  columns the tile needs. It offers splitting the logic across several scopes only where the scope's
  logic has more than one cell. A net that finds no way through the reservation is offered a deeper
  `void` only while `void` is under 5, the most layers a circuit lies in.

- *(formats, redstone)* The `.nbt`, `.mcstructure`, `.litematic` and `.schem` writers name the cell
  of a sign, block entity, entity or `nbt=` compound they cannot write as an `at=` in its body
  writes it, counted from the footprint's corner whatever a roof's `overhang=` or a circuit's
  layers add to the array, as the constraint checks already do (`spec/lint` "Naming a cell"). A
  sign written `at=2,1,3` in a body whose roof has `overhang=1` was named `(3, 1, 4)`, and is now
  named `2,1,3`. Place-and-route's findings, a circuit the structure cannot take included, name a
  cell of the circuit the same way, under the base plane, so the layer right under it is `y = -1`.

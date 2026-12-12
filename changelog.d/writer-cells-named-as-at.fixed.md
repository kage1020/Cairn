- *(formats)* The `.nbt`, `.mcstructure` and `.schem` writers name the cell of a sign, block
  entity, entity or `nbt=` compound they cannot write as an `at=` in its body writes it, `2,1,3`,
  counted from the footprint's corner whatever a roof's `overhang=` or a circuit's layers add to
  the array, as the constraint checks already do (`spec/lint` "Naming a cell"). Place-and-route's
  findings name a cell of the circuit the same way, under the base plane.

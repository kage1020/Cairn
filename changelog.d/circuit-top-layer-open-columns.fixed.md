- *(redstone)* The circuit block now fills the reservation's top layer wherever the circuit leaves
  it empty, and no longer only under a block of the floor row. A struct with a `circuit` under a
  roof's `overhang=` was built with the ring open from the floor row down to the reservation's
  bottom layer, a trench around the building, and so was any other column the floor row left
  empty. Such a column is now closed one row under the floor row, except at a voxel the circuit
  keeps empty: one where a block would take a torch's power from under it, cut a climb of dust past
  it, or stand behind dust that joined nothing when a wire left it, which points back into that
  voxel. The dust, torches and blocks the circuit lays are the ones it laid before.

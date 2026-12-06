- *(core)* `W_EDIT_RIPPLE` names the first cell it changed as a member's `at=` would write it,
  counted from the low corner of the body's `size=` footprint, as the constraint checks do
  (`spec/lint` "Naming a cell"). It counted from the corner of the block array, which a roof's
  `overhang=` widens past the footprint, so under `overhang=2` the cell `at=6,1,1` was named
  `(8, 1, 3)`.

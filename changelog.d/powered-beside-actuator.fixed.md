- *(redstone)* An actuator a riser drives was placed with no finding when a block outside the
  circuit gave it power, beside it or through a block beside it, so it followed that power as well
  as its signal: a `fill` of `@redstone_block` beside a lamp kept it lit whatever its `lit_by=`
  signal was, and a lever hung on the wall block behind a lamp lit it through that block while
  `cairn check` passed and `assert truth` held. Such an actuator is now
  `E_ROUTE_UNREACHABLE_COMPONENT` at its line, with a note at the member that lays each block that
  gives it power, on both editions.

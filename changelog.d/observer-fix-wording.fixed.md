- *(redstone)* `E_ROUTE_UNREACHABLE_COMPONENT` on an `observer` fixes only what its line gets
  wrong: an observer already at `y = 0`, or at `y = 1` over a floor block that passes power, is told
  to write `facing=up`, and one already looking up is told which row to stand in, with no step it
  has already taken.

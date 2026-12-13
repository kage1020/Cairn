- *(redstone)* `E_ROUTE_UNREACHABLE_COMPONENT` on an `observer` fixes only what its line gets
  wrong. One already looking up is no longer told to write `facing=up`, and one at `y = 0`, or at
  `y = 1` over a floor block that passes power, is no longer told to move. One at `y = 1` over a
  floor block that passes no power is offered that floor block as the other way to reach the
  circuit, beside `y=0`, and one at `y = 1` over air is told to stand on a floor block that passes
  power rather than to set the `y=1` it already has.

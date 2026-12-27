- *(redstone)* A door a signal opens is driven from under the block it stands on when its theme
  frames it with a `door[...] -> frame=` row. The circuit took the frame's cells for the door's own,
  so the riser's upper torch hung under the frame's lowest cell, one cell beside the door: the
  struct compiled clean, its `assert truth` passed, and in the game the door never opened. The same
  reading made two false refusals, both gone:
  - a sensor beside the frame and not beside the door was `E_ROUTE_UNREACHABLE_COMPONENT`, as a
    block outside the circuit powering the door;
  - an observer watching a cell of the frame was `E_NO_PORTABLE_IMPL`, as one watching the door.

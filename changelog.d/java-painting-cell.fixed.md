- *(formats)* A Java structure hangs a `painting` of an even width or height where its line puts it.
  Its `pos` was the middle of the painting, as the game saves it, but a loaded painting hangs by the
  cell its `pos` lies in, which for an even side is the next one. So 34 of the 51 paintings loaded a
  block too high or to the side, and dropped as an item where that met a wall or a roof. `pos` is
  now the point of the painting's own cell.

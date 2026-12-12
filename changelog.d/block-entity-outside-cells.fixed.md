- *(formats)* A block entity outside its grid, refused by `BlockVolume::new`, the `.nbt` writer and
  the `.mcstructure` writer, named the grid's size as Rust's `Dims { x: 1, y: 1, z: 1 }` or
  `(2, 2, 3)` and said nothing of how to fix it. Each now writes the size as `XxYxZ`, as every
  other size message does, names the cells the grid holds and says to move the block entity onto
  one of them or widen the grid:

  ```text
  block entity `minecraft:comparator` at (2, 0, 0) lies outside the 2x2x3 grid, so no block holds it: the grid's cells run from (0, 0, 0) to (1, 1, 2); move it onto one of those cells, or widen the grid to hold it
  ```

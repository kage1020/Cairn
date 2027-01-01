- *(formats)* `bedrock_structure::frames_as_blocks` panicked on a hand-built block array holding an
  item frame whose grid held fewer voxels than its dims. It now leaves an array whose grid is not
  one voxel per cell as it is, since every writer refuses that array. The `.mcstructure` builders
  check such a grid before the item frames in it, so one whose voxel count overflows is refused for
  that where it panicked, and one holding voxels on an empty axis for its voxel count where its
  frame was said to hang outside the grid. A compiled block array always matches its dims, so only
  the library API could reach this.
- *(core)* `Dims::index` returns `None` for a cell whose offset a `usize` cannot hold, where it
  overflowed.

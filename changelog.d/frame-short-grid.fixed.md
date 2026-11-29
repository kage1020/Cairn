- *(formats)* `bedrock_structure::frames_as_blocks` panicked on a hand-built block array holding an
  item frame whose grid held fewer voxels than its dims. It now leaves an array whose grid is not
  one voxel per cell as it is, since every writer refuses that array with `VoxelCountMismatch` or
  `VolumeOverflow`. A compiled block array always matches its dims, so only the library API could
  reach this.

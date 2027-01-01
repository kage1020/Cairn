- *(core)* `W_STRUCTURE_TOO_LARGE` names what sets each axis of the extent it refuses: `size=` and
  the roof with the largest `overhang=` for X and Z, and for Y the walls with the highest top, with
  their `level y=` and the roof that rises most over them, the roof alone when no walls stand, or
  the imported raw member that names the highest row. Its note blamed `size=`, `height=` and
  `overhang=` even when a `level y=` or a raw member set the extent.
- *(core)* The extent `W_STRUCTURE_TOO_LARGE` prints is exact: `size=3x3` with
  `walls height=4294967295` reads `3x4294967296x3`, where a saturated axis printed as `4294967295`.
  A footprint whose base row alone is past the maximum is given without a Y, as
  `a footprint of 8589934593x8589934593 voxels` for `size=3x3` under `overhang=4294967295`.

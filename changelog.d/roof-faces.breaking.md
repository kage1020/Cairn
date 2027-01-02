- *(core)* The apex faces of `block_array::roof` are gone, since a roof's top course is a slope
  course: `StairFace::{Apex, ApexLow, ApexHigh}`, `HipFace::{Apex, ApexLow, ApexHigh}` and the types
  `ShedFace` and `ShedVoxel`. `shed_voxels` returns bare positions, `shed_stair_state` takes only
  the wall the slope rises to, and `hip_stair_state` only the face.

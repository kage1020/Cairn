- *(formats)* A `.litematic` region whose packed block states hold an index past its palette was
  refused as "past its 2 entries" without the indices that are valid, which the `.nbt` and
  `.mcstructure` readers name for the same fault. It now names them:

  ```text
  region `house` has palette index 5 at voxel 0, past the palette's end; an index is 0 to 1, one of the palette's 2 entries
  ```

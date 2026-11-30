- *(formats)* `cairn import` no longer refuses a whole `.litematic` when one region holds nothing
  but air. Such a region is left out with a `W_SEMANTIC_LOSS` naming it, still takes its name so
  the other bodies keep theirs, and is no body `cairn diff-blocks` compares or lays out, so its
  corner no longer shifts the regions laid as one. A file whose every body holds only air is still
  refused, now naming each body and saying that a scope of air alone does not build.
- *(core)* A body name `cairn import` takes from a long file or region name is cut at its end so
  that it, its `_2` suffix and the names of its chunks fit the 239 bytes a build writes as a file
  name, and the import writes a source that compiles instead of one whose names no build can write.

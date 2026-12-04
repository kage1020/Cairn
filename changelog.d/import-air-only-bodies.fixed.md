- *(formats)* `cairn import` no longer refuses a whole `.litematic` when one region holds nothing
  but air. Such a region is left out with a `W_SEMANTIC_LOSS` naming it, still takes its name so
  the other bodies keep theirs, and is no body `cairn diff-blocks` compares or lays out, so its
  corner no longer shifts the regions laid as one. A file whose every body holds only air is still
  refused, now naming each body and saying that a scope of air alone does not build.

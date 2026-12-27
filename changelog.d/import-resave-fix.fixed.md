- *(formats)* `cairn import` of a file saved at the target it is stamped with, holding a block or a
  state that target does not have, no longer offers opening and saving the file there, which rewrites
  nothing in it. Nor does an import whose refused blocks are all outside the `minecraft` namespace,
  such as modded ones, which the game never renames. The fix is to replace each such block or state.
  A file an older release may have saved, or a `.mcstructure` with an older entry in its palette, is
  still offered the resave

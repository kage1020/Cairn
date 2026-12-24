- *(formats)* `cairn import` of a file saved at the target it is stamped with, holding a block or a
  state that target does not have, such as a modded id, no longer offers opening and saving the file
  there, which rewrites nothing in it. The fix is to replace each such block or state; a file saved
  at an older version is still offered the resave

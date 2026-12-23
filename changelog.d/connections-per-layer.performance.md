- *(core)* Setting the connection states of panes, fences, walls, fence gates, chests and redstone
  dust holds the settled connection states of two layers at a time and works out each distinct
  state once, instead of copying every connecting block's state and keeping its derived keys per
  cell. The states set are unchanged. In a debug build, `cairn check` of a 64×65×64 body of glass
  panes went from 388 MB peak memory and 6.3 seconds to 27 MB and 1.4 seconds, against 27 MB and
  0.5 seconds for the same body of stone. `cairn check`, `cairn compile`, `cairn info`,
  `cairn lower`, `cairn diff-blocks`, the language server and the playground all run this pass.

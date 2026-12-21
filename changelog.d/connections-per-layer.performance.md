- *(core)* Setting the connection states of panes, fences, walls, fence gates, chests and redstone
  dust holds two layers of the body at a time and works out each distinct state once, instead of
  copying every connecting block's state and keeping its derived keys per cell. The states set are
  unchanged, and a 64×65×64 body of glass panes that took about 390 MB and 7 seconds to `check` in a
  debug build now takes 27 MB and a second, as a body of stone does, in `cairn check`,
  `cairn compile`, `cairn info` and the language server.

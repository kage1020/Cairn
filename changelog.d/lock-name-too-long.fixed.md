- *(cli)* A lock path the file system does not take, as one whose name is too long, is refused as
  that, with a note to give `--lock` a shorter path. `cairn compile`, `cairn info` and `cairn import`
  said to check that the path could be read. When a source `cairn import` writes has a name too long
  for `<source>.lock`, the closing note now names the compile with a `--lock` that fits; the command
  it gave was refused.

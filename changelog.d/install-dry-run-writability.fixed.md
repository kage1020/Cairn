- *(cli)* `cairn install --dry-run` said "would install" and exited 0 for a world whose folders the
  install may not write, which the install itself then refused as `E_WORLD_UNWRITABLE`. The checks,
  dry or not, now make the first entry the install would on each path, the outermost missing
  folder or the file it is written through, and remove it again, so such a folder is refused with
  exit 1 before any file is written, naming the folder to make writable.

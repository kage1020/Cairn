- *(cli)* `cairn install --dry-run` said "would install" and exited 0 for a world whose folders the
  install may not write, which the install itself then refused as `E_WORLD_UNWRITABLE`. The checks,
  dry or not, now make the first entry the install would on each path, the outermost missing
  folder or the file it is written through, and remove it again, so such a folder is refused with
  exit 1 before any structure is installed, naming the folder to make writable. A symbolic link to
  nothing where a folder goes is refused by the checks as an entry in the way, so `--dry-run`
  refuses it too, and the fix says to move it aside.

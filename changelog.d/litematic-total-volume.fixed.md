- *(formats)* `read_litematic` refuses a file whose regions together hold more than 67,108,864
  voxels, four times what one region may, with `LitematicReadError::RegionsTooLarge`, by the path of
  the region that passes the limit and before its voxels are decoded. A 68 KB file of sixteen empty
  256-cubed regions made `cairn import` hold over 1 GiB.
- *(cli)* `cairn compile --structure-format litematic` notes a file whose regions together hold more
  voxels than that, which `cairn import` and `cairn diff-blocks` refuse.
- *(formats)* The readers of `.nbt`, `.mcstructure`, `.litematic` and `.schem` escape the names they
  quote from the file when they refuse it, so a name with a line break or an escape sequence in it
  no longer reaches the terminal as one.

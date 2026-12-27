- *(formats)* `read_litematic` refuses a file whose regions together hold more than 67,108,864
  voxels, four times what one region may, with `LitematicReadError::RegionsTooLarge`, by the path of
  the region that passes the limit and before its voxels are decoded. A 68 KB file of sixteen empty
  256-cubed regions made `cairn import` hold over 1 GiB.

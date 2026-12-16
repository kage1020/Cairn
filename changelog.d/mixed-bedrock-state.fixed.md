- *(formats)* A Bedrock raw block whose states mix the properties of two Java blocks written under
  one Bedrock id, such as `raw_block mat=minecraft:oak_hanging_sign[rotation=0,facing=north]`, is
  `E_STATE_UNMAPPED` at its line in `cairn check --target` and `cairn compile`. It used to pass the
  check and fail only when the structure was written, with a run-level error and no position. The
  reason names the blocks the property or value belongs to. Without a target, `cairn info` counts
  such a raw block as unsupported with that reason, where it withheld the Bedrock figure and exited
  1; a property or value no block written under the id holds still withholds it, whichever key
  sorts first.

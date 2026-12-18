- *(formats)* `cairn diff-blocks` compares a block a Bedrock target writes under another id, such
  as `@bricks` or a wall torch, as an import spells it, so a `.mcstructure` that `cairn compile`
  wrote no longer fails against its own source. A built block whose Bedrock form no canonical state
  at the stamp writes, such as `@lava_cauldron` at 1.21.60, compares by that form's id alone, as the
  file's own cell does, keeping only the connection states it is built with, such as an
  `@andesite_wall`'s at 1.21.0, and a note names it with the warning an import gives it.

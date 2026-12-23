- *(core,formats)* An `E_UNKNOWN_ID` for a Java block that a Bedrock target writes, in every form,
  only as a block it writes others as too, such as `@red_bed`, which every dyed bed shares as
  `bed`, no longer names the nearest block by spelling (`red_sand`, `blue_ice`, `straw_bed`),
  which the language server offered as a quick fix that built that block. It says which block the
  target writes it as and names the material tokens a `bed` member builds it from, `@bed.default`
  and `@bed.red` for `@red_bed`, or says that none does, as for a potted plant or a banner. A floor
  head on Bedrock 1.21.0 is answered so too, rather than with its alias `skull`, which the language
  server offered as the preferred quick fix and which built a head of no kind.
- *(formats)* `cairn info` reports such a block as written as that block, rather than as declared
  by no version with `did you mean` the nearest one.

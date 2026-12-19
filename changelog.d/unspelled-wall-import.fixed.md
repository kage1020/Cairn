- *(formats)* `cairn import` of a Bedrock wall with no canonical state at the stamp, such as an
  andesite wall saved at 1.21.0, which writes it as a cobblestone wall, writes the wall by its id
  alone under a `W_SEMANTIC_LOSS`, as for any other such block. It used to refuse the whole file
  because the wall's line builds connection states that the file's entry does not spell. The
  import's check no longer compares those derived connection states for such a block, nor does
  `cairn diff-blocks`, so the import agrees with its own file. The loss now says the line builds
  its connection states as the rules derive them.

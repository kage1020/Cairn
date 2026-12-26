- *(cli)* `cairn diff-blocks` notes on stderr the Bedrock blocks of the structure file that the
  stamp's state map has no canonical state for, with the warnings `cairn import` gives for them.
  Such a block is compared by its id alone, as the import writes it, so a state region over it, and
  a patch that "fixes" a correct source, now come with their cause.

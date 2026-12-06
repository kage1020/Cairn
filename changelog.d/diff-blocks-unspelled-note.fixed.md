- *(cli)* `cairn diff-blocks` notes on stderr each Bedrock block of the structure file that the
  stamp's state map has no canonical state for, with the warning `cairn import` gives for it. Such
  a block is compared by its id alone, as the import writes it, so a state region over it, and a
  patch that "fixes" a correct source, now come with their cause.

- *(tree-sitter)* The grammar parses a long line, and a file whose lines end in a lone `\r`, in time
  linear in its length. The scanner measured each token's column from the start of the row, so a
  76 KB file of `\r` lines took over 2 seconds.

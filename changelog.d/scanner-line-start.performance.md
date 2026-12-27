- *(tree-sitter)* The grammar no longer measures each token's column from the start of its row, which
  took time quadratic in the length of a line, or of a file whose lines end in a lone `\r`: a 76 KB
  file of `\r` lines took over 2 seconds.

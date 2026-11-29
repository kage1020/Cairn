- *(core)* The `E_INVALID_MEMBER` for a def placed by a wall where it does not fit names the
  columns it takes in order at any `offset=`: at `offset=4294967295` it said "columns 4294967295 to
  4294967294". One column and one row read "column 6" and "1 row in", and a struct with no
  interior gets no range of columns at all, where the note said "columns 1 to 0".

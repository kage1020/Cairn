- *(tree-sitter)* A broken line in a truth table, such as a last line cut short at `{ 0 ->`, keeps
  its error to itself, whether the table is closed or not. The member lines around the table folded
  into one error, or the next one was read into the `assert`.

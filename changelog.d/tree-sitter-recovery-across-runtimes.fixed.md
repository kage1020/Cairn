- *(tree-sitter)* A broken line keeps its `ERROR` to itself under the tree-sitter 0.27.3 runtime
  as it does under 0.27.2: there a broken top-level line folded the body above it into the error,
  and a word ending an unclosed truth table folded the whole body. Under either runtime, what
  none of a truth table's rows holds stays an error inside the table, and a row on another line
  stays a row. That covers each word the `assert truth(...)` header would take, such as
  `x c.d )`, which turned the file into one `ERROR`; a quoted word, whatever it holds; a `{` and
  the `}` that closes it; and a second arrow in a row. A row behind a broken one on the same line
  can still be read as part of it.

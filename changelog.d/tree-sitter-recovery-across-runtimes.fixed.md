- *(tree-sitter)* A broken line keeps its `ERROR` to itself under the tree-sitter 0.27.3 runtime
  as it does under 0.27.2: there a broken top-level line folded the body above it into the error,
  and a word ending an unclosed truth table folded the whole body. Under either runtime, a truth
  table keeps what none of its rows holds as an error on its own line, and the rows around it as
  rows. That covers each word the `assert truth(...)` header would take, such as `x c.d )`, which
  turned the file into one `ERROR`; a quoted word, whatever it holds; a `{` and the `}` that
  closes it; and a second arrow in a row.

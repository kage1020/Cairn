- *(tree-sitter)* A broken line keeps its `ERROR` to itself under the tree-sitter 0.27.3 runtime
  as it does under 0.27.2: there a broken top-level line folded the body above it into the error,
  and a word ending an unclosed truth table folded the whole body. Under either runtime, words the
  `assert truth(...)` header would take, such as `c.d )`, stay an error on their own line inside an
  unclosed table, where they turned the file into one `ERROR`.

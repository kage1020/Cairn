- *(core)* A comment after a `{` that never closes in an `@cairn`, `@requires` or `requires` value
  is a comment. The lexer took it into the value, so the finding quoted it, and a tab in it made the
  line `E_PARSE`.

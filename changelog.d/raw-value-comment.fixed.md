- *(core)* A comment after an NBT compound the lexer refuses, such as `a={` or `a={b:1,}`, in an
  `@cairn`, `@requires` or `requires` value is a comment. The lexer took it into the value, so the
  finding quoted it, and a tab in it made the line `E_PARSE`.

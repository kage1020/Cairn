- *(core)* A comment holding non-ASCII text, such as `# 日本語`, counted each of its bytes as a
  column, so the `Newline` token `lex` returns after it, and a `ParseError` at the end of that line,
  named a column past the line's end. Both now count the comment in characters, as every other
  position does.

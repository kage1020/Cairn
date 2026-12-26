- *(core)* A member line's brackets read as one selector, as a `theme` selector row's and an
  `edit` line's do, so `door[id=a][class=b] opened_by=sig.p` draws the `E_INVALID_MEMBER` naming
  `class` that `door[id=a,class=b]` draws, where it was `E_PARSE` "unexpected `=` in value
  position". A value list straight after the selector, `door[id=a] [1,2]`, which no member reads,
  is `E_PARSE` at the `1`, where it was `E_UNEXPECTED_POSITIONAL`.
- *(core)* A value that opens any bracket of a selector, as in `door[1]`, is an `E_PARSE` that says
  the brackets hold `key=value` attributes only and to write one, as in `[id=a]`, or delete the
  value, where it said only "expected identifier".
- *(core)* An `edit` that opens a line of a `struct`, `def` or `site` body, at any depth, or a row
  of a `theme`, is one `E_PARSE` at its `edit` that says the line is top-level and to remove its
  indent. It was `E_UNKNOWN_KEYWORD`, or an `E_PARSE` that did not say why.
- *(tree-sitter)* The grammar takes the same chained brackets on a member line and refuses an
  `edit` that opens a body line or a theme row, so an editor marks the same lines the compiler
  refuses.

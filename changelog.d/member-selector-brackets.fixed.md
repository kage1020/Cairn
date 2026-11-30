- *(core)* A member line's brackets read as one selector, as a `theme` selector row's and an
  `edit` line's do, so `door[id=a][class=b] opened_by=sig.p` draws the `E_INVALID_MEMBER` naming
  `class` that `door[id=a,class=b]` draws, where it was `E_PARSE` "unexpected `=` in value
  position". A value list straight after the selector, `door[id=a] [1,2]`, which no member reads,
  is `E_PARSE` at the `1`.
- *(core)* An `edit` line indented into a `struct`, `def` or `site` body, at any depth, is one
  `E_PARSE` at its `edit` that says the line is top-level and to write it at the start of a line.
  It was `E_UNKNOWN_KEYWORD`, or an `E_PARSE` inside its target that named no `edit`.
- *(tree-sitter)* The grammar takes the same chained brackets on a member line and refuses an
  `edit` that opens a body line, so an editor marks the same lines the compiler refuses.

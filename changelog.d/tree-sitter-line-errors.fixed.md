- *(tree-sitter)* A broken body line keeps its `ERROR` to itself: the lines after one holding an
  address such as `window@front[0]` or an unterminated list, even one indented by an odd count or a
  tab, parse as their own statements, so an editor keeps their highlighting and structural
  selection.

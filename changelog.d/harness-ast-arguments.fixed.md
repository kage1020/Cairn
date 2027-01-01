- *(eval)* The AST diff sorts every list of `key=value` arguments by key, a theme slot's member
  form included, and compares an `nbt={...}` compound without the spaces outside its quoted
  strings. Reordering those arguments or respacing a compound no longer scores a node removed and
  one added; another spelling of an NBT value, such as `true` for `1b`, is still a change.

- *(core, cli)* Every finding that quotes a value the source wrote escapes each control, format and
  whitespace character other than a space in it, as the ones that quote an `id=` do (`spec/lint`
  "Quoting source text"): a `use=`, `theme=` or `mat_slot=` nothing declares, an argument of the
  wrong kind, a version of `@intended_targets` and the members `W_SEMANTIC_SENSITIVITY` names. The
  `intended targets` and `semantic-sensitive` rows of `cairn info` escape theirs too, and
  `--format json` keeps them as written. An ANSI sequence or a bidirectional control in a string
  literal reached the terminal before

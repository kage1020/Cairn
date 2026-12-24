- *(core)* a sign's or display's text, an `nbt=` string, a `spawn type=` or an item id longer than
  the 65,535 bytes an NBT string holds is `E_INVALID_MEMBER` on its line at a pinned target, where
  `cairn check --target`, the language server and `cairn info`'s `buildable targets` passed it and
  `cairn compile` refused it with no code or line. A `TargetRegistry` measures the strings through
  the new `overlong_string`, which finds none by default

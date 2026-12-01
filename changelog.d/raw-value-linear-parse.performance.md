- *(core)* `parse` takes time linear in the number of `@cairn`, `@requires` and part `requires`
  values that hold a character the lexer has no token for, such as `version~=1.21`. It used to
  take time quadratic in them, and longer still past a parse failure: forty thousand such
  `requires` lines took about ten seconds in a debug build, and a minute behind a failure, where
  both now take a fraction of a second. The language server re-parses on every edit.

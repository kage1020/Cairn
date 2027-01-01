- *(lsp)* Completion at the start of a body line offers, after the member keywords, the other
  keywords whose lines stand there: `logic` and `assert` in a `struct` or `def` body, and
  `requires` at a `def` or `theme` body's own level. They open lines of their own in those
  bodies, yet only the member keywords were offered.
- *(vscode)* The grammar highlights the `logic`, `assert` and `requires` lines: the logic
  primitives on them (`and`, `not` and the other infix and prefix ones as operators, `mux`,
  `delay` and the other called and applied ones as built-in functions), the words of an `assert`
  (`truth`, `always`, `eventually`, `within`, `latency`), and a floor's edition, `version>=` and
  version. It also highlights the braces and keys of the `nbt={...}` compound an `edit` line
  sets. All of these were plain text, in VS Code and in the site's playground, which highlights
  with the same grammar.

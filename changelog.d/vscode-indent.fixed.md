- *(vscode)* Enter indents the line after one that opens a body by two spaces: a `theme`, `def`,
  `site` or `struct` header with or without a trailing `:` or comment, a `level`, `raw_repeat` or
  `@edition` line inside one, and an `assert truth(...) {` line with a comment after its `{`.
  Enter outdented every line it opened, so the line after a body line started one level left of
  it and the line after a header at column 0, and a new `.crn` file indented four spaces, VS
  Code's default, where Cairn reads two per level.

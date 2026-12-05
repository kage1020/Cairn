- *(core)* A lock whose shape the schema refuses is named in the reader's terms: a file that is not
  a mapping is `expected a lockfile document`, and a value where a mapping goes, such as
  `target: x`, names the keys the mapping takes, where the message named an internal type
  (`expected struct LockfileProbe`). A suggestion that holds a backtick is quoted with `"…"`, since
  a code span around it would end at its first backtick.
- *(cli)* `--help` describes what a command prints rather than the types behind it, and shows the
  `cairn info --editions` default as it is typed, `java,bedrock`; the exit-code sentence names an
  unknown edition among the usage errors. `cairn docs PAGE TITLE` takes a title written without the
  backticks of its code spans, as a reader types a citation: `"The verified target row"` prints
  ``The `verified target` row``.

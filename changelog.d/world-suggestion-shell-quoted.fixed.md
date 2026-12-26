- *(cli)* `cairn install` writes the `--world` it offers for a folder with no `level.dat` as an
  argument the shell reads back as that folder: in single quotes when the path holds anything but
  letters, digits and `/._-`, or on Windows in double quotes. A name holding `$`, a backtick or `\`
  was wrapped in double quotes, where a POSIX shell still expands or escapes them. On Windows, a
  path holding `$`, a backtick, `%` or a curly double quote, which PowerShell or `cmd` still reads
  inside double quotes, is offered as the folder alone rather than as an argument. One that starts
  with `-`, which `cairn` took for a flag, is offered from the current folder, as `./-castle`.
- *(cli, formats)* The command `cairn import` names in its closing note quotes the source's path the
  same way, so one with a space, a quote or a leading `-` runs as pasted, and so do the `--lock` a
  note of `cairn info` names and the `.lock` path offered for a `--lock` ending in `.crn`.
  `cairn install` offers a name that starts with `-` as `--name=-x`.
- *(cli, core)* A path or name an install refusal quotes no longer nests its quotes with the
  message's: one holding a backtick is quoted in double quotes, as a suggestion holding one already
  was, and a suggestion or path holding a double quote too is fenced by a longer run of backticks
  in place of being printed bare.

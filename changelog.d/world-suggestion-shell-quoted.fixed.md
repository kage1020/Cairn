- *(cli)* `cairn install` writes the `--world` it offers for a folder with no `level.dat` as an
  argument the shell reads back as that folder: in single quotes when the path holds anything but
  letters, digits and `/._-`, or on Windows in double quotes. A name holding `$`, a backtick or `\`
  was wrapped in double quotes, where a POSIX shell still expands or escapes them. The refusal's
  own quotes no longer nest with the path's: a path holding a backtick is quoted in double quotes,
  as a suggestion holding one already was.

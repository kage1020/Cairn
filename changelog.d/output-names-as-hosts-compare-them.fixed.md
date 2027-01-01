- *(core)* `E_OUTPUT_NAME_COLLISION` compared artifact names by lower-casing them alone, so two
  place ids spelled `café`, one with `é` and one with `e` and a combining accent, passed
  `cairn check` and then wrote one file over the other on macOS, whose default file systems take
  them for one name. Names are now compared by Unicode's canonical caseless match on every host,
  and the note shows the code points of two spellings that print alike.
- *(core)* A struct, site, place id or walkway whose name took more than 239 bytes in UTF-8 passed
  `cairn check` and then failed to compile to `.mcstructure`, since its file name, with the
  extension and the `.tmp` or `.bak` it is written through, passed the 255 bytes a file name holds.
  It is now `E_OUTPUT_NAME_TOO_LONG` from `cairn check` and every build, with a note on what to
  shorten.
- *(core)* `cairn import` named a body after a file or region however long its name, so a source
  it wrote could fail to compile. A body's name is now cut so that it and its chunks' names take at
  most 239 bytes.
- *(cli)* In an output directory that ignores case, `cairn compile` compares its artifacts with one
  another, and its `--lock` with them, by the same caseless match.

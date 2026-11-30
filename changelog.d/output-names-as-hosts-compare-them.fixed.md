- *(core)* `E_OUTPUT_NAME_COLLISION` compared artifact names by lower-casing them alone, so two
  place ids spelled `café` with `é` and with `e` and a combining accent, or `σx` and `ςx`, built on
  Linux and wrote one file over the other on macOS or Windows. Names are now compared ignoring case
  and Unicode normalization, as Unicode's canonical caseless match, on every host, and the note
  shows the code points of two spellings that print alike. A compile into a directory that ignores
  case compares its lockfile with its artifacts the same way.
- *(core)* A struct, site, place id or walkway whose name took more than 239 bytes in UTF-8 passed
  `cairn check` and then failed to compile, since its file name, with its extension and the `.tmp`
  or `.bak` it is written through, would pass the 255 bytes a file name holds. It is now refused as
  `E_OUTPUT_NAME_TOO_LONG` by `cairn check` and every build, with a note on what to shorten.

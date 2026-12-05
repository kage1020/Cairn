- *(core)* Names one under Unicode case folding and normalization, such as `σx` and `ςx`,
  `straße` and `strasse`, or `café` spelled with `é` and with `e` and a combining accent, are now
  one name to `E_OUTPUT_NAME_COLLISION`, so a source that writes two of them as structs, place ids
  or walkways no longer checks. Rename one of them.
- *(core)* A struct, site, place id or walkway whose artifact name takes more than 239 bytes in
  UTF-8 is refused as the new `E_OUTPUT_NAME_TOO_LONG`, so a name of 240 to 247 bytes that
  compiled to `.nbt`, or a site name past 239 bytes a build never wrote as a file, no longer
  checks.
  - New variant `DiagnosticCode::OutputNameTooLong`.

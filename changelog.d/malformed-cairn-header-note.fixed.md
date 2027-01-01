- *(core)* An `E_PARSE` under an `@cairn` header whose value is no language version, such as
  `@cairn 2026.13` or `@cairn banana`, no longer carries a note that the build cannot judge the
  version gap. Only a header naming a version later than the build adds a note to `E_PARSE`; a
  malformed one is `W_INVALID_CAIRN_VERSION` once the source parses.

- *(core)* `resolve::UnsupportedEntry` has a new field, `states`, the palette entry's `key=value`
  pairs, which `resolve::UnsupportedReason::StatesUnmapped` no longer has. `cairn info --format
  json` carries `states` on every `unsupported_entries` element, and the note about an entry names
  it as `id[states]`, since an entry's answer depends on its states.

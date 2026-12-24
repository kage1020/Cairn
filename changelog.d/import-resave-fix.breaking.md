- *(core)* `transliterate::Stamp` and `transliterate::TransliterateError::Refused` gain
  `saved_there`, whether the file was saved at the stamped version, so a literal of either, or a
  pattern of `Refused` with no `..`, no longer compiles without it.

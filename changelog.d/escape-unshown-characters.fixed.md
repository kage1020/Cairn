- *(core)* A message that quotes an `@cairn` or `@requires` value, a place id or a lock's refused
  key, variant or identifier writes each control, format and whitespace character other than a
  space as its escape (`\u{7f}`, `\u{202e}`, `\n`), so a character that prints as nothing still
  shows, and a line break or bidirectional control in a received lock cannot add or reorder a line
  of `cairn info`'s or `cairn compile`'s output. `E_PARSE` names a format character such as U+200B
  or U+202E by its code point alone, as it does a control character.

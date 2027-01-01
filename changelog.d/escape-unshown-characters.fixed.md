- *(core, redstone)* A message that quotes an `@cairn` or `@requires` value, a member's `id=` or a
  value that names one (an `east_of=` or `north_of=`, a patch's `[id=]`, a suggested port, beam
  anchor or villager), a selector's string value, or a lock's refused key, variant or identifier
  writes each control, format and whitespace character other than a space as its escape, such as
  `\u{7f}`, `\u{202e}` or `\n`, so a character that prints as nothing still shows, and a line break
  or bidirectional control in a source or a received lock cannot add or reorder a line of `cairn
  check`'s, `cairn info`'s or `cairn compile`'s output (`spec/lint` "Quoting source text"). `E_PARSE`
  names a format character such as U+200B or U+202E by its code point alone, as it does a control
  character.

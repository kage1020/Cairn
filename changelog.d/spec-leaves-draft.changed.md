- *(spec)* The specification leaves draft as `2027.1`, and with it M3 is reached: every example
  compiles clean for Java and loads in Minecraft. `.crn` syntax (chapters 5 to 9 and §10.7), the
  flags, JSON schemas and exit codes of `cairn compile`, `check` and `info`, the language server's
  `cairn.info` and `cairn.diffBlocks`, the diagnostic codes and the tier-1 material vocabulary now
  break only after a release that warns with `W_DEPRECATED`. Syntax a section flags subject to
  change stays Evolving until the compiler builds it. From now on the specification carries the
  version of the monthly minor that ships it, and a file written against it may declare
  `@cairn 2027.1`; an existing `@cairn 2026.06` stays valid provenance.

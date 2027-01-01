- *(core,redstone)* A `circuit` line whose `region=` or `void=` reserves nothing is
  `E_INVALID_MEMBER` in every scope, a `def` no `place` reaches and a `struct` lowering skips for
  having no `size=` or too large a footprint included. Such a line was accepted there without a
  finding unless its scope had logic and the run laid its circuit, which `cairn lower` without
  `--edition` never does, and placement then reported it as `E_NO_CIRCUIT_REGION`. A source with
  one now fails `cairn check`, `cairn compile` and `cairn lower`. Its `region=` faults are worded
  as its `void=` ones are, with the reason and a `Fix:` note.

- *(core)* `block_array::UnknownId` has a new field, `retired`, set for an id only releases older
  than any target used, so a struct literal naming every field no longer compiles: add
  `retired: false`. `diagnostic::DiagnosticData::UnknownId` has it too. `block_array::TargetRegistry`
  has the new provided method `retired_spellings` that fills it.

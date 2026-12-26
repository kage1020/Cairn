- *(core)* `block_array::UnknownId` and `check::DiagnosticData::UnknownId` have a new field,
  `refused`, each alias and the suggestion with the written pairs it does not take, so a struct
  literal naming every field no longer compiles: add `refused: Vec::new()`.

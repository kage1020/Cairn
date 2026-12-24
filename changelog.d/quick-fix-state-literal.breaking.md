- *(core)* `block_array::UnknownId` and `check::DiagnosticData::UnknownId` have a new field,
  `refused`, the written pairs each alias and the suggestion do not take, by id, so a struct literal
  naming every field no longer compiles: add `refused: BTreeMap::new()`.

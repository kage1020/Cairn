- *(core)* `block_array::UnknownId` has a new field, `shared`, the blocks the Bedrock state map
  writes the id as alongside others, with the material tokens that build it, so a struct literal
  naming every field no longer compiles: add `shared: None`. `block_array::TargetRegistry` has the
  new provided method `shared_spelling` that fills it, and `block_array::SharedSpelling`, built
  with `SharedSpelling::new`, is the type it returns.
- *(core)* `resolve::UnsupportedReason::AbsentFromEdition` has a new field, `shared`, the blocks
  the Bedrock state map writes the entry as together with others, so a pattern or literal naming
  every field no longer compiles. `cairn info --format json` carries it on each
  `absent_from_edition` entry.

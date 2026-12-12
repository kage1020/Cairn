- *(core)* `diagnose_parse_failure` takes a fourth argument, the `Option<&dyn TokenVocabulary>` a
  slot row's block id is answered from, and `check::check_with_intended_targets` a sixth, the
  `&dyn TokenVocabulary` a word bound where a token belongs is answered from.
- *(core)* `block_array::EditionTables` has the new `suggest::TokenVocabulary` as a supertrait, so
  an implementor also lists the tokens its packs name.
- *(core)* `ParseError` gains `BlockIdInSlotRow`, which a slot row binding a block id is now refused
  with instead of `ParseError::Syntax`.
- *(core)* With no vocabulary, as through `resolve::resolve`, `E_UNKNOWN_SLOT_TARGET` no longer
  offers a word as a token; `resolve::resolve_suggesting` answers it from one.

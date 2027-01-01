- *(core)* `diagnose_parse_failure` takes a fourth argument, the `&dyn TokenVocabulary` a slot
  row's block id is answered from, and `check::check_with_intended_targets` a sixth, the one a word
  bound where a token belongs is answered from. `suggest::NoTokens` is the vocabulary that names
  nothing.
- *(core)* `block_array::EditionTables` has the new `suggest::TokenVocabulary` as a supertrait, so
  an implementor also says which tokens its packs name (`names`, `abstract_tokens`) and what each
  edition reads a block id as (`readings`, as `suggest::IdReading`).
- *(core)* `ParseError` gains `BlockIdInSlotRow`, which a slot row binding a block id is now refused
  with instead of `ParseError::Syntax`. Its `user_message()` and `Display` offer a canonical token
  in general, no longer `@stone` for `minecraft:stone`.
- *(core)* With no vocabulary, as through `resolve::resolve` and `check::check`,
  `E_UNKNOWN_SLOT_TARGET` no longer offers a word as a token; `resolve::resolve_suggesting`
  answers it from one.

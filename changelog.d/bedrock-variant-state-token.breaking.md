- *(core)* `block_array::UnknownId` has a new field, `token_writes`, which says whether the
  target's state map writes the id's canonical token apart, so a struct literal naming every field
  no longer compiles: add `token_writes: false`. Where it is set, `aliases` is empty and
  `suggestion` is `None`. `block_array::TargetRegistry` has the new provided method
  `native_state`, which returns the new `block_array::NativeState`, whose pairs are each a new
  `block_array::NativePair`.

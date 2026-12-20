- *(core)* `block_array::UnknownId` has a new field, `token_writes`, which says whether the target
  writes the id's canonical token under an id it shares, so a struct literal naming every field no
  longer compiles: add `token_writes: false`. `block_array::TargetRegistry` has the new provided
  method `native_state`, which returns the new `block_array::NativeState`.

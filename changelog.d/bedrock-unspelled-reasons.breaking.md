- *(formats)* `registry::VersionStates::canonical_spelling` returns
  `Result<CanonicalSpelling, NoCanonicalSpelling>` instead of an `Option`, so a caller matching on
  `None` no longer compiles. The new `registry::NoCanonicalSpelling` says why there is no canonical
  state: none is written as the entry, a block's states are not searched, the target declares none
  of the ids that spell it, or the map refuses the id alone, with its `StateRefusal`.

- *(formats)* On Bedrock, `@stone_stairs` and `@snow` build other blocks than they did: Java's stone
  stairs and snow layer, where they built Bedrock's blocks of those IDs, cobblestone stairs and a
  full snow block. Bind `@cobblestone_stairs` or `@snow_block` to keep the block, or name it in a
  raw member, which still writes the ID it is given.

  Listed here rather than as a fix under `spec/compatibility` "What is not covered by tier":
  `spec/materials-themes` "Canonical vocabulary" wrote a token under its own ID wherever the target
  declares that ID, so the build did what the spec said, and the spec changed.

- *(core)* `TargetRegistry::respelled` is asked of every block a token names, an ID the target
  declares and an unpinned lowering included, where it was asked only of an ID the pinned target
  does not declare. A registry of your own answers `None` for a block it writes under its own ID.

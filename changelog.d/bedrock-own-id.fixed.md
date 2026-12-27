- *(formats)* `@stone_stairs` and `@snow` build Java's blocks of those names on Bedrock, which
  gives their IDs to cobblestone stairs and a full snow block. Bedrock's stone stairs are
  `normal_stone_stairs` and its snow layer `snow_layer`, so `@stone_stairs` built the same block as
  `@cobblestone_stairs`, `@snow` the same as `@snow_block`, and `@snow[layers=3]` was
  `E_STATE_DOMAIN`. `cairn info` names the ID each is written under, and a registry pack whose
  state map gives such a block no one Bedrock ID of its own is refused
- *(core)* The finding on a canonical token in a raw member's `mat=` offers the ID the target writes
  the token's block under, `minecraft:normal_stone_stairs` for `@stone_stairs` on Bedrock, and none
  where no one ID places it. It offered `minecraft:<token>` whatever the target.

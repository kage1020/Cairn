- *(core)* `E_UNKNOWN_SLOT_TARGET` offers a word as a token only when the built-in packs name it, as
  written or in lower case, and otherwise the member form or the token nearest it, or nothing, so
  `stne` is answered with `@stone` and `Oak_Planks` with `@oak_planks` instead of `@stne` and
  `@Oak_Planks`, which name no block.
- *(core)* A slot row binding a block id offers the id's path as a token only when it is a canonical
  block, else the one canonical block the Bedrock pack writes as the id, so
  `minecraft:darkoak_standing_sign` is answered with `@dark_oak_sign`, not `@darkoak_standing_sign`.

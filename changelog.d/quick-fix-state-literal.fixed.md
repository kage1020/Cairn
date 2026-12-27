- *(lsp)* The quick-fixes for an `E_UNKNOWN_ID` leave out the pairs of the state literal written
  after the id that the alias or the nearest block does not take, and name them in their title:
  `@stonebrick[stone_brick_type=mossy]` on Bedrock 1.21.60 becomes `@stone_bricks`. They kept the
  whole literal, so every fix traded the error for an `E_STATE_DOMAIN`, or for an
  `E_STATE_UNMAPPED` on a block that takes no state. A fix that drops a pair is never preferred,
  and none is offered once a pair it would drop is no longer written. The `unknown_id` payload
  lists each such block and its pairs under `refused`.

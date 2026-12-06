- *(formats)* `cairn import` no longer refuses a whole `.litematic` when one region holds no block
  other than `minecraft:air`. Such a region is left out with a `W_SEMANTIC_LOSS` naming it, in place
  of its structure voids, still takes its name so the other bodies keep theirs, and is no body
  `cairn diff-blocks` compares or lays out, so its corner no longer shifts the regions laid as one.
  A file whose every body is such a body is still refused, now naming each body, saying that a
  scope of air alone does not build and how to fix it. In the library, `decode_structure` leaves
  such a body out of `units` and records it as `LossKind::AirOnly`, `import_raw` refuses a file of
  no other body with `ImportError::AirOnly` in place of `ImportError::Transliterate`, and
  `BlockGrid::holds_block` is new. A `.mcstructure`'s `block_position_data` loss now follows its
  other Bedrock losses, in the order the spec lists them.

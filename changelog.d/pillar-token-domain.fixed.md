- *(core)* A `beam` bound to `@quartz_block` or `@purpur_block` on Bedrock 1.21.0 is
  `E_INCOMPATIBLE_MATERIAL` and built from `@beam.default`, as on every other target, rather than
  written as a quartz or purpur pillar the source never named: the pillar test and the check on the
  states lowering derives read a block a canonical token's binding names as the token's own block,
  not as every block Bedrock writes under its id.

- *(core)* A `beam` bound to `@quartz_block` or `@purpur_block` is refused with
  `E_INCOMPATIBLE_MATERIAL` on Bedrock 1.21.0 as on every other target, instead of being built as a
  quartz or purpur pillar the source never named: the pillar test and the check on the states
  lowering derives read a canonical token's own block, not every block Bedrock writes under its id.

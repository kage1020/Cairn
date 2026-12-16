- *(core)* `E_UNKNOWN_ID` names another edition's spelling of a block from the Bedrock state map,
  with the block's states: a raw `redstone_wall_torch[facing=north,lit=false]` on Bedrock is
  answered with `unlit_redstone_torch[facing=north,lit=false]`, and Bedrock's `oak_double_slab` on
  Java with `oak_slab[type=double]`, where the note used to find no candidate. The payload carries
  it as `mapped`, and the language server offers it as a quick-fix, preferred only when it is the
  one answer and keeps every state the line wrote.
- *(formats)* The Java pack lists Bedrock's placeholder blocks and unused variants, such as
  `info_update`, `unknown`, `invisible_bedrock` and `deprecated_anvil`, as blocks only Bedrock
  has, so `E_UNKNOWN_ID` gives the reason. `cairn info`'s portability row answers an unsupported
  entry from the state map too.

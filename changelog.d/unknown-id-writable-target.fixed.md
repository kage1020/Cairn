- *(formats)* On Bedrock, the version note of `E_UNKNOWN_ID` names only a target whose state map
  has a form for the block, so `@skeleton_skull` at 1.21.0 is sent to 1.21.60 rather than to
  1.21.40, whose palette lists the block but which refuses it as `E_STATE_UNMAPPED`. The payload's
  `since` and `until` count the same targets, and so do the `inferred range` row of `cairn info`
  and `E_REQUIRES_CONFLICT`, which read them.

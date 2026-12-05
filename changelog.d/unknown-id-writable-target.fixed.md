- *(formats)* On Bedrock, `E_UNKNOWN_ID` names only targets that write the block: their palette
  declares it and their state map has a form for it. `@skeleton_skull` at 1.21.0 is sent to 1.21.60
  rather than to 1.21.40, which refuses it as `E_STATE_UNMAPPED`, and the `@requires` floor the note
  offers is the first release that writes it. The payload's `since` and `until` count the same
  targets, and so do the `inferred range` row of `cairn info` and `E_REQUIRES_CONFLICT`, which read
  them; their messages say "writes" where they said "declares". An ID no target writes gets the
  nearest-spelling answer of an ID no version declares.

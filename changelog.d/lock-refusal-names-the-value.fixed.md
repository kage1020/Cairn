- *(core)* A lock value the reader refuses is named by its field path and the line and column where
  it starts, for a hash, a `cairn_version` and an `mc_version` as for every other value. The
  refusal says what the field holds rather than the integer type it is read into: a whole
  `lock_schema_version` or `data_version` with the range it is read in, an `origin` or `dims` of
  three whole numbers, and `java` or `bedrock` for an edition of any type.

- *(core)* A lock value the reader refuses is named by its field path and the line and column where
  it starts, a `lock_schema_version` of `0`, a hash, a `cairn_version` and an `mc_version`
  included. A value of the wrong kind is refused saying what the field holds rather than the
  integer type it is read into: a whole `lock_schema_version` or `data_version` with the range it
  is read in, an `origin` or `dims` of three whole numbers, and `java` or `bedrock` for an edition,
  whether it is null, a number, a list, a map or a tag on a value. A number is read as its YAML
  tag types it, as `spec/versioning-editions` "Provenance and lock" now says: `!!int "4189"` and
  `[-0, 1, 1]` are read, while `!!str 1`, `!!float 1` or a tag of the document's own on a number
  is refused, so `lock_schema_version: !!str 5` reads as malformed rather than as a newer schema.
  No lock `cairn compile` writes is spelled either way. JSON no longer reads an edition written as
  the map `{"java": null}`, which no registry pack or evaluation record holds.

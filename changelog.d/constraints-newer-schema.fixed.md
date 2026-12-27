- *(formats)* `parse_constraints` refuses a constraint catalog of a newer schema that adds a table
  or a key with `ConstraintsError::UnsupportedSchemaVersion`, as it does one that adds none, where
  it answered that the catalog does not parse.

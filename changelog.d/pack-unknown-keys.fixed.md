- *(formats)* `registry::load_from_dir` refuses a key that `pack.json`, `data_versions`,
  `materials`, `aliases` or `absent` does not declare, as the other tables already did, so a
  misspelled `"blocks"` no longer loads a pack that checks no id. It also refuses a component file
  outside the pack directory, by its path or through a link, and a table of a newer schema is
  refused for its `schema_version` even when it adds keys

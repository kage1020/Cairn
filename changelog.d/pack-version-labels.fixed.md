- *(formats)* `registry::load_from_dir` refuses a `data_versions` label that is no version, such as
  `latest`, `27,1` or `"1.22 "`, which no `--target` or `@requires` could name or tell apart, and a
  `data_version` or `block_version` below 1. `resolve::validate_version_label` is the check
  `@requires` runs on a label

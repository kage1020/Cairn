- *(cli,formats)* A `--target` the edition does not ship is reported after the file's findings even
  where the build also loses a scope: `cairn check --edition E --target V` and `cairn compile`
  printed `E_PARTIAL_BUILD` instead, counting scopes at a target that pins no version.
  `Lowered::verdict` weighs the target first, so `cairn compile` also reports it after an error
  finding or an `E_REQUIRES_CONFLICT`, where it printed those alone.
- *(wasm)* The playground's `compile` reports an unshipped target beside an error finding or an
  `E_REQUIRES_CONFLICT` too.

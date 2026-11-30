- *(cli)* A `--target` the edition does not ship is reported after the file's findings even where
  the build also loses a scope: `cairn check --edition E --target V` and `cairn compile` printed
  `E_PARTIAL_BUILD` instead, counting scopes at a target that pins no version, and `compile`
  printed nothing past an error finding. The playground reports the target beside an error finding
  too, and answers no IR for it.

- *(core)* A `raw_repeat` whose raw members all stand under `@edition` guards is dropped by a build
  that drops them all, rather than refused as empty: unpinned `cairn lower` and `cairn info` build
  a repeat over both editions' guarded lines, and a repeat over Bedrock's lines alone writes nothing
  on Java, as its guarded lines do.
- *(core)* An unpinned check, `cairn lower` without `--edition` and the language server report a
  finding on a line only one edition's build reads from that edition's lowering: a `raw_repeat`
  whose raw members all stand under its guards, a line indented under a guarded one, and a `trade`
  of a villager only its guards hold.

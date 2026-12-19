- *(formats)* `cairn check` with no `--edition` builds each edition's circuits once, and the
  language server with no `cairn.edition` synthesizes them once. The errors added when every
  edition refuses the source are read from the circuits already built. A source with no error,
  warnings or not, no longer builds Java's circuits twice, assertions included, and a source only
  Java refuses no longer builds Bedrock's twice.

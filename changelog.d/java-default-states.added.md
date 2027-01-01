- *(formats)* The built-in Java pack carries `defaults.json`, each block's default state at each
  targetable version, extracted from the same `--reports` as its block tables. `cairn diff-blocks`
  and the language server's `cairn.diffBlocks` read a property a Java lift leaves out at that
  default, as the game places it, so a lift whose stairs, doors or logs face the default way where
  the structure turns them now counts against `state_accuracy`, with a region and an `edit` line
  that writes the state, where it scored 1.000 and "no cell differs" before. A default can move
  between versions: a bare standing sign or banner faces `rotation=0` up to 1.21.4 and
  `rotation=8` at 26.3, and each structure is compared at its own stamp's.

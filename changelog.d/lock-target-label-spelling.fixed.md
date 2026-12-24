- *(cli)* `W_PREVIOUSLY_VERIFIED_TARGET` compares the lock's `mc_version` with the target's as
  versions, not as text, so a lock naming `1.21.0` no longer warns of a change under
  `--target 1.21`.

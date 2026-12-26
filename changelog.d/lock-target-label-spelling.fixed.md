- *(cli)* `W_PREVIOUSLY_VERIFIED_TARGET` compares the lock's `mc_version` with the target's as
  versions, not as text, so a lock naming `1.21.0` no longer warns of a change under
  `--target 1.21`.
- *(cli)* `W_SEMANTIC_SENSITIVITY` places a pre-release a lock records, such as `1.21-rc1`, at its
  release. It took the version for an unknown one and named every sensitive member.

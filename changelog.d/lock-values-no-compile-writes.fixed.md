- *(core)* The lock reader refuses an upper-case hash and an `mc_version` outside printable
  ASCII, values no compile writes. A `source_hash` in upper-case hex named the same digest as the
  compiler's spelling yet read as `source changed`; every hash in a lock now has to be lower-case
  hex. An `mc_version` holding a bidirectional control such as U+202E was printed raw in
  `W_PREVIOUSLY_VERIFIED_TARGET` and the `verified target` row, reordering what a terminal shows;
  an `mc_version` now has to be printable ASCII, as every version table spells its labels. A
  `cairn_version` with whitespace after the release is refused too: the `verified target` row
  prints it, where a line break added blank lines to the report.
- *(cli)* `cairn compile` says the target of a lockfile it refuses as invalid is not compared with
  this build's, as it already did for one it cannot read.

- *(formats)* `PackFiles` gains `defaults` and is now `#[non_exhaustive]`, so the next field
  costs no second break; a struct literal of it no longer compiles outside the crate. The built-in
  Java pack's hash moves with `defaults.json`, so a lock written for a Java target before records
  another `registry_pack_hash`.
- *(formats)* `DecodedStructure::bodies` is replaced by `DecodedStructure::compared_bodies`,
  whose `ComparedBodies::as_bodies` gives the bodies `voxel_diff::compare` and `voxel_diff::diff`
  take, on Java with the default states attached.
- *(formats)* `cairn diff-blocks` and the language server's `cairn.diffBlocks` can score a Java
  lift lower than before: a property the lift leaves out is read at its block's default state
  rather than left uncompared, so a lift whose blocks turn another way than the file's can fall
  below the `state_accuracy` threshold it met.

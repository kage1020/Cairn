- *(formats)* `build::every_edition::refused_by_every_edition` takes a
  `build::circuits::EveryEdition`, the circuit findings of a build that weighed every edition, in
  place of a `CircuitStage`, and reads each edition's circuit errors from it. A call passing a
  `CircuitStage` no longer compiles: pass what `every_edition()` returns on
  `EditionCircuits::build(&ir, None, None, stage)`, which is `None` for a build pinned to one
  edition.

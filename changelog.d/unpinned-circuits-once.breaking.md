- *(formats)* `build::every_edition::refused_by_every_edition` takes the unpinned check's
  `build::circuits::EditionCircuits` in place of a `CircuitStage`, and reads each edition's circuit
  errors from it. `EditionCircuits::build` builds them, `reported` gives what `check_circuits`
  returns, and `of` gives one edition's findings.

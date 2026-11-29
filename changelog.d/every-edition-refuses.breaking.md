- *(cli,lsp)* A source every edition refuses, each with errors of its own, now fails an unpinned
  `cairn check` with exit 1 where it passed with exit 0, and the language server marks those errors
  when nothing is pinned. So does a source whose theme variants each lack a slot it reads that only
  the other declares, which the edition-variant softening of `E_UNRESOLVED_SLOT` let through.
  `spec/lint` "Error vs warning" states when each edition's errors are reported.

  Listed here rather than as a fix under `spec/compatibility` C.4: the spec reported only the
  findings every edition raises at the same place, so the check did what the spec said, and the
  spec changed.

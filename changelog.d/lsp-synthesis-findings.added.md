- *(lsp)* The diagnostics synthesize each scope's `logic` lines and bindings under every pin, and
  report what synthesis finds where the passes before it report no error. A misspelt signal
  (`E_LOGIC_UNBOUND_SIGNAL`), a cycle of `logic` lines (`E_LOGIC_CYCLE`) and the other `E_LOGIC_`
  codes, which `cairn check` and `cairn compile` refuse a source for, the `W_LOGIC_` warnings and
  the `E_SIM_ASSERTION_FAILED` of an `assert latency` whose end does not depend on its start,
  showed as a clean file in the editor. The server still lays no circuit, so the codes of the
  passes after synthesis stay with the command line.
- *(spec)* `spec/lint` "Materials and targets" and `spec/redstone` "Connection to the IR and
  phases" say the language server reports the findings of synthesis, which takes no edition and
  lays nothing, where they said it raised none of the Redstone codes.

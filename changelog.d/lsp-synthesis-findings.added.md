- *(lsp)* The diagnostics synthesize each scope's `logic` lines and bindings under every pin, and
  report what synthesis finds where no other error is reported. A misspelt signal
  (`E_LOGIC_UNBOUND_SIGNAL`), a cycle of `logic` lines (`E_LOGIC_CYCLE`) and the other `E_LOGIC_`
  and `W_LOGIC_` codes, which `cairn check` and `cairn compile` refuse a source for, showed as a
  clean file in the editor. The server still lays no circuit, so the codes of the passes after
  synthesis stay with the command line.
- *(spec)* `spec/lint` "Materials and targets" and `spec/redstone` "Connection to the IR and
  phases" say the language server reports the findings of synthesis, which takes no edition and
  lays nothing, in place of none of the Redstone codes.

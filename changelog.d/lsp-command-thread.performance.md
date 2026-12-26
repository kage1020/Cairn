- *(lsp)* `cairn.info` and `cairn.diffBlocks` run on a thread of their own, so completion,
  quick-fixes and new diagnostics no longer wait for the build a command makes. A command the client
  cancels before it runs is answered `RequestCancelled`.

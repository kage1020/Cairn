- *(lsp)* Hover is answered on a thread of its own, which lowers a document on the first hover
  that shows a member's state and keeps that lowering for the hovers after it while the document's
  text stays the same. A request other than a hover sent behind it is no longer kept waiting while
  it lowers a large build for both editions, and once the client sends `exit`, neither that thread
  nor the diagnostics thread starts on what is still queued.

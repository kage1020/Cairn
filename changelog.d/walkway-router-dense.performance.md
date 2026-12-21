- *(core)* A walkway that detours round a placement is searched over arrays laid over the search
  rectangle, with a queue bucketed by step count, instead of hash maps and a heap holding every
  state it ever queued. It lays the same strip, and a detour at the router's 4,000,000-cell cap
  that took about 32 seconds and 2.1 GB to lower in a release build now takes a `cairn check` of
  about 2.4 seconds and 156 MB, in `cairn check`, `cairn compile`, `cairn info` and the language
  server alike.

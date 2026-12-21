- *(core)* A walkway that detours round a placement is searched over arrays laid over the search
  rectangle, with a queue bucketed by step count, instead of hash maps and a heap holding every
  state it ever queued. It lays the same strip. A release `cairn check` of a site whose detour
  reaches the router's 4,000,000-cell cap, which took about 32 seconds and 2.1 GB, now takes 2.4
  seconds and 156 MB, and `cairn compile`, `cairn info` and the language server run the same search.

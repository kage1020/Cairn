- *(core)* A walkway that detours round a placement is searched over tiles of the search rectangle,
  each laid when the search first reaches it, with a queue taken one step count at a time and
  bucketed by turns, instead of hash maps and a heap holding every state it ever queued. It lays the
  same strip. A release `cairn check` of a site whose detour reaches the router's 4,000,000-cell cap
  went from 104 seconds and 2.1 GB to 2.0 seconds and 168 MB, and a short detour holds what it
  explores however wide its walk plane is. `cairn compile`, `cairn info`, `cairn lower`, the language
  server and the playground run the same search.

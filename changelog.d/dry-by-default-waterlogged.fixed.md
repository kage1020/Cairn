- *(core)* A coral, coral fan, coral wall fan, `conduit` or `sea_pickle` that no water `fill`
  reaches is written `waterlogged=false` on Java. Its palette entry left the state out, and the
  game places these blocks waterlogged by default, so the structure loaded with water in each,
  though nothing in the source poured any there. A raw member's block still keeps its state as
  written, at the game's default where it leaves `waterlogged` out.

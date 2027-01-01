- *(core)* A coral, coral fan, coral wall fan, `conduit` or `sea_pickle` that no water `fill`
  reaches is written `waterlogged=false`, a `connect` walkway's included, on Java and Bedrock alike.
  Its palette entry left the state out, and the game places these blocks waterlogged by default, so
  the structure loaded with water in each, though nothing in the source poured any there. A raw
  member's block still keeps its state as written, waterlogged where it leaves `waterlogged` out.
- *(core)* `W_WATER_SPILL` warns of a raw member's block that leaves `waterlogged` out where the
  target places it waterlogged, as it does of one written `waterlogged=true`.

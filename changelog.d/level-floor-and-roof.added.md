- *(core)* A `floor` under a raised `level` is laid on that level's base row: inside the room where
  the walls below reach the row, over the whole footprint where they end under it, and between the
  slopes in an attic. It raises the volume to its own row when it lies over every wall.
- *(core)* A `roof` under the highest `level` is built, seated on the tallest walls, in a struct
  whose body writes none. One over a lower storey stays a `W_DEFERRED_MEMBER`.

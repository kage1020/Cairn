- *(core)* `staircase at=inside.<side> offset=N` climbs the inside of a wall from its own level to the
  next one, or to the level `to_level=` names, a step to each row, and `ladder` climbs the same way
  in one column. Both cut their way through the floors between, leaving the headroom a player needs,
  and refuse a place where the steps do not fit, a door opens onto them or a roof is in the way.
  `facing=left` climbs a staircase the other way along its wall. The `watchtower`, `themed-tower` and
  `townhouse` examples show them.
- *(core)* `stairs`, `stairway`, `stairwell` and `steps` are answered with `staircase`, in place of
  the nearest keyword.

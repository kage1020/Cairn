- *(core)* The suggested patch of `cairn diff-blocks` also tries, for a missing or replaced region,
  the member nearest it that builds its block, as for a missing region. A row of windows one short
  leaves cells the walls build, so its region names the walls; the patch now tries the windows'
  `repeat=` there too, and finds it after a fix to the walls themselves.

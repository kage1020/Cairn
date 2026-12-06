- *(core)* The suggested patch of `cairn diff-blocks` also tries a missing or replaced region with
  the member nearest it, at any distance, that builds its block, read as a missing region. A row of
  windows one short leaves cells the walls build, so its region names the walls; the patch now
  tries the windows' `repeat=` there too, even once an earlier line has fixed the walls.

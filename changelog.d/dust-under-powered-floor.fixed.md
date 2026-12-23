- *(redstone)* Place-and-route keeps dust out of the layer under the top one beneath a floor-row
  block that powers the block under it whole: a pressure plate, a trapped chest, a lectern, a
  detector rail, a sculk sensor or calibrated sculk sensor, an observer with `facing=up`, a lever
  or button with `face=floor` or a lightning rod with `facing=up`. A plate that nothing reads,
  stood over another signal's wire, a riser's dust or a cell's, powered the circuit block under it
  and drove that signal, while `cairn check` passed and `assert truth` held. A pad's own dust still
  runs under its sensor.

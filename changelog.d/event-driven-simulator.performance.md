- *(redstone)* Running a circuit to check `assert truth` and `assert always` repowers only the dust
  a change can reach and offers a tick only to the parts within two steps, face to face, of what
  changed, dust included, instead of repowering every dust and rescanning every part after each
  change. The tick order is unchanged, so every verdict is the same, and the ten-sensor
  `assert always` in a 40×40 struct that added about a second and a half per edition to a check now
  adds under a tenth of a second, in `cairn check`, `cairn compile` and the playground.

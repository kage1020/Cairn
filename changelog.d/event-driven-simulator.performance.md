- *(redstone)* Running a circuit to check `assert truth` and `assert always` repowers only the dust
  a change can reach and offers a tick only to the parts within two blocks of it, instead of
  repowering every dust and rescanning every part after each change. The tick order is unchanged,
  so every verdict is the same, and an `assert always` over ten sensors in a 40×40 struct checks in
  a tenth of a second where it took seconds, in `cairn check`, `cairn compile` and the playground.

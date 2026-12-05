- *(redstone)* `E_LOGIC_CYCLE` names the cycle it found, each signal reading the next, as
  ``depends on itself through the signal graph: `sig.q` reads `sig.p`, which reads `sig.q` ``,
  and notes each other `logic` line of it, naming four lines at most and counting the rest. It is
  reported at the cycle's first line in source order, and once on a line several cycles run
  through. It named only the signal the cycle closes on, at whichever of its lines lowering
  entered it by.
- *(redstone)* `E_LOGIC_UNBOUND_SIGNAL` on a `logic` line no longer offers as a rename the signal
  the line defines or any signal that reads it, directly or through other lines.
- *(core)* An operand missing after `=`, `not` or an infix primitive, or inside grouping
  parentheses, is refused as ``expected a signal after `and`, got end of line``, naming what the
  operand follows and what is there instead. Before anything but a name, it was
  `expected identifier, got …`.

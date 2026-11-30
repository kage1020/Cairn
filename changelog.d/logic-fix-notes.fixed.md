- *(redstone)* `E_LOGIC_CYCLE` names the loop it found, each signal reading the next, as
  ``depends on itself through the signal graph: `sig.q` reads `sig.p`, which reads `sig.q` ``,
  and notes each other `logic` line on the loop. It named only the signal the loop closes on.
- *(redstone)* The signals `E_LOGIC_UNBOUND_SIGNAL` offers to rename a `logic` line's reference to
  leave out the one the line defines and every signal that reads it, since the line would read
  itself back through either. The list offered the line's own signal.
- *(core)* A missing operand in a `logic` expression is refused as
  ``expected a signal after `and`, got end of line``, naming what the operand follows and what
  stands in its place wherever the line goes on. At the end of a line, or before a `)`, a `,`, a
  number or a `{`, it was `expected identifier`.

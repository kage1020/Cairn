- *(redstone)* A `counter` steps on every rise of an operand that holds each change for one stage,
  on both editions. It missed the rise after an off of two ticks in some turns of its tile, and in a
  built circuit after a longer one too, where the wire its output ran back by took a buffer
  repeater. Its output now changes three ticks after the operand, one sooner than before, its tile
  is smaller, and it holds up to five stages.
- *(redstone)* A circuit that holds a `counter` fits `void=3`, as any other does.
- *(redstone)* A `latch` or a `counter` whose operand pulses while the circuit comes to rest is
  built off. `latch(set=edge_falling(sig.a and sig.b), reset=sig.c)` was built on, with every sensor
  off, and `counter(edge_falling(sig.a and sig.b), 1)` could be one step ahead.

- *(redstone)* A `counter` steps on every rise of an operand that holds each change for one stage,
  on both editions. It missed the rise after an off of two ticks in some turns of its tile, and in a
  built circuit after a longer one too, where the wire its output ran back by took a buffer
  repeater. Its output now changes three ticks after the operand, one sooner than before, its tile
  is smaller, and it holds up to five stages.
- *(redstone)* A circuit that holds a `counter` fits `void=3`, as any other does.

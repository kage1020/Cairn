- *(redstone)* A Java `and` whose rear operand is a sensor left out as `W_DEFERRED_MEMBER`, such
  as an `at=<side>.outside` plate beside a roof whose overhang draws nothing, made delay insertion
  step below strength 0, so `check`, `compile`, `lower --edition`, `synth`, `info`, `diff-blocks`
  and the language server's `cairn.info` panicked in debug builds. That `and` now drives no dust: no
  buffer goes on its net, and the inputs that net feeds are not held to a strength.

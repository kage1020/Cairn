- *(redstone)* Nothing outside the circuit may power an actuator a riser drives, so a source with
  a block that gives power beside such an actuator, or with one that powers a block beside it
  through, no longer checks, whatever member lays that block: a redstone block, a lever, a
  daylight detector or a target beside a lamp, a lever or button hung on the block a lamp stands
  against, or a pressure plate on the floor block beside a lamp at `y=1`. A sensor whose signal
  drives the actuator unchanged, by its binding or through `logic` that only renames it, may still
  stand there. Move the actuator, or the block that gives it power.

  Listed here rather than as a fix under `spec/compatibility` "What is not covered by tier":
  `spec/redstone` "Place-and-route" let a sensor, and with it any block that gives power, stand
  beside such an actuator, so the build did what the spec said, and the spec changed.

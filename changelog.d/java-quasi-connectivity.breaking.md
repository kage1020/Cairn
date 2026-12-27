- *(redstone)* On Java, a driven piston or dispenser takes no power from a block outside the circuit
  through the cell above it, so a source that lets one no longer checks, whatever member lays that
  block: a redstone block, a target, a redstone torch or a daylight detector over the cell above the
  actuator or diagonally over the actuator, or dust that points into that cell. It is refused with
  `E_NO_PORTABLE_IMPL`, as a sensor there already was, with a note at each member that lays such a
  block. Move the block, or guard a hand-built circuit with `@edition java`.

  Listed here rather than as a fix under `spec/compatibility` "What is not covered by tier":
  `spec/redstone` "Edition differences" named sensors as the only blocks that power that cell, so
  the build did what the spec said, and the spec changed.

- *(redstone)* `verify_portable` takes the `ScopedEditionNetlistIr` of the circuit first and no
  `Edition`, which it reads from that netlist. Pass what `compile_edition_netlist` returns.

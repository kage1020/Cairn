- *(core)* `check::weigh_target` takes `other_floors`, the floors a build of the other edition is
  held to, after `floors`, so a call written with five arguments no longer compiles. Pass
  `declared_version_floors(module, edition.other())`: `E_VERSION_CAP` offers the other edition
  only when one of its targets meets them.

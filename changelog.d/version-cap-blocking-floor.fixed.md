- *(core)* When no supported target meets every `@requires` floor, `E_VERSION_CAP` names the floor
  no target meets, and its fix lowers that one. It named the first floor in source order the target
  was below, whose lowering left the build refused.

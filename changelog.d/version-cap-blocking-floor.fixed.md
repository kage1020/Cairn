- *(core)* When no target of the edition meets every `@requires` floor, `E_VERSION_CAP` names the
  first floor none of them meets, and its fix lowers that one. It named the first floor in source
  order the target was below, though no target could build until the floor it now names was
  lowered.

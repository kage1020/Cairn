- *(xtask)* The `tier-1-tokens` and `readme-*` rules of `cargo xtask lint` report a table row that
  names its entry outside a code span, or names none. They passed over it, so a token or a module
  that does not exist could stand there.

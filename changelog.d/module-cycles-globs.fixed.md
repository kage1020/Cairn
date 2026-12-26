- *(xtask)* `cargo xtask lint module-cycles` follows a path that reaches a sibling through a glob, as
  `a::A` does in a module that writes `use super::*`. It read only the paths that open with
  `crate`, `super` or `self`, so two modules could import each other that way.

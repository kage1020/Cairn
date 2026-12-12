- *(core)* With no `--edition` pin, a `walls`, `floor`, `fill`, `window`, `block_display` or
  `hologram` whose slot only a sibling variant of its theme binds builds nothing, and now says so
  with `W_DEFERRED_MEMBER` at its line, as a `roof` built from its default block there already did.
  A `floor` whose slot an abstract token binds is now said to leave its cells air.

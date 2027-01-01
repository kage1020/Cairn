- *(core)* With no `--edition` pin, a `walls`, `floor`, `fill`, `window`, `block_display` or
  `hologram` whose slot only a sibling variant of its theme binds builds nothing, and now says so
  with `W_DEFERRED_MEMBER` at its line, as a `roof` built from its default block there already did.
  A `hologram` there whose own line puts it nowhere is `E_INVALID_MEMBER`, as it is once its slot is
  bound. The `W_ABSTRACT_TOKEN_DEFERRED` on a `floor`, raised when there is no registry pack, now
  says the floor is not laid and its cells stay air.

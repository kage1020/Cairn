- *(core)* A `connect` port names only a `door` or `window` of the `def`'s body or of a `level`
  directly in it, as `spec/components-editing-sites` "Ports and `connect`" says. A `walls` carrying
  the same `id=` as a door no longer makes the reference `E_AMBIGUOUS_PORT`, and a port whose `id=`
  only another member carries is `E_UNRESOLVED_PORT` when the source is checked, naming what that
  member is, rather than a `W_DEFERRED_MEMBER` once the site lowers. `E_AMBIGUOUS_PORT` counts
  only the doors and windows that carry the `id=`, and the fix `E_UNRESOLVED_PORT` offers puts the
  `id=` on a `door` or `window`.

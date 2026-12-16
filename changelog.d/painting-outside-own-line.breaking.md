- *(core)* A `painting` its own line puts partly outside the struct as written, with a `variant=`
  too large for where it hangs, is `E_INVALID_MEMBER`, where it was a `W_DEFERRED_MEMBER` the build
  passed. Every cell of it is judged before the row its line's cell stands on, or the overhang it
  hangs in, waits on another member, so such a painting is refused even then, and so is a
  `variant=` the target has no painting of. An entity at a coordinate triple whose `facing=` is
  missing or not one it takes is refused there too, where it was deferred.

  Listed here rather than as a fix under `spec/compatibility` C.4: `spec/entities` gave such a
  painting `W_DEFERRED_MEMBER`, so the build did what the spec said, and the spec changed.

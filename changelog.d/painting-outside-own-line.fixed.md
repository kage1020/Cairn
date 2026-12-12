- *(core)* A painting its own line puts partly outside the struct as written, with a `variant=` too
  large for where it hangs, is `E_INVALID_MEMBER`, where it was a `W_DEFERRED_MEMBER` the build
  passed. One that only a `walls` painting nothing or a `roof` drawing nothing keeps out is still
  deferred, now with a note naming that member.

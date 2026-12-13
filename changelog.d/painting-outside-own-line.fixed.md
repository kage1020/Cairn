- *(core)* A `painting` that only a `walls` painting nothing, a `roof` drawing nothing or a `level`
  that is not placed keeps out of the struct is deferred with a note naming that member, and with a
  note for each when its rows wait on one and its columns on a `roof` whose `overhang=` draws
  nothing. Its `E_INVALID_MEMBER`, when its own line is at fault, gives the struct's size as written
  and the rows that wait on a member that is not built.

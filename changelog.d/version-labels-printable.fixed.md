- *(formats)* The registry pack loader refuses a `data_versions` row whose label holds a character
  outside printable ASCII, naming the row and the character's code point. The lock a compile writes
  records the target's label, and the lock reader refuses one outside printable ASCII, so such a
  pack built locks that `cairn info` then read as unreadable. A `latest` that names no row is now
  quoted with its control and bidirectional characters escaped.

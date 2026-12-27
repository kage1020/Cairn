- *(cli)* `cairn compile` refuses a lock path that is a directory, ends in a separator or names no
  file before it writes anything, and offers a `.lock` path. It staged its artifacts, put them back
  and printed a bare `Is a directory`. `cairn import` refuses such an `--out` the same way.
- *(formats)* The lock notes of `cairn info` name `cairn compile` only for a path it writes. For a
  taken `.tmp` or `.bak` path, a directory at the path or one ending in a separator they promised a
  compile that refuses, and for a lock in a missing directory they said that the directory "is not
  a directory". Each such path now has a note with the compile's reason and fix.

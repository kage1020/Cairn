- *(cli)* `cairn compile` created `--out`, and every missing directory above it, before its last
  checks, so a compile those refused, such as for two artifacts that would be one file, left those
  directories behind, empty. A compile that is refused or fails now removes the directories it
  made. An `--out` that cannot be made names the directory that failed, or the file in its way,
  with a note. No other directory is made for the lockfile: a `--lock` whose directory does not
  exist once `--out` is made, or is a file, used to be reported only once the artifacts were
  written to their scratch files, as a bare write error. It is now refused before any file is
  written, still with exit 1, with a note to create the missing directory or to give `--lock` a
  path in a directory.
- *(cli)* `cairn import` kept the directories it made for its source when the source could not be
  written. It now removes them, and names the directory it could not make, or the file in its way.
- *(cli)* A scratch file that could not be created, as on a read-only file system, was reported as
  a failure to write the file it stands for. The error now names the scratch file, the path the
  system refused, beside the file it was for: ``creating scratch file `out/hut.nbt.tmp` for
  artifact `out/hut.nbt` ``. `cairn import` and `cairn install` report it the same way.

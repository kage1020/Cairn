- *(cli)* `cairn compile` created `--out`, and every missing directory above it, before deciding
  whether to build, so a compile refused afterwards, such as for two artifacts that would be one
  file, left those directories behind, empty. A compile that writes nothing now removes the
  directories it made. No other directory is made for the lockfile: a `--lock` in a directory that
  does not exist once `--out` is made, or under a file, used to be reported only once the artifacts
  were written aside, as a bare write error. It is now refused before any file is written, still
  with exit 1, with a note to create the directory or give `--lock` a path in one that exists.
- *(cli)* A scratch file that could not be created, as on a read-only file system, was reported as
  a failure to write the file it stands for. The error now names the scratch file, the path the
  system refused, beside the file it was for: ``creating scratch file `out/hut.nbt.tmp` for
  artifact `out/hut.nbt` ``. `cairn import` and `cairn install` report it the same way.

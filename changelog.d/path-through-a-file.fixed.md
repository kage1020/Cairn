- *(cli)* A source or structure file named by a path that runs through a file, such as
  `hut.crn/x.crn`, exited 1 on Linux and macOS, as an unreadable file does, and 2 on Windows,
  which reports that path as not found. Every command reading a source or a structure file now
  takes such a path for one that cannot be located and exits 2 on every host, as a path through a
  missing directory already did. So does a file named with a separator at its end, such as
  `hut.crn/`, which asks for a directory and exited 1 on every host. `--lock` and `--world` already
  took a path through a file for one with nothing there.

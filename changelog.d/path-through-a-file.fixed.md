- *(cli)* A source or structure file named by a path that runs through a file, such as
  `hut.crn/x.crn`, exited 1 on Linux and macOS, as an unreadable file does, and 2 on Windows,
  which reports that path as not found. Every command reading a source or a structure file now
  takes such a path for one that locates nothing and exits 2 on every host, as it already did for
  a path through a missing directory, and as `--lock` and `--world` already read the same path.

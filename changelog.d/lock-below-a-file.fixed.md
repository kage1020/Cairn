- *(cli)* A `--lock` two or more levels below a file, such as `cottage.crn/sub/x.lock`, made
  `cairn compile` warn on Linux and macOS that it could not check the lock against the build's
  artifacts, and only then refuse it. Its directory is now taken as absent on every host, as a
  missing one is, so every host refuses it at once for the file in its way, with no warning:

  ```text
  error: lockfile `cottage.crn/sub/x.lock` would be written in `cottage.crn/sub`, and `cottage.crn` is not a directory
    note: give `--lock` a path in a directory, or leave it out to write `cottage.crn.lock`
  ```

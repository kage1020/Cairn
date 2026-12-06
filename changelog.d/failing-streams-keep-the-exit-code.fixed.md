- *(cli)* A run whose stderr reader had gone, as in `cairn check x.crn 2>&1 | head -1`, panicked
  on its next diagnostic and exited 101, or aborted in a release build. So did a stdout write that
  failed for a reason other than a closed pipe, such as a full disk, even after `cairn compile` had
  written its files. A diagnostic whose reader has gone is now dropped, as stdout's lines already
  were. Any other failed write ends the writes to that stream, is reported on stderr while stderr
  takes it, and turns an exit of 0 into 1, since the run could not say what it found. The one
  exception is a stdout that fails once `compile`, `import` or `install` has put its files in
  place: the command keeps its exit code and warns on stderr that the lines naming the files were
  lost. `cairn --help` and `--version` whose stdout fails exit 1 too, where they exited 0.

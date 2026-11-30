- *(cli)* A run whose stderr reader had gone, as in `cairn check x.crn 2>&1 | head -1`, panicked
  on its next diagnostic and exited 101, or aborted in a release build. So did a stdout write that
  failed for a reason other than a closed pipe, such as a full disk, even after `cairn compile` had
  written its files. A diagnostic whose reader has gone is now dropped, as stdout's lines already
  were. Any other failed write ends the writes to that stream and is reported on stderr, and a run
  that would have exited 0 exits 1, since it could not say what it found. `compile`, `import` and
  `install`, once their files are in place, keep their exit code and warn that the lines naming
  them were lost.

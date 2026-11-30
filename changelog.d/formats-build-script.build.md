- *(formats)* The build script is gone. Cargo already rebuilds the crate when any built-in
  registry pack file it embeds changes, so the script, which named three of those files, only added
  a program to compile and run on every clean build.

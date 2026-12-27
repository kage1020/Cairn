- *(formats)* `world::worlds_in` returns `Vec<OsString>` instead of `Vec<String>`, so a name that is
  not UTF-8 text still names its folder. A caller that shows one uses `to_string_lossy`.

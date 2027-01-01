- *(formats)* Whether a path `cairn compile` or `cairn import` writes through, or `cairn info` notes
  `cairn compile` refusing, reaches the source by its own name or through a link compared the two
  file names in lower case only. Where a directory takes the two Unicode normalizations of a name,
  or `σ` and `ς`, as one name, as APFS does, a path spelled the other way was refused with a note
  saying a link makes them one file. A hard link beside the source whose name differs from it only
  in case, which a case-sensitive directory keeps as an entry of its own, was refused with a note
  to rename the source, which does not help. The names are now compared by Unicode's canonical
  caseless match, as artifact names are, and two spellings that match are one name unless the
  directory lists both as entries of their own.

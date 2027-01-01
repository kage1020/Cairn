- *(formats)* Several reader refusals said something false about the file they refused:
  - A `.schem`, `.litematic` or `.mcstructure` whose version is newer than the reader reads was
    refused with the reason for an older one, such as "version 1 has no `DataVersion`". It now
    says the file is newer than the reader reads and that a newer `cairn` may read it, and a
    `.schem` `Version` below 1 is no longer given version 1's reason.
  - A `.nbt` block `state` below 0, or a `.mcstructure` palette index below the `-1` of a
    structure void, was called "past the palette's" entries. The refusal now says which side of
    the palette the index falls off and names the indices that are valid. A `.litematic` index
    past its region's palette now names them too.
  - A `.mcstructure` block state of a type no state map reads, such as a float, was spelled in the
    import's `W_SEMANTIC_LOSS` as Rust debug output (`Float(1.5)`). It is now spelled in SNBT
    (`1.5f`), a number in decimal with no exponent, and a float or double SNBT has no literal for
    as `NaNf`, `Infinityf` or `-Infinityf`.

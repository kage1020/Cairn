- *(core)* `Palette::try_intern` answered a state found only past the last slot a `PaletteIndex`
  names by panicking, and `bedrock_structure::frames_as_blocks` reached it for a hand-built palette
  longer than `PALETTE_CAPACITY`. It now looks a state up only among the slots an index names, so
  such a state is refused with `PaletteFull` as a new one on a full palette is, and
  `frames_as_blocks` leaves that frame's cell as it is.

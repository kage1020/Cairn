- *(core)* With no `--edition` pin, `E_UNRESOLVED_SLOT` suggests only a slot the variant of some
  edition declares, and of two equally near, one the variant of every edition declares. When the
  slot it suggests is one only one of those variants declares, the note names that variant and the
  one it still needs adding to, since taking it as written leaves the other edition's build refusing
  the line. A slot only the logical theme declares beside its variants is no longer suggested.

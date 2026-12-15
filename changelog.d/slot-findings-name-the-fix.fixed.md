- *(core)* Without an `--edition` pin, an `E_UNRESOLVED_SLOT` for a slot that no variant of the
  theme declares is now reported against the logical theme (``not declared in any variant of theme
  `shop` ``), and its fix names the variant each edition's build binds (``add `slot nowhere -> @...`
  to themes `shop_java` and `shop_bedrock` ``), since adding the slot to the one variant it used to
  name left the other edition's build failing. A pinned build and a theme with no sibling variant
  still name the one theme bound. So does a `place` that names one variant, unless the same line is
  also resolved under the softening, as a def's own scope is in a module with one logical theme;
  the softened finding is then the one kept, whatever order the `place` rows come in.
- *(core)* `E_UNKNOWN_SLOT_TARGET` on a bare word or dotted name now says what it most likely meant:
  on a slot a `hologram` reads, `text_dispaly` or `sing` is answered with the member form
  `text_display` or `sign`, and any other slot or selector binding value with the value written as a
  token, as `oak_planks` with `@oak_planks`.

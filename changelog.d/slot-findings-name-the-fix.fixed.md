- *(core)* Without an `--edition` pin, an `E_UNRESOLVED_SLOT` for a slot that no variant of the
  theme declares is now reported against the logical theme (``not declared in any variant of theme
  `shop` ``), and its fix names every variant (``add `slot nowhere -> @...` to themes `shop_java`
  and `shop_bedrock` ``), since adding the slot to the one variant it used to name left the other
  edition's build failing. A pinned build, a single theme, and a `place` that names one variant
  still name the one theme bound.
- *(core)* `E_UNKNOWN_SLOT_TARGET` on a bare word now says what it most likely meant: a slot written
  `text_dispaly` or `sing` is answered with the member form `text_display` or `sign`, and a slot or
  selector binding written `oak_planks` with `@oak_planks`.

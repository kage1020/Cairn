- *(core)* `E_REQUIRES_UNORDERABLE` on a `def`'s or `theme`'s `requires` line offers to scope that
  line to the other edition, as in `requires java version>=1.21.4`. It offered an `@requires`
  header, which left the part's own floor refusing the build. It offers no scope for a floor that
  no build of the other edition inherits, such as one on a `NAME_bedrock` theme.

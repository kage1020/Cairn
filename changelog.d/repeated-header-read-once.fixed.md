- *(core)* A repeated `@cairn` or `@intended_targets` header is now reported as
  `E_DUPLICATE_HEADER` alone, and the first declaration is the one read: a repeated `@cairn` no
  longer also draws `W_INVALID_CAIRN_VERSION` or `W_FUTURE_CAIRN_VERSION`, a repeated
  `@intended_targets` no longer draws the cap or unsupported findings, and `cairn info`'s
  `intended targets` row lists the first header's versions where it joined every header's.
- *(core)* A version `@intended_targets` names twice, in any spelling of it such as `1.21` and
  `1.21.0`, is weighed once and named once in the finding, where it was listed and noted twice.

- *(core)* A repeated `@cairn` or `@intended_targets` header is now reported as
  `E_DUPLICATE_HEADER` alone. The first declaration is the one read, so the repeat's value is no
  longer also weighed as a language version or against the file's floors, and `compute_axes` takes
  its `intended_targets` row from the first header only.
- *(core)* A version `@intended_targets` names twice, in any spelling of it such as `1.21` and
  `1.21.0`, is weighed once and named once in the finding, where it was listed and noted twice.

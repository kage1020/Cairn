- *(formats)* A Bedrock state literal that mixes the properties of two Java blocks written under
  one Bedrock id, such as `oak_hanging_sign[rotation=0,facing=north]`, is `E_STATE_UNMAPPED` at
  its line in `cairn check --target` and `cairn compile`. It used to pass the check and fail only
  when the structure was written, with a run-level error and no position. The reason names the
  block the property or value belongs to.

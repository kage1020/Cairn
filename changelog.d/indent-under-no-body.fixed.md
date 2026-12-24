- *(core)* The `E_PARSE` for a line indented under one that opens no body names the line above it,
  such as a `slot` row, a directive or an `edit` line. Where no line stands above it, it says that
  none opens a body. Both say to dedent the line and any lines under it by one level, where they
  said only "expected identifier, got indent".

- *(formats)* A Java `block_display` centres its block on its cell, and an `item_display` lifts its
  item onto its cell's floor. The game draws a block out from the display's position toward +x,
  +y and +z, and an item centred on it, so each one's `transformation` now moves it to match.

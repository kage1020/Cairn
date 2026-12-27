- *(formats)* What a block covers of a wall under it is read off the bottom of its collision shape,
  as the game reads it, where it was read off the block's model. An upright chain, a cactus, an
  ender chest, two to four sea pickles or a piston's head facing up covers the post alone, a
  campfire the post and every side, and a torch, a floor button, a pressure plate or one layer of
  snow nothing. So a wall under one of them stands its sides `tall` and raises its post where the
  game does.
- *(core)* A wall under a chest raises its post, and stands tall toward the other half of a pair, as
  the game builds it. A chest covered nothing.
- *(formats)* Which faces of a block are sturdy is the game's own answer too. Leaves, honey, cactus
  and powder snow have none: a torch or redstone dust on one is `W_UNSUPPORTED_BLOCK` and a lever or
  a ladder `W_NO_ATTACHMENT_FACE`, where neither drew a warning, and a pane, fence or wall no longer
  joins honey, cactus or powder snow. The back of a ladder, the bottom of a campfire, and every face
  of a barrier or a shulker box are sturdy.

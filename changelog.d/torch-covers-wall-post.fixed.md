- *(formats)* A wall under a torch, soul torch or redstone torch now leaves its joined sides `low`
  and raises its post at Java 1.20.4 and 1.21 and at Bedrock 1.21.0 and 1.21.40, as the game builds
  it and as the later targets already did. The connection tables had read the torch model's crossed
  planes, which draw no top or bottom face, as covering every side. A box of a model now covers a
  part of the wall under it only when it draws its top or bottom face, or faces across both
  horizontal axes. For the same reason, a nether portal, which covered the post and the two sides
  along its axis, now covers nothing.

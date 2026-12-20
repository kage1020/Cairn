- *(formats)* A wall under a torch, soul torch or redstone torch keeps its joined sides `low` and
  raises its post at Java 1.20.4 and 1.21 and at Bedrock 1.21.0 and 1.21.40, as the game builds it
  and as the later targets already did. The connection tables had read the torch model's crossed
  planes, which draw no top or bottom face, as covering every side. A box of a model now covers a
  part of the wall under it only where it draws its top or bottom face. For the same reason, a
  nether portal covers nothing.

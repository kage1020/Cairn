- *(core)* `BlockState::is_air` and `BlockState::is_air_id` say whether a block is air, cave air or
  void air, the one definition the constraint checks, the block diff, the `.litematic` block count
  and the evaluation harness now share. A hanging entity with cave or void air behind it is
  reported as holding air, as one with air behind it is, rather than by the block's id. The
  `edition portability` row still counts cave and void air, which a member wrote and an edition
  without them cannot write; the spec now says so.

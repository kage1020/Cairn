- *(core)* `BlockState::is_air` and `BlockState::is_air_id` say whether a block is air, cave air or
  void air, the one definition the constraint checks, the block diff, the `.litematic` block count
  and the evaluation harness now share. `W_NO_ATTACHMENT_FACE` on a painting or an item frame with
  cave or void air behind it now says that the cell holds air, where it gave the block's id. The
  `edition portability` row still counts cave and void air, which a palette holds only where the
  source names them and an edition without them cannot write; the spec now says so.
- *(core)* A redstone dust now joins diagonally through a cell of cave or void air, as through air,
  where either cut the diagonal as a block does; `spec/blockstate` "Connections" now says so.

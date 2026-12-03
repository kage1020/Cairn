- *(core)* `E_UNKNOWN_ID` for an id that no version of the edition declares and nothing in the
  target resembles no longer tells the author to compile against a target that declares it, since
  no other version of the edition does. It says no block is near enough to suggest and to pick one
  the target has.
- *(core)* The nearest block id is now found across namespaces, an edit to the namespace counting
  against the cap the path's length sets and a tie going to the namespace the source wrote, and is
  named as the target spells it: `Minecraft:oak_planks` and `minecraf:oak_plank` are answered with
  `minecraft:oak_planks`, and a foreign namespace such as `foo:oak_planks` still gets no suggestion.
  `cairn info`'s portability row names the same nearest id.

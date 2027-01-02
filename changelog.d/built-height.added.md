- *(core)* A struct is as tall as what its members build. A `fill`, a `column`, a raw member, a
  `place` in a body and any member set at a coordinate triple raise the volume to the highest row
  they name, where a row above the walls and the roof was an `E_INVALID_MEMBER`. So a gate, a tree
  or a bridge needs no `walls`, and a chimney or a parapet stands above the roof.
- *(core)* A `roof` in a struct with no `walls` seats on the tallest `column`, where it lay on the
  floor with the posts standing through it.

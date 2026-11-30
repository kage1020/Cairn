- *(core)* Three shapes `spec/syntax` refuses where a value should start now say what to write
  instead of only "unexpected X in value position", at the same position and still as `E_PARSE`:
  - a negative number, as `offset=-1` or `scale=-1.5`, is told no value is negative, since
    offsets, positions, distances and scales count up from 0;
  - a coordinate triple with no key, as `fill 1,1,1` or `lever -> 1,1,1`, is told a bare value or
    a `->` binding reads one integer, and is shown as `at=1,1,1` or `from=1,1,1`;
  - a block id in a value list, after `->` or as a bare value is told only a raw member's `mat=`
    reads one, and is offered `mat=minecraft:stone` or the canonical token `@stone`.

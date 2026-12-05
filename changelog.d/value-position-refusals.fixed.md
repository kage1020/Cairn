- *(core)* Three shapes `spec/syntax` refuses where a value should start now say what to write
  instead of only "unexpected X in value position", at the same position and still as `E_PARSE`:
  - a `-` no name or number runs into is told no value starts with `-`, and to write the number
    after it, as `1` for `offset=-1`, or else to delete it;
  - a coordinate triple with no key, as `fill 1,1,1` or `lever -> 1,1,1`, is told a bare value or
    a `->` binding reads one integer, and is shown as `at=1,1,1` or `from=1,1,1`;
  - a block id in a value list, after `->` or as a bare value, on a raw member's line or in the
    `minecraft` namespace, is told only a raw member's `mat=` reads one, and is shown as
    `mat=minecraft:stone`, with its state literal if it writes one.

  A hyphen inside a name, a run of integers other than three and a `:` that need not join a block
  id keep the plain refusal.

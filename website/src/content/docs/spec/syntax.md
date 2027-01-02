---
title: "5. Syntax"
description: Lines, literals, nesting and selectors, and the keyword reference with every member and key.
---

## 5.1 Lexical

One line is one command, and `#` begins a line comment. The line starts with a command keyword;
**every remaining argument MUST be `key=value`.** A truth table's braces are the one place a command
may run onto the lines below it ([Literals and separators](#511-literals-and-separators)).

```
window side=front mat_slot=glass offset=2 y=2 size=2x2 sym=true   # OK
window front G 2 2 2x2                                            # forbidden (positional args)
```

Positional arguments would mean remembering argument order, which an LLM hallucinates and omits.
Keys like `mat_slot=` and `side=` act as attention anchors and stabilize generation, which is worth
more than the tokens they cost.

A bare value on a line that reads none is `E_UNEXPECTED_POSITIONAL`. `connect FROM.PORT to TO.PORT`
is the one form with a reader for positionals, and its shape is checked by `E_CONNECT_ARITY`
instead.

The parser puts anything that is not `key=`, `-> binding`, or `[selector]` into the positional list,
so a dropped `=` lands there too. `walls mat_slot=wall height 3` is not a `walls` with a shortened
height. It is not built at all.

A header, a `theme` rule and an `assert` line keep a positional list too, so a bare value there
does not end the parse. A header's list holds the bare values after its name and before its `:`. A
bare value after the `:`, as in `struct s size=3x3: tall`, is `E_PARSE`. So is a block id among the
values before it, refused at the block id's own `:`, since a block id is a `key=` value ([Literals
and separators](#511-literals-and-separators)). A `struct` or `def` header and a `theme` selector
rule keep their bare values beside their `key=value` arguments, so `struct s size 3x3` is
`E_UNEXPECTED_POSITIONAL` on `size 3x3`, fixed as `size=3x3`. A `site` or `theme` header reads
nothing after its name, a `slot` row nothing after the value it binds, and an `assert` line nothing
after the end of its form: a bare value there is the same finding, and a `key=value` there is
`E_PARSE`. A `slot` row that binds a bare word reads the `key=value` arguments of a member form
after it, as `slot floating_text -> text_display scale=2.0` ([Materials and Themes
§7.1](/spec/materials-themes/#71-slots-as-dependency-injection)). A `logic` line whose `=` is
dropped, `logic sig.a sig.b or sig.c`, still reads the expression after its name, binds nothing, and
is `E_UNEXPECTED_POSITIONAL` on the whole line. No expression starts with an infix primitive, so
`logic sig.a or sig.b` is `E_PARSE` at the `or`, for its missing `=`. An `edit` line keeps no
positional list yet, so a bare value after its `set` is `E_PARSE`, which ends the parse:
`edit window[0] set shape arch` is refused with "expected `=`".

### 5.1.1 Literals and separators

No `key=` value starts with `-`, so a negative number does not parse: `offset=-1` and `scale=-1.5`
are `E_PARSE`. An **integer** is a run of decimal digits, up to 2^63 − 1, or 2^32 − 1 for a size's
extent, the `N` of an address step ([§5.5](#55-ids-classes-addresses)), the `within` bound of an
`assert always`, the `<=` bound of an `assert latency` and the stage count of a macro such as
`pulse(sig.ring, 4)`, which is at least 1 ([Redstone
§14.1](/spec/redstone/#141-two-tiers-and-the-v1-boundary)). An integer past its ceiling is
`E_PARSE` at that integer, and the finding names the ceiling.

A **decimal** is two runs of decimal digits joined by `.`, as in `scale=1.5`. It has no exponent
and no type suffix, so a run that continues past its digits, such as `1.5e3`, `1.5f` or `1.5.2`, is
refused at the literal, as a size's is. A `.` with no digit after it, `1.`, or none before it, `.5`,
is refused too, and the finding names `1.0` and `0.5`. A decimal stands where an integer stands as
a value: after a key's `=`, in a value list and as a bare value. It is not an integer, so a
coordinate triple's component, a size's extent, a stage count, an assertion's bound and a value in
a block-state literal each refuse one at the literal. The parser keeps it as written, digit for
digit, and refuses one past a double's range, about 1.8 × 10^308, as `E_PARSE` at the literal. The
key that reads one says whether the writer stores it as a float or a double, and the writer rounds
the written value to the nearest one of that type. Such a key reads an integer as the same number,
so `scale=2` and `scale=2.0` are one value.

Wherever two values are compared, a number compares by the number it writes: `1.5` and `1.50` are
one value, and so are `2` and `2.0`. A theme selector's attribute matches a member's value that way
([Materials and Themes §7.1](/spec/materials-themes/#71-slots-as-dependency-injection)), and an
address spells each number one way ([§5.5](#55-ids-classes-addresses)).

The key that reads one is a display's `scale=`, which the writer stores as a float ([Entities
§8.1](/spec/entities/#displays)). A key that reads another kind of value treats a decimal as it
treats a coordinate triple (below): a label or size key refuses it as a type mismatch, a member key
such as `height=` or `offset=` refuses its member as `E_INVALID_MEMBER`, and a key that falls back
to its default, such as `sym=` or `overhang=`, says so with `W_IGNORED_ARGUMENT`.

An **identifier** is an ASCII letter or `_` followed by any run of ASCII letters, digits and `_`,
such as `front_door` or `_2`. Every keyword and key is one, and so is the name a `struct`, `def`,
`theme`, `site` or `slot` line gives and each part of a token or a dotted name, as in
`@oak_planks`, `@floor.wood` or `sig.a`. `true` and `false` are booleans rather than identifiers,
so `struct true size=3x3` is `E_PARSE`. Outside a string or a comment, a letter outside ASCII, such
as the `é` of `struct café`, is a stray character, `E_PARSE` where it stands.

A **string** is `"`, then any characters but `"` and a line break, then `"`, as in
`text="Welcome home"`. It holds no escapes: a `\` is kept as written and a `#` starts no comment,
and since nothing stands for `"`, no string holds one. `text="a\"b"` is the string `a\`, the
identifier `b` and a string left open, so it is `E_PARSE`, as is any string whose line ends before
its closing `"`. Only `"` quotes a string, so `text='ab'` is `E_PARSE` at its `'`. A string inside
an NBT compound is the one that differs: it may be quoted with `'` too, and it escapes `\` and its
own quote (below).

An **NBT compound** is raw NBT written as SNBT in braces, as in `nbt={variant:"black"}`. It is what
a key reads when a `{` follows its `=`, with a space between them or none. Anywhere else a `{` keeps
its own meaning, so a bare `{a:1}` and a compound in a value list are `E_PARSE`. A compound closes
on the line it opens on, since only a truth table's braces run onto the lines below, and one left
open at the end of its line is `E_PARSE` there. What it holds is the part of Java's SNBT that every
version Cairn targets reads alike:

- A compound is `{}`, or entries `key:value` with exactly one `,` between two of them. A key is
  quoted, or a run of letters, digits, `_`, `-`, `.` and `+`, and a compound names each key once.
- A list is `[]`, or values with exactly one `,` between two of them, all of one type. An array
  opens with `[B;`, `[I;` or `[L;`, nothing between the three characters, and holds bytes, ints or
  longs, each written as a number with its suffix.
- A number is an optional sign, digits, an optional `.` and digits, and an optional suffix, in
  either case: `b`, `s` and `l` for a byte, a short and a long, `f` and `d` for a float and a
  double. With no suffix it is an int, or a double when it has a `.`. A byte, a short, an int or a
  long has no `.` and no leading zero, and every number is inside its type's range.
- A string is quoted with `"` or `'`, and escapes only `\` and its own quote. `true` and `false` are
  the bytes `1b` and `0b`, and any other unquoted word is refused, so a value is a string only
  where it is quoted: `variant:black` is written `variant:"black"`.
- Compounds, lists and arrays nest at most 64 deep, the outermost compound included.

Anything else is `E_PARSE` where it starts, an exponent, a hexadecimal or binary number, a `_`
between digits, an escape such as `\n`, a function such as `bool(...)` and a comment among them. The
parser keeps the compound as written, braces included, and checks no field in it against the
target: what its fields mean, and the `@edition` guard a line that writes one stands under, are
[Entities §8.1](/spec/entities/#81-two-tiers)'s. The keywords that read `nbt=` are the entities'
and `raw_block`. On any other line it is a key like any other that its line does not read:
`E_UNKNOWN_ARGUMENT`, on a header, on a member and as a theme selector's binding. A key that reads
another kind of value treats a compound as it treats a decimal.

A size literal is exactly two non-zero extents, `WxH`. A run that continues past the second, such
as `2x2x9` or `2x2y`, is refused at the literal rather than read as a size followed by something
else.

A **coordinate triple** is three integers joined by `,` with nothing between them, `x,y,z`, as in
`at=4,3,2` or `from=1,1,1`. It names one cell of the scope it is written in, in the frame the
scope's member lines are measured in ([Open Issues](/spec/open-issues/)): `x` along the `size=`
footprint's `W` from its low-`x` corner, `z` along its `H` from its low-`z` corner, and `y` up from
the base plane, or from the `level`'s under `level y=N`. Under a `level` on a footprint of its own
all three count from that footprint's low corner ([Compilation Model
§4.7](/spec/compilation/#a-level-on-its-own-footprint)). A cell named this way shifts with a roof's
`overhang=`, as every member does. No component is negative, since none counts back past the low
corner, and each is read under the same ceiling as any integer. A key a later chapter defines as a
distance rather than a cell, such as the `step=` of `raw_repeat` ([Materials and Themes
§7.4](/spec/materials-themes/#74-raw-blocks)) or of a `column` or `arch` series ([Blockstate Model
§6.1](/spec/blockstate/#61-derive-by-default-promote-on-override)), reads the same three integers
as the distance from one repeat to the next.

A triple is a `key=` value: it is what a key reads when an integer, a `,` and another integer
follow its `=`. A `-` before either of those integers still starts a triple, which is then refused
at the `-`, so `from=-1,2,3` and `from=1,-2,3` are told why no component is negative. Anywhere else
the commas keep their own meaning. In a value list they separate
items, so `[1,2,3]` is three integers, and a bare value or a `->` binding reads one integer, so
`fill 1,1,1` is `E_PARSE` at its first `,`. In a selector a `,` followed by a key still separates
attributes: `[y=2,side=front]` is two of them, and `[at=1,2,3, y=2]` a triple and an attribute. A
space on either side of a `,` inside the triple, two components alone, a fourth component, and a
`-` before a component are each refused at the literal.

A cell outside the footprint is outside the scope, and the member that reads the triple refuses it
as `E_INVALID_MEMBER`, as one refuses an `offset=` at or past its wall's length. No row is too high:
the struct is as tall as the highest row a triple names, but for an `arch`'s, which cuts what stands
there ([Compilation Model §4.7](/spec/compilation/#47-level-grouping-and-volume-derivation)). These
keys read a triple, and no other key does:

- the `from=` and `to=` of a `fill` ([Blockstate Model §6.3](/spec/blockstate/#63-waterlogged)), a
  `raw_fill` ([Materials and Themes §7.4](/spec/materials-themes/#74-raw-blocks)) and an `arch`
  ([Blockstate Model §6.1](/spec/blockstate/#61-derive-by-default-promote-on-override));
- the `at=` of a `level` ([Compilation Model
  §4.7](/spec/compilation/#a-level-on-its-own-footprint));
- the `at=` of a `raw_block` ([Materials and Themes §7.4](/spec/materials-themes/#74-raw-blocks)),
  a Tier 0 part ([Redstone §14.1](/spec/redstone/#tier-0-parts)), a `column`, a `trapdoor`, a
  `note_block`, a `sign` and a `bed` ([Blockstate Model
  §6.1](/spec/blockstate/#61-derive-by-default-promote-on-override)), an entity and a `hologram`
  ([Entities §8.1](/spec/entities/#81-two-tiers)), and a `place` in a body ([Components, Editing,
  and Multi-building §9.1.1](/spec/components-editing-sites/#911-a-def-placed-in-a-body));
- the `step=` of a `raw_repeat`, a `column` and an `arch`, read as a distance rather than a cell.

A key that reads another kind of value treats a triple as any value of the wrong kind. A label or
size key refuses it as a type mismatch, a member key such as `side=` or `height=` refuses its member
as `E_INVALID_MEMBER`, and a key that falls back to its default, such as `sym=` or `overhang=`, says
so with `W_IGNORED_ARGUMENT`.

Outside a coordinate triple, commas are **optional separators**, not structure.
`@intended_targets ["1.20.4", "1.21.4"]` and `@intended_targets ["1.20.4" "1.21.4"]` name the same
two versions, as do `[side=front, y=2]` and `[side=front y=2]`. The two list kinds differ in how
much punctuation they tolerate:

- A `[selector]`'s attribute list skips a comma wherever it finds one, so `[side=front, , y=2]`
  parses.
- A value list reads at most one comma between items and refuses `[a, , b]`.

A canonical token may carry a **block-state literal**, as in `@oak_log[axis=x]` or
`@oak_stairs[half=top, facing=north]`. The `[` must touch the token. After a space it is whatever
comes next, so in a value list `[@a [b]]` is still a token and a nested list, while `[@a[b]]` is
refused because `b` is not a property. Each pair inside is `property=value`, where the value is a
word, a run of digits, or `true` / `false`. This is Minecraft's own block-state syntax rather than a
Cairn list, so exactly one comma separates two pairs. An empty literal, a trailing or doubled comma,
and a property named twice are refused. A dotted token such as `@floor.wood` is abstract and takes
no literal, because the theme that binds it chooses the block, so a `[` touching it is whatever
comes next, as one after a space is.

Reading a touching `[` as the literal refuses no source that could build otherwise. Read as whatever
comes next, `mat_slot=@a[1]` would leave a bare value on a member line that reads none, which is
`E_UNEXPECTED_POSITIONAL`, and `mat_slot=[@a[b]]` would put a list where a label belongs, which is
`E_TYPE_MISMATCH_LABEL`.

A **block id** is a namespace and a path joined by `:` with nothing between them, `namespace:path`,
as in `mat=minecraft:stone`, each half a run of letters, digits and `_` that does not start with a
digit. `true` and `false` are booleans everywhere else, but a half like any other word here, so
`minecraft:true` is a block id. It names a block as Minecraft spells it, rather than a meaning a
theme binds, and only the `mat=` of a raw member reads one ([Materials and Themes
§7.4](/spec/materials-themes/#74-raw-blocks)). It takes the block-state literal a canonical token
takes, touching it, as in `minecraft:light[level=15]`. Like a triple, it is a `key=` value.
Anywhere else the `:` keeps its own meaning, so the theme rule `slot wall -> minecraft:stone` is
`E_PARSE`: a theme binds canonical tokens ([Materials and Themes
§7.2](/spec/materials-themes/#72-canonical-vocabulary)). Its fix offers the canonical token each
edition's built-in pack reads a `minecraft:` id as, whatever the target. Java reads the id as its
path, with the state literal, where some version of the pack declares that block with each of the
literal's states: `@stone` for `minecraft:stone`. Bedrock reads it through the newest state map that
maps the id, as the one canonical block that map writes as the id with the literal's states, which a
token spells as Java does, adding each state every such mapping holds at one value off the block's
default: `@bricks` for `minecraft:brick_block` and `@furnace[lit=true]` for `minecraft:lit_furnace`.
With no literal and no one such block, Bedrock reads the id as its path where some version of the
pack declares it, as `@border_block`. The fix names one token where only one edition reads the id or
both read it alike, and both where they differ: `minecraft:snow` is answered with `@snow` for Java's
block of that id, the snow layer, or `@snow_block` for Bedrock's. Otherwise it offers a canonical
token in general rather than one that would name another block or none, as for `my_mod:stone`, and
for `minecraft:stone[stone_type=granite]`, a state `stone` takes in no carried version. A space on
either side of the `:` is `E_PARSE` too, and a key that reads a label, a token or an integer refuses
a block id as it refuses any value of the wrong kind.

A build that pins a version checks the literal's properties and values against the states its
block takes there, so `@oak_log[axis=q]` is `E_STATE_DOMAIN` ([Lint](/spec/lint/)), naming `x`, `y`
and `z` ([Versioning and
Editions](/spec/versioning-editions/#a-state-is-checked-against-its-blocks-states-at-the-target)).

Besides that literal and a coordinate triple, the one place a comma carries meaning is the input
list of `assert truth(...)`, where it separates the signals whose count the row width is checked
against. A row writes one character per input signal (`0`, `1`, or `-`), so `truth(a, b -> out)`
takes rows two characters wide and refuses `{ 2->0 }` or `{ 0->0 }`.

`-` is a **don't-care**: the row means every value of that input, so `0- -> 1` says what `00->1` and
`01->1` say together. It is a shorthand for those rows and not a construct of its own, which is why
two rows may not both stand for one combination (see the table below).

`-` and `->` share a character, and the lexer takes the arrow whenever it can. A row whose last
input is a don't-care is therefore written `11--> 0` or `11- -> 0`; both are the same three-wide
row. Whitespace ends a pattern, so `0- 1 -> 1` is a two-wide pattern and a stray `1`, not a
three-wide row.

A row's **output** is `0`, `1`, or `-` as well, and there it means something else: the row's
combinations are deliberately unconstrained. `--0 -> -` says the table has nothing to say about any
combination with a low third input, which is what answers `W_TRUTH_TABLE_PARTIAL` without asserting
four outputs the author does not mean. The arrow is already read by then, so `-> -` and `->-` are
the same row. A table every row of which has a `-` output constrains nothing and is
`E_TRUTH_TABLE_EMPTY`, the same as a table with no rows.

The table around those rows is read the same way:

| Case | Code |
|---|---|
| One signal listed as two or more inputs | `E_TRUTH_TABLE_DUPLICATE_INPUT` (and nothing else for the table until each signal is listed once) |
| No rows at all, or no row with a `0` or `1` output | `E_TRUTH_TABLE_EMPTY` |
| Two rows assign one input combination different outputs | `E_TRUTH_TABLE_CONFLICT` (on the later row) |
| Two rows cover one input combination without contradicting each other | `W_TRUTH_TABLE_DUPLICATE_ROW` (on the later row) |
| Some input combinations are unassigned | `W_TRUTH_TABLE_PARTIAL` |

The last two are warnings because the rows that *are* present still assert what they say. A
four-input table is sixteen rows, and an author part way through is not blocked.

Between the braces a line break may come before or after any row, after a row's `;`, and before the
`}`, so a table can sit on its `assert` line or give each row a line of its own:

```
assert truth(sig.a, sig.b, sig.enable -> sig.out) {
  001 -> 0
  011 -> 1
  101 -> 1
  111 -> 1
}
```

Inside the braces a line carries no indentation: the rows and the closing `}` may sit at any depth,
and blank and comment lines between them are skipped. A tab in front of a row or the `}` is still
refused, as it is in front of a command. A row is still one line, so a break between its pattern,
its `->` and its output is refused. The `{` stays on the `assert` line, and a `;` ends the row in
front of it on that row's line, so no line may open with one. A table whose `}` is missing is
refused at whatever follows its last row, such as the next command, or at the end of that row's line
when nothing does.

Indentation is two spaces per level and opens one level at a time. A width that is not a multiple of
two and a jump of more than one level are different mistakes and are reported as such. Neither can
be made inside a truth table's braces, whose lines carry no indentation.

Spaces before a line break are not part of the line, so a row may end in them, and a line holding
nothing but spaces is a blank line. A blank line's leading spaces are counted like any other line's
and then discarded with the line, so their width is neither an indent nor a mistake.

A space is the one whitespace character between tokens. Outside a string or a comment, a tab
among a line's leading spaces is `E_PARSE` as indentation, a blank or comment line's included, and
a tab anywhere else, or any other whitespace character anywhere, is `E_PARSE` as a stray character
where it stands. That holds in the value of an `@cairn` or `@requires` header and of a part's
`requires` line too, which take any other text up to a comment ([§5.3](#53-headers)). Inside a
string, a quoted string of an NBT compound included, or a comment, it is text like any other
character.

A UTF-8 byte-order mark at the very start of a file is ignored; one anywhere else is an ordinary
stray character.

A line ends at `\n`, at `\r\n`, or at a lone `\r`, and all three are the same line break. VS Code
and Monaco use the same rule, so a diagnostic's line number and the line under the cursor name the
same row. A position always points at the text that is wrong, so an error at the end of a line is
reported there and never at the first column of the next one.

The tree-sitter grammar is a known exception in three ways. Its runtime advances the row on `\n`
alone, so a file terminated only by lone `\r` highlights as one long line even though it parses
correctly. It also accepts sixteen forms the parser refuses, because tree-sitter cannot express
their rules: a size with a zero extent (`0x3`), a third extent (`2x2x9`) or a trailing word
(`2x2y`); an integer past 2^63 − 1, alone or as a coordinate's component; a size's extent, an
address step's `N`, an assertion's `within` or `<=` bound or a macro's stage count past 2^32 − 1; a
stage count of 0; a coordinate whose last component runs into a size (`1,2,3x4`), and a latency
bound that runs into one (`<= 4x4`); a truth row whose width differs from the input count; a
block-state literal naming one property twice; a decimal that runs into a word (`1.5e3`) or is past
a double's range; and an NBT compound that names one key twice, holds a list of mixed types or a
number past its type's range, or nests past 64. And it refuses two forms the parser accepts. One is
a bare value after the name on a `site` or `theme` header, which the parser reads and reports as
`E_UNEXPECTED_POSITIONAL`, because taking one there would let error recovery read an over-indented
first body line into the header. The other is a tab on a line whose header value, or whose part's
`requires` value, holds a single-quoted string of an NBT compound: a tab inside that string, as
between the quotes of `@requires feature={a:''}`, or in a comment behind it when the string holds an
unpaired `"`, as behind `@requires feature={a:'"'}`. The parser reads the compound as one token,
while the grammar reads the value as text, where a `'` that opens a string and a stray `'` look
alike.

## 5.2 Nesting

Keep nesting shallow: `struct` / `def` / `level` / `theme` / `site`. Deep nesting increases LLM
generation errors. (`room` is not on this list, so writing one is `E_UNKNOWN_KEYWORD`: a room is
walled off with an inner wall ([§5.4](#54-selectors)) and laid out with `inside.<side>` and the
furniture library. See [Open Issues
§15.1](/spec/open-issues/#151-choices-to-settle-at-implementation-time).)

Inside a body, a `level` is the only member that groups other members, and only in a `struct` or a
`def`. A `raw_repeat` holds lines too, but only the `raw_block` and `raw_fill` lines it writes
again, each indented under it on a line of its own ([Materials and Themes
§7.4](/spec/materials-themes/#74-raw-blocks)); any other line under it is `E_UNSUPPORTED_NESTING`,
and a member written after a `:` on its own line is `E_PARSE`. A `site` body is a flat list of
`place` and `connect` rows with no grouping construct at all. An indented body anywhere else is
`E_UNSUPPORTED_NESTING` rather than a silent drop. It lowers to nothing, places nothing, and lays no
walkway.

That rule is about members, and reaches only bodies that hold them. A `theme` body holds rules,
which bind materials and open nothing, so a line indented under one is a syntax error and not a
nesting diagnostic. So is a line indented after a directive: a directive is one line, and the line
under it belongs to no construct.

An `@edition` guard indents the lines under it too, but it is not a member and groups nothing. Its
lines stand in the body around it, and it holds only the escape-hatch layer: raw members, `spawn`,
Tier 0 parts, and an entity's line that writes `nbt=` ([Versioning and Editions
§10.7](/spec/versioning-editions/#an-edition-guard-holds-the-escape-hatch)).

[Compilation Model §4.7](/spec/compilation/#47-level-grouping-and-volume-derivation) defines what a
level's `y=N`, or its `at=X,Y,Z size=WxH`, means to each grouped member.

**Which keywords a body accepts** follows the same split. A `struct` / `def` body describes one
building's geometry: `floor`, `walls`, `fill`, `door`, `window`, `roof`, `stair`, `beam`, `column`,
`arch`, `staircase`, `ladder`, `level`, `pressure_plate`, `lever`, `button`, `daylight`, `observer`,
`lamp`, `piston`, `dispenser`, `chest`, `trapdoor`, `note_block`, `sign`, `bed`, `painting`,
`item_frame`, `armor_stand`, `villager`, `trade`, `text_display`, `block_display`, `item_display`,
`hologram`, `spawn`, `repeater`, `comparator`, `redstone_torch`, `redstone_dust`, `circuit`,
`raw_block`, `raw_fill`, `raw_repeat`, `place`. A `site` body describes a layout: `place`,
`connect`. `place` is read in both, and in a `struct` / `def` body builds a `def` inside it
([Components, Editing, and Multi-building
§9.1.1](/spec/components-editing-sites/#911-a-def-placed-in-a-body)). The keyword table is global,
so any other keyword written in the other body parses and classifies and then reaches nothing. That
is `E_MISPLACED_MEMBER`, reported once at the offending row, taking anything indented under it
along. A `level` groups the other members of a `struct` / `def` body, but not a `circuit` line,
whose reservation spans the whole scope: a `circuit` line under a `level` reaches nothing either,
and is `E_MISPLACED_MEMBER` on that line ([Redstone §14.5](/spec/redstone/#145-place-and-route)).

`logic` and `assert` lines are not members, so the rule does not reach them. A `logic` line is read
by redstone synthesis from either body. An `assert` is checked for its own shape and its names:
`cairn check` checks a truth table ([Literals and separators](#511-literals-and-separators)), and
redstone synthesis resolves the signals it names (`E_LOGIC_UNBOUND_SIGNAL`). A latency bound is
counted along the laid circuit, and `truth` and `always` are checked by running it ([Redstone
§14.7](/spec/redstone/#147-verification)).

An `edit` line is not a member either, and no body reads one. It is a top-level line, so an `edit`
that opens a line of a `struct`, `def` or `site` body, at any depth, or a row of a `theme`, is
`E_PARSE` at its `edit` ([Components, Editing, and Multi-building
§9.2](/spec/components-editing-sites/#92-editing-model)).

**Top-level names are scoped per kind.** `theme` / `def` / `struct` / `site` are four namespaces, so
one name may appear once in each. Declaring it twice within one kind is `E_DUPLICATE_ITEM`. For
`theme` / `def` / `struct` the name is what binds, so the first declaration resolves and the repeat
would otherwise vanish without a signal. Two `site` blocks of one name merge instead, sharing one
`site::NAME::` namespace, but `east_of=` cannot reach across the blocks. The merge is half a merge,
and still an error.

## 5.3 Headers

Metadata MAY go in headers rather than in the semantic body:

```
@cairn 2026.06                           # the Cairn language version this file was written against
@requires version>=1.20                  # capability floor on the Minecraft target
@intended_targets ["1.20.4","1.21.4"]    # a hint, not a verification record
```

**`@cairn`** is the version of the Cairn language itself, a separate axis from the two Minecraft
headers. It is optional and exists as provenance, so a future compiler can parse and warn correctly.
No pass branches on the value, but it is read: `YYYY.M` or `YYYY.M.PATCH`, with a four-digit year
and a month `1 … 12`. A leading zero on the month is accepted, so `2026.06` and `2026.6` are one
version. Anything else is `W_INVALID_CAIRN_VERSION`, and a version later than the compiler reading
it is `W_FUTURE_CAIRN_VERSION`: provenance that a later compiler cannot read is not doing the job
the header exists for.

**`@requires`** is a capability floor. Its expression is an optional edition, the subject
`version`, the operator `>=`, and a version label. Whitespace is optional around the operator, so
`version>=1.21` and `version >= 1.21` are one requirement, and required after an edition:
`javaversion>=1.21` is `E_INVALID_REQUIRES`. `>=` is the only operator, since a floor is the only
constraint that composes by folding to the strictest. Every other expression is
`E_INVALID_REQUIRES` rather than a line that quietly declares nothing: a floor that evaporates is
worse than an absent one, because a reader will still believe it.

```
@requires version>=1.21                  # a floor on whichever edition is built
@requires java version>=1.21.4           # a floor in Java's numbering, inert on a Bedrock build
@requires bedrock version>=1.21.40
```

The edition is there because Java releases run `1.20.4 / 1.21 / 1.21.4 / 26.3 / 26.4.1` and Bedrock
`1.21.0 / 1.21.40 / 1.21.60 / 1.26.60 / 1.26.70`: `1.21.4` is a Java release and names no Bedrock
release at all. A label is dot-separated components that each begin with a digit and carry only
letters and digits, with an optional `-` and a pre-release tag of letters and digits, its runs
separated by `.` or `-`. `1.21.4`, `1.21.4-rc1`, `26.3-rc-1` and `24w14a` are all labels. Which of
them the *target edition* can order is not a syntax question and is not answered here. See
[Versioning and Editions](/spec/versioning-editions/).

**`@intended_targets`** says which Minecraft versions the file was designed for. It is not a claim
of being verified. That record lives only in the lock.

A hint is still weighed against the floor beside it. Take the versions a file's
`@intended_targets` names that the target edition can build. If its `@requires` refuses every one
of them, the file states an intention the compiler will refuse the moment anyone acts on it, and
that is `E_INTENDED_TARGET_CAP`. A list only partly below the floor is `W_INTENDED_TARGET_CAP`, and
a version the target edition cannot build at all is `W_INTENDED_TARGET_UNSUPPORTED`. See
[Versioning and Editions §10.4](/spec/versioning-editions/#the-hint-is-weighed-against-the-floor).

`@cairn` and `@intended_targets` appear at most once per module. A repeat is `E_DUPLICATE_HEADER`,
and the first line is the one read. `@requires` is the exception: its floors compose, so repeating
it adds a constraint rather than displacing one.

A `def` or a `theme` may carry the same expression as a body line, spelled `requires` without the
`@`. It is a floor on that part rather than on the file, inherited by every build that instantiates
it. The sigil is what marks a file directive, and a part's floor is not one. See
[Versioning and Editions](/spec/versioning-editions/). Inside a body the sigil opens only an
`@edition` guard, which is not a directive either: it picks the edition whose build keeps the lines
under it ([§10.7](/spec/versioning-editions/#an-edition-guard-holds-the-escape-hatch)).

## 5.4 Selectors

Wall selectors are `front` (+z), `back`, `left`, and `right`. `offset` runs along the wall, and `y`
is measured from the floor (`y = 0`). Inside faces are prefixed: `inside.front`. Blocks, block
entities, and entities all use one selector grammar.

**Brackets on a member line.** A member line's `[selector]` holds attributes in the grammar of a
`theme`'s selector rows and an `edit` line's selector ([Materials and Themes
§7.1](/spec/materials-themes/#71-slots-as-dependency-injection)), so brackets may follow one another
and read as one: `door[id=a][class=b]` is `door[id=a,class=b]`, and an actuator patch refuses that
`class=` either way, as `E_INVALID_MEMBER` ([Redstone §14.2](/spec/redstone/#142-signal-binding)).
Every `[` right after the keyword or after one of the selector's `]`, with a space before it or
none, opens a bracket of the selector. A bracket of a selector holds attributes only, so
`door[id=a] [1,2]` is `E_PARSE` at the `1`. The fix writes an attribute in place of the value, as
`door[id=a]` for `door[1]`, or deletes the value, as `door[id=a]` for `door[id=a] [1,2]`.

**`offset` origin.** `offset=0` sits at the wall's left end viewed from outside that wall, for a
member at `inside.<side>` as for an opening. `back` and `right` therefore count down from the high
end. In a `size=WxH` body, the column `offset=N` names is:

| Wall | `offset=N` |
|---|---|
| `front` | `x = N` |
| `back` | `x = W - 1 - N` |
| `left` | `z = N` |
| `right` | `z = H - 1 - N` |

In a `size=7x7` struct, `chest at=inside.back offset=1` stands at `x = 5`, and `offset=5` at
`x = 1`.

**Inner walls.** The `side=` of a `door` or `window` names one of the four walls, or the `id=` of an
inner wall: a `fill` of a material, in the same body, whose box is one cell thick along `x` or `z`
and longer than that along the other.

```
fill   id=mid from=1,1,4 to=7,4,4 mat_slot=plaster   # a wall across the house
door   id=between side=mid at=center                 # the way through it
window side=mid offset=0 y=2 size=1x1                # a hatch at its low x end
```

An inner wall along `x` is read as the `front` wall is and one along `z` as the `left` wall is, so
its `offset=0` is the end of lowest `x` or `z`. `wall_length` is the length of its box, and the rows
of its box are the one course it has, whichever `level` each of the two lines stands under. Where
its box lies over the edge of the `size=` footprint on a row the `walls` are written to hold, that
column belongs to the outer wall, and no door stands in it. A wall name is read before an id, so
`side=front` never names a `fill id=front`.

A `side=` that is missing or names no wall is `E_INVALID_MEMBER`. So is one that names a member
other than a `fill`, a `fill` that pours water or is not one cell thick, or a `fill` that lies in
the outer walls. An opening in a `fill` that is not built is `W_DEFERRED_MEMBER`.

**`anchor=` window anchors.** `offset=` and `y=` place one cell of a window, and `anchor=` names
which, seen from outside the wall:

| Anchor | Column from the window's first | Row from its lowest |
|---|---|---|
| `bottom_left`, `middle_left`, `top_left` | `0` | `0`, `size_h / 2`, `size_h - 1` |
| `bottom_center`, `center`, `top_center` | `size_w / 2` | `0`, `size_h / 2`, `size_h - 1` |
| `bottom_right`, `middle_right`, `top_right` | `size_w - 1` | `0`, `size_h / 2`, `size_h - 1` |

The three rows are the anchors in the order the first column lists them, so `top_center` is the
column `size_w / 2` and the row `size_h - 1`. Division rounds down, so on an even span the middle is
the later of the two middle cells, as `at=center` picks on an even wall. A window without `anchor=`
is placed by `bottom_left`, its first column and lowest row. `anchor=bottom_center offset=4
size=3x3` cuts the columns `3` to `5`, as `offset=3` does without it. Any other value is
`E_INVALID_MEMBER`, and so is an anchor that puts the window's first column before the left end of
its wall or its lowest row below the base row of its struct or `level`. In what follows, `offset`
is the window's first column, which is `offset=` itself unless `anchor=` names a later one, and a
`repeat=` series steps from it ([Entities §8.2](/spec/entities/#82-anchor-conventions)).

`sym=true` mirrors the opening across the wall's midpoint
(`mirror_offset = wall_length - offset - size_w`). A mirror overlapping the primary rectangle
is rejected with `W_DEFERRED_MEMBER`, and only the primary is painted. That includes the
mirror of a window centred on the wall's midpoint (`2 * offset + size_w = wall_length`), which
coincides with the primary. A mirror that only touches the primary, beginning in the column after
the primary's last (`2 * (offset + size_w) = wall_length`) or ending in the column before its first
(`2 * offset = wall_length`), shares no cell with it, so it is neither rejected nor reported: both
are painted, and read as one opening twice the window's width. `sym=` takes a bare `true` or
`false`, and a window without it is not mirrored. Any other value (`sym=yes`, `sym="true"`, `sym=1`)
is an unreadable value: the window is drawn without its mirror, and the value is reported as
`W_IGNORED_ARGUMENT` ([Lint §11.3](/spec/lint/#113-error-vs-warning)). A window whose `repeat=` is
greater than 1 is the exception. Mirroring a series is reserved for a later extension, so a
`sym=true` series is not cut yet and is reported as `W_DEFERRED_MEMBER`, and an unreadable `sym=` is
not read as `false` there: that window is not cut either, and is reported as `W_DEFERRED_MEMBER`
beside the `W_IGNORED_ARGUMENT`.

**An arched window.** `shape=arch` rounds the top of each rectangle the window cuts: the two cells
at the ends of its top row are left to the wall, neither cut nor filled, and every other cell is cut
as `shape=rect` cuts it. A window without `shape=` is `rect`. A `repeat=` series and a `sym=true`
mirror round each rectangle they cut, and a frame is laid round the rectangle, so the two cells stay
the wall's ([Materials and Themes](/spec/materials-themes/#selector-bindings)). An arch needs a cell
between the ends of its top row and a row under it, so `shape=arch` on a window narrower than 3 or
lower than 2 is `E_INVALID_MEMBER`, as is any other identifier for `shape=`. So is an arched
`repeat=` series whose `step=` is less than the window's width, since each copy would cut the ends
the one before leaves to the wall. A value that is no identifier is `W_IGNORED_ARGUMENT`, and the
window is cut as `rect`.

**Which column a door stands in.** A door's wall-local column comes from an `at=` anchor or from
`offset=N`. The anchors are:

| Anchor | Column |
|---|---|
| `at=center` | `u = floor(wall_length / 2)`. Odd walls have a unique centre; even walls pick the column right of the midpoint. |
| `at=left` | The wall-local axis origin, `u = 0`. |
| `at=right` | The far corner, `u = wall_length - 1`. |

`offset=N` counts as a window's `offset=` does: from 0 at the wall's left end as seen from outside.
A number names a column between the wall's corners, `1 … wall_length - 2`. A corner column is where
the wall meets the one beside it, so a door there opens onto that wall: an `offset=` of 0 or
`wall_length - 1` is refused, and so is one of `wall_length` or more. A wall shorter than 3 has no
column between its corners. `at=` takes an anchor and nothing else, so `at=3` is refused. Its
finding names `offset=3` when column 3 lies between the corners, and the columns `offset=` takes
otherwise.

On an inner wall, `offset=N` names any column the outer walls do not take, and `at=left` and
`at=right` name the first and the last of them.

On an outer wall, from 2027.3.0, `at=left` names the first column between the corners, `u = 1`, and
`at=right` the last, `u = wall_length - 2`, and a wall with no such column refuses both. Until then
each is reported as `W_DEPRECATED`, whose note gives the `offset=` that stands the door there in
every release ([Compatibility Tiers §C.3](/spec/compatibility/#c3-how-a-break-is-communicated)).

A door names its column once. A door with neither key, with both, with an `at=` that names no
anchor, or whose column is not one its wall lets a door stand in is `E_INVALID_MEMBER` and cuts
nothing. The same column resolves both the door and any `connect` walkway anchored to it
([§9.3.5](/spec/components-editing-sites/#935-ports-and-connect)).

**Which rows a door opens.** A door under `level y=N` opens at row `N + 1`, the row above that
level's base plane, and stands two rows tall: its door block takes that row and the one above it
([Blockstate Model §6.1](/spec/blockstate/#61-derive-by-default-promote-on-override)). Both rows
MUST be inside one course of the masonry. A door whose two rows the walls as written hold in no one
course is `E_INVALID_MEMBER` and cuts nothing, the same finding the `window` on that body earns. A
door under a one-row course is refused the same way, since the row above it belongs to the roof or
to nothing. A door in a course whose `walls` paint nothing, or beside `walls` under a `level` that
is not placed, is `W_DEFERRED_MEMBER` instead, since the repair is on those walls or that level
([§9.3.5](/spec/components-editing-sites/#935-ports-and-connect) states the courses a `walls`
paints).

**What a door is built from.** A door's `mat_slot=` names its door block, and a door without one is
built from the registry pack's `@door.default`
([Materials and Themes §7.2](/spec/materials-themes/#tier-1-tokens)). The block MUST be a door, one
whose id ends in `_door`. Any other is `E_INCOMPATIBLE_MATERIAL` ([Lint](/spec/lint/)), as a sloped
roof bound outside the stair family is, and the door is built from `@door.default` beside the
error.

## 5.5 IDs, classes, addresses

Important members MAY declare `id=`, and `class=` groups members. Every member of a `struct` or
`def` body also gets an **address**, which the compiler derives from where the member stands
(parent, role, side, level and offset) and from what its line writes, not from the order lines are
written in. See
[Components, Editing, and Multi-building §9.2](/spec/components-editing-sites/#92-editing-model).

An address is one segment for each step from the body down to the member, joined by `.`, outermost
first: `window@front[0]`, or `level[1].window@front[0]` for a window under a `level`. A segment is
`ROLE@SIDE[N]`:

- `ROLE` is the member's keyword.
- `@SIDE` is the wall the line names, as written: its `side=` (`door@front[0]`), or else a dotted
  `at=` (`chest@inside.back[0]`, `button@front.outside[0]`). A `beam` over an opening writes its
  `at=` too, the opening's `id=` in place of a wall (`beam@entry.top[0]`). A line that names no wall
  writes no `@SIDE`: `walls[0]`, `level[1]`.
- `N` counts from 0 among the members of the same parent with the same `ROLE` and `@SIDE`, in the
  order of where they stand:
  1. along the wall: `offset=`, or else the column a door anchor in `at=` names
     ([§5.4](#54-selectors)) on the wall the line names, which runs the `W` of `size=` for `front`
     and `back` and its `H` for `left` and `right`, that `size=` being the `level`'s where the one
     the line stands under writes one. A line that writes neither, or whose `at=` names a wall or a
     cell, stands at 0. A window counts by its `offset=` as written, which with `anchor=` is the
     column of the cell the anchor names, not its first column;
  2. then up: `y=`, or the `Y` of a `level`'s `at=`, 0 when absent, so `level`s count from the
     lowest; a window's `y=` counts as written too;
  3. then the cell a coordinate `at=X,Y,Z` names, or else the box `from=` and `to=` span, whichever
     end is written first: its low corner, then its high corner, each compared by `y`, then `z`,
     then `x`. A line that writes none of them stands at `0,0,0`.

  A value these steps cannot read as a whole number sorts after every number: an `offset=`, `y=`,
  `from=` or `to=` of another kind, an `at=` that is no door anchor, wall or cell, such as the
  number [§5.4](#54-selectors) reserves, and `center` or `right` where the wall has no length to
  measure, on a line that names no `front`, `back`, `left` or `right` or in a `def` with no
  `size=`.

  Members that stand in the same place are ordered by what their lines write other than `id=`,
  `class=` and a `[selector]`. Their `key=value` pairs come first, sorted by key and compared pair
  by pair, key then value. Then come their bare values in the order written, the value after `->`,
  the edition of the `@edition` guard they stand under, and last the members nested under them
  that take an address: each body sorted by keyword, then by `@SIDE` with a line that names no wall
  first, then as this list orders members, and compared member by member. At each of these, the
  line that runs out first, or has no `->` or no guard, sorts first. Keys, values and editions
  compare as text, by Unicode code point, each value spelled one way: an integer in decimal digits,
  a decimal with no zero leading its whole part or ending its fraction and no `.` left with nothing
  after it, a string between its double quotes, a token with its `@` and any state literal without
  spaces, a list as its items joined by `, ` between `[` and `]`, a `mat_slot=` as the name of its
  slot, and anything else as written. So `height=10` sorts before `height=9`, `frame="oak"` before
  `frame=oak`, and `scale=02.50` and `scale=2.5` tie, as `scale=2.0` and `scale=2` do. Members
  that tie at every step keep the order their lines are written in.

A member carries its address whether or not it has an `id=`, so adding an `id=`, a `class=` or a
`[selector]` to a line renumbers nothing. A member under an `@edition` guard counts among the
members the guard stands in. An actuator patch (`door[id=front] opened_by=sig.x`) has no address
and takes no place in the count, and neither does a line nested under one: a patch stands nowhere,
and acts on the member its selector picks. A `[selector]` on a line of any other keyword makes no
patch, and the line is counted as any other is.

Reordering lines moves no address, except between members that tie at every step, which trade
theirs when their lines trade places. Adding a member of another role, on another wall, under
another parent, or further along the wall moves none either. A member added ahead of others of its
role on its wall renumbers those after it, so a member an edit must keep naming across such a
change carries an `id=`.

An `edit` line names a member by its address, `edit window@front[0] set y=2`, and selects the
member whose line gives it that address as written. An edit that moves a member, by setting its
`side=` or `offset=`, keeps its address, so the next edit names it the same way ([Components,
Editing, and Multi-building §9.2](/spec/components-editing-sites/#92-editing-model)).

`cairn parse --format json` prints each member line's address, and the ASCII dump of `cairn lower`
lists those of the members that built a cell or placed an entity. The `resolved_state` record of
each of those members, a struct's `circuit` included, carries its address
([Blockstate Model §6.2](/spec/blockstate/#62-intent_state-and-resolved_state)), so those
addresses feed `resolved_ir_hash`
([Versioning and Editions §10.6](/spec/versioning-editions/#106-provenance-and-lock)).

A `site` body's rows take no address. A `place` row's `id=` is required instead, and omitting it is
`E_INCOMPLETE_PLACE`. An address names nothing outside the body it sits in. A `place`'s `id=` is
what `east_of=` and `connect` refer to, and what its `.nbt` is written under, so an invented one
would be a name the author never wrote and cannot point at.

## 5.6 Keyword reference

Each item and member keyword, those of an `edit` line, and each `key=` a member's line accepts, in
one line with the section that specifies it. That section is normative, and this list is its index:
``cairn docs spec/syntax "`door`"`` prints one entry with the keys nested under it, and the language
server shows the entry's own line on hover.

**Items.**

- **`struct`.** One building, built from its body over the `size=WxH` footprint its line declares.
  See [Compilation Model §4.7](/spec/compilation/#47-level-grouping-and-volume-derivation).
- **`def`.** A reusable building, or a piece of one, with slots, which the `place` rows of a
  `site` put down and a body's `place` lines build inside it. See [Components, Editing, and
  Multi-building §9.1](/spec/components-editing-sites/#91-def-the-component-construct).
- **`theme`.** Binds each slot name to a material token, and through a selector row the block of a
  part of each member it selects. See
  [Materials and Themes §7.1](/spec/materials-themes/#71-slots-as-dependency-injection).
- **`site`.** Places `def`s beside one another and lays walkways between them. See
  [Components, Editing, and Multi-building
  §9.3](/spec/components-editing-sites/#93-multi-building-with-site).

**Top-level lines.**

- **`edit`.** Changes the members its target selects, wherever they are written. See [Components,
  Editing, and Multi-building §9.2](/spec/components-editing-sites/#92-editing-model).
  - **`set`.** Opens the `key=value` pairs those members take, each a key a line of their keyword
    takes or a `theme` selector of it matches on, apart from `id=`. See [Components, Editing, and
    Multi-building §9.2](/spec/components-editing-sites/#92-editing-model).

**Keys every member accepts.**

- **`id=`.** The member's name, which selectors, ports and `connect` rows refer to. See
  [§5.5](#55-ids-classes-addresses).
- **`class=`.** A group the member belongs to, which a theme's selector rows can match. See
  [§5.5](#55-ids-classes-addresses).
- **`mat_slot=`.** The slot whose material the member is built from. See [Materials and Themes
  §7.1](/spec/materials-themes/#71-slots-as-dependency-injection).

**Members.**

- **`floor`.** One layer of its material over the whole footprint, on the base plane. See
  [Compilation Model §4.7](/spec/compilation/#47-level-grouping-and-volume-derivation).
- **`walls`.** The footprint's outer ring in its material, from the row above the floor. See
  [Compilation Model §4.7](/spec/compilation/#47-level-grouping-and-volume-derivation).
  - **`height=`.** How many rows the walls rise.
  - **`to_roof=`.** With `true`, each column of the ring goes on above those rows to the roof over
    it; with `false`, the walls end at those rows and leave what is above them open. See
    [Compilation Model §4.3](/spec/compilation/#43-gable-roof-voxel-rules).
- **`fill`.** A box of its material, or of water poured once the blocks it may hold are placed.
  See [Blockstate Model §6.3](/spec/blockstate/#63-waterlogged). One cell thick and with an `id=`,
  it is an inner wall, which a `door` or `window` is cut in. See [§5.4](#54-selectors).
  - **`from=`.** One corner of the box, a coordinate triple.
  - **`to=`.** The opposite corner of the box, a coordinate triple.
  - **`fluid=`.** The fluid it pours in place of a material: `water`.
  - **`kind=`.** The kind of water it pours: `source`.
- **`door`.** A door cut into a wall, two rows tall. See [§5.4](#54-selectors).
  - **`side=`.** The wall it is cut in: `front`, `back`, `left` or `right`, or the `id=` of an inner
    wall, a `fill` one cell thick.
  - **`at=`.** Where along the wall it is cut: `center`, `left` or `right`.
  - **`offset=`.** In place of `at=`, the column it is cut in, between the wall's corners, counted
    from the wall's left end as seen from outside.
  - **`opened_by=`.** The signal that opens it. See
    [Redstone §14.2](/spec/redstone/#142-signal-binding).
  - **`facing=`.** The way it faces through its wall, `north`, `south`, `east` or `west`, in place
    of the derived way.
  - **`hinge=`.** The side its hinge is on, `left` or `right`, in place of the derived side.
  - **`open=`.** Whether it is built open, `true`, or closed, `false`.
- **`window`.** An opening cut into a wall and filled with its `mat_slot=` material, or left open
  without one. See [§5.4](#54-selectors).
  - **`side=`.** The wall it is cut in: `front`, `back`, `left` or `right`, or the `id=` of an inner
    wall, a `fill` one cell thick.
  - **`y=`.** The row of the cell its `anchor=` names, counted from the floor: its lowest row
    without one.
  - **`offset=`.** The column of the cell its `anchor=` names, counted from the wall's left end as
    seen from outside: its first column without one.
  - **`size=`.** Its width and height, `WxH`.
  - **`sym=`.** With `true`, a mirrored copy across the wall's midpoint is cut too.
  - **`repeat=`.** How many windows the series cuts along the wall, the first included.
  - **`step=`.** How many columns each window starts after the one before it.
  - **`shape=`.** The opening's outline: `rect`, or `arch`, which leaves the two ends of its top
    row to the wall. See [§5.4](#54-selectors).
  - **`anchor=`.** The cell of the window `offset=` and `y=` place, `bottom_left` when absent. See
    [Entities §8.2](/spec/entities/#82-anchor-conventions).
- **`roof`.** A roof over the walls, in the shape its `kind=` names. A sloped one climbs away from
  the wall top, and `to_roof=true` on the `walls` closes the gap under it. In a struct with no
  `walls` a roof seats on the tallest `column`, and with neither it lies on the base plane. See
  [Compilation Model
  §4.3](/spec/compilation/#43-gable-roof-voxel-rules).
  - **`kind=`.** Its shape: `gable`, `shed`, `hip` or `flat`.
  - **`overhang=`.** How many columns it reaches past the walls on every side.
  - **`slope_to=`.** The wall a `shed` roof rises toward.
  - **`footprint=`.** The cells it covers: only `struct`, the struct's `size=` footprint. See
    [Entities §8.2](/spec/entities/#82-anchor-conventions).
  - **`bounds=`.** What its overhang does to the body: only `expand`, which widens the block array.
    See [Entities §8.2](/spec/entities/#82-anchor-conventions).
- **`stair`.** An eave: a band of stairs in the overhang outside one wall. See [Compilation Model
  §4.3](/spec/compilation/#43-gable-roof-voxel-rules).
  - **`kind=`.** The kind of stair: `stairs`.
  - **`side=`.** The wall the band runs outside.
  - **`half=`.** The half of the cell the stairs sit in: `top` or `bottom`.
  - **`facing=`.** Which way the stairs face: `out` from the wall or `in` toward it.
  - **`shape=`.** The stairs' shape: `straight`, `inner_left`, `inner_right`, `outer_left` or
    `outer_right`.
  - **`y=`.** The row the band is on, counted from the base plane: `0`, the base plane, without one.
  - **`waterlogged=`.** `true` or `false` written into the stairs' state, or `auto` to let a water
    `fill` decide. See [Blockstate Model §6.3](/spec/blockstate/#63-waterlogged).
- **`beam`.** A run of pillar blocks laid along a wall's top row or over an opening. See
  [Blockstate Model §6.1](/spec/blockstate/#61-derive-by-default-promote-on-override).
  - **`kind=`.** The kind of beam: `pillar`.
  - **`at=`.** Where it is laid: `<side>.top` along that wall's top row, or `<id>.top` over the
    `door` or `window` with that `id=`.
  - **`axis=`.** The axis its blocks lie along, `x`, `y` or `z`, in place of along its wall.
- **`column`.** A run of its material standing upright on a cell, or a series of them. See
  [Blockstate Model §6.1](/spec/blockstate/#61-derive-by-default-promote-on-override).
  - **`at=`.** The cell its lowest block stands in, a coordinate triple.
  - **`height=`.** How many rows it rises.
  - **`repeat=`.** How many columns the series stands, the first included.
  - **`step=`.** How far each column stands from the one before it, a coordinate triple.
- **`arch`.** An opening cut through a box, with an upside-down stair at each end of its top row.
  See [Blockstate Model §6.1](/spec/blockstate/#61-derive-by-default-promote-on-override).
  - **`from=`.** One corner of the box, a coordinate triple.
  - **`to=`.** The opposite corner of the box, a coordinate triple.
  - **`axis=`.** The axis it spans, `x` or `z`, in place of the longer of the box's `x` and `z`
    sides.
  - **`repeat=`.** How many arches the series cuts, the first included.
  - **`step=`.** How far each arch lies from the one before it, a coordinate triple.
- **`staircase`.** Steps along the inside of a wall up to a `level`, cut through the floors between.
  See [Blockstate Model §6.1](/spec/blockstate/#61-derive-by-default-promote-on-override).
  - **`at=`.** The wall it climbs along: `inside.<side>`.
  - **`offset=`.** The wall column its first step is beside.
  - **`facing=`.** The way it climbs along the wall as seen from outside: `right`, or `left`.
  - **`to_level=`.** The `id=` of the `level` it climbs to, or the next one up without one.
- **`ladder`.** A ladder on the inside of a wall up to a `level`, cut through the floors between.
  See [Blockstate Model §6.1](/spec/blockstate/#61-derive-by-default-promote-on-override).
  - **`at=`.** The wall it hangs on: `inside.<side>`.
  - **`offset=`.** The wall column it hangs on.
  - **`to_level=`.** The `id=` of the `level` it climbs to, or the next one up without one.
- **`level`.** Groups the members under it, lifting each of them `y=` rows above the base plane, or
  standing them on a footprint of their own. See [Compilation Model
  §4.7](/spec/compilation/#47-level-grouping-and-volume-derivation).
  - **`y=`.** How many rows above the base plane its members stand.
  - **`at=`.** The low corner of a footprint of its own, a coordinate triple, in place of `y=`.
  - **`size=`.** That footprint, `WxH`, inside the struct's.
- **`pressure_plate`.** A pressure plate by a wall, a sensor. See
  [Redstone §14.2](/spec/redstone/#142-signal-binding).
  - **`at=`.** The wall and the face of it: `inside.<side>` or `<side>.outside`.
  - **`offset=`.** The wall column it is beside.
  - **`y=`.** The row it is on.
- **`lever`.** A lever on a wall or the floor by it, a sensor. See
  [Redstone §14.2](/spec/redstone/#142-signal-binding).
  - **`at=`.** The wall and the face of it: `inside.<side>` or `<side>.outside`.
  - **`offset=`.** The wall column it is beside.
  - **`y=`.** The row it is on.
  - **`facing=`.** The way it points, in place of away from the wall: `in`, `out`, `left`,
    `right`, `up` to stand on the block under it, or `down`. See
    [Blockstate Model §6.1](/spec/blockstate/#61-derive-by-default-promote-on-override).
- **`button`.** A button on a wall or the floor by it, a sensor. See
  [Redstone §14.2](/spec/redstone/#142-signal-binding).
  - **`at=`.** The wall and the face of it: `inside.<side>` or `<side>.outside`.
  - **`offset=`.** The wall column it is beside.
  - **`y=`.** The row it is on.
  - **`facing=`.** The way it points, in place of away from the wall: `in`, `out`, `left`,
    `right`, `up` to stand on the block under it, or `down`. See
    [Blockstate Model §6.1](/spec/blockstate/#61-derive-by-default-promote-on-override).
- **`daylight`.** A daylight detector by a wall, a sensor. See
  [Redstone §14.2](/spec/redstone/#142-signal-binding).
  - **`at=`.** The wall and the face of it: `inside.<side>` or `<side>.outside`.
  - **`offset=`.** The wall column it is beside.
  - **`y=`.** The row it is on.
- **`observer`.** An observer by a wall, a sensor. See
  [Redstone §14.2](/spec/redstone/#142-signal-binding).
  - **`at=`.** The wall and the face of it: `inside.<side>` or `<side>.outside`.
  - **`offset=`.** The wall column it is beside.
  - **`y=`.** The row it is on.
  - **`facing=`.** The way it faces, in place of away from the wall: `in`, `out`, `left`,
    `right`, `up` or `down`. See
    [Blockstate Model §6.1](/spec/blockstate/#61-derive-by-default-promote-on-override).
- **`lamp`.** A redstone lamp by a wall, an actuator. See
  [Redstone §14.2](/spec/redstone/#142-signal-binding).
  - **`at=`.** The wall and the face of it: `inside.<side>` or `<side>.outside`.
  - **`offset=`.** The wall column it is beside.
  - **`y=`.** The row it is on.
  - **`lit_by=`.** The signal that lights it.
- **`piston`.** A piston by a wall, an actuator. See
  [Redstone §14.2](/spec/redstone/#142-signal-binding).
  - **`at=`.** The wall and the face of it: `inside.<side>` or `<side>.outside`.
  - **`offset=`.** The wall column it is beside.
  - **`y=`.** The row it is on.
  - **`powered_by=`.** The signal that powers it.
  - **`facing=`.** The way it pushes, in place of away from the wall: `in`, `out`, `left`,
    `right`, `up` or `down`.
  - **`sticky=`.** With `true`, a sticky piston.
- **`dispenser`.** A dispenser by a wall, an actuator. See
  [Redstone §14.2](/spec/redstone/#142-signal-binding).
  - **`at=`.** The wall and the face of it: `inside.<side>` or `<side>.outside`.
  - **`offset=`.** The wall column it is beside.
  - **`y=`.** The row it is on.
  - **`fired_by=`.** The signal that fires it.
  - **`facing=`.** The way it fires, in place of away from the wall: `in`, `out`, `left`,
    `right`, `up` or `down`.
- **`chest`.** A chest by a wall, which pairs with a chest beside it. See [Blockstate Model
  §6.1](/spec/blockstate/#61-derive-by-default-promote-on-override).
  - **`at=`.** The wall and the face of it: `inside.<side>` or `<side>.outside`.
  - **`offset=`.** The wall column it is beside.
  - **`y=`.** The row it is on.
  - **`facing=`.** The way it faces, in place of away from the wall: `in`, `out`, `left` or
    `right`.
  - **`size=`.** With `single`, the chest is not paired.
  - **`waterlogged=`.** `true` or `false` written into the chest's state, or `auto` to let a water
    `fill` decide. See [Blockstate Model §6.3](/spec/blockstate/#63-waterlogged).
- **`trapdoor`.** A trapdoor by a wall or at a coordinate triple. See [Blockstate Model
  §6.1](/spec/blockstate/#61-derive-by-default-promote-on-override).
  - **`at=`.** Its cell, a coordinate triple, or a wall face as a `chest`'s is.
  - **`offset=`.** By a wall, the wall column it is beside.
  - **`y=`.** By a wall, the row it is on.
  - **`facing=`.** The way it faces: by a wall `in`, `out`, `left` or `right`, in place of away
    from the wall, and at a triple a compass word.
  - **`half=`.** The half of the cell it sits in: `top` or `bottom`.
  - **`open=`.** Whether it is built open, `true`, or closed, `false`.
  - **`waterlogged=`.** `true` or `false` written into the trapdoor's state, or `auto` to let a
    water `fill` decide. See [Blockstate Model §6.3](/spec/blockstate/#63-waterlogged).
- **`note_block`.** A note block at a coordinate triple. See [Blockstate Model
  §6.1](/spec/blockstate/#61-derive-by-default-promote-on-override).
  - **`at=`.** Its cell, a coordinate triple.
  - **`note=`.** Its note, a whole number from 0 to 24.
  - **`instrument=`.** The name of the instrument it plays.
- **`sign`.** A sign by a wall or at a coordinate triple, holding the text its line writes. See
  [Blockstate Model §6.1](/spec/blockstate/#61-derive-by-default-promote-on-override).
  - **`at=`.** Its cell, a coordinate triple, or a wall face as a `chest`'s is.
  - **`offset=`.** By a wall, the wall column it is beside.
  - **`y=`.** By a wall, the row it is on.
  - **`facing=`.** At a triple, the compass word it looks toward, hung on the block behind it, in
    place of standing on the block under it.
  - **`text=`.** Its front's text, a string or a list of up to four lines. See [Entities
    §8.1](/spec/entities/#81-two-tiers).
  - **`back=`.** Its back's text, a string or a list of up to four lines.
  - **`glowing=`.** With `true`, the text on both faces is lit.
- **`bed`.** A bed's head and foot, by a wall or at a coordinate triple. See [Blockstate Model
  §6.1](/spec/blockstate/#61-derive-by-default-promote-on-override).
  - **`at=`.** Its head's cell, a coordinate triple, or a wall face as a `chest`'s is.
  - **`offset=`.** By a wall, the wall column its head is beside.
  - **`y=`.** By a wall, the row it is on.
  - **`facing=`.** The way its head points: by a wall `left` or `right`, in place of toward the
    wall, and at a triple a compass word, which a bed there must write.
- **`painting`.** A painting hung on the face of the block behind it. See [Entities
  §8.1](/spec/entities/#hanging-entities).
  - **`at=`.** Its cell, a coordinate triple, or a wall face as a `chest`'s is.
  - **`offset=`.** By a wall, the wall column it is beside.
  - **`y=`.** By a wall, the row it is on.
  - **`facing=`.** At a triple, the way it looks, which it must write there: `north`, `south`,
    `east` or `west`.
  - **`variant=`.** The painting it shows, by the name the target's `paintings` table gives it.
  - **`nbt=`.** A compound put over what the build writes for it, under an `@edition` guard. See
    [Entities §8.1](/spec/entities/#81-two-tiers).
- **`item_frame`.** An item frame hung on a face, holding one item or none. See [Entities
  §8.1](/spec/entities/#hanging-entities).
  - **`at=`.** Its cell, a coordinate triple, or a wall face as a `chest`'s is.
  - **`offset=`.** By a wall, the wall column it is beside.
  - **`y=`.** By a wall, the row it is on.
  - **`facing=`.** At a triple, the way it looks, which it must write there: a compass word, `up`
    or `down`.
  - **`item=`.** The item it holds.
  - **`glowing=`.** With `true`, a glow item frame.
  - **`nbt=`.** A compound put over what the build writes for it, under an `@edition` guard. See
    [Entities §8.1](/spec/entities/#81-two-tiers).
- **`armor_stand`.** An armor stand on its cell's floor. See [Entities
  §8.1](/spec/entities/#standing-entities).
  - **`at=`.** Its cell, a coordinate triple, or a wall face as a `chest`'s is.
  - **`offset=`.** By a wall, the wall column it is beside.
  - **`y=`.** By a wall, the row it is on.
  - **`facing=`.** At a triple, the way it looks: `north`, `south`, `east` or `west`, or `south`
    without one.
  - **`nbt=`.** A compound put over what the build writes for it, under an `@edition` guard. See
    [Entities §8.1](/spec/entities/#81-two-tiers).
- **`villager`.** A villager on its cell's floor, offering the trades its `trade` lines name. See
  [Entities §8.1](/spec/entities/#standing-entities).
  - **`at=`.** Its cell, a coordinate triple, or a wall face as a `chest`'s is.
  - **`offset=`.** By a wall, the wall column it is beside.
  - **`y=`.** By a wall, the row it is on.
  - **`facing=`.** At a triple, the way it looks: `north`, `south`, `east` or `west`, or `south`
    without one.
  - **`profession=`.** Its profession, such as `librarian`, or `none` without one.
  - **`level=`.** Its level, from `novice` to `master`, or `novice` without one.
  - **`nbt=`.** A compound put over what the build writes for it, under an `@edition` guard. See
    [Entities §8.1](/spec/entities/#81-two-tiers).
- **`trade`.** One offer of a `villager` of the same body. See [Entities
  §8.1](/spec/entities/#standing-entities).
  - **`villager=`.** The `id=` of the villager that offers it.
  - **`buy=`.** The item it buys.
  - **`count=`.** How many of that item it buys, from 1 to 64.
  - **`sell=`.** The item it sells.
  - **`sell_count=`.** How many of that item it sells, from 1 to 64.
  - **`enchant=`.** An enchantment on the item it sells.
  - **`enchant_level=`.** That enchantment's level, from 1 to 255.
- **`text_display`.** Java's text display, drawing its text where it stands. See [Entities
  §8.1](/spec/entities/#displays).
  - **`at=`.** Its cell, a coordinate triple, or a wall face as a `chest`'s is.
  - **`offset=`.** By a wall, the wall column it is beside.
  - **`y=`.** By a wall, the row it is on.
  - **`facing=`.** At a triple, the way it looks: `north`, `south`, `east` or `west`, or `south`
    without one.
  - **`text=`.** Its text, a string or a list of lines.
  - **`billboard=`.** How it turns to the viewer: `fixed`, `vertical`, `horizontal` or `center`.
  - **`scale=`.** How much it scales what it draws along each axis, a number above 0.
  - **`nbt=`.** A compound put over what the build writes for it, under an `@edition` guard. See
    [Entities §8.1](/spec/entities/#81-two-tiers).
- **`block_display`.** Java's block display, drawing the block its `mat_slot=` binds. See
  [Entities §8.1](/spec/entities/#displays).
  - **`at=`.** Its cell, a coordinate triple, or a wall face as a `chest`'s is.
  - **`offset=`.** By a wall, the wall column it is beside.
  - **`y=`.** By a wall, the row it is on.
  - **`facing=`.** At a triple, the way it looks: `north`, `south`, `east` or `west`, or `south`
    without one.
  - **`scale=`.** How much it scales what it draws along each axis, a number above 0.
  - **`nbt=`.** A compound put over what the build writes for it, under an `@edition` guard. See
    [Entities §8.1](/spec/entities/#81-two-tiers).
- **`item_display`.** Java's item display, drawing the item its `item=` names. See [Entities
  §8.1](/spec/entities/#displays).
  - **`at=`.** Its cell, a coordinate triple, or a wall face as a `chest`'s is.
  - **`offset=`.** By a wall, the wall column it is beside.
  - **`y=`.** By a wall, the row it is on.
  - **`facing=`.** At a triple, the way it looks: `north`, `south`, `east` or `west`, or `south`
    without one.
  - **`item=`.** The item it draws, which it must write.
  - **`scale=`.** How much it scales what it draws along each axis, a number above 0.
  - **`nbt=`.** A compound put over what the build writes for it, under an `@edition` guard. See
    [Entities §8.1](/spec/entities/#81-two-tiers).
- **`hologram`.** Floating text built as the member form its `mat_slot=` binds, a `text_display`
  or a `sign`. See [Versioning and Editions
  §10.7](/spec/versioning-editions/#writing-an-alternative).
  - **`at=`.** Its cell, read as the member it is built as reads its own.
  - **`offset=`.** By a wall, the wall column it is beside.
  - **`y=`.** By a wall, the row it is on.
  - **`facing=`.** The way it looks, read as the member it is built as reads its own.
  - **`text=`.** Its text.
- **`spawn`.** Any other entity, by its id: the escape hatch for entities. See [Entities
  §8.1](/spec/entities/#standing-entities).
  - **`type=`.** The entity's id, which it must write.
  - **`at=`.** Its cell, a coordinate triple, or a wall face as a `chest`'s is.
  - **`offset=`.** By a wall, the wall column it is beside.
  - **`y=`.** By a wall, the row it is on.
  - **`facing=`.** At a triple, the way it looks: `north`, `south`, `east` or `west`, or `south`
    without one.
  - **`nbt=`.** A compound put over what the build writes for it, under an `@edition` guard. See
    [Entities §8.1](/spec/entities/#81-two-tiers).
- **`repeater`.** A redstone repeater placed by hand, a Tier 0 part. See
  [Redstone §14.1](/spec/redstone/#tier-0-parts).
  - **`at=`.** Its cell, a coordinate triple, or a wall face as a `pressure_plate`'s is.
  - **`offset=`.** By a wall, the wall column it is beside.
  - **`y=`.** By a wall, the row it is on.
  - **`facing=`.** The way it drives: `in`, `out`, `left` or `right` by a wall, a compass word at
    a triple.
  - **`delay=`.** Its delay, a whole number from 1 to 4.
- **`comparator`.** A redstone comparator placed by hand, a Tier 0 part. See
  [Redstone §14.1](/spec/redstone/#tier-0-parts).
  - **`at=`.** Its cell, a coordinate triple, or a wall face as a `pressure_plate`'s is.
  - **`offset=`.** By a wall, the wall column it is beside.
  - **`y=`.** By a wall, the row it is on.
  - **`facing=`.** The way it drives: `in`, `out`, `left` or `right` by a wall, a compass word at
    a triple.
  - **`mode=`.** Its mode: `compare` or `subtract`.
- **`redstone_torch`.** A redstone torch placed by hand, a Tier 0 part. See
  [Redstone §14.1](/spec/redstone/#tier-0-parts).
  - **`at=`.** Its cell, a coordinate triple, or a wall face as a `pressure_plate`'s is.
  - **`offset=`.** By a wall, the wall column it is beside.
  - **`y=`.** By a wall, the row it is on.
  - **`facing=`.** At a triple, the compass word naming the way it points from the side of the
    block it hangs on.
- **`redstone_dust`.** Redstone dust placed by hand, a Tier 0 part. See
  [Redstone §14.1](/spec/redstone/#tier-0-parts).
  - **`at=`.** Its cell, a coordinate triple, or a wall face as a `pressure_plate`'s is.
  - **`offset=`.** By a wall, the wall column it is beside.
  - **`y=`.** By a wall, the row it is on.
  - **`connect=`.** `none` for a dot or `all` for a cross, in place of the derived sides.
- **`circuit`.** Reserves the layers under the base plane that the scope's logic is laid in. See
  [Redstone §14.5](/spec/redstone/#145-place-and-route).
  - **`region=`.** The label naming the reservation.
  - **`void=`.** How many layers it reserves, at least 1.
- **`raw_block`.** One block named by its id, in one cell. See [Materials and Themes
  §7.4](/spec/materials-themes/#74-raw-blocks).
  - **`mat=`.** The block id, `namespace:path`, with an optional state literal.
  - **`at=`.** The cell, a coordinate triple.
  - **`nbt=`.** Its block's block entity, a compound written as given, under an `@edition` guard.
    See [Entities §8.1](/spec/entities/#81-two-tiers).
  - **`origin=`.** `imported`, which marks a line `cairn import` wrote.
- **`raw_fill`.** One block named by its id, in every cell of a box. See [Materials and Themes
  §7.4](/spec/materials-themes/#74-raw-blocks).
  - **`mat=`.** The block id, `namespace:path`, with an optional state literal.
  - **`from=`.** One corner of the box, a coordinate triple.
  - **`to=`.** The opposite corner of the box, a coordinate triple.
  - **`origin=`.** `imported`, which marks a line `cairn import` wrote.
- **`raw_repeat`.** Writes the `raw_block` and `raw_fill` lines under it again at a fixed step. See
  [Materials and Themes §7.4](/spec/materials-themes/#74-raw-blocks).
  - **`count=`.** How many copies are written, a positive integer.
  - **`step=`.** How far each copy lies from the one before, a coordinate triple.
- **`place`.** Places a `def` in a `site`, or builds one inside a `struct` or `def` body. See
  [Components, Editing, and Multi-building
  §9.3.2](/spec/components-editing-sites/#932-origin-selectors) and
  [§9.1.1](/spec/components-editing-sites/#911-a-def-placed-in-a-body).
  - **`use=`.** The `def` it places, in a body one of the file's or of the furniture library.
  - **`theme=`.** In a site, the theme the `def` is built with.
  - **`at=`.** In a site `origin`, which anchors it at world `(0, 0, 0)`, and in a body a wall face,
    `inside.<side>`, or a coordinate triple.
  - **`east_of=`.** In a site, the earlier place it stands east of.
  - **`north_of=`.** In a site, the earlier place it stands north of.
  - **`gap=`.** In a site, how many cells it leaves between itself and the place it stands beside.
  - **`offset=`.** By a wall, the wall column its back row starts at.
  - **`y=`.** By a wall, the row its lowest cells stand in.
  - **`facing=`.** At a triple, the compass word its front looks toward, in place of `south`.
- **`connect`.** A walkway between two ports, `FROM.PORT to TO.PORT`. See [Components, Editing,
  and Multi-building §9.3.5](/spec/components-editing-sites/#935-ports-and-connect).
  - **`path=`.** The material token the walkway is laid with.

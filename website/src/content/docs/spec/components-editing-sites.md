---
title: "9. Components, Editing, and Multi-building"
description: Reusable defs, the furniture library, edits by selector, and sites of several buildings joined by paths.
---

## 9.1 `def`, the component construct

`def` defines a slot-bearing Component, unified with `theme` and `site` by the same mechanism, so
the reference system does not fracture across editing, theming, and multi-building.

Parameterization (variable size and so on) is allowed; recursion is forbidden. A `def` may declare
`requires version>=X`, and the minimum version of a composite is the max of its parts
([Versioning and Editions](/spec/versioning-editions/)).

Until a parameter mechanism is specified, the header vocabulary is closed. A `def` header takes
`size=`, which lowering reads, and nothing else, and a `struct` header takes the same. Any other
key on either is refused as `E_UNKNOWN_ARGUMENT`. A key every member takes, `id=`, `class=` or
`mat_slot=`, is one of them: it belongs to a member, so it goes on a line in the body, as
`class=outer` does on the `walls` below ([Lint §11.3](/spec/lint/#113-error-vs-warning)).

```
def cottage size=9x7:
  floor  id=floor mat_slot=floor
  walls  id=walls class=outer mat_slot=wall height=4
  door   id=door  class=entry side=front at=center
  roof   id=roof  kind=gable mat_slot=roof
```

### 9.1.1 A `def` placed in a body

A `place` line in a `struct` or `def` body builds a `def` inside that body, as one piece of it: a
table on the floor, a hearth against a wall. Its `use=` names the `def`, its `at=` says where it
stands, and the theme of the body builds its slots.

```
struct tavern size=13x9
  floor id=base  mat_slot=floor
  walls id=shell mat_slot=wall height=5
  place use=fireplace at=inside.right offset=3 y=1
  place use=table     at=3,1,5
  place use=chair     at=2,1,5 facing=east
  place use=chair     at=4,1,5 facing=west
```

**What it builds.** A `def` placed in a body is built from its `fill` lines that write a
`mat_slot=`, each box measured from the low corner of the def's `size=` footprint, as on any `def`
body. Such a def holds nothing else. One with no `size=`, with a member line of any other kind, a
water `fill` among them, or with a `fill` whose `from=` and `to=` are not two coordinate triples or
whose box reaches past the def's footprint, is `E_INVALID_MEMBER` on the `place` line, which names
the first line it cannot build, and nothing is built there. So a def placed in a body places none
itself, and nesting stays one deep ([Syntax §5.2](/spec/syntax/#52-nesting)). It is a member of the
body it stands in, not a placement: it writes no structure file, the lockfile records no placement
for it, and it exposes no port.

**Which way it faces.** A def is written facing `front`, `+z`, and a body turns it about the
vertical axis by whole quarter turns. Its cells turn with it, and so does each state its blocks
write: a horizontal `facing`, an `axis` of `x` or `z`, a `rotation`, a `north`, `east`, `south` or
`west`, and the compass words of an `orientation` and of a rail's `shape`, each as the game turns
the blocks of a structure placed turned. A state the block leaves unwritten is not turned, though
the game would turn its default, so a slot whose block should turn writes that state: a bare
`@spruce_stairs` faces its default way however the def is turned, and `@spruce_stairs[facing=north]`
turns with it. The connection states of [Blockstate Model](/spec/blockstate/#connections) are
derived once the body is painted, from the blocks beside each cell in the body.

**Where it stands.** `at=` takes one of two forms:

- `at=inside.<side>` stands it against the inside face of that wall, turned so its front looks away
  from the wall: as written by the `back` wall, a half turn by `front`, and a quarter turn by `left`
  or `right`. For a `size=WxH` def, its back row takes the cells a `chest` with the same `at=` and
  `y=` takes at `offset=` and at the `W − 1` columns after it, toward the wall's right end seen from
  outside, and its `H` rows reach that far into the struct, each cell strictly inside the wall ring.
  `y=` is the row its lowest cells stand in, counted from the base row of the struct or of its
  `level`, and `offset=` and `y=` are `0` when absent.
- `at=X,Y,Z` stands it with the low corner of its turned footprint at that cell, its lowest cells
  in row `Y`. `facing=` is the compass word its front looks toward, `south` when absent: `south` is
  `+z`, as the def is written, and `west`, `north` or `east` turns it to look that way.

**Its materials.** Its slots are resolved against the theme of the body it stands in, as the body's
own members' are ([Materials and Themes
§7.1](/spec/materials-themes/#71-slots-as-dependency-injection)), once for each `place` line. A def
of the furniture library resolves a slot that theme does not bind against the library's own theme
instead ([§9.1.2](#912-the-furniture-library)). A def of the file in a body with no theme bound
builds none of its cells, and the body draws `W_NO_THEME_BOUND` ([Lint
§11.3](/spec/lint/#113-error-vs-warning)).

**How it is painted.** It paints in the `fixtures` phase ([Compilation Model
§4.1](/spec/compilation/#41-phase-evaluation)), over what the phases before it leave, so a table
set on the floor row replaces floor and a hearth set into a wall replaces wall. Its `place` line
owns every cell it paints, and two lines of that phase contesting a cell are resolved as
[Compilation Model §4.8](/spec/compilation/#48-within-phase-conflicts-and-the-palette) resolves
them.

**Its line.** In a body, `id=` is optional, and `theme=`, `east_of=`, `north_of=` and `gap=` are a
site's keys, which nothing reads there: each is `W_IGNORED_ARGUMENT` ([Lint
§11.3](/spec/lint/#113-error-vs-warning)). So are `offset=` and `y=` beside a coordinate `at=`,
`facing=` beside a wall's, and `offset=`, `y=` and `facing=` on a `site`'s rows. A line with no
`use=` or no `at=`, an `at=` of neither form, an `offset=` or `y=` that is not a non-negative
integer, a `facing=` that is not a compass word, and a def whose cells leave the wall ring or the
struct's footprint, or take a cell a `door`, `window` or `arch` holds, which painting it would
erase, are each `E_INVALID_MEMBER`, and the def is not built there. The def sizes the volume, so the
struct is at least as tall as its top row ([Compilation Model
§4.7](/spec/compilation/#47-level-grouping-and-volume-derivation)). A `use=` that names no `def`
of the file and none of the library's is `E_UNRESOLVED_PLACE_REF`, with the nearest name among both.
A `def` that a body's `place` names is used, so it draws no `W_UNUSED_DEF`.

### 9.1.2 The furniture library

The compiler ships a library of `def`s for furnishing a room. A body's `place use=NAME` that names
no `def` of the file names the library's, so a file that declares a `def` of the same name builds
its own. A `site`'s `use=` names the file's defs alone: one that names a def of the library and
none of the file is `E_UNRESOLVED_PLACE_REF`, with a note that only a body's `place` builds the
library's defs, ahead of the nearest name among the file's defs when one is near enough ([did you
mean](/spec/lint/#did-you-mean)).

The library is the source below. Its theme binds every slot its defs read, so a body whose theme
binds none of them still builds each piece. Each slot is named for its def and the part it builds. A
body whose theme binds one of those slots builds that piece from it instead, so `slot chair_seat ->
@spruce_stairs[facing=north]` makes every chair spruce. A binding the piece cannot be built from is
reported at the slot's row, as for a member of the file: a member form, which only a `hologram` is
built as, is `E_INVALID_MEMBER`, and a token, block or state literal the target lacks, or an
abstract token with no pack to map it, draws the finding it draws on any member's slot. Since none
of the def's lines is in the file, `E_PARITY_UNSUPPORTED` offers no `raw_block` under an `@edition`
guard. When no line of the file in the body reads the slot, each of those findings closes with a
note that names the library's def as reading it and offers dropping the row, so that the library's
theme binds it. When one does, dropping the row would leave that line unbound, so the note is left
out, and a finding the line draws too is said once. A slot the body's theme leaves unbound takes
the library theme's binding, and a finding on that stands on the `place` line, with a note that
names the slot for the body's theme to bind. `E_UNKNOWN_SLOT_TARGET` judges the row whatever reads
it, and `E_STATE_UNMAPPED` judges the state the def builds once turned, on the `place` line as on
any member's own line, so neither carries a note. The library's theme is not one of the file's:
`theme=` cannot name it, and a file may declare a theme of the same name.

```
theme furniture:
  slot table_leg            -> @oak_fence
  slot table_top            -> @oak_pressure_plate
  slot chair_seat           -> @oak_stairs[facing=north]
  slot fireplace_hearth     -> @bricks
  slot fireplace_fire       -> @campfire[facing=south]
  slot bookcase_shelves     -> @bookshelf
  slot crafting_table_bench -> @crafting_table
  slot furnace_oven         -> @furnace[facing=south]
  slot barrel_cask          -> @barrel[facing=up]
  slot lectern_stand        -> @lectern[facing=south]
  slot wall_torch_flame     -> @wall_torch[facing=south]
  slot lantern_light        -> @lantern[hanging=true]

def table size=1x1:
  fill id=leg mat_slot=table_leg from=0,0,0 to=0,0,0
  fill id=top mat_slot=table_top from=0,1,0 to=0,1,0

def chair size=1x1:
  fill id=seat mat_slot=chair_seat from=0,0,0 to=0,0,0

def fireplace size=3x1:
  fill id=left   mat_slot=fireplace_hearth from=0,0,0 to=0,2,0
  fill id=right  mat_slot=fireplace_hearth from=2,0,0 to=2,2,0
  fill id=mantel mat_slot=fireplace_hearth from=1,2,0 to=1,2,0
  fill id=fire   mat_slot=fireplace_fire   from=1,0,0 to=1,0,0

def bookcase size=1x1:
  fill id=shelves mat_slot=bookcase_shelves from=0,0,0 to=0,2,0

def crafting_table size=1x1:
  fill id=bench mat_slot=crafting_table_bench from=0,0,0 to=0,0,0

def furnace size=1x1:
  fill id=oven mat_slot=furnace_oven from=0,0,0 to=0,0,0

def barrel size=1x1:
  fill id=cask mat_slot=barrel_cask from=0,0,0 to=0,0,0

def lectern size=1x1:
  fill id=stand mat_slot=lectern_stand from=0,0,0 to=0,0,0

def wall_torch size=1x1:
  fill id=flame mat_slot=wall_torch_flame from=0,0,0 to=0,0,0

def lantern size=1x1:
  fill id=light mat_slot=lantern_light from=0,0,0 to=0,0,0
```

Each def is written with its front toward `+z` and its back toward `-z`, so a `chair`'s stair has
its back to the def's back, a `furnace` or `lectern` opens toward its front, and a `wall_torch`
hangs on the block behind it. By a wall, its back is the wall: a `place use=wall_torch
at=inside.left offset=3 y=3` hangs a torch on the left wall, and a `place use=chair
at=inside.back offset=2 y=1` sets a chair with its back to the back wall. A `lantern` hangs from
the block above it.

## 9.2 Editing model

Important members carry `id=`. Every member of a `struct` or `def` body also gets a **meaning-based
stable address** derived from parent / role / side / level / offset rather than from generation
order. `window@front[0]` is the window whose `offset=` is nearest the left end of the front wall,
and `level[1].window@front[0]` the one nearest it under the second `level` from the bottom. [Syntax
§5.5](/spec/syntax/#55-ids-classes-addresses) gives the form and how members of one role on one wall
are counted. Reordering lines moves no address, except between members that tie at every step of
that count, which trade theirs. Adding a member of another role, on another wall or further along
the wall moves none either. A member added ahead of others of its role on its wall renumbers those
after it, which is what `id=` is for.

Edits are a patch DSL against a selector or address:

```
edit window[class=vent][level=floor2] set shape=arch
edit window@front[0]                  set mat_slot=accent_glass
edit door[id=entry]                   set side=front at=center
```

**The line.** An edit is a top-level line, `edit TARGET set key=value …`, with at least one
`key=value` after `set`. It may stand anywhere among the items, before or after the bodies it
changes. No body reads one, so an `edit` that opens a line of a `struct`, `def` or `site` body, at
any depth, or a row of a `theme`, is `E_PARSE` at its `edit`, whatever follows it. Its target takes
one of two forms:

- A **selector**: a member keyword and its attributes in brackets, in the grammar of a `theme`'s
  selector rows ([Materials and Themes
  §7.1](/spec/materials-themes/#71-slots-as-dependency-injection)). It selects every member of that
  keyword that matches each attribute, so `window[]` selects every window. Brackets may follow one
  another, and `window[class=vent][level=floor2]` is `window[class=vent,level=floor2]`. `level=NAME`
  matches a member that stands under a `level` whose `id=` is `NAME`. Any other attribute matches
  the value its key holds on the member's line, with `class=`, `id=` and `mat_slot=` compared as
  label text.
- An **address** ([Syntax §5.5](/spec/syntax/#55-ids-classes-addresses)), such as `window@front[0]`
  or `level[1].door@inside.back[0]`, which selects the member of each body that carries it. A
  bracket that holds a whole number is an address step, so `roof[0]` names the first `roof`, and
  anything else in a bracket is a selector's attributes.

A keyword with neither after it, as in `edit window set shape=arch`, does not parse (`E_PARSE`). A
theme's selector row always carries its brackets, and an edit's selector is written the same way, so
every window is `window[]`.

**What an edit reaches.** An edit selects among the members of every `struct` and `def` body, those
under a `level` or an `@edition` guard included, so an edit of a `def`'s member changes every
`place` that uses the `def`. It reaches no `site` row: a row places a whole build rather than
standing in one, takes no address, and is edited on its own line. It reaches no actuator patch
(`door[id=entry] opened_by=sig.open`) either, which stands nowhere and adds to the member its
selector picks. An edit of that member changes the member, and the patch still binds to it, since no
edit changes an `id=`.

**Each edit reads the lines as written.** An edit selects among the members as their lines write
them, before any edit applies, and the edits then apply in source order, so when two edits set one
key on the same member the later value stands. No edit changes what another selects. After `edit
window[class=a] set class=b`, an `edit window[class=b] set y=3` changes the windows written
`class=b` and not the ones the first edit gave that class. A member keeps the address its line gives
it in the same way: an edit that sets `side=` or `offset=` moves the member's blocks and not its
address, so every edit names the member by that address. What an edit selects can therefore be read
from its own line and the lines it names, wherever the other edits stand.

**Where a key goes.** An edit writes each `key=value` where the member's line would have put it
([Blockstate Model §6.2](/spec/blockstate/#62-intent_state-and-resolved_state)), replacing the value
the line wrote or adding one it did not. A blockstate key the keyword names goes into the member's
`intent_state`, a `class=` or `mat_slot=` whose value is a label into the field of its own, and
every other key into the member's arguments. An edit never writes `resolved_state`: lowering derives
it again from the edited members. Every later pass reads the edited members, so a key an edit sets
is checked as the line's own would be. A value of the wrong type is a type mismatch, a key written
twice in one edit's selector or after its `set` is `E_DUPLICATE_ARG`, and a key no pass reads yet is
`W_IGNORED_ARGUMENT`. A finding about a value an edit wrote judges the value itself, as a type
mismatch does, or a name in it that names nothing, such as a `mat_slot=` its theme does not declare,
a `use=` that names no def or a block id the target does not have. It points at that value on the
edit's line, and is reported once however many members the edit selects. A finding that refuses a
member, such as the `E_INVALID_MEMBER` of a value the member does not take or of a member the edit
leaves unbuildable, judges the member as the edits leave it: an `offset=` that fits one wall can run
past another. It is reported on the line of each member it refuses. Any finding on the line of a
member carries a note at each edit that set a key of that member; an edit none of whose keys is
applied sets none, and draws no such note.

**What an edit may set.** An edit sets the keys a line of its keyword takes, and the keys a `theme`
selector of that keyword matches on ([Lint §11.3](/spec/lint/#113-error-vs-warning)), apart from
`id=`. Any other key is `E_EDIT_UNKNOWN_KEY` and is not applied, while the edit's other keys are. A
key outside the keyword's vocabulary names nothing, as it would on the line, and the finding lists
the keys an edit of that keyword sets. `id=` is what edits, theme selectors and actuator patches
name a member by, so an edit that renamed a member would change what the other lines select: a
member's `id=` is written on its own line.

**An edit that selects nothing.** An edit whose target matches no member changes nothing, and is
`E_EDIT_UNMATCHED`, an error ([Lint §11.3](/spec/lint/#113-error-vs-warning)). For an address, the
finding lists the addresses the members of its keyword carry. An edit that names a keyword that is
not a member keyword, as its selector's or at any step of its address, is `E_UNKNOWN_KEYWORD` alone.
A line refused for standing under an `@edition` guard (`E_SEMANTIC_IN_EDITION_GUARD`) is no member,
since no build reads it. An edit that selects no member, but would select that line or one indented
under it were every guard's lines written outside it, is not `E_EDIT_UNMATCHED`: the repair is on
the refused line, and its finding carries a note at the edit.

**Edit stability.** Editing at the level of a concept, such as "make only the second-floor windows
arched", must be possible without breaking the whole. An edit's AST diff looks only at what a line
writes, its `intent_state` and its arguments ([Blockstate Model](/spec/blockstate/)), so a change in
derived results does not count against it. Its NBT diff counts every cell whose block changed,
derived states included, which is where a change that ripples into an unrelated member shows. The
evaluation measures both on two whole programs, before and after a follow-up request ([Evaluation
Framework](/spec/evaluation/#131-primary-metrics)). An edit still reaches past the members it
selects where another member's `resolved_state` follows them: a chest an edit moves away leaves its
pair a single chest, and walls an edit makes taller lift the roof on them. `W_EDIT_RIPPLE` reports
each member that changes this way ([Lint](/spec/lint/#edits)), so an edit meant for the second-floor
windows says so when it changed something else.

When an edit selects a member, lowering builds each body twice, with its edits and as written, and
compares the cells of every member no edit selected, matched by its line. A member under one an edit
selects counts as selected, since it moves with that member, as the windows of a `level` do when an
edit sets the level's `y=`. Such a member is reported once per structure when one of its cells holds
another state with the edits than without them, or when it holds a cell in one build and not in the
other. The finding names the first such cell in block-array order, written as a member's `at=` would
write it ([Lint](/spec/lint/#naming-a-cell)), and the edits that set a key of a member of that body.
A cell a selected member holds in either build is left out, since what stands there is the edit's
own doing. A `def` placed in a body is one member of that body, its `place` line, and a ripple into
any cell that line holds is reported on it. In leaving cells out, though, each of those cells counts
as held by the def's `fill` that painted it last, so a cell a selected `fill` holds in either build
is left out as one a selected member holds is. An edit that sets a key of a member of that def is
among the edits a finding in that body names. An edit that changes the box a body builds into moves
every other member's cells with it, as a roof's `overhang=` widens the box on each side alike, so
the written build's cells are shifted by half the change in width and in depth before they are
compared.

`W_EDIT_RIPPLE` is a finding of block-array lowering, and each command sees the changes its lowering
derives. `cairn compile`, `cairn lower`, `cairn info`, `cairn synth` from its `edition` stage on,
and `cairn check --edition E --target V` read the blocks beside a member from a registry pack
([Blockstate Model §6.1](/spec/blockstate/#connections)), so they see a chest's pairing or a pane's
sides change. A `cairn check` with no `--target`, and the language server, lower with no target at
all and derive no connection, so they see only the changes in where a member's blocks stand, such as
the roof that taller walls lift.

## 9.3 Multi-building with `site`

Never make the AI do absolute-coordinate arithmetic. Placements are topological constraints;
resolving them to coordinates is the compiler's job.

```
site village:
  place id=home1 use=cottage theme=medieval at=origin
  place id=home2 use=cottage theme=medieval east_of=home1 gap=4
  connect home1.door to home2.door path=@gravel
```

Each struct exposes ports (position, normal, width) and `connect` joins them. Villages and castles
past the structure block's 48³ limit are expressed as a composition of several structs.

### 9.3.1 Coordinate convention

`east` advances along `+x` and `north` retreats along `-z`. This matches "front is `+z`" from
[§5.4](/spec/syntax/#54-selectors): a building whose `front` faces south sits with its facade on `+z`, and
`north_of=X` puts the next placement behind it. The four wall selectors face outward along
`front` `+z`, `back` `-z`, `left` `-x` and `right` `+x`.

The Y axis is unaffected by topological selectors; every placement currently lands at `y = 0`.

### 9.3.2 Origin selectors

Each `place` of a site carries **exactly one** of `at`, `east_of`, `north_of`. In the formulas
below, `prior` is the placement `ID` names and `new` is the one being placed. An origin is a
placement's low-`x`, low-`z` corner, and `dims` is its full extent: the `size=WxH` footprint plus
the roof's `overhang=` columns on each side, the same inflated extent the lockfile records.

| Selector | Effect | Notes |
|---|---|---|
| `at=origin` | Anchors at world `(0, 0, 0)`. | The only legal `at=` value in a site. The first `place` in a site must use it, since there is no implicit default. |
| `east_of=ID gap=N` | New origin = `(prior.x + prior.dims.x + N, prior.y, prior.z)`. | `ID` must name a place declared earlier in the same `site`. `gap` is in blocks between the two facing bounding-box faces (each the wall plus its `overhang=` columns; `0` → the boxes touch), defaulting to `0`. |
| `north_of=ID gap=N` | New origin = `(prior.x, prior.y, prior.z − new.dims.z − N)`. | Same `ID` and `gap` rules as `east_of`. Because an origin is the low-`z` corner, the step back is the new placement's own depth: that is what puts its `+z` face `N` blocks from the prior's `−z` face whichever of the two is deeper. |

A `place` with no origin selector or more than one, an `at=` other than `origin`, or an `east_of=`
/ `north_of=` whose value is not a label is `E_INVALID_PLACE_ORIGIN`.

`east_of=` and `north_of=` keep a row clear of the row they name and of no other, and `at=origin`
keeps it clear of nothing. So a second `at=origin`, or a chain of relative rows that comes back
onto a row placed along another chain, can land on a placement. Two rows of one site whose boxes
share a cell are `E_PLACEMENT_OVERLAP` ([Lint](/spec/lint/#sites-and-placements)).

`gap=` belongs to the two relative selectors. An `at=origin` row is anchored absolutely and reads
no distance, so a `gap=` written beside it is read by nothing and reported as `W_IGNORED_ARGUMENT`
([Lint §11.3](/spec/lint/#113-error-vs-warning)). The argument is real, and which of the two the
author meant is theirs to say.

On a relative row, `gap=` takes a non-negative integer, the number of cells left between the two
bodies, so neither reaches into the other. A negative value does not parse: `gap=-3` is `E_PARSE`,
since no `key=` value starts with `-`. Any other value (`gap=wide`, `gap="4"`) is an unreadable
value: the row is placed as `gap=0` places it, and the value is reported as `W_IGNORED_ARGUMENT`.

An origin is recorded as a 32-bit signed coordinate. A row whose origin, or the far edge of whose
body, works out past that range is not placed at all and is reported as `W_DEFERRED_MEMBER`, as is
every row placed relative to it. It is refused rather than clamped to the edge: a clamped origin is
not the one the source asks for, two rows clamped to one edge land on one coordinate, and a cell
past the range has no coordinate at all.

Every row refused for its origin or its far edge still reports what its `def` body raises, and so
does one refused because the row it is placed relative to was. An `E_INCOMPATIBLE_MATERIAL` or
`W_NO_THEME_BOUND` is a defect in the `def` or the theme wherever the row lands. An unreadable
`gap=` on any row that is not placed is reported with a note saying so.

### 9.3.3 Cross-scope references

Every `place` row of a site declares `id=`, `use=`, and `theme=`. A row short of any of them cannot
become a placement: there is no name for its structure file, no `def` to instantiate, or no theme to
resolve its `mat_slot=` members against. That is `E_INCOMPLETE_PLACE`. The message names every
missing key, and the row is dropped. A key that is present but not a label (`use=3`) is
`E_TYPE_MISMATCH_LABEL` instead.

`id=` is required rather than auto-assigned, unlike the geometry members of
[§9.2](#92-editing-model), because it is the name `east_of=` and `connect` refer to and the name its
structure file is written under ([§9.3.4](#934-output-naming)).

| Code | Cause |
|---|---|
| `E_UNRESOLVED_PLACE_REF` | `use=NAME` does not name a top-level `def`. Carries a nearest-match suggestion. When `NAME` is a def of the furniture library, a note ahead of the suggestion says that only a body's `place` builds that def ([§9.1.2](#912-the-furniture-library)). |
| `E_UNRESOLVED_THEME_REF` | `theme=NAME` does not name a `theme` in the same file. Carries a nearest-match suggestion. |
| `E_DUPLICATE_PLACE_ID` | Two `place` rows in one site share an `id=`. The diagnostic points back to the first declaration. |
| `W_UNUSED_DEF` | A `def` no `place use=NAME` references. Advisory, so a typo on the `use=` side does not silently produce an empty build. |

### 9.3.4 Output naming

The compiler writes one structure file (`.nbt` on Java, `.mcstructure` on Bedrock) per `place`,
named after the `id=` (`home1.nbt`, `home2.nbt`), directly into the output directory. These ids are
each `E_INVALID_PLACE_ID` ([Lint](/spec/lint/)):

- one carrying `/` or `\`, which would name a path rather than a file;
- one carrying a character a Windows file name cannot hold, which could not be written there;
- one spelling a device name Windows reserves, such as `CON` or `NUL`, which may be opened there as
  the device.

The site is not part of the name. The same directory holds every `struct`, written under its own
name (`E_INVALID_STRUCT_NAME` when that name spells such a device), and every walkway
([§9.3.5](#935-ports-and-connect)). Two artifacts that would share a file name, compared ignoring
case and Unicode normalization, are `E_OUTPUT_NAME_COLLISION`: a `place` named after a `struct`, or
one `id=` placed in two sites, is refused rather than written over the other. A name longer than 239
bytes in UTF-8 is `E_OUTPUT_NAME_TOO_LONG`, since a file name has no room left once the longest
extension and scratch suffix a build adds, `.mcstructure.tmp`, follow it. Nor is an artifact written
over the source being compiled: one whose path, or a scratch path it is written through, names the
source, as `hut.nbt` does when the source is `hut.nbt` and builds `struct hut`, refuses the compile
([Versioning and Editions §10.6](/spec/versioning-editions/#106-provenance-and-lock)).

`cairn compile --structure-format litematic` writes a site as one `.litematic` named after the site
instead, each placement and walkway a region in it named as its `.nbt` file would be. A `struct` or
another site whose name matches the site's ignoring case would write the same file, and the compile
refuses it ([§12.1.1](/spec/ecosystem-interop/#1211-litematica)). A site named after such a device
is `E_INVALID_SITE_NAME`, and one whose name is longer than 239 bytes `E_OUTPUT_NAME_TOO_LONG`,
whichever format the build writes. `--structure-format schem` names the files as `.nbt` does, each
`.schem` carrying its placement's or walkway's origin as its `Offset`
([§12.1.2](/spec/ecosystem-interop/#1212-sponge-schematic)).

The world-space origin and the `(site, def, theme)` provenance of every placement is recorded in
the lockfile, by default `<source>.lock` beside the source (`village.crn.lock` for `village.crn`),
under `placements`, so a downstream consumer can rebuild the layout without re-running the
coordinate solver.

### 9.3.5 Ports and `connect`

`connect FROM.PORT to TO.PORT path=@MATERIAL` lays a 1-block-wide walkway between two named ports on
placements within the same `site`. The two ends name two different ports, of one placement or of
two. A row that names one port at both ends, as `connect a.door to a.door`, joins nothing and is
most likely a typo for another port, so it is `E_SELF_CONNECT` and lays no walkway.

**What a port is.** A port is the `(place, member_id)` pair that `PLACE.PORT` resolves to. Ports are
exposed on `door` and `window` members declared in the body of the referenced `def` or directly
under one of its `level`s. Every such member is a candidate, so one `id=` carried by two of them is
`E_AMBIGUOUS_PORT`, whether the two are a member of the body and one under a `level` or members
under two `level`s. A member under a `level` inside a `level` is no port: that nesting builds
nothing (`E_UNSUPPORTED_NESTING`). A member that is no `door` or `window` is no port either: an
`id=` that only such a member carries, a `walls`, a `stair` or a `roof` say, is `E_UNRESOLVED_PORT`,
naming what that member is, and the member is no candidate beside a door or window carrying the same
`id=`. A port is where a strip enters a building, through a wall the source opened, and no other
member opens one: an eave `stair` is a band along the top of a wall, and a roof is reached only by
climbing, which a walkway does not do. Nor does a strip reach an opening in an inner wall, which has
the building on both sides of it ([§5.4](/spec/syntax/#54-selectors)): its row is dropped with a
`W_DEFERRED_MEMBER` whose note names that wall.

**Where a port sits.** One block outside the member's `side=` wall, on the base row of the `level`
it stands under: `place_origin.1 + N` under `level y=N` or a `level` whose `at=` names row `N`, and
the placement's ground row `place_origin.1` for a member of the body. For a door, that is the row
its threshold stands on. `front` / `back` / `left` / `right` map to `+z` / `-z` / `-x` / `+x`
([§9.3.1](#931-coordinate-convention)). The wall-local offset comes from:

- a `door`'s column, from its `at=` anchor or its `offset=` ([§5.4](/spec/syntax/#54-selectors)).
- a `window`'s geometric centre, `offset + size.w / 2`, where `offset` is the window's first
  column, read the way the cut reads it: an absent `offset=` as `0`, and an `anchor=` naming a
  later column moving it left ([§5.4](/spec/syntax/#54-selectors)).

Under a `level` on a footprint of its own ([Compilation Model
§4.7](/spec/compilation/#a-level-on-its-own-footprint)) the wall, and the offset along it, are that
level's, so the door of a wing opens into the corner the wing and the house leave between them.

The placement's overhang shifts the port out into the overhang ring beyond the outer face. A
`window`'s authored `y=` does **not** lift the port off its level's base row: the walkway is a
1-voxel flat strip whose Y must agree with the other endpoint. A `sym=true` window contributes a
single port at the primary `offset` side. Its mirrored cut, when there is one, appears in the wall
too, but the `id=` resolves to one coordinate. A mirror that overlaps or coincides with the window
is skipped ([§5.4](/spec/syntax/#54-selectors)), and the window keeps its primary cut and its port.

**A port is somewhere a wall was opened.** Both port roles are openings cut through masonry, so a
placement whose walls do not reach the rows the opening needs anchors neither: a `door` needs the
two rows it stands in inside one course, and a `window` needs its whole rectangle inside one.

```
rows N + 1 and N + 2 in one course                     # door
offset + size.w ≤ wall_length                          # window, horizontal
every row of N + y … N + y + size.h - 1 in one course  # window, vertical
```

There `N` is the base row of the `level` the member stands under, `0` in the body, and `offset` and
`y` are the window's first column and lowest row, which its `anchor=` moves off the values written
([§5.4](/spec/syntax/#54-selectors)). A member under a `level` whose `y=`, `at=` or `size=` does not
read builds nothing, and its port is refused with a note at that `level`.

Those are the rules a port reads for itself. It also anchors only on an opening the openings pass
actually cut. A `window` left uncut by an argument only the cut reads (`repeat=` or `step=`,
including a `repeat=` above 1 written beside `sym=true` or an unreadable `sym=`), or whose own
`mat_slot=` resolves to no block, leaves its wall standing, and its port is refused with it. A
`sym=true` window whose mirror is skipped is reported with `W_DEFERRED_MEMBER` for the mirror, but
its own rectangle is cut, so its port anchors.

A `walls height=H` member under `level y=N` paints world rows `N + 1 … N + H`, starting one above
the level's base row. The base row is where that level's `floor` lies
([Compilation Model §4.7](/spec/compilation/#47-level-grouping-and-volume-derivation)), and the
struct's own slab owns row `0`. Courses that touch merge, so
`walls height=5` plus a `level y=5 walls height=4` is one wall from row 1 to row 9, and a window
spanning the seam is inside it. Courses with air between them do not merge, and a window hung in
the gap is outside every one of them. A `door` member of the `def` body opens at row `1`, so a
placement whose only masonry is a `level y=6 walls` is a wall the doorway never reaches. The same
body's `window` is refused for the same reason, while a `door` under that `level y=6` opens at row
`7`, inside it once those walls are two rows tall.

The rows a port is judged against are the rows the placement **painted**. That is the same value
the openings pass cut against, not a second reading of the `def`. A `walls` whose `mat_slot=` does
not resolve paints nothing, so the cut is deferred and the port is refused with it. A `walls`
declared inside a `level` paints its rows, so the cut happens and the port stands on it.

A port that cannot be placed drops its row with a `W_DEFERRED_MEMBER` carrying one note per refused
endpoint, naming the one rule that endpoint broke: the `side=` or `at=` it was written with, the
inner wall its `side=` names, the window argument it lacks or wrote in the wrong shape, how far its
rectangle runs past the wall, which rows the masonry does and does not cover, that the openings pass
did not cut it, or that the `level` it stands under is not placed. The note points at the member's
line, or for that last rule at the `level`'s line; the finding on the `level` or on its members says
why it is not. When the fault is a `side=` that names no wall, an argument or the masonry, that line
carries the member's own finding too, worded from the same reading of the argument, so the two never
disagree about what was written. A port pushed past the coordinate range by its `place` has no
member line to point at and says so on the row alone.

**How the path runs.** A Manhattan L, x-axis leg then z-axis leg, at the two ports' shared Y. 3D
path search over staircases and multi-level walkways is out of scope by design. Two ports on
different rows, such as a door under `level y=4` and a door in a `def` body, share no Y, so the
row lays nothing and is reported as `W_DEFERRED_MEMBER`. Two ports on one row in two placements are
joined by a strip on that row: two under `level`s of one `y=`, or a member of the body and one under
`level y=0`. Above the ground row, that strip is a bridge between upper floors. It stands only on
what its site builds under it, so at a pinned target a bridge of a block that falls, such as
`@gravel`, over air is `W_UNSUPPORTED_BLOCK` ([Lint](/spec/lint/#constraint-checks)).

The strip's row is its plane, and every cell a placement of its site takes up on that plane is in
the way. On a row from its ground row to its top, a placement takes up every cell of its `size=`
footprint, the room inside its walls as much as the walls, so a strip neither crosses a room nor
runs in at a window. With `level`s on footprints of their own, it takes up those of each from the
level's base row to its roof, and the cells of its `size=` from the lowest row of a `floor` or
`walls` that stands on it. Outside the footprint, a placement the walkway does not join takes up the
rest of its box too, the overhang ring under its eaves, where its file writes air above the ground
row, and a strip keeps the same distance on every row. One of the two it joins takes up only the
blocks it builds in that ring, such as an eave, and leaves the rest open, since its own ports stand
there. A placement whose top is below the row takes up none of it, so a strip can bridge over a
lower building. When the L would cross a taken cell, the compiler searches that plane for a detour:
the shortest route around the obstacle, and among equal-length routes the one with the fewest turns,
with deterministic tie-breaking so the same source always lays the same strip.

The row falls back to the straight L, with the colliding cells skipped, only when no unobstructed
route exists at all:

- a port stands on a cell another placement of its site takes up, on a block its own placement lays
  on the port cell, or inside a footprint of its own placement, as the door of a keep that opens on
  its courtyard does;
- the target is fully enclosed;
- the search goes past the router's area cap.

The router searches the box spanning both ports and every placement of the walkway's site that
reaches the walk plane, so the cap can be reached by a distant pair of ports or by placements spread
wide. A placement of another site is never in the way, since each site is a layout of its own.

That earns one `W_WALKWAY_BLOCKED` naming the concrete cause and its remedy: move the buried door
or window (or the block on its port cell), widen the gap, bring the two structures closer, or bring
the placements that stretch the box closer. `--format json` carries `data: { kind:
"walkway_blocked", skipped: N }` when cells were skipped. When the straight L itself is past the
cap, the walkway is not laid at all and the finding carries no `data`.

**Material.** `path=@TOKEN` lifts through the same `mat_slot=` pipeline as member materials.
Concrete tokens like `@gravel` work without a registry pack; abstract tokens like `@path.gravel`
need the pack's materials catalog and surface `W_ABSTRACT_TOKEN_DEFERRED` or
`E_UNKNOWN_ABSTRACT_TOKEN` on a miss.

**Output.** Each `connect` row that lays its walkway writes one structure file named after its site
and ports (`hamlet_walkway_home1_entry__home2_entry.nbt`) and records a `walkways:` entry in the
lockfile with the world origin, dims, and resolved path material. The file's box is the box around
the strip, and every cell of it the strip does not lay, as round a detour or where a
`W_WALKWAY_BLOCKED` fallback skips a cell, is a structure void
([Ecosystem Interop §12.1](/spec/ecosystem-interop/#121-forward-direction)). Placing the file leaves
those cells as the world has them, so the cells it does not lay never clear a building or another
strip in its box.

A row that lays no block has lost a walkway the source asked for. That happens for:

- an endpoint whose `place` resolved but did not lower (`W_DEFERRED_MEMBER`), as when its `def` has
  no `size=` or its origin falls past the coordinate range;
- a port that cannot be placed;
- an id the walkway's name cannot carry;
- a path material that does not resolve;
- a straight L that is itself past the router's search-area cap;
- a straight L whose every cell overlaps a placement, which leaves no cell of the strip to lay;
- two ports on different rows.

At a shipped target, `cairn compile` then refuses the build with `E_PARTIAL_BUILD`, as it does for
a lost scope, and `cairn check --edition E --target V` refuses with it too ([Lint](/spec/lint/)). A
`cairn check` without `--target` reports the findings behind the loss that need no target, but not
the loss itself ([Lint §11.3](/spec/lint/#113-error-vs-warning)). The loss is named
`site::SITE::FROM ↔ TO`, with the ports as the row wrote them.

An endpoint whose `place` row did not resolve at all (such as `E_INCOMPLETE_PLACE`,
`E_INVALID_PLACE_ID`, `E_INVALID_PLACE_ORIGIN` or `W_DEFERRED_PLACE`) is not one of these losses.
The `connect` row is dropped with `W_DEFERRED_CONNECT` ([Lint](/spec/lint/)), and the error that
refused the `place` is what refuses the build.

A `W_DUPLICATE_WALKWAY` row loses nothing, since the earlier row laid its pair, and two rows naming
one pair that neither laid are one loss. One mistake can cost more than one loss: a `place` whose
def has no `size=` is a lost scope, and every walkway with an endpoint on it is lost too, so each
adds a note to `E_PARTIAL_BUILD` and one to the count of scopes that did not lower.

**Diagnostics.**

| Code | Cause |
|---|---|
| `E_CONNECT_ARITY` | The row's shape is not `FROM.PORT to TO.PORT`. Enforced before resolution, since an unreadable endpoint costs the row its walkway. |
| `E_UNRESOLVED_PORT` | The right-of-dot port id names no door or window of the referenced def's body or of a `level` directly in it. Carries a nearest-match note when one fits the spell cap. When the id belongs to a door or window under a `level` inside a `level`, or to another member of the body or of a `level` in it at any depth, the finding says so instead, with a note at that member. When no member a build reads carries the id, and a door or window refused under an `@edition` guard does, there is no `E_UNRESOLVED_PORT`: the repair is on the refused line, and its `E_SEMANTIC_IN_EDITION_GUARD` carries a note at the endpoint. The note says what the id would be on, were every guard's lines written outside it: that one port; several, all but one of which need another id; or a door or window that is still no port, such as one under a `level` inside a `level`. |
| `E_AMBIGUOUS_PORT` | The def exposes the same `id=` on more than one door or window of its body or of a `level` directly in it. Rename the collision. |
| `E_SELF_CONNECT` | Both ends name one port, which joins nothing. The note names up to three other ports the placement's def exposes, leaving out an id two doors or windows carry, or asks for a port of another placement when it exposes no other. |
| `E_MISSING_PATH_MATERIAL` | The row omits `path=`, or gives it a value that is not a `@TOKEN` (`path=gravel`), so walkway lowering has nothing to lay. |
| `E_UNRESOLVED_PLACE_REF` | The head place id does not name a prior place in this site (shared with [§9.3.3](#933-cross-scope-references)). When a `place` row further down declares the id, the finding notes that row in place of a nearest-match suggestion, saying to move the `connect` row below it. |
| `W_WALKWAY_BLOCKED` | No unobstructed route exists; the row falls back to the straight L and the rest of the strip still lays. When every cell of the straight L overlaps a placement, or the straight L alone is past the router's search-area cap, nothing is laid and the walkway is lost. |
| `W_DUPLICATE_WALKWAY` | The same two ports, in either order, already have a walkway laid in this site; the duplicate row is dropped. |
| `W_INVALID_WALKWAY_IDENT` | A site, place or port id cannot be carried in the walkway's name ([Lint](/spec/lint/)); the row is dropped. |

### 9.3.6 Placing a site

A site is built by placing each of its structure files at the origin its lockfile records, from one
spot: the point `at=origin` names. An origin is the low corner of the file, so a building whose
circuit lies under its floor is placed that many blocks lower, and its floor meets its neighbours'.
Placements go before walkways: a strip that joins upper floors crosses the cells under the eaves,
which a placement's file writes as air above the ground row.

`cairn compile` ends with these commands for each site it writes as one file per placement:
`/place template minecraft:home2 ~15 ~ ~` on Java, and on Bedrock
`/structure load "mystructure:home2" ~15 ~ ~`, the name a file has in the root of a behavior pack's
`structures` folder. Run in the order printed, from one spot, they build the site. On Java a file
whose name is no structure id the game loads is listed with its offset alone.

`cairn install` with `--lock` installs the same commands as one Java function ([Versioning and
Editions §10.7](/spec/versioning-editions/#installing-a-site)). A `.litematic` holds the whole site,
and each `.schem` carries its offset, so neither needs them.

---
title: "Tutorial"
description: Build up from a single cottage to a themed tower, a house of several rooms, a redstone gatehouse, and a village.
---

This page builds up from one cottage to a village, one idea at a time, so read it top to bottom.
[Install `cairn`](/install/) first, or paste the listings into the [playground](/playground/).

Every listing is a whole file. Save it under the name given, in any folder, and run the commands
under it in that folder.

## 1. A cottage

Save this as `cottage.crn`:

```
@cairn 2026.06
@requires version>=1.20

theme medieval:
  slot floor -> @oak_planks
  slot wall  -> @cobblestone
  slot roof  -> @spruce_stairs
  slot glass -> @glass_pane

struct cottage size=9x7
  floor  mat_slot=floor
  walls  class=outer mat_slot=wall height=4
  door   side=front at=center
  window class=small side=front offset=2 y=2 size=1x2 sym=true mat_slot=glass
  roof   kind=gable mat_slot=roof overhang=1
```

Compile it for the Minecraft you play. `--target` is its version, and `cairn info cottage.crn` lists
the ones Cairn builds for:

```sh
cairn compile cottage.crn --edition java    --target 1.21.4
cairn compile cottage.crn --edition bedrock --target 1.21.60
```

The first line writes `cottage.nbt`, which Java loads, and the second `cottage.mcstructure`, which
Bedrock loads. [Put it in your world](/worlds/) takes either of them into the game. On Java that is
one more command, with your world's folder, and `/place template minecraft:cottage` in the game:

```sh
cairn install cottage.nbt --world ~/.minecraft/saves/MyWorld
```

That is where Linux keeps worlds. The folder is `%APPDATA%\.minecraft\saves` on Windows and
`~/Library/Application Support/minecraft/saves` on macOS.

**Check as you write.** `cairn check` reports what is wrong, what would be valid and how to fix it,
and writes nothing. `cairn lower` draws each layer of the build in the terminal:

```sh
cairn check cottage.crn --edition java --target 1.21.4
cairn lower cottage.crn
```

**The source never picks the Minecraft version.** It lives in `--target`, and `--edition` is
required alongside it. What the source *may* declare is `@requires`, a floor on what the target has
to support; `@intended_targets`, a hint naming the versions the author has in mind; and `@cairn`,
the language version the file was written against.

**The struct says where; the theme says what.** `mat_slot=wall` is an injection point, not a block
name. The theme binds it. Swap `theme medieval` for another and the geometry never changes. This is
the CSS idea, applied to blocks.

**Positions are semantic.** `side=front`, `offset=2`, `y=2`, `at=center` are positions along a wall.
No absolute coordinates appear anywhere you write.

**The walls meet the roof.** `height=4` counts the rows the walls have on every side. A gable climbs
from there, and each wall goes on up to the roof over it, so the two end walls close the triangle
under its slopes. `to_roof=false` on the `walls` line leaves that triangle open.

**Order does not matter.** Move the `window` line above `walls` and it is still cut as an opening
in the wall. The compiler sorts commands into fixed phases before evaluating them, so you can write
lines in whatever order reads best.

**Blockstate is derived.** Nobody writes `facing`, `half`, or `shape` for the roof's stairs. The
compiler works them out from where each stair sits on the roof. The door is set the same way: it
faces into the cottage, and its hinge is read from the wall on either side of it. So are the
panes' connections: each pane joins the wall on either side of it.

## 2. Abstract materials and levels

A tower adds four ideas to the same shape. Save it as `keep.crn`:

```
theme keep_dark:
  slot floor -> @floor.wood.broadleaf   # abstract token
  slot wall  -> @wall.stone.cobble
  slot roof  -> @roof.dark_wood

struct keep size=11x9
  floor  mat_slot=floor
  walls  mat_slot=wall height=5
  roof   kind=gable mat_slot=roof overhang=1

  level id=floor1 y=0
    door   side=front at=center
    window side=front y=2 offset=2 size=2x2
    staircase id=flight at=inside.back offset=2

  level id=floor2 y=5
    floor  mat_slot=floor
    walls  mat_slot=wall height=4
    window side=front offset=3 repeat=3 step=2 y=2 size=1x2
    stair  id=eave kind=stairs mat_slot=roof side=front half=top facing=out shape=outer_left
```

```sh
cairn compile keep.crn --edition java --target 1.21.4
```

**Two kinds of token.** `@oak_planks` is a *canonical block token*, a specific meaning that can
never be silently downgraded. `@floor.wood.broadleaf` is an *abstract material token*, an aesthetic
choice a theme may resolve to oak or birch depending on the target.

**`level y=5` gives the upper floor its own `y=0`.** The second-floor window stays at `y=2` from its
own floor rather than from the ground.

**A `staircase` climbs to the next level.** Its first step stands at `offset=2` along the inside of
the back wall, and the rest follow along that wall, one column and one row at a time, until they are
level with the floor above. The compiler cuts the hole in that floor. Where there is no room for a
flight, a `ladder` takes one column, as in
[`watchtower.crn`](https://github.com/kage1020/Cairn/blob/main/examples/watchtower.crn).

**Writing a blockstate promotes it to intent.** The `stair id=eave` line writes `half=top facing=out
shape=outer_left` explicitly, so those values are now yours, not the compiler's. The rule is "derive
by default; any blockstate that *can* be intent is overridable".

Read on: [Materials and Themes](/spec/materials-themes/),
[Blockstate Model](/spec/blockstate/).

## 3. Rooms

A bungalow splits one floor into a hall, a bedroom and a kitchen. Save it as `bungalow.crn`:

```
theme bright:
  slot floor  -> @oak_planks
  slot wall   -> @white_terracotta
  slot inner  -> @birch_planks
  slot roof   -> @smooth_stone_slab
  slot glass  -> @glass_pane
  slot spring -> @birch_stairs

struct bungalow size=13x9
  floor  mat_slot=floor
  walls  mat_slot=wall height=4
  roof   kind=flat mat_slot=roof overhang=1
  door   id=entry side=front at=center

  fill id=across  from=1,1,4 to=11,4,4 mat_slot=inner
  fill id=between from=6,1,1 to=6,4,3  mat_slot=inner

  door   id=bedroom side=across offset=2 facing=south
  window side=between offset=1 y=3 size=1x1 mat_slot=glass
  arch   id=kitchen from=8,1,4 to=10,3,4 mat_slot=spring
```

```sh
cairn compile bungalow.crn --edition java --target 1.21.4
```

[`bungalow.crn`](https://github.com/kage1020/Cairn/blob/main/examples/bungalow.crn) in the examples
is the same house with its furniture.

**An inner wall is a `fill` one cell thick.** `from=` and `to=` are the corners of its box, as
`x,y,z` from the corner of the floor where the back and left walls meet: `y=0` is the floor, so a
wall starts at `y=1`. Inside a `size=13x9` house `x` runs 1 to 11 and `z` runs 1 to 7.

**A door or window takes the wall's `id=` as its `side=`.** `offset=` counts from the wall's low `x`
or `z` end, and the compiler cuts the opening, faces the door and hinges it as in an outer wall.
`facing=` turns the door round when it should open the other way.

**An `arch` is a way left open.** It cuts the box between its corners and rounds the top with
stairs, so the kitchen needs no door.

Read on: [Syntax](/spec/syntax/#54-selectors).

## 4. More than one box

`size=` is one rectangle. This manor is an L with a tower at its corner, and gives each box a
`level` of its own. Save it as `manor.crn`:

```
theme slate:
  slot floor -> @spruce_planks
  slot wall  -> @calcite
  slot keep  -> @stone_bricks
  slot roof  -> @deepslate_tile_stairs
  slot glass -> @glass_pane

struct manor size=19x14
  level id=hall at=4,0,0 size=15x8
    floor  mat_slot=floor
    walls  mat_slot=wall height=5
    roof   kind=gable mat_slot=roof overhang=1
    door   side=front offset=5

  level id=wing at=12,0,6 size=7x8
    floor  mat_slot=floor
    walls  mat_slot=wall height=4
    roof   kind=gable mat_slot=roof overhang=1
    window side=front offset=2 y=2 size=3x2 mat_slot=glass

  level id=tower at=0,0,1 size=6x6
    floor  mat_slot=floor
    walls  mat_slot=keep height=6
    ladder at=inside.left offset=1 to_level=lookout

  level id=lookout at=0,6,1 size=6x6
    floor  mat_slot=floor
    walls  mat_slot=keep height=4
    roof   kind=hip mat_slot=roof overhang=1
    window side=left offset=2 y=2 size=2x2 mat_slot=glass
```

```sh
cairn compile manor.crn --edition java --target 1.21.4
```

**`level at=x,y,z size=WxH` is a box of its own.** `at=` is its low corner: how far right of the
struct's left edge, how many rows up, and how far in front of its back edge. The members under it
read that box as they would a struct's `size=`, so the hall's door stands at column 5 of the hall's
front wall, and each `roof` covers its own box and seats on its own walls. The struct's `size=` is
the rectangle round all of them.

**Boxes that overlap open into one room.** The wing starts two rows inside the hall, so neither
builds a wall between the two, and their roofs meet in a valley. Where boxes meet in one row of
cells they share the wall there, so overlap them by two rows for one room.

**A box may stand on another.** `at=0,6,1` puts the lookout on row 6, on top of the tower's walls,
where it has windows and a roof of its own. A box smaller than the one below it is set back from it,
and a larger one juts out over it. Started on a lower row, inside the tower, it would keep its own
walls too.

Read on: [Compilation Model](/spec/compilation/#a-level-on-its-own-footprint).

## 5. Redstone as a signal graph

Instead of placing dust and repeaters, you declare what depends on what. Save this as
`gatehouse.crn`:

```
theme entry:
  slot wall -> @oak_planks

struct gatehouse size=7x5
  floor mat_slot=wall
  walls class=outer mat_slot=wall height=3
  roof  kind=flat mat_slot=wall overhang=1
  door  id=front side=front at=center

  pressure_plate id=plate at=front.outside offset=3 y=0 -> sig.step
  pressure_plate id=inner at=inside.front  offset=2 y=1 -> sig.exit

  logic sig.open = sig.step or sig.exit
  door[id=front] opened_by=sig.open

  circuit region=floor void=3

  assert truth(sig.step, sig.exit -> sig.open) { 00->0; 01->1; 10->1; 11->1 }
  assert latency(sig.step -> sig.open) <= 3
  assert always(sig.step -> eventually sig.open within 3)
```

```sh
cairn compile gatehouse.crn --edition java --target 1.21.4
```

**A plate outside a wall stands under the roof's overhang.** `at=front.outside` takes the cell in
front of the wall at `offset=3`, right outside the door, in the ring the roof's `overhang=1` adds.
Without an overhang the struct ends at its walls, so the plate has nowhere to go and is refused with
`E_INVALID_MEMBER`. `at=inside.front` takes the cell just inside, at `y=1`, on top of the floor:
inside the walls row `y=0` is the floor itself, while outside it is the ground. The inner plate
stands one column aside of the door, since the dust under a plate right in front of it would lie
beside the torch under the door that opens it.

**Sensors emit, actuators consume.** `-> sig.step` is a sensor's output; `opened_by=sig.open` is an
actuator's input. `logic` writes the dependency between them.

**There is no tick arithmetic.** The logic expression carries no time at all. The `<= 3` and the
`within 3` in the assertions are the only numbers that mean ticks, because delay is not known until
the circuit has been placed and routed. A tick is a redstone tick, two game ticks or 0.1 s, so
`within 3` allows 0.3 s.

**`circuit region=floor void=3` reserves three layers under the floor.** `cairn compile` builds
the circuit there at full size, dust, torches and repeaters, and the gatehouse rises three layers
over it. If the circuit does not fit you get `E_ROUTE_CONGESTION` with a suggested fix, never a
silent overflow, and a sensor or actuator the circuit under the floor cannot reach, such as a lever
high on a wall, is `E_ROUTE_UNREACHABLE_COMPONENT`.

**Assertions come in three kinds:** `truth(…)` for combinational logic, `latency(in -> out) <= N`
for bounded delay, and `always(in -> eventually out within N)` for bounded temporal. There is no
full LTL by design, only what a per-tick simulator can decide cheaply. Every command that builds
the circuit checks all three against the laid circuit for the edition it builds, and refuses one
it misses with `E_SIM_ASSERTION_FAILED`. A latency bound is counted along the circuit's slowest
path, and `truth` and `always` are checked by running it, from rest, with every combination of the
plates stepped on. The OR here is two repeaters, one tick, and the two torches that carry the
signal up to the door take two more, so the door opens three ticks after a step.

**The edition difference is in the cell library, not the language.** This OR is a `RepeaterOR` on
both editions, but an `and` becomes a `ComparatorAND` cell on Java and a `TorchAND` on Bedrock, as
in [`crossbar.crn`](https://github.com/kage1020/Cairn/blob/main/examples/crossbar.crn). A circuit
that depends on quasi-connectivity or block-update order is a compile error, `E_NO_PORTABLE_IMPL`,
rather than a silent footgun: an observer that watches the door the circuit opens, say, or on Java
a driven piston a lever powers through the cell above it.

Read on: [Redstone](/spec/redstone/).

## 6. Several buildings

Once one cottage works, reuse it. Save this as `village.crn`:

```
theme medieval:
  slot floor -> @oak_planks
  slot wall  -> @cobblestone
  slot roof  -> @spruce_stairs
  slot glass -> @glass_pane

def cottage size=9x7:
  floor  id=floor mat_slot=floor
  walls  id=walls class=outer mat_slot=wall height=4
  door   id=entry class=entry side=front at=center
  window id=front side=front y=2 offset=2 size=1x2 sym=true mat_slot=glass
  roof   id=roof  kind=gable mat_slot=roof overhang=1

site hamlet:
  place id=home1 use=cottage theme=medieval at=origin
  place id=home2 use=cottage theme=medieval east_of=home1 gap=4
  place id=home3 use=cottage theme=medieval north_of=home1 gap=5

  connect home1.entry to home2.entry path=@gravel
  connect home1.entry to home3.entry path=@gravel
```

**`def` is a reusable component** built on the same slot mechanism as `theme` and `site`, so
references work the same way across editing, theming, and multi-building.

**Placement is relational.** `east_of=home1 gap=4` is a constraint; turning it into coordinates is
the compiler's job. That removes the single worst class of LLM arithmetic error.

**Structs expose ports.** `home1.entry` is the door member declared in the `def`, and `connect`
joins two ports with a walkway.

**The 48³ structure-block limit dissolves.** A village too large for one structure block is
several `def`s composed on a `site`.

The compile writes a structure file for each building and each walkway, and ends with the commands
that place them from one spot. On Java, `cairn install` puts those commands in a function, so the
village is built at once. Compile the village for the release that saved the world, and install its
files with the lockfile beside the source:

```sh
cairn compile village.crn --edition java --target 1.21.4 --out village
cairn install village/*.nbt --lock village.crn.lock --world ~/.minecraft/saves/MyWorld
```

In the game, stand where the village is to start and run `/reload`, then `/function
minecraft:hamlet`. On Bedrock, put the files in a [behavior pack](/worlds/#bedrock-edition) and run
the `/structure load` commands the compile prints.

Read on: [Components, Editing, and Multi-building](/spec/components-editing-sites/).

## Where to go next

| If you want to… | Read |
|---|---|
| Write a house that is not in this tutorial | [Write your own house](/authoring/), which has every member with its keys, and recipes for storeys, rooms, furniture and lights |
| Change part of a build without rewriting it | [Editing model §9.2](/spec/components-editing-sites#92-editing-model), as in `edit window[class=vent] set y=2` |
| Know which Minecraft versions a file works on | [Versioning and Editions §10.5](/spec/versioning-editions#105-which-version-is-it-for-has-three-answers), the `cairn info` report |
| Bring an existing schematic into Cairn | [Ecosystem Interop §12.2](/spec/ecosystem-interop/#122-reverse-direction-the-compiler-transliterates-an-llm-lifts): `cairn import` writes it as raw members, and `cairn diff-blocks` checks the walls, windows and themes an LLM lifts them into |
| Try the other roof kinds | The `roof-shed`, `roof-hip`, and `roof-flat` [examples](/examples/) |
| Look up a term | [Glossary](/spec/glossary/) |

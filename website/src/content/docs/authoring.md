---
title: Write your own house
description: "What a house of your own takes, on one page: where each cell is, every member with its keys, and recipes for storeys, rooms, furniture, lights and streets."
---

This page has what it takes to write a house, furnish it and put several on a street: one finished
house, a table of every member a house is built from, and recipes that change that house. The
[tutorial](/tutorial/) explains the same ideas one at a time.

## A whole house

Save this as `house.crn`:

```
theme warm:
  slot floor -> @spruce_planks
  slot wall  -> @white_terracotta
  slot roof  -> @dark_oak_stairs
  slot glass -> @glass_pane

struct house size=11x9
  floor  mat_slot=floor
  walls  id=shell mat_slot=wall height=4 to_roof=true
  door   id=entry side=front at=center
  window id=front side=front offset=2 y=2 size=2x2 sym=true mat_slot=glass
  window id=back side=back offset=3 y=2 size=5x2 mat_slot=glass
  roof   id=top kind=gable mat_slot=roof overhang=1
```

```sh
cairn check house.crn --edition java --target 1.21.4
cairn lower house.crn --edition java --target 1.21.4
cairn compile house.crn --edition java --target 1.21.4
```

`check` says what is wrong, what would be valid and how to fix it. `lower` draws every layer.
`compile` writes `house.nbt`, which you [put in your world](/worlds/).

- The `theme` binds each slot to a block, and a member takes its block from the slot its `mat_slot=`
  names. A struct builds with the one theme of its file.
- A line is a keyword and its `key=value` pairs, and both pairs and lines may stand in any order.
  Two more spaces of indentation put a line under the one above it. `#` starts a comment.
- The compiler works out which way a stair, a pane or a door faces.

## Where things are

`size=11x9` is 11 cells along `x` and 9 along `z`. This is row `y=2` of the house seen from above,
with `x` from 0 to 10. `#` is wall, `=` glass and `D` the door:

```text
y=2        back
  z=0   ###=====###
  z=1   #.........#
  z=2   #.........#
  z=3   #.........#
  z=4   #.........#  right
  z=5   #.........#
  z=6   #.........#
  z=7   #.........#
  z=8   ##==#D#==##
           front
```

- **Rows.** `y=0` is the floor itself and `y=1` stands on it. Walls of `height=4` fill rows 1 to 4,
  so the next floor goes on row 5.
- **Inside.** The outer ring of cells is the walls, so the room is `x` 1 to 9 and `z` 1 to 7.
- **Sides.** `front` is the high `z` side, south, and `right` the high `x` side, east.
- **Along a wall**, `offset=` counts from 0, the corner at the wall's left end as you see it from
  outside. On `front` that is `x` and on `left` it is `z`. `back` and `right` run the other way:
  `offset=3` on this back wall is `x=7`.

## Every member and its keys

`key!` has to be written. Any other key may be left out, and the first thing after its `=` is then
what you get, in `(…)` where it is not a value you write. `or` joins two keys of which a line writes
one. A keyword with two rows is written one way or the other. Any line may have `id=` and `class=`.

`N` is a whole number, `X,Y,Z` a cell, `SIDE` one of `front`, `back`, `left` and `right`, `WALL` a
`SIDE` or the `id=` of an inner wall, `FACE` the cells against a wall, `inside.SIDE` or
`SIDE.outside`, `COMPASS` one of `north`, `south`, `east` and `west`, and `SLOT` a slot of the theme.

```text
floor       mat_slot!=SLOT
walls       height!=N mat_slot!=SLOT to_roof=false|true
roof        kind!=gable|hip|flat overhang=0 mat_slot=@spruce_stairs footprint=struct bounds=expand
roof        kind!=shed slope_to!=SIDE overhang=0 mat_slot=@spruce_stairs
door        side!=WALL at!=center|left|right or offset!=N mat_slot=@door.default open=false|true
            hinge=(derived)|left|right facing=(inward)|COMPASS opened_by=(no signal)|sig.NAME
window      side!=WALL y!=N size!=WxH offset=0 mat_slot=(an open hole)|SLOT shape=rect|arch
            sym=false|true repeat=1 step=(one window)|N anchor=bottom_left|bottom_center|center|(6 more)
level       y!=N
level       at!=X,Y,Z size!=WxH
fill        from!=X,Y,Z to!=X,Y,Z mat_slot!=SLOT
fill        from!=X,Y,Z to!=X,Y,Z fluid!=water kind=source
column      at!=X,Y,Z height!=N mat_slot=@column.default repeat=1 step=(one column)|X,Y,Z
arch        from!=X,Y,Z to!=X,Y,Z mat_slot=@arch.default axis=(the longer side)|x|z repeat=1
            step=(one arch)|X,Y,Z
beam        kind!=pillar at!=SIDE.top|ID.top mat_slot=@beam.default axis=(along the wall)|x|y|z
stair       kind!=stairs side!=SIDE y=0 half=top|bottom facing=out|in mat_slot=@spruce_stairs
            shape=(derived)|straight|inner_left|inner_right|outer_left|outer_right
            waterlogged=(dry)|true|false|auto
staircase   at!=inside.SIDE offset!=N facing=right|left to_level=(the next up)|ID
            mat_slot=@staircase.default
ladder      at!=inside.SIDE offset!=N to_level=(the next up)|ID
place       use!=DEF at!=inside.SIDE offset!=N y=0
place       use!=DEF at!=X,Y,Z facing=south|north|east|west
place       id!=NAME use!=DEF theme!=THEME at!=origin
place       id!=NAME use!=DEF theme!=THEME east_of!=ID or north_of!=ID gap=0
chest       at!=FACE offset=0 y=0 mat_slot=@chest.default
            facing=(away from the wall)|in|out|left|right size=(a pair beside a chest)|single
            waterlogged=(dry)|true|false|auto
bed         at!=FACE offset=0 y=0 mat_slot=@bed.default facing=(head to the wall)|left|right
bed         at!=X,Y,Z facing!=COMPASS mat_slot=@bed.default
trapdoor    at!=FACE offset=0 y=0 mat_slot=@trapdoor.default half=bottom|top open=false|true
            facing=(away from the wall)|in|out|left|right waterlogged=(dry)|true|false|auto
trapdoor    at!=X,Y,Z facing=(as the block)|COMPASS mat_slot=@trapdoor.default half=bottom|top
            open=false|true
sign        at!=FACE offset=0 y=0 mat_slot=@sign.oak text=(blank)|"TEXT"|["LINE","LINE"]
            back=(blank)|"TEXT" glowing=false|true
sign        at!=X,Y,Z facing=(standing)|COMPASS mat_slot=@sign.oak text=(blank)|"TEXT"
painting    at!=FACE offset=0 y=0 variant!=NAME nbt=(as built)
painting    at!=X,Y,Z facing!=COMPASS variant!=NAME
item_frame  at!=FACE offset=0 y=0 item=(empty)|ITEM glowing=false|true nbt=(as built)
item_frame  at!=X,Y,Z facing!=COMPASS|up|down item=(empty)|ITEM glowing=false|true
lamp        at!=FACE offset=0 y=0 lit_by=(no signal)|sig.NAME
lever       at!=FACE offset=0 y=0 facing=(away from the wall)|in|out|left|right|up|down
button      at!=FACE offset=0 y=0 facing=(away from the wall)|in|out|left|right|up|down
            mat_slot=@button.default
pressure_plate at!=FACE offset=0 y=0 mat_slot=@pressure_plate.default
daylight    at!=FACE offset=0 y=0
circuit     region!=NAME void!=N
```

A `lever`, `button`, `pressure_plate` or `daylight` line ends with `-> sig.NAME`, the signal it
sends, and a `circuit` line makes room for the wires under the floor. The `place` rows with a
`theme=` are a `site`'s.

## Recipes

Each recipe is lines for `house.crn`. Where it has an empty line, the lines above that go in the
`theme`. The rest go in the `struct`. A slot or an `id=` the file already has is replaced.

### Size, doors and windows

```
struct house size=15x9
  door   id=entry side=front offset=3
  window id=front side=front offset=6 y=2 size=1x2 repeat=4 step=2 mat_slot=glass
  window id=back side=back offset=5 y=2 size=5x2 mat_slot=glass
```

```text
y=2
  z=0   #####=====#####
  z=1   #.............#
  z=8   ###D##=#=#=#=##
```

`repeat=4 step=2` cuts four windows, each two cells after the last. `sym=true` cuts one more,
mirrored across the middle of the wall.

### Other blocks, corner posts and frames

```
  slot wall -> @bricks
  slot roof -> @blackstone_stairs
  slot oak  -> @dark_oak_door
  walls[id=shell] -> trim=@stripped_oak_log
  door[id=entry]  -> frame=@stripped_oak_log

  door id=entry side=front at=center mat_slot=oak
```

```text
y=2
  z=0   P##=====##P
  z=8   P#==PDP==#P
```

`@` takes any block's Minecraft name, without `minecraft:` and with a state in brackets where you
mean one: `@spruce_log[axis=x]`. `check` tells you when your version has no such block. A sloped
`roof` needs a `…_stairs` block. A `flat` one takes a slab or a whole block.

### A footing, or a stripe of another block

```
  slot footing -> @cobblestone

  walls id=footing mat_slot=footing height=1
  level id=ground y=1
    walls id=shell mat_slot=wall height=3 to_roof=true
```

```text
z=8
  y=4   ###########
  y=3   ##==###==##
  y=2   ##==#D#==##
  y=1   oooooDooooo
  y=0   fffffffffff
```

`level y=1` lifts the lines under it one row, so its walls stand on the footing's.

### Stairs or a ladder to a second floor

```
  walls id=shell mat_slot=wall height=4
  staircase at=inside.right offset=2
  level id=upper y=5
    floor  mat_slot=floor
    walls  mat_slot=wall height=3 to_roof=true
    window side=front offset=2 y=2 size=2x2 sym=true mat_slot=glass
```

```text
y=5
  z=0   fffffffffff
  z=1   fffffffffff
  z=2   fffffffffSf
  z=3   fffffffff.f
  z=4   fffffffff.f
  z=5   fffffffff.f
  z=6   fffffffffff
```

The lower walls are 4 rows, so the level starts at row 5, and `y=` inside it counts from its own
floor. The flight climbs a row with each cell and cuts its own hole in the floor. Where it does not
fit, `ladder at=inside.right offset=2` takes one column. Only the top walls meet the roof, so only
they write `to_roof=true`.

### A wall between two rooms

```
  slot inner -> @birch_planks

  fill id=partition mat_slot=inner from=1,1,4 to=9,4,4
  door side=partition offset=2
```

```text
y=2
  z=3   #.........#
  z=4   #iiDiiiiii#
  z=5   #.........#
```

An inner wall is a `fill` one cell thick with an `id=`, and `offset=` along it counts from its low
`x` or `z` end. For a way with no door, cut an `arch`.

### Bed, chest, table and chairs

```
  slot blanket -> @bed.blue

  bed   at=inside.left offset=1 y=1 mat_slot=blanket
  chest at=inside.right offset=7 y=1
  place use=furnace at=inside.right offset=1 y=1
  place use=table at=4,1,4
  place use=chair at=3,1,4 facing=east
  place use=chair at=5,1,4 facing=west
```

```text
y=1
  z=1   #BB......C#
  z=4   #..hTh....#
  z=7   #........F#
```

Furniture stands on `y=1`. Without a `y=` it would be at `y=0`, sunk in the floor. A `bed` takes two
cells, and two members that share a cell are a warning.

### Torch, lantern and lamp

```
  slot joist -> @spruce_log[axis=z]

  place use=wall_torch at=inside.left offset=4 y=3
  fill  mat_slot=joist from=5,4,1 to=5,4,7
  place use=lantern at=5,3,4
  lamp  at=inside.right offset=4 y=1 lit_by=sig.on
  lever at=inside.front offset=6 y=1 facing=up -> sig.on
  circuit region=floor void=3
```

```text
y=3
  z=4   #t...L....#
```

A lantern hangs from the block over it, here a joist. The lever lights the lamp through wires in
three rows under the house, so leave those last three lines out where a torch will do.

### Porch, pillar, fence and gate: outside the walls

Walls stand on the edge of the `size=`, so nothing fits outside them. Put the house in a larger
struct, as a `level` with a footprint of its own. Save this as `yard.crn`:

```
theme oak:
  slot floor -> @oak_planks
  slot wall  -> @white_terracotta
  slot roof  -> @spruce_stairs
  slot grass -> @grass_block
  slot post  -> @oak_log
  slot fence -> @oak_fence
  slot gate  -> @oak_fence_gate[facing=south]

struct cabin size=9x11
  level id=hut at=1,0,0 size=7x5
    floor mat_slot=floor
    walls mat_slot=wall height=3 to_roof=true
    door  side=front at=center
    roof  kind=gable mat_slot=roof overhang=1

  level id=porch at=1,0,5 size=7x2
    floor  mat_slot=floor
    column at=0,1,1 height=2 repeat=2 step=6,0,0 mat_slot=post
    roof   kind=flat mat_slot=floor

  fill mat_slot=grass from=0,0,7 to=8,0,10
  fill mat_slot=fence from=0,1,7 to=0,1,10
  fill mat_slot=fence from=8,1,7 to=8,1,10
  fill mat_slot=fence from=1,1,10 to=3,1,10
  fill mat_slot=gate  from=4,1,10 to=4,1,10
  fill mat_slot=fence from=5,1,10 to=7,1,10
```

```sh
cairn compile yard.crn --edition java --target 1.21.4
```

```text
y=1
  z=4   .###D###.
  z=5   .........
  z=6   .P.....P.
  z=7   x.......x
  z=8   x.......x
  z=9   x.......x
  z=10  xxxxGxxxx
```

Cells in such a level count from its `at=`. Two levels that overlap by two rows open into one room,
which is how to build an L or a tower, as the tutorial's [manor](/tutorial/#4-more-than-one-box).

## The furniture library

`place use=NAME` in a struct builds one of these, by a wall with its back to it.

| Name | `size=` | What it is |
|---|---|---|
| `table` | `1x1` | A fence post with a pressure plate on it. |
| `chair` | `1x1` | A stair to sit on. |
| `fireplace` | `3x1` | A brick hearth 3 rows tall round a campfire. |
| `bookcase` | `1x1` | Bookshelves 3 rows tall. |
| `crafting_table`, `furnace`, `barrel`, `lectern` | `1x1` | The block itself. |
| `wall_torch` | `1x1` | A torch on the wall behind it. |
| `lantern` | `1x1` | A lantern hanging from the block over it. |

Anything else is a `fill` of its block, such as `@white_carpet` or `@cauldron`. A `def` of your own
that holds only `fill` lines is placed the same way.

## Materials by what they are for

A slot may name a purpose in place of a block, which builds on either edition and every version:

| Token | Builds |
|---|---|
| `@floor.wood.broadleaf`, `@wall.wood.broadleaf`, `@wood.warm` | `oak_planks` |
| `@floor.wood.conifer`, `@wall.wood.conifer`, `@wood.cool` | `spruce_planks` |
| `@wood.dark` | `dark_oak_planks` |
| `@wood.light` | `birch_planks` |
| `@floor.stone.cobble`, `@wall.stone.cobble` | `cobblestone` |
| `@floor.stone.smooth`, `@wall.stone.smooth` | `stone_bricks` |
| `@roof.warm_wood` | `oak_stairs` |
| `@roof.cool_wood` | `spruce_stairs` |
| `@roof.dark_wood` | `dark_oak_stairs` |
| `@roof.light_wood` | `birch_stairs` |

`@bed.white`, `@bed.light_blue` and the other dyes name beds.

## Several houses and a path

A `struct` is one building. A `def` is one a `site` places as often as you like. Save this as
`street.crn`:

```
theme white:
  slot floor -> @oak_planks
  slot wall  -> @calcite
  slot roof  -> @dark_oak_stairs

theme red:
  slot floor -> @oak_planks
  slot wall  -> @bricks
  slot roof  -> @spruce_stairs

def hut size=7x7:
  floor mat_slot=floor
  walls mat_slot=wall height=3 to_roof=true
  door  id=entry side=front at=center
  roof  kind=gable mat_slot=roof overhang=1

site street:
  place id=one   use=hut theme=white at=origin
  place id=two   use=hut theme=red   east_of=one gap=4
  place id=three use=hut theme=white north_of=one gap=6
  connect one.entry to two.entry path=@gravel
```

```sh
cairn compile street.crn --edition java --target 1.21.4 --out street
```

For a street of `house.crn`, write `def house size=11x9:` in place of `struct house size=11x9`.
A `place` stands `east_of=` or `north_of=` an earlier one, `gap=` cells from it, and `connect` lays a
path between two doors by their `id=`. The compile writes a file for each house and path, and
[Put it in your world](/worlds/) places them all at once.

## What to read next

| When you want | Read |
|---|---|
| a villager, an armor stand, floating text, redstone placed by hand | the [keyword reference](/spec/syntax/#56-keyword-reference), which has every keyword |
| doors, windows and inner walls in detail | [Selectors](/spec/syntax/#54-selectors) |
| other roofs, and how a roof meets the walls | [Gable roof voxel rules](/spec/compilation/#43-gable-roof-voxel-rules) |
| levels, and boxes that overlap | [Level grouping and volume derivation](/spec/compilation/#47-level-grouping-and-volume-derivation) |
| to set a state yourself | [Derive by default, promote on override](/spec/blockstate/#61-derive-by-default-promote-on-override) |
| furniture of your own | [A `def` placed in a body](/spec/components-editing-sites/#911-a-def-placed-in-a-body) |
| one house in two styles, or for both editions | [Slots as dependency injection](/spec/materials-themes/#71-slots-as-dependency-injection) |
| doors, lamps and pistons on a switch | the [gatehouse](/tutorial/#5-redstone-as-a-signal-graph), then [Redstone](/spec/redstone/) |
| what an error means, and whole builds to start from | [Lint](/spec/lint/) and [Examples](/examples/) |

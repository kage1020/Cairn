---
title: "4. Compilation Model"
description: "How members become blocks: phases, targets, walls and roofs, levels and their footprints, and members that meet."
---

## 4.1 Phase evaluation

Write commands flat and in any order. The compiler assigns each one to a phase and evaluates the
phases in this fixed order:

```
massing     floor / walls / fill / column
envelope    roof / stair / beam
openings    door / window / arch / staircase / ladder
fixtures    sign / bed / chest / trapdoor / note_block / sensors / actuators / Tier 0 parts /
            painting / item_frame / armor_stand / villager / trade / displays / hologram / spawn /
            place in a body
fluids      fill fluid= / water
logic_synth redstone: Logic IR → Netlist IR (and Edition Cell selection)
logic_place pads, risers and cells laid under the floor → Placement IR
logic_route routing, delay insertion and legalization over the Placement IR, delay determined
raw         raw_block / raw_fill / raw_repeat (the escape hatch)
```

A `fill` is `massing` with a `mat_slot=` and `fluids` with a `fluid=`
([Blockstate Model §6.3](/spec/blockstate/#63-waterlogged)), so its water is poured once the blocks
it may hold are placed. A part a `theme` selector row binds is its member's and is laid in its
member's phase ([Materials and Themes](/spec/materials-themes/#selector-bindings)): a `walls`
member's corner posts in `massing`, and a `door` or `window` frame in `openings`, once every
opening is cut.

Not every row runs today. `water` is not a keyword yet and is refused as `E_UNKNOWN_KEYWORD`, so the
phases that paint are `massing`, `envelope`, `openings`, `fixtures` (whose members are `sign`,
`bed`, `chest`, `trapdoor`, `note_block`, every sensor and actuator but `door`, the Tier 0 parts
([Redstone §14.1](/spec/redstone/#tier-0-parts)), the entities ([Entities
§8.1](/spec/entities/#81-two-tiers)) and a `def` placed in a body ([Components, Editing, and
Multi-building §9.1.1](/spec/components-editing-sites/#911-a-def-placed-in-a-body))), `fluids` and
`raw` ([Materials and Themes §7.4](/spec/materials-themes/#74-raw-blocks)). The three `logic_*`
phases lay each struct's circuit in the layers its `circuit` line reserves under the base plane,
where no other phase paints, so they read the struct as every other phase leaves it, `raw` included,
and contest no voxel with any of them.

A `window` written after `roof` is still cut as an opening in the wall. Source order never decides
what a member means. Nor does it decide what the artifact is
([§4.8](#48-within-phase-conflicts-and-the-palette)): permuting two members that share no voxel
leaves the whole `BlockArray` equal, palette numbering included, not only the voxels.

`circuit` reserves the layers the circuit is laid in and writes no voxel itself, so it belongs to
no phase. The three
`logic_*` phases follow `fixtures` because port coordinates are not fixed until sensors and
actuators are placed in 3D, and `fluids` because water washes away the wire it reaches. See
[Redstone](/spec/redstone/).

Last-wins applies only to **local overrides within the same phase**, and `raw` always runs last. Two
different members contesting a voxel inside a phase resolve the same way and are reported. See
[§4.8](#48-within-phase-conflicts-and-the-palette).

```
theme stone:
  slot floor -> @oak_planks
  slot wall  -> @cobblestone
  slot roof  -> @spruce_stairs
  slot glass -> @glass_pane

struct keep size=11x9
  floor  id=base   mat_slot=floor
  walls  id=shell  mat_slot=wall height=5
  roof   id=roof   kind=gable mat_slot=roof overhang=1
  window id=front_windows side=front y=2 offset=2 size=2x2 mat_slot=glass   # still cut as an opening
  door   id=entry  side=front at=center
```

## 4.2 Target axes

The target is the pair `(edition, version)`. Neither is written in the source; only the backend
knows them. See [Versioning and Editions](/spec/versioning-editions/).

```sh
cairn compile build.crn --edition java    --target 1.21.4
cairn compile build.crn --edition bedrock --target 1.21.40
```

`--edition` is required and `--target` alone is refused. "1.21" means different things on Java and
Bedrock, and Java's DataVersion has nothing to do with Bedrock's block_version.

The file format is not part of the target. `--structure-format` picks one of Java's formats, which
changes the files written and never the block array or the lockfile
([§12.1](/spec/ecosystem-interop/#121-forward-direction)).

## 4.3 Gable roof voxel rules

`roof kind=gable [overhang=N] mat_slot=...` lowers to two opposite stair slopes meeting at a ridge.

The four roof kinds (`gable`, `shed`, `hip`, `flat`) share the overhang and wall-top conventions
below. Their layouts are this section and the three that follow. `overhang=` is read whatever the
kind; `slope_to=` belongs to `shed` alone, and written on any other kind it is read by nothing and
reported as `W_IGNORED_ARGUMENT` ([Lint §11.3](/spec/lint/#113-error-vs-warning)).

**Material.** A sloped roof takes its material from `mat_slot=`, and it MUST be in the stair family
(an id whose path ends in `_stairs`). The geometry attaches `facing`, `half`, and `shape` to
whatever it paints, and a whole block cannot carry them. A binding outside the family is
`E_INCOMPATIBLE_MATERIAL` and stops the build. With no `mat_slot=` at all the roof falls back to
`minecraft:spruce_stairs`. The registry pack's four roof species (`roof.dark_wood`,
`roof.light_wood`, `roof.warm_wood`, `roof.cool_wood`) all resolve inside the family.

A binding inside the family that carries blockstates of its own keeps its id and loses those states
to the geometry, with `W_DEFERRED_MEMBER`. An eave `stair kind=stairs` follows the same material
rule, but takes its states from its own arguments.

Those arguments are `facing=out | in`, `half=top | bottom` and
`shape=straight | inner_left | inner_right | outer_left | outer_right`, each a bare identifier,
defaulting to `out`, `top` and `straight`. The `shape=` values are a stair's five shapes, written
on Java as named. A Bedrock version with no stair `shape` state drops any but `straight`, and the
stair renders straight, with `W_INTENT_DEGRADED`
([§10.7](/spec/versioning-editions/#107-java--bedrock-portability)). An identifier outside the
list is `E_INVALID_MEMBER`, and the stair is not built. A value of another shape (`half="bottom"`,
`facing=1`) is an unreadable value: the stair is built with that key's default, and the value is
reported as `W_IGNORED_ARGUMENT`. The value is reported even when the stair is refused for another
reason, with a note saying the stair is not built either way
([Lint §11.3](/spec/lint/#113-error-vs-warning)).

An eave band lies on the row its `y=` names, counted from the base plane, or from the base plane of
the `level` it stands under ([§4.7](#47-level-grouping-and-volume-derivation)), and on that base
plane itself without one. It does not follow the roof: a band written directly in the body with no
`y=` lies on the struct's base plane, below the walls, however high the eaves are.

**Ridge axis.** The ridge runs along the long horizontal axis of the footprint. A square footprint
(`size=WxW`) ties to `x`, giving an east-west ridge.

**Ridge height.** A gable rises `ceil(short_span / 2)` voxels above the wall top, where
`short_span` is `min(dims.x, dims.z)` after the overhang inflation.

**Layers.** Layer `0` seats on the wall top and is a pair of slope rows, or one row when
`short_span` is 1 and the two converge. Each layer above steps inward by one on each side, up to the
ridge:

- odd span: the two slopes converge on the centre row, which is one row of stairs.
- even span: they end on two adjacent rows, one of each slope, whose stairs meet at the ridge.

**Overhang.** `overhang=N` inflates the voxel grid by `N` on both horizontal axes
(`Dims.x = size.w + 2N`, `Dims.z = size.h + 2N`). Floors, walls, doors, and windows keep their
authored coordinates and shift inward by `+N`. The roof spans the full inflated box, so eaves and
gable ends extend past the wall ring.

**Walls to the roof.** A roof seats on the wall top and a sloped one climbs away from it, which
leaves air between the top of a wall and the roof over it: under the triangle a gable's slopes
make over its two end walls, under a shed's one slope, and under an eave that an `overhang=`
carries past the wall. Past an overhang of 1 that air is open to the outside on every side, a
hip's included. `walls to_roof=true` fills it. Each column of the ring goes on from the row above
the wall top to the row below the lowest cell a roof draws over that column. The rows gained are
built from what the walls below them are: their material, and a theme's `trim=` on the corner
columns ([Materials and Themes](/spec/materials-themes/#selector-bindings)). A column a roof seats
on gains no row, so the key adds nothing under a `flat` roof, or under a `hip` with no overhang.

The rows gained are cells the walls fill and nothing else of theirs. The wall top stays the last of
the `height=` rows: a roof seats on it, a `beam` at `<side>.top` lies on it, and the volume is the
one [§4.7](#47-level-grouping-and-volume-derivation) derives without the key. A `door` or `window`
is cut in the `height=` rows alone, so one that reaches into the rows gained is refused as it is
without them ([Syntax §5.4](/spec/syntax/#54-selectors)).

The key is read on the `walls` whose top row is the wall top, in a struct that writes a `roof`.
On `walls` that end below the wall top, and in a struct that writes no `roof`, it gains no row and
is reported as `W_IGNORED_ARGUMENT` ([Lint §11.3](/spec/lint/#113-error-vs-warning)). Under a roof
that is written and draws nothing it gains no row either, and that roof's own finding is the only
one. A value that is not `true` or `false` is unreadable: the walls are built as they are without
the key, and the value is reported as `W_IGNORED_ARGUMENT`.

From 2027.3.0, `walls` without the key are built as with `to_roof=true`, so they meet the roof, and
`to_roof=false` leaves the air. Until then a line without the key is built as with `to_roof=false`,
and is reported as `W_DEPRECATED` where the key would gain a row
([Compatibility Tiers §C.3](/spec/compatibility/#c3-how-a-break-is-communicated)).

**Stair orientation.** Slope rows are `half=bottom, shape=straight` with `facing` pointed at the
ridge: `south` on the `-z` slope and `north` on the `+z` slope for an x-axis ridge, `east` / `west`
mirrored for a z-axis ridge. The ridge rows are slope rows like the ones below them, and an odd
span's one row takes the low slope's facing. The lower half of a `half=bottom` stair fills its cell,
so a roof is closed from eave to ridge.

## 4.4 Shed roof voxel rules

`roof kind=shed slope_to=front|back|left|right [overhang=N] mat_slot=...` lowers to a single stair
slope rising toward the wall named in `slope_to=`. Rows are shaped like a gable's low slope
(`half=bottom, shape=straight`), but only one slope is emitted, so the opposite wall keeps its
authored height. `walls to_roof=true` carries all four walls up to the slope
([§4.3](#43-gable-roof-voxel-rules)).

- **Slope axis.** `slope_to=front|back` rises along `z`; `slope_to=left|right` rises along `x`. The
  high edge sits on the named wall, the low edge on the opposite one.
- **Height.** A shed rises `slope_span` voxels above the wall top: `dims.z` for `front|back` and
  `dims.x` for `left|right`, both after overhang inflation. Each layer steps inward by 1 from the
  low edge as `y` rises.
- **Stair orientation.** Every slope stair points at the high edge: `front` → `facing=south`,
  `back` → `north`, `left` → `west`, `right` → `east`, the top layer's row included.
- **`slope_to=` is required.** It has no default. A missing or unknown value is
  `E_INVALID_MEMBER` rather than a guessed direction.

## 4.5 Hip roof voxel rules

`roof kind=hip [overhang=N] mat_slot=...` lowers to a four-sided stair pyramid: all four walls
slope inward toward a centre ridge.

- **Ridge axis and height.** As `gable`: long axis, square ties to `x`, `ceil(short_span / 2)`
  above the wall top.
- **Layer layout.** Layer `L ∈ 0..extra_height` is the inset rectangle frame
  `[L, dims.x − 1 − L] × [L, dims.z − 1 − L]`. Layer `0` seats on the wall top and is always this
  frame, even when it is also the last layer:

  | Edge | States |
  |---|---|
  | north row (`z = L`) | `facing=south, shape=straight` |
  | south row (`z = dims.z − 1 − L`) | `facing=north, shape=straight` |
  | west column (`x = L`) | `facing=east, shape=straight` |
  | east column (`x = dims.x − 1 − L`) | `facing=west, shape=straight` |
  | NW / NE corners | `facing=south` with `outer_left` / `outer_right` |
  | SW / SE corners | `facing=north` with `outer_right` / `outer_left` |

- **Ridge.** When `extra_height > 1`, the top layer fills its whole inset rectangle with straight
  stairs laid as a gable's ridge rows, with no corner pieces. A square footprint ends in a single
  stair (odd short span) or a `2x2` block of them (even short span). A rectangular footprint ends in
  a band along the long axis, one row deep on an odd short span and two on an even one. One row
  takes the low slope's facing, `south` for an x-ridge and `east` for a z-ridge. Two rows each face
  the ridge: `south` on the `-z` row and `north` on the `+z` row for an x-ridge, `east` on the `-x`
  row and `west` on the `+x` row for a z-ridge. A square ties to `x`, so its `2x2` is the x-ridge
  pair.
- **Overhang.** As `gable`.

## 4.6 Flat roof voxel rules

`roof kind=flat [overhang=N] mat_slot=...` lowers to one layer of solid blocks at
`y = wall_top + 1`, spanning the whole inflated bounding box.

- **Material.** Every deck cell is the `mat_slot=` binding's id with no blockstate, falling back to
  `minecraft:spruce_planks`. A deck is whole blocks, so any id is valid where a sloped roof would
  refuse: a stair among them is a stair in its default state.
- **Height.** A flat roof adds `1` to `Dims.y` whatever the footprint, so `size=WxH` with
  `walls height=K` gives `Dims.y = 1 + K + 1`.
- **No slope arguments.** `slope_to=`, kind-specific facings, and ridge axes do not apply.

## 4.7 Level grouping and volume derivation

`level y=N` groups members and places each of them `N` voxels above the struct's base plane. The
`level` line itself lowers to no blocks; every member under it lowers as if written in the body with
`N` added to its vertical coordinate. Written `at=X,Y,Z size=WxH` in place of `y=`, it stands them
on [a footprint of their own](#a-level-on-its-own-footprint). A `level` does not group a `circuit`
line, whose reservation spans the whole scope: one under a `level` is `E_MISPLACED_MEMBER`
([Redstone §14.5](/spec/redstone/#145-place-and-route)).

The volume a struct lowers into is derived, never written:

```
Dims.x = size.W + 2 × overhang
Dims.z = size.H + 2 × overhang
Dims.y = void + max(1 + wall_top + roof_extra, built)
```

Each `level` on a footprint of its own derives the three by its own members, in rows over the
struct's base plane, and so do the struct's other members on its `size=`. `Dims.y` is the largest of
them, and `overhang` how far the roof that reaches furthest past the struct's `size=` does, on every
side alike.

Each term counts only the members that will paint:

- `overhang`: the largest `overhang=` on any roof that will draw (a `kind=` the compiler knows,
  plus a `slope_to=` if that kind is `shed`).
- `wall_top`: the row a roof seats on. It is the largest `N + height` over the walls whose
  `mat_slot=` resolves, `N` being the enclosing level's offset and `0` in the body. With no such
  walls it is the highest row a `column` reaches, so a pavilion's roof rests on its posts, and with
  no column either it is `0`, so a tent's roof lies on the base plane. The rows `to_roof=true` gains
  are not counted: they lie under a roof, whose rise already holds them.
- `roof_extra`: the tallest per-kind contribution from [§4.3](#43-gable-roof-voxel-rules)–[§4.6](#46-flat-roof-voxel-rules).
- `1`: the base plane, which every struct has.
- `built`: one more than the highest row a member reaches by rows its own line names, and `0` with
  none. They are the row a `floor` lies on, the box of a `fill` or `raw_fill`, the cells of a
  `column`, the def a `place` stands in the body, the last step of a `staircase` or `ladder`, and
  the one cell any other member's `at=` names as a coordinate triple ([Syntax
  §5.1.1](/spec/syntax/#511-literals-and-separators)). The last copy of a `repeat=` or a
  `raw_repeat` counts, and so does the enclosing level's offset. An `arch` cuts what other members
  built, so it does not count.
- `void`: the layers a `circuit` line reserves under the base plane once the struct's logic lays a
  circuit in them, raising every other row by as many, while a `def` placed in a `site` has its
  origin lowered by as many ([Redstone §14.5](/spec/redstone/#145-place-and-route)), and `0`
  otherwise.

**A cell no member builds in holds air**, which placing the file writes into the world, so a room is
cleared of whatever stood there. The ring `overhang` adds round the footprint is the exception on
the base plane's row: a cell of it that no member builds in, neither a block nor an entity, holds
`minecraft:structure_void` and stays as the world has it. So a build whose floor is level with the
ground digs no trench round itself, and keeps the path that leads to its door. In a struct with a
`level` on a footprint of its own, so does a cell outside every footprint based on that row, such as
the corner an L-shaped house leaves. There the struct's `size=` is such a footprint when a `floor`
or `walls` stands in the body or under `level y=0`. The rows above hold air, and so do the layers
under the base plane, where the circuit counts on it ([Redstone
§14.5](/spec/redstone/#145-place-and-route)).

Members inside a `level` count in each, at their offset: `walls height=3` written directly gives
`Dims.y = 4`, and the same walls under `level y=5` give `Dims.y = 9` (`1 + 5 + 3`).

Every role but two reads `N` as the base its geometry is measured from: a `beam` over an opening lies
where its opening's `level` puts it, and a `roof` seats as below.

**A `floor` is a plane on its `level`'s base row**, row `N`, over the `size=` footprint. Massing lays
it in every cell of that row but these:

- a cell of the wall ring, when the walls hold row `N`. Over `walls height=4`, a `floor` under
  `level y=4` lies inside the room, and one under `level y=5`, where no wall holds the row, covers
  the whole footprint;
- a cell the roof's slope has come in past, above the lowest cell the roof draws over that column,
  and a cell of the ring that `to_roof=true` carries up to the roof
  ([§4.3](#43-gable-roof-voxel-rules)). A `floor` among the slopes is an attic's, and keeps inside
  them. Above the roof's last row nothing is left out.

**A footprint has one roof plane**, and it seats on the wall top wherever the `roof` is written. A
`roof` in the body, or under `level y=0`, is the one that draws. In a struct with none there, the
`roof` under the highest `level` that has one draws, as if written in the body. A `roof` under any
other raised `level` covers a lower storey, which is reserved for a later extension: it fires
`W_DEFERRED_MEMBER` and lowers to nothing. A `level` on a footprint of its own has the `roof`
written under it beside these, so a storey set back from the one below it, or a wing, has its own.

**A member that does not paint does not size the volume.** The `overhang=` of a `roof` over a lower
storey does not widen the footprint, and its height does not raise `Dims.y`. The same holds for
every way a member drops out: a `roof` with no `kind=`, a `shed` with no `slope_to=` and a `roof`
whose `footprint=` or `bounds=` takes a value other than its one
([Entities §8.2](/spec/entities/#82-anchor-conventions)) do not widen the footprint, and `walls`, a
`floor` or a `fill` whose material does not resolve do not raise `Dims.y`, nor does a line
refused for a cell outside the footprint.

So nothing has to hold a build up to its height. A gate of two `column`s and a `fill` across them
needs no `walls`, and a chimney, a parapet or a flagpole stands above the roof, which seats where it
would without them. A member set by a wall, such as a `window` or a sign at `<side>.outside`, names
a row of that wall and raises nothing.

The material half applies to `walls`, `floor` and `fill` and not to `roof`, because a roof whose `mat_slot=` does not
resolve falls back to a material of its own and still draws. A themeless struct shows the asymmetry:
its walls are not built and take up no rows, while a `roof kind=gable` over them still draws, seated
where it would sit with no walls at all.

"Does the material resolve" is asked against the pinned target, so a block only some versions
declare can change `Dims.y` between two `--target` values. An id the pinned target does not declare
is `E_UNKNOWN_ID`, so no artifact ships from that shape.

### A level on its own footprint

`level at=X,Y,Z size=WxH` stands its members on a footprint of `W` cells along `x` and `H` along
`z`, whose low corner is the cell `X,Y,Z` of the struct. An L-shaped house, a tower set back from
the storey under it and a porch are each one struct that way:

```
struct house size=14x11
  level id=main at=0,0,0 size=14x7
    floor mat_slot=floor
    walls mat_slot=wall height=4 to_roof=true
    roof  kind=gable mat_slot=roof overhang=1
  level id=wing at=8,0,5 size=6x6
    floor mat_slot=floor
    walls mat_slot=wall height=3 to_roof=true
    roof  kind=gable mat_slot=roof overhang=1
    door  id=side_door side=left at=center
```

Each member under it lowers as it would in a struct of that `size=` whose base plane is row `Y`. A
`side=`, an `offset=` and an `at=` name the level's own walls, a coordinate triple counts from its
low corner, and its `roof` spans its footprint and seats on its own wall top. The struct's other
members, those under `level y=N` included, stand on the struct's `size=` as they do without it.

The footprint lies inside the struct's `size=`, which is why the struct above writes the box round
both. One that reaches past it is `E_INVALID_MEMBER` at the `level`, and so are `at=` beside `y=`, a
`size=` with no `at=`, and an `at=` with no `size=` whose `X` or `Z` is above `0`; none of the
members under such a `level` is built. `at=0,Y,0` with no `size=` is `level y=Y`.

### Overlapping footprints

Footprints of one struct may overlap, and where they do they open into one room. The **room** of a
footprint over a column inside its walls is the cells from the row above its base row up to what
covers it there: the base of the walls of a `level` that stands on it, or else the lowest cell of
its roof, or else its highest floor above its base row, or else the floor of a `level` that stands
on it. A `level` stands on a footprint where its base row is above that one's base row and no higher
than the row above its wall top. A footprint whose walls and floors leave a row open below its wall
top is covered by its floors under that row alone. Where nothing covers a column it is open to the
sky, as a yard is, and is no room.

Where a cell would be built by two footprints, or lies in the room of one:

- **Walls.** A cell of a footprint's walls that lies in another's room is not built, so nothing
  divides the two. In a yard it is built, so a keep stands in its courtyard. A cell two footprints'
  walls share is built by the first of them: the struct's own, then each `level` in the order the
  levels are written.
- **Floors.** A `floor` is laid over its footprint but where a wall of any footprint is built and
  where its own roof keeps it out.
- **Roofs.** A cell of a roof that lies in another footprint's room, or that a wall or another
  footprint's `floor` takes, is not built. A cell several roofs draw is built by a `flat` roof among
  them, or else by the first. Where two climb in opposite directions there, as along the bottom of a
  valley, it holds a full block, that of the first one's walls. A stair is written in the shape the
  game turns it to beside its neighbours, such as the inner corner a valley turns on. One that would
  leave a room open in that shape gives way to the stair of the next roof that draws there, and the
  last of them to the full block.
- **Openings.** A `door` or `window` is cut where its wall is built.
- **Beams.** A `beam` lies along its wall where that wall is built, and one over an opening lies
  over the `door` or `window` of any footprint that has its id.
- **Eave stairs.** A `stair` lies along its wall but in a cell another footprint's room, walls,
  floors or roof take.

These replace the source order [§4.8](#48-within-phase-conflicts-and-the-palette) settles such cells
by, and none of them is a `W_PHASE_CONFLICT`. A `door` or `window` any cell of which lies where its
wall is not built, and `walls`, a `roof`, a `beam` or an eave `stair` no cell of which is built, are
`E_INVALID_MEMBER`.

## 4.8 Within-phase conflicts and the palette

Across phases, the phase order decides: a `door` set into `walls` is massing followed by
openings, and taking the wall's cells is the point. Inside one phase, only source order separates
two members, which is what [§4.1](#41-phase-evaluation) grants to "local overrides within the same
phase".

That grant is for an author restating a member. Two footprints that intersect by accident are a
different thing, so the compiler keeps the last write and emits `W_PHASE_CONFLICT` naming both
members and how many voxels changed hands. The build is unchanged; the author is told that a line
they could move is deciding the result.

Two cases are not conflicts:

- A cell whose value does not change, as when two `walls` of one material meet over shared rows.
- A member writing over itself, as when a `window`'s `repeat=` / `step=` stamps overlap.

A cell's value is its block and what the block keeps in its block entity ([Entities
§8.1](/spec/entities/#81-two-tiers)), so two signs of one wood on one cell whose text differs
conflict, and the finding says the block entity changed hands.

A `door` whose `hinge` is derived is judged by the hinge it is built with, which is settled once
every opening is cut ([Blockstate Model
§6.1](/spec/blockstate/#61-derive-by-default-promote-on-override)): two doors in one opening
conflict when the blocks they would build differ, whichever line comes first. An opening that
takes one of a door's two cells, or a fixture that takes one of a bed's, leaves half a door or half
a bed, which the game removes, and the finding says so.

A member of a later phase that takes one of a door's two cells leaves the same half, though there
the phase order rather than the line order decides it: a `sign` on a door's upper cell, or a `bed`
whose head lies in a doorway. That is `W_PHASE_CONFLICT` too, naming both members, and its note
says to move one of them, since reordering the lines changes nothing. A door an opening already
split is reported for that opening alone. A member of the `raw` phase is the exception: a raw line
names the block it writes, so the split is what the line asks for, and nothing warns
([Materials and Themes §7.4](/spec/materials-themes/#74-raw-blocks)).

**The palette** of an evaluated body (a `struct`, a `def`, and each `place` that instantiates one)
is a *set with a canonical rendering*, not a log of the writes that filled it. It lists the blocks
that body contains, and it lists them in one fixed order: air at slot `0`, then every other entry
ascending by `(id, properties)`.

The id decides first. When two entries share an id, each one's properties are sorted by name and the
two lists are then compared pair by pair, so the **value** decides once the names agree
(`facing=north` before `facing=south`), and a shorter bag sorts before a longer one that begins with
it (`oak_stairs[facing=north]` before `oak_stairs[facing=north,half=top]`). Sorting the names is what
makes the order independent of how a state literal happens to spell its properties:
`@oak_stairs[half=top,facing=north]` and `@oak_stairs[facing=north,half=top]` name one block, and
which of them a theme wrote first must not move a slot.

"The blocks that body contains" counts the structure void of a cell left as the world has it
([§4.7](#47-level-grouping-and-volume-derivation)), and has two exceptions. Slot `0` is one: air
holds it whatever happens, so a fully paved volume still carries the entry. A slot that was never painted at all is the other,
and it is kept on purpose. Dropping it would delete the only evidence a released build carries that
a generator interned a material for geometry it does not emit.

Two rules follow, and both exist because the numbering reaches the `.nbt`, `cairn info`'s per-entry
rows, and `resolved_ir_hash`:

- A material whose last voxel a later phase covered is **dropped**, and the remaining slots renumber
  onto the gap. Otherwise two sources differing only in which member lost would produce different
  artifacts for the same build.
- Two members that share no voxel do not order each other. Nothing about the finished grid depends
  on which of their lines came first, so nothing about the artifact may either. That is the promise
  §4.1 opens with, and it is a claim about the bytes, not only about the voxels. Sorting is what
  makes it true: the palette is derived from the finished grid alone, so any permutation of the
  source that leaves the grid alone leaves the whole `BlockArray` alone. The body's `members`
  record is ordered the same way, by the first cell each member owns
  ([Blockstate Model §6.2](/spec/blockstate/#62-intent_state-and-resolved_state)), so it does not
  move either.

The sort is over the resolved state, so it is stable across editions and versions in the sense that
matters: it does not consult source spans, member ids, phases, or paint order. It is not a claim
that two targets agree on the palette, because two targets need not agree on the ids in it.

The `.mcstructure` palette is written from this one and stays a set. Translating to Bedrock can map
several entries to one Bedrock block (stairs that differ only in `shape`, once `shape` is dropped).
Those entries share the first one's slot, so air stays at `0` and no Bedrock block is listed twice.

A walkway's array is laid by the `connect` pass rather than by the phases, and is not covered here.

## 4.9 Exit codes

`cairn compile`, `cairn check` and `cairn info` end with one of three exit codes. The code is the
verdict a script reads, and stdout and stderr say what it rests on.

| Code | Meaning |
|---|---|
| `0` | The command did what it was asked: `compile` wrote its structure files and its lockfile, `check` found no error and refused nothing, and `info` wrote its report. A warning never changes it. |
| `1` | The source, or the build it describes, is refused, or the run fails: the source does not parse, a finding is an error ([Lint §11.3](/spec/lint/#113-error-vs-warning)), a refusal names no place in the source ([Lint §11.2](/spec/lint/#112-machine-readable-payload)), the source file is found but cannot be read, or a file cannot be written. |
| `2` | A usage error: the command line cannot be acted on, so nothing in the source is checked. A flag or value the command does not take, one it requires left out, `--target` without `--edition` ([§4.2](#42-target-axes)), or a path that locates no source file. |

A run that ends with any other code has crashed, as on a panic, and gives no verdict on the source.
Nor does a reader of stdout that stops early change the code: what is written after the reader has
gone is dropped, and the command exits as it would have.

Each command draws the line between `0`, `1` and `2` as follows.

- **`check`** exits `1` when a finding it reports is an error, `E_PARSE` included, and on the two
  refusals at the run level, a `--target` the edition does not ship and a lowering that lost a scope
  (`E_PARTIAL_BUILD`), which it reports on stderr in either format ([Lint
  §11.2](/spec/lint/#112-machine-readable-payload)).
- **`info`** exits `0` whatever its rows report, a source no supported version builds, a floor
  above its inferred range (`E_REQUIRES_CONFLICT`) and a lock it cannot read among them
  ([Versioning and Editions
  §10.5](/spec/versioning-editions/#105-which-version-is-it-for-has-three-answers)). It exits `1`
  when a finding refuses the run before any row is computed: a parse failure, an error from the
  check passes or from a requested edition's lowering or circuit, or a palette carrying a
  blockstate a registry pack was expected to refuse. An `--editions` list with an empty entry, or
  one naming anything but `java` and `bedrock`, is a usage error.
- **`compile`** exits `1` on every refusal of the build: an error from the lowering or from a
  circuit, an `@requires` floor that refuses `--target` or that the blocks the build paints
  contradict ([Versioning and Editions
  §10.4](/spec/versioning-editions/#104-fail-loud-and-minimum-version-inference)), a lost scope, a
  `--target` the edition does not ship, a file it would write over the source and a scratch path
  that already holds an entry ([Versioning and Editions
  §10.6](/spec/versioning-editions/#106-provenance-and-lock)), and on a file it cannot write. Two
  command lines are usage errors as well: `--structure-format` with `--edition bedrock`, and a
  `--lock` whose file name ends in `.crn` or that reaches the source.

The other subcommands give the three codes the same meanings, at the tier [Compatibility
Tiers](/spec/compatibility/#c1-tier-definitions) gives each.

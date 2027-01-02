---
title: "Examples"
description: Worked .crn files, from whole builds to small files that put one part of the language on screen.
---

Every file lives in [`examples/`](https://github.com/kage1020/Cairn/tree/main/examples). The first
group is whole builds, furnished and made to be walked into. The rest are intentionally minimal, one
part of the language to a file. The [Tutorial](/tutorial/) walks through the five under [Start
here](#start-here) and through `manor.crn`.

> Every file here compiles with the current compiler, and a file with `logic` gets its circuit built
> under its floor.

## Builds

| File | Shows |
|---|---|
| [`farmhouse.crn`](https://github.com/kage1020/Cairn/blob/main/examples/farmhouse.crn) | A timber-framed house on a stone footing, under a hip roof: corner posts and frames round the openings from the theme's selector rows, a step round the footing from `stair` bands, the furniture library, and a chimney written as a `def` placed in the body, which is laid after the roof and so comes through it. |
| [`manor.crn`](https://github.com/kage1020/Cairn/blob/main/examples/manor.crn) | A building of more than one box: a hall, a wing and a corner tower, each a `level` with a footprint, walls and a roof of its own by `at=` and `size=`. Where they overlap they open into one room and their roofs meet in a valley. The tower's upper storey stands on it clear of the hall's roof, and a porch seats its roof on two posts. |
| [`watchtower.crn`](https://github.com/kage1020/Cairn/blob/main/examples/watchtower.crn) | Three storeys stacked by `level`, two of stone and a timber lookout: a `floor` in each, slits and openings left unglazed, and a `ladder` that climbs to the lookout by its `to_level=`, through the floor between. |
| [`longhouse.crn`](https://github.com/kage1020/Cairn/blob/main/examples/longhouse.crn) | A hall with a door at each end and, inside each, a lever under a side table. `xor` makes the two a two-way switch, so either one changes the lamps in the floor. Posts from `column`, and a `def` of the file placed as benches and boards. |
| [`garden.crn`](https://github.com/kage1020/Cairn/blob/main/examples/garden.crn) | A walled garden with no roof: a gateway from `arch`, a basin from a `def`, trees and hedges from `fill`. Its lamps read the sky: `not` turns the daylight sensor's signal into night, and `or` lets the lever under the seat by the gate light them by day. |
| [`vault.crn`](https://github.com/kage1020/Cairn/blob/main/examples/vault.crn) | A strongroom whose iron door opens to one setting of three levers, `and` and `not` making the combination. A `latch` holds the alarm lamp lit from the moment the plate before the jewel is stood on until the combination is set. |
| [`farmstead.crn`](https://github.com/kage1020/Cairn/blob/main/examples/farmstead.crn) | A `site`: one `def` of a house built under two themes, a barn and a well, stood beside one another by relation and joined by `connect` walkways. |

A build with a circuit keeps it in the layers under its floor, so its structure starts that many
blocks under the floor. The comment at the top of each says how far down to place it.
`farmstead.crn` is a `site`: it writes a structure for each building and each walkway, and its
lockfile lists the origin of each. The compile ends with the commands that place them, and
`cairn install --lock` puts those in one function
([Tutorial](/tutorial/#6-several-buildings)).

## Start here

| File | Shows |
|---|---|
| [`cottage.crn`](https://github.com/kage1020/Cairn/blob/main/examples/cottage.crn) | The minimum useful build: `struct`, `theme`, slots. |
| [`themed-tower.crn`](https://github.com/kage1020/Cairn/blob/main/examples/themed-tower.crn) | Abstract material tokens, per-floor `level`, a `staircase` between the floors, override-promotion. |
| [`bungalow.crn`](https://github.com/kage1020/Cairn/blob/main/examples/bungalow.crn) | Three rooms on one floor: inner walls from `fill`, a door and a window cut in them by the wall's `id=`, and an `arch` as the wide way into the kitchen. |
| [`redstone-door.crn`](https://github.com/kage1020/Cairn/blob/main/examples/redstone-door.crn) | Logical redstone: signal binding, `circuit` region, assertions. |
| [`village.crn`](https://github.com/kage1020/Cairn/blob/main/examples/village.crn) | Multi-building with `site` and topological `connect`. |

## Roof kinds

| File | Shows |
|---|---|
| [`roof-shed.crn`](https://github.com/kage1020/Cairn/blob/main/examples/roof-shed.crn) | `kind=shed slope_to=front`: a single slope rising toward the front wall, with `to_roof=true` carrying the walls up under it. |
| [`roof-hip.crn`](https://github.com/kage1020/Cairn/blob/main/examples/roof-hip.crn) | `kind=hip` on a square footprint: four slopes onto one stair. |
| [`roof-flat.crn`](https://github.com/kage1020/Cairn/blob/main/examples/roof-flat.crn) | `kind=flat`: a single deck layer, with the overhang extending it past the walls. |
| [`pavilion.crn`](https://github.com/kage1020/Cairn/blob/main/examples/pavilion.crn) | A roof with no walls under it: it seats on the posts a `column` series stands, and a finial from `fill` stands above its apex. |

## Walkways and ports

| File | Shows |
|---|---|
| [`l-walkway.crn`](https://github.com/kage1020/Cairn/blob/main/examples/l-walkway.crn) | A path between two ports that differ on both axes, laid as an L of two straight legs. |
| [`at-side-walkway.crn`](https://github.com/kage1020/Cairn/blob/main/examples/at-side-walkway.crn) | `offset=`: a door near the end of each of two walls, and the path between the two ports they anchor. |
| [`window-walkway.crn`](https://github.com/kage1020/Cairn/blob/main/examples/window-walkway.crn) | A path to a window's port, which stands at the middle of the window's width on the ground row. |

## Blockstates

| File | Shows |
|---|---|
| [`storeroom.crn`](https://github.com/kage1020/Cairn/blob/main/examples/storeroom.crn) | `chest` against the walls: each faces away from its wall, two side by side pair, and `size=single` keeps two apart. |
| [`workshop.crn`](https://github.com/kage1020/Cairn/blob/main/examples/workshop.crn) | `beam`, `trapdoor`, `note_block`, `bed` and `sign`: logs laid over a door and a window and along the side walls' tops, a trapdoor hung open against a wall and one laid high at a coordinate triple, a note block with the note and instrument its line writes, on the block that gives it that instrument in the game, a brown bed with its head to the back wall, and a sign hung beside the door with the text its line writes. |
| [`control-room.crn`](https://github.com/kage1020/Cairn/blob/main/examples/control-room.crn) | Every sensor and actuator against the walls: a lever and a button hung facing away from theirs, a daylight detector, an observer and a sticky piston turned upward, a lamp, a dispenser facing out, and the piston bound through a patch. A step of stone around the walls and a shelf over each switch in the floor cover what the circuit leaves open. |
| [`mailroom.crn`](https://github.com/kage1020/Cairn/blob/main/examples/mailroom.crn) | The Tier 0 parts, placed by hand: a `comparator` reading the letter chest behind it, a `repeater` lifting its signal, `redstone_dust` carrying it to a lamp, and a `redstone_torch` hung on a block to invert it for a second lamp. |
| [`aquarium.crn`](https://github.com/kage1020/Cairn/blob/main/examples/aquarium.crn) | `fill`: a tank's glass front and sand bed painted with a material, then water poured around what stands in the tank, waterlogging a pane divider and a chest while `waterlogged=false` keeps another dry. |
| [`cloister.crn`](https://github.com/kage1020/Cairn/blob/main/examples/cloister.crn) | `column`, `arch` and an arched `window`: three arches through the front wall, each sprung from upside-down stairs, birch pillars down the hall, an arched window across from each arch, and a `raw_repeat` hanging a lantern in each arch. |

## Entities

| File | Shows |
|---|---|
| [`trading-post.crn`](https://github.com/kage1020/Cairn/blob/main/examples/trading-post.crn) | A librarian villager by the back wall with the two trades it sells, a painting and an item frame hung on the side walls, an armor stand at a coordinate triple, and a `hologram` over the door that each edition's theme builds its own way: a text display on Java and a glowing sign on Bedrock. |
| [`gallery.crn`](https://github.com/kage1020/Cairn/blob/main/examples/gallery.crn) | A `block_display` and two `item_display`s on plinths, and a cat placed by `spawn`: the displays and Java's cat stand under Java's guard, which their `nbt=` asks for, and Bedrock's cat under its own. Bedrock has no display entity, so its build keeps the room, the plinths and its cat. |

## Components and edits

| File | Shows |
|---|---|
| [`tavern.crn`](https://github.com/kage1020/Cairn/blob/main/examples/tavern.crn) | `place` building every def of the furniture library inside the struct: a hearth between two bookcases with a torch beside it, a table and two chairs under a lantern, a kitchen along one wall and a lectern by the other, with the file's theme laying a cloth on the table. |
| [`townhouse.crn`](https://github.com/kage1020/Cairn/blob/main/examples/townhouse.crn) | Two storeys joined by a `staircase`, and `edit` lines after the build: a selector with `level=` arching the upper windows, an address glazing the lower ones green, and an `id=` selector hanging the door on its other side. |

## Edge cases

| File | Shows |
|---|---|
| [`edition-fallback.crn`](https://github.com/kage1020/Cairn/blob/main/examples/edition-fallback.crn) | Per-edition theme variants binding one slot to a standing sign on Java and a wall sign on Bedrock, and `@edition` guards around a block each edition spells differently. Floating text is a `hologram`, as `trading-post.crn` builds it. |
| [`crossbar.crn`](https://github.com/kage1020/Cairn/blob/main/examples/crossbar.crn) | Two plates feed both gates, whose outputs drive doors at opposite ends, so two wires must cross: one runs over the other a layer up inside `void=4`, and at `void=3` the router refuses with `E_ROUTE_CONGESTION`. |

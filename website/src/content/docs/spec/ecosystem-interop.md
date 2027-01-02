---
title: "12. Ecosystem Interop and Reverse Conversion"
description: The structure files Cairn writes and reads, importing a schematic as raw members, and comparing it with a source.
---

## 12.1 Forward direction

Serializing the block-array IR emits `.nbt`, `.litematic`, `.schem`, and `.mcstructure`
([Architecture](/spec/architecture/)). Each format is a serializer, and an existing format is one
more backend around the pivot. All four serializers exist today.

`cairn compile --edition bedrock` writes `.mcstructure`. `--edition java` writes `.nbt`, or the
format `--structure-format` names:

| `--structure-format` | Writes | A `site` becomes |
|---|---|---|
| `nbt` (the default) | a vanilla structure file per struct, placement and walkway | a file per placement and per walkway ([§9.3.4](/spec/components-editing-sites/#934-output-naming)) |
| `litematic` | a Litematica schematic per struct and per site ([§12.1.1](#1211-litematica)) | one file, with a region per placement and per walkway |
| `schem` | a Sponge Schematic per struct, placement and walkway ([§12.1.2](#1212-sponge-schematic)) | a file per placement and per walkway, each offset by its origin in the site |

The format changes the files and nothing else. The block array is the same, an artifact is named by
the same rule and refused by the same guards, which under `litematic` also catch a struct and a
site, or two sites, whose names match ignoring case, and the lockfile is the same, byte for byte,
whichever format is written.
Bedrock has one structure format, so `--structure-format` with `--edition bedrock` is a usage
error, exit 2, refused before the source is read.

A cell of the block array that holds `minecraft:structure_void` is one the file leaves as the world
has it when the file is placed, as the game reads a structure void. A `.nbt` lists nothing at that
cell in `blocks`, as the game's structure blocks save one, and leaves `minecraft:structure_void` out
of its palette, unless a `raw_block`'s `nbt=` gives the cell a block entity: it then lists the cell,
the void in its palette and the compound as given. A `.mcstructure` holds `-1` there in its first
layer and lists no `minecraft:structure_void` in its palette. A `.litematic` and a `.schem` have no
such cell, so they write the block, which Litematica and, from 7.3.0, WorldEdit leave out when they
paste. A walkway's array holds one in each cell of its box that its strip does not lay
([§9.3.5](/spec/components-editing-sites/#935-ports-and-connect)), and a struct's or a placement's
in each cell its base row leaves to the ground under its eaves ([Compilation Model
§4.7](/spec/compilation/#47-level-grouping-and-volume-derivation)).

### 12.1.1 Litematica

A `.litematic` is the gzip-wrapped Java NBT that Litematica saves and loads. A struct is a file of
its own, named after the struct (`cottage.litematic`), with one region at the origin. A site is one
file named after the site (`hamlet.litematic`), with a region per placement and per walkway, each at
the origin the solver gave it, which the lockfile records. A region is named after the `.nbt` file
its array would be (`home1`, `hamlet_walkway_home1_entry__home2_entry`). Each region that holds a
block other than `minecraft:air` and `minecraft:structure_void` reads back as a struct of its own,
its name and corner kept as provenance ([§12.4](#124-import-stamping-and-pitfalls)). A site whose
regions together hold more voxels than Cairn reads of one file
([§12.4](#124-import-stamping-and-pitfalls)) is written all the same, and `cairn compile` notes that
`cairn import` and `cairn diff-blocks` refuse the file. A site and a struct that share a name would
write one file, and the compile refuses the pair before writing anything, as it refuses two `.nbt`
files of one name. The names of sites and structs are compared ignoring case, as `.nbt` names are:
`site s` and `site S`, or `site s` and `struct S`, are refused on every host, not only on a
case-insensitive file system.

The root holds:

- `MinecraftDataVersion`, the target's DataVersion, and `Version`, the schematic version a
  Litematica for that release reads: 6 below 1.20.5's DataVersion (3837), and 7 from it.
  `SubVersion` is 1.
- `Metadata`: `Name`, the file's stem; `Author`, `Cairn`, since a source names no author; an empty
  `Description`; `RegionCount`; `TotalVolume`, the regions' voxels; `TotalBlocks`, those that are
  not air, cave air or void air; and `EnclosingSize`, the box around every region. The times the
  file was created and modified and its preview image are left out, so a source always compiles to
  the same bytes.
- `Regions`, each with `Position`, its minimum corner, and `Size`, positive on every axis.
  `BlockStatePalette` lists the region's block states with air first, under `Name` and `Properties`
  at every DataVersion, since Litematica keeps those keys where structure files turn to `id` and
  `properties`. `BlockStates` packs each voxel's palette index, in `(y, z, x)` order, into as many
  bits as the largest index needs, and at least 2, from the low end of each long. An index that
  does not fit what is left of one long runs on into the next. `TileEntities` holds each block
  entity as the `.nbt` writer writes its `nbt`, with its `x`, `y` and `z` from the region's corner.
  `Entities`, `PendingBlockTicks` and `PendingFluidTicks` are empty, so `cairn compile` notes how
  many entities the build places are left out, and that `--structure-format nbt` writes them.

### 12.1.2 Sponge Schematic

A `.schem` is the gzip-wrapped Java NBT of the Sponge Schematic Specification, which WorldEdit saves
and loads. Cairn writes version 3. Each struct, placement and walkway is a file of its own, named as
its `.nbt` file is (`cottage.schem`, `home1.schem`), so a site writes the same set of files as under
`nbt`. A file's `Offset` is where its array sits in its site, the origin the lockfile records, and
`[0, 0, 0]` for a struct: pasting every file of a site at one point rebuilds the site.

Version 3 is written rather than version 2 because:

- WorldEdit has read and written version 3 since 7.3.0.
- A version 3 block entity keeps its fields in a `Data` compound beside its `Id` and `Pos`, as the
  block array keeps a block entity's id apart from its fields. Version 2 lays the fields out beside
  `Id` and `Pos`, where a field of either name collides with them.
- Version 3 nests the schematic in an unnamed root, as Minecraft's own data files do.

The root holds one `Schematic` compound:

- `Version` 3, and `DataVersion`, the target's.
- `Metadata`: `Name`, the file's stem, and `Author`, `Cairn`. The date the file was saved is left
  out, so a source always compiles to the same bytes.
- `Width`, `Height` and `Length`, the array's extents along x, y and z. Each is stored as an
  unsigned short, so an array past 65535 on an axis is refused.
- `Offset`, as above.
- `Blocks`. `Palette` maps each block state, spelled `namespace:id[name=value,...]` with its
  properties sorted by name, to its index in the block array's palette, air first. A state whose
  spelling would read back as another, such as one with a comma in a property value, is refused.
  `Data` holds each voxel's index as a varint, in `(y, z, x)` order. `BlockEntities` holds each
  block entity as its `Pos`, its `Id`, and a `Data` holding the fields the `.nbt` writer writes in
  its `nbt`, without `id`. Since `Id` names a block entity, one with no string `id`, which a
  `raw_block`'s `nbt=` compound can leave out, is refused.

Biomes and entities are not written, and `cairn compile` notes the entities left out as it does for
a `.litematic`.

The `.schem` reader takes version 2 or 3, so a file from a tool that writes only version 2 still
reads. It holds the file to the layout its `Version` gives it, in whatever order the fields are
stored. Version 2 keeps every field in the root, its block data as `BlockData`, and a block entity's
fields beside its `Id` and `Pos`. Version 3 keeps them in the root's `Schematic`, its `Palette`,
`Data` and `BlockEntities` in `Blocks`, and a block entity's fields in its `Data`. The reader reads
each field of the schematic and of its `Blocks` but `PaletteMax` and the biomes, and a block
entity's `Id`, `Pos` and version 3 `Data`. It returns `Metadata` and each entity as stored, skips
any other name in the root, the schematic and `Blocks`, and refuses, by its path:

- a missing `Version`, `DataVersion`, `Width`, `Height`, `Length`, `Palette` or block data, and a
  block entity missing its `Id` or `Pos`;
- a field it reads that is not where the file's version keeps it, such as a `Palette` beside a
  version 3 file's `Version`, that is stored twice, or that is not the type the specification gives
  it, an optional one such as `Offset` included;
- in version 3, a block entity holding a field beside `Id`, `Pos` and `Data`, and in either version
  one outside the extents or at an earlier one's `Pos`;
- a palette key stored twice, two keys that spell one block state, such as `stone` and
  `minecraft:stone`, two keys that map to one index, and an index below 0;
- a varint past five bytes or 32 bits, and an index no palette key maps;
- extents or a palette past what a block array holds, and NBT read whole past what a reader holds
  of one file ([§12.4](#124-import-stamping-and-pitfalls)).

A `Version` it does not read is reported before any fault in a field that `Version` would explain.
NBT read whole past what a reader holds is no such fault, and is refused where the reader reaches
it. `Offset` is returned as stored. Version 3 defines it as the vector a paste moves the schematic
by; WorldEdit writes version 2's as the minimum corner of the region it copied, and that vector as
`Metadata`'s `WEOffsetX`, `WEOffsetY` and `WEOffsetZ`.

## 12.2 Reverse direction: the compiler transliterates, an LLM lifts

The compiler does not look at voxels and decide "this is a wall": that kind of computer vision
becomes unmaintainable. What it implements is robust, faithful transliteration, verification, and a
voxel diff. Lifting the result to meaning is an LLM's job, done as a refactor of the raw-centric
DSL. That dogfoods the language and matches P5's self-correction loop.

```text
cairn import house.litematic --mode raw    → house.raw.crn     # fill/raw_block centric
(an LLM refactors house.raw.crn into a semantic DSL) → house.lifted.crn
cairn compile house.lifted.crn --edition java --target 1.21.4
cairn diff-blocks house.litematic house.lifted.crn             # voxel XOR → into self-correction
```

The first step is built. `cairn import FILE --mode raw` reads a `.nbt`, `.litematic`, `.schem` or
`.mcstructure` file and writes `<stem>.raw.crn` beside it, or the path `--out` names, replacing a
file already there. The extension, in any case, names the format, and the format the edition:
`.mcstructure` is Bedrock's and the other three are Java's. An extension that names none of them is
a usage error, exit 2, as are a file that is not there and an `--out` that would write over the file
itself: one that reaches it, or whose `.tmp` or `.bak` scratch path the source is written through
does, by any spelling or link, counted as the paths that reach a compile's source are ([Versioning
and Editions §10.6](/spec/versioning-editions/#106-provenance-and-lock)). `<stem>.raw.crn` is
refused the same way when a link makes one of its paths the file, and a path the file system cannot
answer for refuses the import with exit 1. An entry already at either scratch path refuses the
import as it refuses a compile, here with exit 1 before the file to import is read. So does a path
that is a directory, ends in a separator or names no file. The note gives a `.crn` path inside the
directory, or the path without its separator when that ends in `.crn` and is not the file to import,
and names no path where any other file is. `raw` is the one mode, since L1 is the compiler's ceiling
([§12.3](#123-three-tiers-of-transliteration)) and the lift is a refactor of what it writes.

The four readers read blocks and block entities alike wherever their formats agree. Each Java
reader, of `.nbt`, `.litematic` or `.schem`, reads a block id stored without a namespace, or with
an empty one, as the game does, `stone` and `:stone` as `minecraft:stone`. Each reader refuses, by
its path, an entry at a voxel an earlier one takes, which the game would load as one: a `.nbt`
`blocks` entry at an earlier one's `pos`, whether or not it holds a block entity; a `.litematic`
`TileEntities` entry at an earlier one's `x`, `y` and `z`; a `.schem` block entity at an earlier
one's `Pos` ([§12.1.2](#1212-sponge-schematic)); and a `.mcstructure` `block_position_data` key
stored twice, whatever its entries hold. A compound holds each name once, and the game keeps one of
two entries of a name, so each reader also refuses, by its path, an entry stored twice: any name in
a `.nbt`'s root; in a `.litematic`, a field it reads of the root, of its `Metadata` or of a region,
and a name in `Regions`, as `Regions.home1`, whatever either entry holds; a field of a `.schem` it
reads ([§12.1.2](#1212-sponge-schematic)); and in a `.mcstructure`, a field it reads of the root, of
its `structure`, of `structure.palette` or of `structure.palette.default`, as
`structure.palette.default.block_palette`. A block entity of a `.nbt`, a `.litematic` or a
`.mcstructure` that stores no string `id`, as one a `raw_block`'s `nbt=` writes may
([Entities §8.1](/spec/entities/#81-two-tiers)), takes the id of the block at its cell,
`minecraft:structure_void` at a `-1` of a `.mcstructure`'s first layer, and the import counts it
under that id where it reports block entity data lost ([§12.4](#124-import-stamping-and-pitfalls)).
A `.schem` block entity names itself by its `Id`, which the reader requires
([§12.1.2](#1212-sponge-schematic)).

The source is checked before it is written. It is compiled against the target it is stamped with
([§12.4](#124-import-stamping-and-pitfalls)), a scope that lowers to air and structure voids alone
refused as `cairn compile` refuses it, and compared with the file cell by cell, so `cairn compile`
at that target builds the blocks the file holds; the note `cairn import` prints last names the
`--edition` and `--target` that do, in a command whose path the shell reads back as the source's
([Versioning and Editions](/spec/versioning-editions/#cross-version-application)), or, where no
quoting keeps that path, as `cairn compile` with those flags and no path. When the file system does
not take a path `<source>.lock` is written through, as one whose name is too long, the note also
names a `--lock` beside the source: the start of the source's name and a hash of the whole of it, so
no two sources are offered one lock. Where no compile would write that lock, as with an entry at one
of its scratch paths, the note says that the compile needs a `--lock` and names none. Two blocks
compare as the target builds them: a state the target builds the same at any value is not compared,
and on Bedrock a block compares as the canonical block its state map reads it as. A file whose
blocks the stamped target does not declare is refused with the errors that compile raises, each with
the line it would have written, and a fix: replacing those blocks, or, when one is in the
`minecraft` namespace and the file was not saved at that target
([§12.4](#124-import-stamping-and-pitfalls)), opening and saving the file in that release, which
renames a block an older one spelled otherwise. A cell no raw member builds as the file holds it
refuses the import rather than writing it wrong. So does a structure whose blocks take more palette
entries than a block array holds, counting a block that stands in water apart from the same block
dry, and so does a block whose id or state no `mat=` value can spell, such as an id with a `-` in
it, which the refusal names. So does a body cut into chunks whose chunks of air and structure voids
alone, left out, leave a chunk that no `east_of=` or `north_of=` stands where it stood
([§12.3.1](#1231-what-an-import-writes)). A file whose every body holds no block other than
`minecraft:air` and `minecraft:structure_void` is refused too, naming each, since an import does not
write such a body ([§12.3.1](#1231-what-an-import-writes)). Every refusal, bytes the format's reader
refuses included, is exit 1, and nothing is written.

The last step closes the loop. `cairn diff-blocks` builds the lift at the target the structure file
is stamped with and compares the two cell by cell ([§12.2.1](#1221-diffing-a-lift)), names each
region of cells that differ with its likely cause ([§12.2.2](#1222-regions-and-their-causes)), and
suggests `edit` lines that bring the build nearer the file
([§12.2.3](#1223-the-suggested-patch)). The refactor between the import and the diff is the LLM's,
and the loop runs until the lift converges:

```text
house.litematic against house.lifted.crn at java 1.21.4, the shipped target the file was saved at
block IoU       0.982  converges at >= 0.985
state_accuracy  1.000  converges at >= 0.995
residual raw    0%     converges at <= 5%
1 region differs:
  replaced house (9,1,6)..(10,2,6): 4 cells of minecraft:glass_pane built as minecraft:oak_planks → likely `window[id=front_windows]` `repeat=3` too small
suggested patch, reaching block IoU 1.000, state_accuracy 1.000, residual raw 0%:
  edit window[id=front_windows] set repeat=4
error[E_DECOMPILE_DIFF]: block IoU = 0.982 < threshold 0.985
```

A lift converges at block IoU ≥ 0.985, `state_accuracy` ≥ 0.995, and residual raw ≤ 5%. An exact
match is not required, and what the lift leaves raw stays explicit as raw members marked
`origin=imported` ([§12.3.1](#1231-what-an-import-writes)).

### 12.2.1 Diffing a lift

`cairn diff-blocks STRUCTURE FILE [--format text|json]` reads STRUCTURE as `cairn import` reads it:
its extension names its format and edition, and it is stamped by the rules of
[§12.4](#124-import-stamping-and-pitfalls). FILE is then built at that stamp, with every pass
`cairn compile` runs at it, and the blocks it builds are compared with the blocks STRUCTURE holds.
Building at the stamp keeps the comparison within one edition and one version.

Each side is a set of bodies. STRUCTURE's are the bodies an import writes
([§12.3.1](#1231-what-an-import-writes)): one for each Litematica region that holds a block other
than `minecraft:air` and `minecraft:structure_void`, at the minimum corner the schematic gives it,
else one for the file when it holds such a block, its structure voids read as air. FILE's are its
structs and its sites, each site laid as one body: its placements and walkways at their positions in
the site, a later array's block over an earlier one's and its air and structure voids over nothing,
moved so its lowest corner is `(0, 0, 0)`. On Bedrock, an item frame takes its cell as the `frame`
or `glow_frame` block Bedrock builds it as ([Entities §8.1](/spec/entities/#hanging-entities)), by
its id alone, as an import reads that block. A block FILE builds whose id the stamped target does
not declare, which the state map writes as a Bedrock block
([Materials and Themes §7.3](/spec/materials-themes/#73-mappings-across-version-and-edition)), takes
its cell as an import spells that Bedrock block ([§12.3.1](#1231-what-an-import-writes)): under the
id the import's line names, with the states FILE builds it with, and with each state that line must
write at the value FILE builds. For example, `minecraft:bricks` compares as `minecraft:brick_block`,
`minecraft:wall_torch[facing=south]` as `minecraft:torch[facing=south]`, and
`minecraft:quartz_pillar` written with no states at 1.21.0 as `minecraft:quartz_block[axis=y]`.
Where the import writes that Bedrock block by its id alone, since no canonical state at the stamped
target writes it, the cell holds that id, as a cell of STRUCTURE the import writes so does, with
only the connection states the rules derive for that id
([Blockstate Model](/spec/blockstate/#connections)) at the values FILE builds, since the import's
line builds them as the rules derive them: at 1.21.0, `minecraft:stone_bricks` and
`minecraft:mossy_stone_bricks` both compare as bare `minecraft:stonebrick`, and
`minecraft:andesite_wall` as `minecraft:cobblestone_wall` with the `north`, `east`, `south`, `west`
and `up` it is built with, and at 1.21.60 `minecraft:lava_cauldron` compares as bare
`minecraft:cauldron`, as an empty cauldron does. On either side, then, two blocks no canonical state
tells apart compare as one, as an import reads them, and the report names each block compared so
([§12.2.4](#1224-the-report)). When FILE builds one body, it is compared with the whole of
STRUCTURE, whatever either is named: with STRUCTURE's one body, or with its regions laid as one body
by the same rule, each at its corner, in the order the file stores them, or, when STRUCTURE has no
body, with a body that holds nothing. So the `.litematic` a site compiles to, when it holds no more
voxels than Cairn reads of one file, compares with that site cell for cell. Laid regions, and the
body that holds nothing, are named after STRUCTURE's stem, as the body of a `.nbt` is. Otherwise a
body pairs with the body of the other side that has its name, and a body with none is compared with
nothing. Two paired bodies are compared cell by cell from their `(0, 0, 0)` cells, over the box that
holds both.

A cell holds a block unless it lies outside its body or holds `minecraft:air`, `minecraft:cave_air`,
`minecraft:void_air` or `minecraft:structure_void`. Only blocks are compared: the block entity data
and entities STRUCTURE holds, which an import reports lost ([§12.3.1](#1231-what-an-import-writes)),
are not. Two blocks match when their ids are the same, and their states agree when every property
agrees as the stamped target builds it:

- A property both write agrees when the two values are the same.
- A property one side leaves out is read at the default the target builds for it: on Java the
  default state the registry pack gives its block at the target ([Versioning and Editions
  §10.3](/spec/versioning-editions/#103-backend--data-tables)), at which the game places a palette
  entry that leaves the property out; on Bedrock the default its state map gives; and `waterlogged`
  as `false` where no such default gives it a value, which is on Bedrock, since lowering leaves it
  out where no water stands. A source writes only the properties it sets, so a lift whose
  `minecraft:oak_stairs` leaves `facing` out builds stairs facing north, the default, and differs
  from a game-saved file whose stairs face south.
- A property STRUCTURE writes and the build leaves out, with no such default, is not compared. On
  Java that is only a property the block does not take at the target, since the pack gives every
  block that takes one a default state.
- On Bedrock, a property a line must write, since a line that leaves it out is not built as
  STRUCTURE's block ([§12.3.1](#1231-what-an-import-writes)), differs when the build leaves it out,
  whatever default the state map gives it: bare `minecraft:redstone_torch` is not the wall torch
  `facing=north` picks.
- A property the build writes and STRUCTURE leaves out, with no such default, differs.
- A property the target builds the same at any value is not compared, but one a line must write
  still differs when the build leaves it out. At 1.21.0, a floor head's `rotation`, which Bedrock
  keeps in its block entity, is what tells `minecraft:skull` from a wall head, so a build of
  `minecraft:skull[rotation=8]` agrees with the file's floor head and bare `minecraft:skull` does
  not.
- On Bedrock, a block with no canonical state, which an import writes by its id alone
  ([§12.3.1](#1231-what-an-import-writes)), is compared without the connection states the rules
  derive for that id ([Blockstate Model](/spec/blockstate/#connections)), since STRUCTURE spells
  none of them as the target's states. An andesite wall saved at 1.21.0 agrees with its import's own
  `minecraft:cobblestone_wall`, and with a lift that writes the wall's connections otherwise.

Over every pair, the diff counts the cells STRUCTURE holds a block at, the cells FILE builds a block
at, the cells both hold a block at, the cells where both hold the same id, which are *matched*, and
the matched cells whose states agree. A built cell is *residual* when the member that owns it once
the body is built is a `raw_block` or `raw_fill`, a `raw_repeat`'s copies included, whether or not
its line is marked `origin=imported`. From those counts:

- **block_iou.** The block IoU: matched cells over the cells either side holds a block at. A cell
  where the two hold different ids is in the union and not in the intersection. It is 1 when
  neither side holds a block.
- **state_accuracy.** Matched cells whose states agree over every matched cell, so a cell of two
  different ids counts against the block IoU and not here. It is 1 when no cell is matched.
- **residual_ratio.** Residual raw: residual cells over the cells FILE builds a block at. It is 0
  when FILE builds none.

A lift **converges** when all three meet their thresholds, each compared unrounded. Short of that,
the diff reports `E_DECOMPILE_DIFF` ([Lint §11.1](/spec/lint/#import)).

The metrics are defined on any two sets of bodies, and the library computes them for any caller,
such as an evaluation harness
([Evaluation Framework §13.2](/spec/evaluation/#132-reverse-conversion-auxiliary-metrics)). Between two
editions or two versions nothing is respelled: ids are compared as each side writes them, so a
block one version renamed, or one the other edition spells otherwise, is replaced, and a property
one side leaves out is read at the defaults of STRUCTURE's target. `cairn diff-blocks` does not
meet that case, since it builds FILE at STRUCTURE's stamp.

### 12.2.2 Regions and their causes

A cell that differs is *missing* when STRUCTURE holds a block there and the build none, *extra* when
the build holds one and STRUCTURE none, *replaced* when the two hold different ids, and *state* when
they hold one id whose states do not agree. Within a pair, the cells of one kind with the same ids,
STRUCTURE's and the build's, are one region when each stands within two cells of another on every
axis, so one cell of anything else between them does not split it.

A region reports its kind, its body (the build's name, else STRUCTURE's), the box from its lowest
corner to its highest, how many cells in it differ, its block (STRUCTURE's, or the build's for an
extra region), the build's block for a replaced region, and each property that differs, with both
values, for a state region. Regions are listed most cells first, then by pair, by kind in the order
above, by lowest corner (`y`, then `z`, then `x`) and by block.

Its cause is read from the members that own its cells once the build is laid, by the member that
owns the most of them, the one written first of those that own as many:

- **built_by.** An extra, replaced or state region names the member that built it.
- **cleared_by.** A missing region whose cells a member owns names that member, which left them
  air.
- **short_of.** A missing region no member owns names the member nearest it, within two cells, of
  those that build its block, the one written first of those as near: a wall a row short, a fill a
  column narrow.
- **walkway.** A walkway of the site laid the region's block.
- **no_member.** No member builds the block there, or none within two cells of a missing region.
- **unpaired.** The region's body has no body on the other side to pair with.

A member is named by its keyword, its `id=` when its line writes one, its address in the body it is
written in ([Components, Editing, and Multi-building
§9.2](/spec/components-editing-sites/#92-editing-model)), and its line. A member of a `def` is named
in the `def`, wherever a site places it.

### 12.2.3 The suggested patch

The patch is up to three `edit` lines ([§9.2](/spec/components-editing-sites/#92-editing-model))
that bring the build nearer STRUCTURE when appended to FILE. Each is found by building with it, not
by inference alone:

1. The regions are taken in the order they are listed. A region is tried with the member of FILE
   its cause names, unless an earlier region's cause named it. A missing or replaced region is
   also tried with the member nearest it, at any distance, of those that build its block, the one
   written first of those as near, unless its cause names that member or an earlier region was
   tried with that member as its nearest. A region tried with neither is passed over. So where a
   row of windows is one short, the region the walls build in the missing window's place names the
   walls as its cause, and is tried with the windows too.
2. The named member's candidates are tried first, then the nearest member's, as though the region
   were missing. A member's candidates are tried in this order: for a raw member's replaced or state
   region, its `mat=` set to the block most of the region's cells hold in STRUCTURE; for a state
   region, each state argument its keyword takes set to STRUCTURE's value; for a replaced region,
   its `mat_slot=` set to each other slot whose members build the region's block; each whole
   number its line writes, one more, one less, two more and two less, none below 0; `repeat=2` and
   `repeat=3` when its keyword takes `repeat=` and its line leaves it out; and its `from=` and `to=`
   grown to cover a missing region, or cut back from an extra one that spans the box on two axes
   and lies at one end of the third.
3. Each candidate is appended as a line of its own to FILE, after the lines already kept, and the
   text is built at the stamp with every pass `cairn compile` runs. A candidate that does not parse,
   raises an error, drops a scope or builds a structure the target's backend refuses is discarded,
   and the build of every other is compared with STRUCTURE.
4. The candidate that leaves the fewest cells differing is kept, when that is fewer than the lines
   kept so far leave; of two that leave as many, the earlier. The cells counted are those only one
   side holds a block at, those where the two hold different ids, and the matched cells whose states
   disagree.
5. The search stops once three lines are kept, 48 candidates have been built, or no cell differs.

A kept line is reported with the region it was found for, and that region's cause then reads as the
change: `` `walls[0]` `height=3` too small `` for one whole number, `` `walls[0]` without
`repeat=2` `` for a key its line leaves out, and `` `raw_fill[0]` `mat=minecraft:granite` where
`mat=minecraft:stone` builds it `` otherwise. The patch lists its lines in order, with the metrics
FILE reaches with all of them appended. When no candidate helps, there is no patch.

### 12.2.4 The report

STRUCTURE is read first, so one that cannot be read as its format refuses the run ahead of any
finding of FILE. FILE is then built, each structure it builds is checked by the target's backend as
`cairn compile` checks it before writing, and its findings print on stderr as `cairn compile` prints
them, `W_INTENT_DEGRADED` among them. An error, a `@requires` floor no target declaring the blocks
the build paints clears (`E_REQUIRES_CONFLICT`,
[Versioning and Editions](/spec/versioning-editions/#a-floor-is-weighed-against-the-registry)), a
scope the build drops ([Lint §11.1](/spec/lint/#lowering)), a floor the stamp falls short of or one
naming no release ([Versioning and Editions](/spec/versioning-editions/)), or a structure the
backend refuses refuses the comparison, in that order. The command takes no `--target`, so an
`E_VERSION_CAP` refusal on the stamp's floor offers as its fix lowering the floor to the stamp or
below, or saving STRUCTURE again at the oldest shipped target whose files read back stamped only
with targets the floors admit, when there is one: a Bedrock file is stamped with one of the targets
that save its block version ([§12.4](#124-import-stamping-and-pitfalls)), not always the one it was
saved at. That refusal, like an `E_REQUIRES_UNORDERABLE` one, ends with a note naming the stamp.
A finding another target would clear, such as the `E_UNKNOWN_ID` of a block a later version adds or
an `E_STATE_UNMAPPED`, offers saving STRUCTURE again too, where `cairn compile` offers a `--target`
or a floor: at the target nearest the stamp, one after it ahead of one before it, whose files read
back stamped only with targets that clear the finding and that FILE's floors admit. When there is
none, only the fix to the source is left.
When STRUCTURE holds block entity data or entities, a note on stderr says they are not compared, in
either format. A note there also gives each warning an import gives for Bedrock blocks its state map
has no canonical state for ([§12.4](#124-import-stamping-and-pitfalls)), since they are compared as
the import writes them, by their id alone. The blocks FILE builds that are compared so get a note
too, one for each of their ids and Bedrock ids and each reason, which names one of them with the
warning an import gives the Bedrock block it is saved as, and counts the others.

The text report prints on stdout:

- `STRUCTURE against FILE at EDITION VERSION, REASON`, the reason being the stamping rule of
  [§12.4](#124-import-stamping-and-pitfalls) that chose the version;
- each metric with its threshold, the block IoU and `state_accuracy` to three decimals rounded down
  and residual raw as a percentage to a tenth rounded up, so a printed value never reads as meeting
  a threshold its metric misses;
- when more than one pair is compared, each pair's metrics on a line of its own;
- `no cell differs`, or how many regions differ followed by the first ten, one per line, and how
  many more there are;
- the patch, after the metrics it reaches.

When the lift does not converge, stderr under `--format text` carries `error[E_DECOMPILE_DIFF]:`
with each metric that misses its threshold, a note giving the thresholds, and a note on what to do
next: append the patch, edit what the regions name, or, when every cell matches and only residual
raw falls short, name what the raw members build.

`--format json` writes one document to stdout ([Lint §11.2](/spec/lint/#112-machine-readable-payload)):

| Key | Value |
|---|---|
| `structure` | STRUCTURE's file name. |
| `target` | `edition` and `version`, the stamp FILE is built at. |
| `saved` | The version STRUCTURE was saved at, as an import's header names it. |
| `converged` | Whether the lift converges. |
| `code` | `"E_DECOMPILE_DIFF"`, present when it does not. |
| `block_iou`, `state_accuracy`, `residual_ratio` | The metrics, unrounded. |
| `thresholds` | The three thresholds, under the same keys. |
| `counts` | `structure_blocks`, `built_blocks`, `both_blocks`, `matched`, `states_matched` and `residual`, the cells the metrics are ratios of. |
| `bodies` | Each pair: `structure` and `source`, the name of each side's body, absent for a side with none; its metrics; its `counts`. |
| `regions` | Every region: `kind`, `body`, `from` and `to` as `[x, y, z]`, `cells`, `mat`; `built` for a replaced region; `states` for a state region, each `key` with its `structure` and `built` values, `null` for a side that writes none; `cause`, its `kind` and, for the three that name one, its `member` (`keyword`, `id` when written, `address`, `line`); and `patch`, the kept line found for it. |
| `patch` | Present when lines are kept: `edits` in order, the metrics reached, and their `counts`. |

Where FILE does not build at the stamp, the document is `{"diagnostics": [ ... ]}` with the
findings, as `cairn lower` writes it. A refusal at the run level (a conflicting floor, a dropped
scope, a floor the stamp falls short of, or a structure the backend refuses) and a STRUCTURE that
cannot be read as its format write `{"diagnostics": []}` and say the rest on stderr. Stderr carries
no `E_DECOMPILE_DIFF` under `--format json`: the report's `code` is where it reads.

The exit code is 0 when the lift converges; 1 when it does not, when FILE does not parse, raises an
error, has a floor no target clears (`E_REQUIRES_CONFLICT`), drops a scope, needs a later target
than the stamp or builds a structure the backend refuses, or when STRUCTURE cannot be read as its
format or was saved past every shipped target; and 2 when either file cannot be located or
STRUCTURE's extension names no format the command reads.

### 12.2.5 The report in an editor

The language server gives the same answer for a document the editor has open, as the
`workspace/executeCommand` command `cairn.diffBlocks`. Its one argument is an object: `uri`, the
open document, and `structure`, the `file:` URI of the structure file. The result is the document
`cairn diff-blocks --format json` prints for the two ([§12.2.4](#1224-the-report)): the report, or
the `{"diagnostics": [ ... ]}` document where the source does not build at the stamp. Two inputs
differ from a command-line run:

- The source is the text the editor holds, saved or not, so a lift is compared as it is edited, and
  `uri` need not name a file.
- The structure file is read from disk, as `cairn diff-blocks` reads STRUCTURE.

What `cairn diff-blocks` writes on stderr is not sent: the findings it carries on past, the notes on
what it leaves out of the comparison, renames or compares by id alone, and `E_DECOMPILE_DIFF`, which
the document carries as `code`. An argument the command cannot read, a document the editor does not
have open, a `structure` that names no local file, or a file the command cannot read as a structure
file is answered with an `InvalidParams` error that says which. A run refused at the run level has
no finding to put in the document, and no exit code to say it was refused, so it is answered with a
`RequestFailed` error carrying the lines `cairn diff-blocks` writes on stderr about the refusal, a
floor's ending with the note naming the stamp.

## 12.3 Three tiers of transliteration

Naming is the boundary between transliteration and lift.

| Tier | What it is | Ceiling |
|---|---|---|
| **L0, raw cells** | One voxel per line. Too large for LLM context, so it is an intermediate only. | — |
| **L1, spatially compressed** | Fill aggregation, AABB palette compression, `resolved_state` inverted to the fewest states that build it again (`minecraft:oak_stairs[facing=east,half=top]`, a pane's sides left to the connection rules), a period folded into `raw_repeat`. **No naming.** | The compiler's ceiling. |
| **L2, semantically lifted** | fill → `wall`, repeat → `def` / `use`, concrete block → `mat_slot` + `theme`. | The LLM's ceiling. |

```
# L1: no naming, deterministic
raw_repeat count=5 step=3,0,0
  raw_fill mat=minecraft:glass_pane from=0,2,0 to=1,3,0 origin=imported
# L2: the LLM names it and gives it meaning
window id=front_windows side=front mat_slot=glass repeat=5 ...
```

### 12.3.1 What an import writes

`cairn import --mode raw` writes L1, and one file always imports to one source:

- **Bodies.** Each structure the file holds is a body: the one structure of a `.nbt`, `.schem` or
  `.mcstructure`, and each region of a `.litematic`, in the file's order. A body is named after the
  file's stem, or the region's name, as an identifier: lower case, each run of characters other than
  ASCII letters and digits one `_`, none at either end. A name left empty is `structure`, one that
  would start with a digit takes a `structure_` prefix, one that is a top-level keyword or a name
  Windows reserves a `_structure` suffix, and a name an earlier body took ends in `_2`, then `_3`. A
  name is cut at its end before such a number is added, with no `_` left at the cut, so that it and
  the names of its chunks take at most the 239 bytes in UTF-8 an artifact's name may ([Lint
  §11.1](/spec/lint/#sites-and-placements), `E_OUTPUT_NAME_TOO_LONG`). A body that holds no block
  other than `minecraft:air` and `minecraft:structure_void` is not written, since a scope that
  lowers to those alone does not build (`E_PARTIAL_BUILD`, [Lint §11.1](/spec/lint/#lowering)). It
  is reported lost ([§12.4](#124-import-stamping-and-pitfalls)), and a file whose every body is such
  a body is refused ([§12.2](#122-reverse-direction-the-compiler-transliterates-an-llm-lifts)). Such
  a body still takes its name, so the name of a body written does not depend on what another holds.
- **Header.** The source opens with three comment lines: the file and the version it was saved at,
  the target it is stamped with and why ([§12.4](#124-import-stamping-and-pitfalls)), and that what
  follows is blocks and their regularity rather than intent. `@cairn`,
  `@requires <edition> version>=<target>` and `@intended_targets ["<target>"]` follow, so the source
  builds at its stamp and is refused below it. A comment above a body keeps what the file says of
  where it stood: a region's name and minimum corner in the schematic, a `.schem`'s `Offset`, and a
  `.mcstructure`'s `structure_world_origin`, the last two only when they are not `0,0,0`.
- **Boxes.** A body's blocks are cut into boxes of one block each, a `raw_block` for a box of one
  cell and a `raw_fill` for any other. The cells are visited `x` fastest, then `z`, then `y`, and at
  each one no box has taken, a box grows along `x`, then `z`, then `y`, as far as every cell it
  would take holds its block. Air is not written, except for one `raw_block mat=minecraft:air` at
  the first cell of the top row when no box reaches that row, so the struct is as tall as the file.
- **Repeats.** Boxes of one block and one size whose corners stand a fixed step apart fold into a
  `raw_repeat`, which writes the box once ([Materials and Themes
  §7.4](/spec/materials-themes/#74-raw-blocks)). Each box not yet folded is tried, in the order of
  the cut, as the first copy of a run whose second is one of the next 32 boxes of its kind, and the
  longest run is folded. A step is never negative, so a run is found from its lowest copy. The boxes
  of every run of one count and step are written under one `raw_repeat`.
- **States.** A block is written with the states that build it again and no others. On Java that is
  every state the file stores, as the target spells it ([§12.4](#124-import-stamping-and-pitfalls)),
  but the connection states the connection rules derive back from the blocks beside it ([Blockstate
  Model §6.1](/spec/blockstate/#connections)), which `origin=imported` asks them to. A connection
  state the file leaves out, as one of a raw block's is, is at the block's default state, as the
  game loads it, and is written at that value where the rules would derive another. On Bedrock a
  block is first read back as the canonical state its state map writes as it
  ([§12.4](#124-import-stamping-and-pitfalls)), and a state at the default the target builds, or one
  the target builds the same at any value, is left out as well, unless the line that leaves it out
  builds another block or none. One Bedrock block can be the form of several Java blocks, and such a
  state picks which: a redstone wall torch facing north is `minecraft:redstone_torch[facing=north]`,
  since bare `minecraft:redstone_torch` builds a standing torch. A line keeps the fewest such states
  that build its block again, the first in the block's order among as few. Of a block with more than
  twelve states it would leave out, only the first 4096 sets in that order are tried, and past them
  a line keeps every one. A cell whose connection states the rules would derive otherwise is written
  with every one of them, and the check is run again until every cell agrees. A Bedrock block with
  no canonical state is written by its id alone, and `W_SEMANTIC_LOSS` says why
  ([§12.4](#124-import-stamping-and-pitfalls)). The check compares its cell without the connection
  states the rules derive for that line, since the line writes none of the file's states. An id the
  target does not declare, or whose form alone the state map refuses, leaves a line the target does
  not build, so the import is refused with the error compile raises, which says why
  ([§12.2](#122-reverse-direction-the-compiler-transliterates-an-llm-lifts)). Any other such line
  builds its block's default states, with any connection states as the rules derive them. The block
  has no canonical state because no state of a Java block mapped onto its id is written as it, nor,
  with none mapped, is its id alone; because the state written as it is of a Java block mapped onto
  its id that the target does not declare, and that state spelled with the block's own id is not
  written as it; because it stores a state as a tag other than a byte, an int or a string, which no
  state map reads; or because the values a Java block mapped onto its id reads its states from take
  more than 65536 combinations, past which its states are not searched.
- **Chunks.** A body wider or deeper than 48 blocks is a `site` of `def`s rather than a `struct`:
  columns of at most 48 by 48 at the body's full height, named `<body>_x<i>_z<j>` by their place
  along `x` and `z`. A chunk that holds no block other than `minecraft:air` and
  `minecraft:structure_void` is not written, as such a body is not, and is reported lost
  ([§12.4](#124-import-stamping-and-pitfalls)). Each chunk written in the westmost column of those
  written reaches west over the chunks left out before it to the body's west face, and each in the
  northmost row of them north to its north face, so the `site`'s lowest corner is the file's, from
  which a diff lays it ([§12.2.1](#1221-diffing-a-lift)); a chunk left out that one reaches over is
  not reported lost. The `site` places each chunk written where it stood beside the rest, under a
  `theme imported` that binds nothing, since a `place` names a theme and no raw member reads one:
  `east_of=` the nearest chunk written west of it in its row of chunks, else `north_of=` the nearest
  written south of it in its column, with the `gap=` of the cells between, `0` where the two touch,
  and the one with neither at `at=origin`. When more than one chunk has neither, no `site` stands
  every chunk where it stood, and the import is refused, naming the chunk at `at=origin`, each chunk
  no `place` row places, and the chunks left out
  ([§12.2](#122-reverse-direction-the-compiler-transliterates-an-llm-lifts)). Each chunk can be
  lifted alone ([§12.4](#124-import-stamping-and-pitfalls)).

## 12.4 Import stamping and pitfalls

On import, the `(edition, version)` pair and provenance are stamped onto the source the import
writes (`.nbt`, `.litematic` and `.schem` → java, `.mcstructure` → bedrock). This is what makes an
import reproducible ([Versioning and Editions](/spec/versioning-editions/)). The version is a target
the build ships, chosen by what the file says it was saved at:

| Format | Saved at |
|---|---|
| `.nbt` | `DataVersion` |
| `.litematic` | `MinecraftDataVersion` |
| `.schem` | `DataVersion` |
| `.mcstructure` | the newest `version` a block of its palette carries, the block-state version, which several releases share |

- A file saved at a shipped target's `DataVersion`, or at its block version, is stamped with that
  target. Of several that share a block version, those that declare every block the file places
  are considered, since a release that does not declare a block cannot have saved it, or, when
  none does, those that declare the most. Of these, it is the oldest whose state map has a
  canonical state for every block of the file, or, when none has, the oldest that has one for the
  most of them.
- A file saved between two shipped targets is stamped with the nearest after it. The game loads a
  file an older release saved, renaming what it has renamed since, and the import does the same, so
  the later target reads the file as the game would.
- A file saved before every shipped target is stamped with the earliest, on the same terms.
- A file saved after every shipped target is refused, exit 1, since no target this build ships can
  check its blocks; the refusal names the newest.
- A `.mcstructure` whose palette carries no version is stamped with the edition's `latest`.

A file counts as saved at its target, whose game then renames nothing in it, when its `DataVersion`
is that target's. A `.mcstructure` does when every entry of its palette carries the target's block
version and the target is the release that version is numbered after, as 1.21.60 is for
`1.21.60.33`. One stamped with a later target that shares the block version may come from any release
between the two, and the game renames an entry that carries an older version.

A Java file saved at 1.13 or later is read as the game reads it: a block whose spelling a release
after the file's changed, up to the target's, is written with the new one: its id, its states or
both. A file saved at 1.20.2 and stamped 1.20.4 stores `minecraft:grass`, which 1.20.3 renamed, and
the import writes `minecraft:short_grass`; one saved at 1.15.2 stores a wall's `north=true`, which
1.16 gives as `north=low`. The registry pack's `renames` hold each change with the `DataVersion` the
game makes it at ([Versioning and Editions
§10.3](/spec/versioning-editions/#103-backend--data-tables)). `cairn import` and `cairn diff-blocks`
print one note for each, with how many cells it covers:

```
note: 57 cells of `minecraft:grass` are written `minecraft:short_grass`, as java 1.20.3 renamed it
note: 4 cells of `minecraft:cobblestone_wall` are written with the states java 1.16 gives it
```

A block no row covers keeps the id and states the file stores, and is refused where the target does
not declare them ([§12.2](#122-reverse-direction-the-compiler-transliterates-an-llm-lifts)): a block
of a `.mcstructure`, a block of a file saved before 1.13, whose ids can name another block since,
and a state only a snapshot saved. Opening the file in the target's release and saving it there
renames those.

The header names the saved version as the file has it, `DataVersion 3955 (1.21.1)` with its release
when the build knows it, or a Bedrock block version as its four bytes, `block version 1.21.60.33`,
and names which of these rules chose the stamp.

**Never present import as "recovering author intent."** That is the biggest pitfall. Only voxels and
some regularity can be recovered, and the CLI says so: every import warns with `W_SEMANTIC_LOSS`,
first that it recovers blocks rather than intent, then once for each kind of thing the file holds
that the source does not carry, by the body it is in:

- block entity data, such as a chest's contents, a sign's text or a command block's command, which
  an import does not write, with how many block entities of each id;
- entities, with how many of each id, since an import writes blocks only
  ([Entities](/spec/entities/));
- structure voids, the cells a `.nbt`'s `blocks` lists nothing at and the `-1` of a `.mcstructure`'s
  first layer, which a placement leaves as the world has them, and which the import writes as air,
  which a placement clears;
- the palettes of a `.nbt` past its first, of which a placement picks one at random;
- a body that holds no block other than `minecraft:air` and `minecraft:structure_void`, such as a
  Litematica region drawn over empty space, which is not written, reported in place of its structure
  voids and the water over them ([§12.3.1](#1231-what-an-import-writes));
- the chunks of a body that hold no block other than `minecraft:air` and `minecraft:structure_void`,
  which are not written, reported in one line naming each after the body's other losses, in place of
  their structure voids and the water over them ([§12.3.1](#1231-what-an-import-writes));
- on Bedrock, a block with no canonical state, written by its id alone and built with its block's
  default states and any connection states the rules derive, and why it has none, one warning for
  the states of an id that share the reason, naming one of them and counting the others
  ([§12.3.1](#1231-what-an-import-writes)); water at a block that cannot hold it as `waterlogged`,
  which is not written; water over a structure void, which the import writes as air; a block that
  always stands in water where the file's second layer holds none; a second-layer block other than
  water, which no raw member writes; and what `block_position_data` holds other than block entity
  data, such as a tick queue, by its key and with how many cells hold it, which is not written.

Other rules:

- A line an import writes carries `origin=imported` ([Materials and Themes
  §7.4](/spec/materials-themes/#74-raw-blocks)), which keeps it apart from first-class design DSL:
  it takes the connection states it leaves out from the blocks beside it, as no hand-written raw
  member does. A lift keeps the mark on what it leaves raw, so the residue stays
  explicit.
- Litematica's regions are kept as provenance rather than flattened. Each that holds a block other
  than `minecraft:air` and `minecraft:structure_void` is a struct of its own, named after the
  region, with its name and its minimum corner in the schematic in a comment above it. A region does
  not read back as a `site` placement: a `place` row sets a body beside another, not at a corner a
  schematic gives it ([Components, Editing, and Multi-building
  §9.3.2](/spec/components-editing-sites/#932-origin-selectors)), and two regions may overlap.
  `cairn diff-blocks` lays them at those corners to compare them with a lift that builds one body
  ([§12.2.1](#1221-diffing-a-lift)).
- For entity-bearing schematics, do not mark success on block IoU alone. Keep a separate entity
  metric and extract only first-class entities ([Entities](/spec/entities/)).
- Huge schematics, wider or deeper than 48 blocks or whole villages, do not fit in an LLM's context
  if lifted at once. They need chunk split → per-chunk L1 → per-part lift → join with `site`, run
  over a streaming parse. The import does the first two: such a body is written as a `site` of
  chunks ([§12.3.1](#1231-what-an-import-writes)), and each reader streams its file, holding the
  grid rather than the NBT that encodes it. A structure or a region holds at most 16,777,216 voxels,
  256 along each side of a cube, and the regions of one `.litematic` hold at most 67,108,864
  together, four times as many. A larger one is refused before its voxels are decoded, and so is the
  region that takes a file's past their limit, by its path. Of the NBT a reader does hold whole, its entities, its
  block entities' data, its palettes and its metadata, it holds at most 64 MiB of one file, counting
  each tag at an estimate of the memory it takes, and refuses a file past that by the path of the
  field that passes it. The names in a `.litematic`'s `Regions`, which its reader keeps to refuse
  one stored twice, count toward it too. A `.nbt`, `.mcstructure` or `.litematic` palette longer
  than a block array holds is refused at the length its list declares, before an entry of it is
  read. So a small file that unpacks to more than 64 MiB of such NBT is refused with exit 1 by
  `cairn import` and `cairn diff-blocks`, and by `cairn-lsp`, which reads the file in its own
  process, instead of running out of memory.
- Legacy numeric-ID `.schematic` files from before 1.13 flattening are not supported in v1 ([Purpose
  and Scope](/spec/overview/)): `cairn import` refuses one as an extension it does not read.

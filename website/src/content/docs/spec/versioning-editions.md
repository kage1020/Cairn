---
title: "10. Versioning and Edition Strategy"
description: "How one source builds for Java and Bedrock and for each Minecraft version: registry packs, `@requires`, edition guards and the lockfile."
---

## 10.1 The target is a compile-time parameter

The target is the pair `(edition, version)`, and neither is written in the source. Only the backend
knows them ([Compilation Model](/spec/compilation/)).

**Version strings are opaque labels.** A Minecraft version may be the legacy semver-ish `1.21.4` or,
from the latest release onward, date-based. Cairn does not compare version strings; it orders by
**DataVersion**, the monotonically increasing integer Mojang assigns. That keeps `since`/`until`,
Vmin/Vmax, `@requires`, and `semantic_sensitivity` boundaries working across the semver → date-based
transition.

The backend holds a "version string ↔ DataVersion" table that orders the labels. `--target` takes a
label, not the integer the table keys it by, and every spelling of one version names the same row.
Bedrock has no DataVersion, so its table keys each release by the release's own numbers, packed into
one monotonic integer. The block-state version a Bedrock structure carries is not that key, since
releases can share one, as `1.21.60` and `1.26.60` do. Two labels are the same version when they
differ only in ways that carry no information: a missing trailing component is zero, a leading zero
in a numeric component is padding rather than a digit, and inside a pre-release tag neither the `.`
or `-` between its runs nor the point where its letters meet its digits marks anything. So `1.21`,
`1.21.0` and `1.021` are one version (`1.21.0` is Java's `1.21`, and `1.21` is Bedrock's `1.21.0`),
and so are `1.21.4-rc1`, `1.21.4-rc-1` and `1.21.4-rc.1`, since Mojang has spelled a tag both ways.
`@requires` and `@intended_targets` read a label by the same rule, and so does a compile comparing
its target with the one the lock it replaces records. The build and its lockfile name the version as
the table spells it.

## 10.2 Language contract: recompile, don't transcode

> The spec does **not** guarantee NBT portability across version or edition. The only guarantee is
> "the result of compiling the same source to a given target".

The source is the blueprint; the `.nbt` is a target-pinned build output, the equivalent of a binary.
To use a build on a new version or another edition, recompile the source.

DataFixerUpper is forward-only, lossy, and incomplete, and loss is common in items, signs,
paintings, and block entities. It is a rescue tool, kept out of the language semantics.

Some residue is unsolvable and is stated rather than hidden:

- Meaning changes across versions (the cauldron split, item `tag` → `components`).
- Game behaviour not in data tables (fluids, gravity, attachment, redstone).
- Visual consistency (colour-temperature drift).
- Physics rule changes (1.21 wind charges breaking old traps).

Geometrically correct NBT is emitted; the gameplay experience is not guaranteed. Where the
constraint catalog knows the game will drop a block, let it fall or let water run out, a pinned
build warns ([Lint](/spec/lint/#constraint-checks)), and where it knows a member's meaning changes at
a version, `cairn info` and the lock name the member ([§10.5](#the-semantic-sensitive-row)). Neither
is a guarantee: the catalog lists what it knows.

## 10.3 Backend = data tables

Two sources feed the backend, and they are kept apart.

**Machine-extracted** from the game's `--reports` / registry dumps. This is the truth about syntax
and domains: block and entity IDs, blockstate properties with their domains and defaults, item and
component schemas, DataVersion, tags. Taking the game itself as the source of truth, rather than
anyone's memory, closes the knowledge gap about new versions at its root. Of that list the built-in
packs carry each version's block IDs, each block's state properties with their domains, on Java each
block's default state, and the version table. The block tables are extracted: Java's from the server
jar's `--reports`, Bedrock's from the release's block palette, every block state the game accepts.
Each `pack.json` names the file every table was extracted from and that file's hash, and rerunning
the extraction against them is a check.

**Hand-written constraint catalog** for what the data does not carry: attachment (a lever cannot
hang on a glass pane), gravity and support (gravel, hanging lanterns), fluid behaviour, entity AABB,
redstone, and the versions at which a block's meaning changes. Defined once, and every user
benefits. The built-in catalog ships beside the packs, one file for both editions in canonical IDs.
Its rules hold at every version that declares their blocks, and read each version's faces from the
pack; a meaning that changes at a version is tagged with that version. Its tables, and the checks
that read them, are [Lint §11.4](/spec/lint/#114-constraint-catalog)'s. A lock records the sha256 of
its text ([§10.6](#106-provenance-and-lock)).

```json
"support": [
  {"ids": ["lantern"], "when": {"hanging": "false"}, "defaults": {"hanging": "false"},
   "on": "below", "needs": "center"},
  {"ids": ["lantern"], "when": {"hanging": "true"}, "defaults": {"hanging": "false"},
   "on": "above", "needs": "center"}
]
```

### Folding the `(edition, version)` matrix

The canonical token is the primary key. An abstract token maps to a block ID through the
edition's `materials`, a canonical token names its own, and the canonical states, which are Java's,
map to the edition's own through a state map. Java is the base, so its states need no map. The
hand-written semantic catalog records only the points that differ.

Each edition has a registry pack of its own, whose `pack.json` names its `edition`, and versions
fold with `inherits + diffs` inside one pack only. The two packs do not fold onto each other,
because they answer different questions: Java's tables are the canonical vocabulary itself, and
Bedrock's state maps translate *from* it. A Bedrock version's map reads the states of the Java
release its source maps from, which need not be any version of the Java pack, so a Bedrock table
cannot be written as a diff over a Java one. Inside one pack the `blocks` component holds one
version's blocks, each with the values every state property takes. Each later version inherits the
one listed before it and names it, with the blocks it adds, the blocks whose states it changes, and
the IDs it removes (Java `1.20.4` → `1.21` → `1.21.4` → `26.3` → `26.4.1`, Bedrock `1.21.0` →
`1.21.40` → `1.21.60` → `1.26.60` → `1.26.70`):

```json
{ "mc_version": "26.3", "inherits": "1.21.4",
  "added": { "iron_chain": { "axis": ["x", "y", "z"], "waterlogged": ["true", "false"] } },
  "removed": ["chain"] }
```

The first and last carried version that declares an ID follow from that chain rather than being
written beside it: `pale_oak_planks` is Java's from 1.21.4 on, and `chain` Java's until 1.21.4. A
version between the two may still lack the ID, when one diff removes it and a later one adds it
back. Java values are strings, as the game's reports give them; Bedrock's are booleans, integers and
strings, as its block palette types them. A `materials` entry maps a token to one block ID, which
a pinned version reads as it reads a canonical token's ([Materials and Themes
§7.3](/spec/materials-themes/#73-mappings-across-version-and-edition)), so a rename or a block the
version writes under another ID needs no row. Its `overrides` name the versions that build another
block instead, such as a version that lacks the entry's block. The built-in packs carry none; a
pack could write:

```json
{ "token": "wood.pale", "block": "pale_oak_planks",
  "overrides": [{ "mc_version": "1.20.4", "block": "birch_planks" },
                { "mc_version": "1.21", "block": "birch_planks" }] }
```

An entry whose block the edition spells for several Java blocks also names, as `canonical`, the
Java block the token stands for. Bedrock's one `bed` is every dyed bed, and its writer saves the
colour of the bed `canonical` names in the bed's block entity ([Entities
§8.1](/spec/entities/#81-two-tiers)). The loader refuses a `canonical` that a version's state map
does not map onto the entry's block, and any `canonical` in a Java pack, whose blocks are the
canonical ones:

```json
{ "token": "bed.blue", "block": "bed", "canonical": "blue_bed" }
```

Both packs carry a `meanings` component, written by hand: each canonical token whose block split
into several, its meaning token, a property the block does not have whose value picks one of them,
and the block each value names ([Materials and Themes
§7.3](/spec/materials-themes/#73-mappings-across-version-and-edition)):

```json
{ "token": "cauldron", "meaning": "fluid",
  "blocks": { "water": "water_cauldron", "lava": "lava_cauldron",
              "powder_snow": "powder_snow_cauldron" } }
```

The loader refuses a component with no rows, a row that names no block, an empty meaning token or
value, a token two rows name, a token or block no version of `blocks` declares and no version's
state map writes, and a meaning token its block takes as a state at some version, which the row
would hide. A pack without `blocks` tables has nothing to check a row's token and blocks against, so
it checks only the rest.

The Bedrock pack carries its state maps as two more components. `states` is generated from
GeyserMC's mappings, one pinned per version, and checked against that version's block palette when
the pack is extracted and again when it is loaded. The Java states of one block that become one
Bedrock block form a **family**, and each Bedrock state a family writes is a constant or a lookup
over the fewest Java properties that decide it. `ids` names the pairs a row maps, as the Bedrock ID,
then `=` and the Java ID when the two are spelled apart (`oak_double_slab=oak_slab`):

```json
{ "mc_versions": ["1.26.60", "1.26.70"], "ids": ["acacia_stairs", "andesite_stairs", "..."],
  "java": { "facing": ["north", "south", "west", "east"], "half": ["top", "bottom"],
            "shape": ["straight", "inner_left", "inner_right", "outer_left", "outer_right"],
            "waterlogged": ["true", "false"] },
  "defaults": { "facing": "north", "half": "bottom", "shape": "straight", "waterlogged": "false" },
  "states": {
    "minecraft:corner": { "reads": ["shape"],
                          "map": { "inner_left": "inner_left", "...": "...", "straight": "none" } },
    "upside_down_bit": { "reads": ["half"], "map": { "bottom": false, "top": true } },
    "weirdo_direction": { "reads": ["facing"],
                          "map": { "east": 0, "north": 3, "south": 2, "west": 1 } } },
  "dropped": [] }
```

A palette entry is read by its ID. An ID a row pairs with itself names its own Java block, and the
entry reads as that block's family. Any other ID is a Bedrock spelling, and the entry reads as the
family, among the Java blocks spelled that way, that takes its states. An ID that is both reads as
its own Java block unless the entry carries a state that block does not take: Bedrock spells Java's
`redstone_wall_torch` as `redstone_torch` too, so there `redstone_torch[facing=north,lit=true]` is
the wall torch and `redstone_torch[lit=true]` the standing one. The states such an ID takes are
those of every block it reads as, though the map need not write every combination of them under it.
Bedrock writes the unlit wall torch as `unlit_redstone_torch`, so
`redstone_torch[facing=north,lit=false]` has no form there: it is `E_STATE_UNMAPPED`, whose reason
names `unlit_redstone_torch`. A Java ID that is no Bedrock spelling at the version, such as
`oak_sign`, reads as its own Java block's family too: that is how a canonical token Bedrock writes
as a block of its own reaches the palette ([Materials and Themes
§7.3](/spec/materials-themes/#73-mappings-across-version-and-edition)). A Java ID that spells only
other Java blocks there, as `stone_stairs` spells `cobblestone_stairs`, never reads as its own,
whose token reaches the palette under the Bedrock ID it is written as, `normal_stone_stairs`. The
loader refuses a map that gives such a block no one Bedrock ID of its own.

Read as a block, an entry is the canonical state of each block it reads as: its states, with each
state it leaves out at that block's Java default where the block's family holds it, else at the one
value the family holds, so `oak_double_slab` is `oak_slab[type=double]` and `oak_slab` with no
`type` a bottom slab. A state the family holds at several values, none of them its default, is read
at each, so Bedrock's `flowing_water` is `water` at every `level` from 1 to 15. The connection rules
([Blockstate Model §6.1](/spec/blockstate/#connections)), the [constraint
checks](/spec/lint/#constraint-checks) and the conductor table below answer for an entry only what
they answer alike for every canonical state it reads as.

The same stairs at 1.21.60 have no `minecraft:corner`, so that row lists `shape` under `dropped`: a
property the family holds at more than one value that no Bedrock state reads. `waterlogged` never
drops, because the `.mcstructure` carries it as the water layer. A family writes every state its
Bedrock block's palette declares, and a Bedrock state that is no function of the Java states fails
the extraction. A version's `refused` list names the pairs whose GeyserMC states its palette does
not declare, so the pack carries no form for them there, not even the bare block. `in_water` names
the Bedrock blocks GeyserMC always places in water (`kelp`, `seagrass`, `bubble_column` and their
kin), whose Java blocks have no `waterlogged`.

What dropping a property costs is not in GeyserMC's mappings, so `sensitivity` is written by hand,
one row per property and the blocks it covers, or every other block that drops it. A `missing_state`
loses a value other than the Java default (a stair's `shape` up to 1.21.60), and a `derived` one
loses nothing the lowering derived, because Bedrock works it out itself (a fence's connections), but
loses at any value one a member's material or line wrote ([Blockstate Model
§6.1](/spec/blockstate/#connections)). A `block_entity` one loses nothing, because Bedrock keeps it
in the block's block entity, which the writer fills from it: a chest's `type`, as the pairing of its
two halves, and a note block's `note` ([Entities §8.1](/spec/entities/#81-two-tiers)). A
`block_entity` row the writer has no block entity for is a defect in the pack, and the writer
refuses each entry whose value it would have to keep there. A row's `reason` is the sentence
`W_INTENT_DEGRADED` prints where the property is lost ([§10.7](#107-java--bedrock-portability)).
The loader refuses a dropped property no row classifies, and the extractor a row nothing drops.

Both packs carry a `connections` component: what each block is to the rules that join panes, fences,
walls, chests and redstone dust to their neighbours ([Blockstate Model
§6.1](/spec/blockstate/#connections)). It is read off the Java release each version's states follow,
the version itself on Java and the release its state map follows on Bedrock, so `ids` names
canonical blocks in both. The release's block tags say which blocks are walls, fences and fence
gates, which fences are wooden, and which raise a wall's post, the tags of the feature packs its jar
ships included. A pane is a block with a pane's states that is no fence, a chest is a block whose
`type` is `single`, `left` or `right`, dust is the one block the game names `redstone_wire`, and the
blocks never joined by a face are the ones the game names in code. Which faces dust beside a block
joins is the game's code too: a repeater's two along its facing, an observer's back when that is a
side, and every side of a block that gives off a signal from any side, the `buttons` and
`pressure_plates` tags' and the rest by name. Which faces of each state are sturdy, and which parts
of a wall below it covers, no file of the game says: the extraction boots the release's server jar
and asks every block state, through the methods the game's own rules ask, and `extracted` names the
jar and, for a release that obfuscates its names, the mappings Mojang publishes for it. Each is a
lookup over the fewest properties that decide it where it varies:

```json
{ "mc_versions": ["1.20.4", "1.21", "1.21.4", "26.3", "26.4.1"], "ids": ["acacia_slab", "..."],
  "defaults": { "type": "bottom" },
  "sturdy": { "reads": ["type"],
              "map": { "bottom": ["down"], "double": ["down", "up", "north", "south", "west", "east"],
                       "top": ["up"] } },
  "covers": { "reads": ["type"],
              "map": { "bottom": ["post", "north", "east", "south", "west"],
                       "double": ["post", "north", "east", "south", "west"], "top": [] } } }
```

A row's `kind` is `pane`, `wall`, `fence`, `wooden_fence`, `fence_gate`, `chest` or `redstone_dust`,
`never_joined_by_face` marks a block a pane, fence or wall never joins by a face, `raises_post` one
in the `wall_post_override` tag, and `defaults` gives the default of each state the rules read,
which a state that leaves it out takes, a fence gate's `facing` and `open` and a chest's `facing`
among them. A block `never_joined_by_face` marks fills its cell, leaves included, though none of
their faces is sturdy. `covers` names `post` and the sides' directions, and a row with a `kind` has
none, since the rules read a connecting block by its connection states. `dust` names the sideways
faces dust beside the block joins, as a list or a lookup like `sturdy`'s, a repeater's reading its
`facing`; a row without it is joined by no dust. A block no row names is nothing to the rules. Every
target postdates 1.16, where wall connections turned from booleans into `none` / `low` / `tall`
([§10.5](#105-which-version-is-it-for-has-three-answers)), so a wall's sides are derived as those
three values at every target.

The loader refuses a component with no rows, a row that names no block or no version, a lookup that
reads no property or maps no value, a default no rule reads, a fence gate whose default `facing` is
no sideways face or whose `open` is no boolean, a chest whose default `facing` is no sideways face,
and a `dust` face that is no sideways face, since dust lies on the block under it. On Java it also
refuses a row naming a block, or a value of a state, that the version's block table does not give.

Both packs carry a `conductors` component: the states of each block that conduct redstone power,
which decide where a circuit meets a component over the floor ([Redstone
§14.5](/spec/redstone/#145-place-and-route)), what passes power on to the cell above a piston
([Redstone §14.6](/spec/redstone/#146-edition-differences)) and what cuts a redstone dust's diagonal
([Blockstate Model §6.1](/spec/blockstate/#connections)). Java's is extracted from the game: the
extraction boots each version's server jar and asks every block state whether it conducts, through
the method the game's own redstone asks, and `extracted` names the jar and, for a release that
obfuscates its names, the mappings Mojang publishes for it. Neither Bedrock's block palette nor
GeyserMC's mappings record conduction, so Bedrock's is written by hand. Its table at each version
holds the blocks that conduct in the Java release its state map follows, of those the map names,
less each block that a Bedrock source shows passes no power, plus each block that a source shows
Bedrock alone makes conduct, and marks the rest of those Java conductors unsettled, since no source
settles their Bedrock conduction. So a Bedrock honey block, bell and big dripleaf conduct; a sea
lantern and a beacon conduct at 1.21.0 only, since 1.21.30 made both stop, and mangrove roots only
from 1.21.40; and mud, a spawner and a command block are unsettled. `ids` names canonical blocks in
both, and a block that conducts in some of its states only is a lookup over the fewest properties
that decide it:

```json
{ "mc_versions": ["1.20.4", "1.21", "1.21.4", "26.3", "26.4.1"], "ids": ["acacia_slab", "..."],
  "defaults": { "type": "bottom" },
  "conducts": { "reads": ["type"], "map": { "bottom": false, "double": true, "top": false } } }
```

A row without `conducts` conducts in every state, and a block no row names conducts in none. A row
with `"unsettled": true` names blocks whose conduction no source settles: the table says neither
that they conduct nor that they do not, as it says nothing of a Bedrock block no canonical block is
written as, or of a state the version's tables do not give the block. A Bedrock id is read as the
canonical states its entry reads as, above, so `oak_double_slab` is `oak_slab[type=double]`.

The loader refuses a component with no rows, a row that names no block or no version, a block two
rows name at one version, a lookup that reads no property, maps no value or maps no state to
`true`, a lookup key that does not give one value for each property the lookup reads, a default the
lookup does not read and a read it gives no default, an unsettled row that gives a lookup or a
default, and a table that misses a targetable version or names one the version table lacks. It also
refuses a row naming a block, or a value of a state, that the tables it is checked against do not
give at the version, the block table on Java and the state map on Bedrock, and a lookup that maps
no key for a state those tables give the block, so a value the map leaves out is one the block does
not take.

The Java pack carries a `defaults` component too: each block's default state at each version, the
value of each of its properties at which the game places a palette entry that leaves the property
out. It is extracted from the same `--reports` as the block table, which marks one state of each
block as its default. `cairn diff-blocks` reads a property a lift leaves out at it ([Ecosystem
Interop §12.2.1](/spec/ecosystem-interop/#1221-diffing-a-lift)), and lowering writes
`waterlogged=false` on a dry block it gives `waterlogged=true` ([Blockstate Model
§6.3](/spec/blockstate/#63-waterlogged)) and `persistent=true` on leaves it lets decay ([Blockstate
Model §6.5](/spec/blockstate/#65-leaves-that-stay)). Blocks that share a default state at the same
versions share a row, and a block that takes no property has none:

```json
{ "mc_versions": ["1.20.4", "1.21", "1.21.4", "26.3", "26.4.1"], "ids": ["acacia_stairs", "..."],
  "defaults": { "facing": "north", "half": "bottom", "shape": "straight", "waterlogged": "false" } }
```

A default can move between versions: a standing sign's `rotation` is `0` up to 1.21.4 and `8` at
26.3. Lowering writes such a property, so one source builds one block at every target ([Blockstate
Model §6.4](/spec/blockstate/#64-defaults-that-move-between-targets)). Bedrock's defaults are its
state maps', each family's `defaults`, so a Bedrock pack names no `defaults` component. The loader
refuses a Bedrock pack that names one, a component with no rows, a row that names no block, no
version or no property, a block named twice at one version, and a table that misses a targetable
version or names one the version table lacks. Checked against the block table, it also refuses a
block the version does not declare, which every block of a version with no block table is, a
property the block does not take there or a value outside its values, a default state that leaves
out a property of its block, and a block that takes a property and has no default state at the
version. A connection or conductor row whose default for a block is not the value the block's
default state holds is refused too.

The Java pack carries a `renames` component too: each block, or state of a block, an older release
saved otherwise, with the spelling the game's data fixer gives it on loading and the `DataVersion`
that spelling came in. `cairn import` and `cairn diff-blocks` read an older file by it ([Ecosystem
Interop §12.4](/spec/ecosystem-interop/#124-import-stamping-and-pitfalls)). It is written by hand
from the fixer, run on every state of every block of each release since 1.13. A row names its blocks
by `ids` and gives either the id they all take, `becomes`, or the `states` that change, each read
against the block as the file stores it: the values it applies at, `when`, and the id it takes,
`becomes`, the properties it loses, `drop`, and the ones it takes, `set`:

```json
{ "mc_version": "1.20.3", "data_version": 3692, "ids": ["grass"], "becomes": "short_grass" }
{ "mc_version": "1.17", "data_version": 2679, "ids": ["cauldron"],
  "states": [{ "when": {"level": "0"}, "drop": ["level"] },
             { "when": {"level": "1"}, "becomes": "water_cauldron" }] }
```

`since` is the oldest `DataVersion` whose files the rows read. The loader refuses a Bedrock pack
that names the component, whose files carry no `DataVersion`, a component with no rows, a row that
names no block or gives both `becomes` and `states` or neither, a row older than `since` or the row
before it, and one whose `mc_version` is not the first release the version table lists at or after
its `data_version`.

Both packs carry a `paintings` component too: the paintings each targetable version has, each with
its `width` and `height` in blocks, which a `painting`'s `variant=` names and hangs by ([Entities
§8.1](/spec/entities/#hanging-entities)). It is written by hand from the game: Java's from each
version's server jar, whose data files give each painting's size from 1.21, and Bedrock's from the
painting table GeyserMC ships with the block palette each version's `blocks` came from, which also
gives the `spelling` Bedrock saves a painting's `Motive` as. Rows group the versions that share
their paintings:

```json
{ "versions": ["1.21", "1.21.4", "26.3", "26.4.1"],
  "paintings": [{"variant": "orb", "width": 4, "height": 4}] }
```

The loader refuses a table that names no version or no painting, a version no targetable row of
the version table names, a targetable version given no painting, a painting given twice at one
version, a `variant` that is no bare name, a side outside 1 to 16 blocks, and a `spelling` that is
empty.

## 10.4 Fail-loud and minimum-version inference

Unknown IDs, out-of-domain states, and parity gaps are hard errors. Silent substitution and implicit
dropping are forbidden. Writing a canonical token under the spelling the target gives the same block
is neither ([Materials and Themes
§7.3](/spec/materials-themes/#73-mappings-across-version-and-edition)), and `cairn info` names each
one ([§10.5](#the-respelled-row)). An error returns the closed set of candidates valid in the
target, the minimum version, and a suggested fix. That sends the model back to registry-derived
candidates rather than to its memory.

```text
E_UNKNOWN_ID line 4: "minecraft:pale_oak_planks" not in java 1.21 registry.
  First target that writes it: 1.21.4. Fix: --target 1.21.4, or @requires java version>=1.21.4

E_VERSION_CAP line 2: this file requires version>=1.21.4 (target 1.21).
  Valid java targets: 1.21.4. Fix: --target 1.21.4, or lower the @requires floor

E_STATE_DOMAIN line 18: minecraft:creaking_heart has no state `active` at java 26.3. Valid: axis, creaking_heart_state, natural.
  `active=true` is valid at 1.21.4. Fix: --target 1.21.4, or correct the state literal

E_PARITY_UNSUPPORTED line 2: minecraft:border_block is a block only Bedrock has, so java 26.3 cannot build it.
  Bedrock uses it to wall players in; Java has no such block.
  Fix: bind the slot from theme NAME_bedrock and give NAME_java a Java block, or raw_block under @edition bedrock
```

### A state is checked against its block's states at the target

Every property and value of a block state a member resolves to is checked against the states its
block takes at the pinned version, and one outside them is `E_STATE_DOMAIN` ([Lint](/spec/lint/)).
On Java those are the `blocks` table's. On Bedrock they are the canonical vocabulary the version's
state map reads ([Folding the matrix](#folding-the-edition-version-matrix)), since a palette entry
carries Java's states until the writer maps them; an ID no Java block maps onto there, or one whose
states the version's palette refuses, has none, and a state on it is `E_STATE_UNMAPPED` instead. The
check runs where the ID check runs and nowhere else
([below](#which-registry-an-unknown-id-is-unknown-to)): a lowering with no version pinned leaves
both to a build that pins one.

A state literal ([Syntax](/spec/syntax/)) is checked at its token, and the member or walkway that
binds it is not built. Where Bedrock writes a canonical token's own Java block under the token's ID,
the token's literal is checked against that block's states, as on Java ([Materials and Themes
§7.2](/spec/materials-themes/#72-canonical-vocabulary)), even where other Java blocks are written
under that ID too: `@torch[facing=east]` is outside `torch`'s states on both editions, and a wall
torch is `@wall_torch[facing=east]`. A state a member's own line writes, such as a `note_block`'s
`instrument=` ([Blockstate Model §6.1](/spec/blockstate/#61-derive-by-default-promote-on-override)),
is checked the same way at its value. The finding names the pair, the values the property takes, or
the properties the block has when it has no such property, and the other versions whose tables take
the pair: a domain that changed between releases is the likeliest cause of a literal that is valid
somewhere, and the repair is then a target rather than an edit. Lowering checks the states it
derives as well (a stair's `facing`, `half` and `shape`), at the member, so a derivation the
target's block cannot hold is refused rather than written; that is a defect in Cairn or the pack's
table, and the finding says so. A derived state on the block a canonical token bound to a member's
`mat_slot=` names is checked as a literal on that token is, against the states of the token's own
block. Any other block is read by its ID alone, and a state derived on it is checked against the
states of every Java block written under that ID. That covers a raw member's block and a Tier 0
part's, one a registry pack material, a selector binding or a `place`d def's member names, the
default a member is built from in place of a refused binding, and a block lowering derives from the
one the binding names, such as a hanging sign's wall sign.

A Bedrock version's own block table gives an ID states of its own, which are not the canonical
vocabulary: `stone_brick_type` on 1.21.0's `stonebrick`, `sand_type` on its `sand`. A literal naming
one, on a raw block or on a token the version writes under that ID, is outside the block's states,
and its finding says the key is the target's own name for a state of the block while a literal
names canonical states, which the state map writes as the target's. Dropping the pair can build
another block, so what the finding offers turns on it:

- A value the table does not give the key is answered with the values it gives and the nearest of
  them, and the fix corrects the value: `stone_brick_type=mosy` is told `mossy`. A byte state's
  value is spelled `true` or `1`, `false` or `0`.
- A pair the state map writes the block with from the literal's canonical states alone is removed,
  since it changes nothing: `sand[sand_type=normal]` is `sand`.
- A key each Java block the map writes under the ID holds at one value says which block it is. Its
  pair names the Java blocks the map writes, in every form, as the ID carrying that pair, and whose
  canonical token the target writes: `stonebrick[stone_brick_type=mossy]` names
  `@mossy_stone_bricks`, and `anvil[damage=very_damaged]` names `@damaged_anvil`. On a raw block
  the fix binds that token to a theme slot; on a token it writes that token in its place. Several
  such pairs in one literal name only the blocks that carry them all:
  `coral_fan_hang[coral_hang_type_bit=true,dead_bit=true]` names `@dead_brain_coral_wall_fan`
  alone.
- Any other pair is removed. A key some Java block holds at several values says how the block
  stands, not which it is, as a button's `facing_direction` or a cauldron's `fill_level` does, and
  is written from the block's canonical states; a pair no Java block is written with, such as
  `stone_brick_type=smooth`, has no token to name.

A literal on a block the pinned target's pack records no states for is written as given, with
`W_STATE_LITERAL_UNCHECKED` ([Lint](/spec/lint/)) so that it is said rather than silent. Both
built-in packs record every block's states, so only an external pack can leave one unrecorded.

### Which registry an unknown ID is unknown to

An ID is checked against the block table for the one `(edition, version)` the compile pinned, not
against the edition as a whole. Bedrock 1.21.0 has no `pale_moss_block`, which 1.21.60 adds, and
1.21.40 no longer has `stonebrick`, which it split four ways, so an edition-wide answer would accept
both everywhere and catch neither mistake. The tables ship in the registry pack's `blocks`
component, folded with the `inherits + diffs` rule of [§10.3](#103-backend--data-tables).

The ID checked is the one the build writes. A canonical token the pinned target does not declare is
first read through the target's meaning, alias and state-map tables ([Materials and Themes
§7.3](/spec/materials-themes/#73-mappings-across-version-and-edition)), so `@chain` on Java 26.3 is
checked, and written, as `iron_chain`, and only a token none of them answers is unknown. The block
an abstract token's catalog entry maps for the target, and the block a member is built from when
no `mat_slot=` binds one, are read through the same tables first, so `@floor.stone.smooth`, whose
entry maps `stone_bricks`, is written at Bedrock 1.21.0 as `@stone_bricks` is. A raw block's ID is
checked as written.

The check therefore runs where a version is pinned and nowhere else: on `cairn compile --target`, on
`cairn check --edition E --target V`, which pins the same pair to run the same pass without writing
anything, on `cairn lower --edition E --target V`, which prints what that pass builds, in the
`buildable targets` row of `cairn info`, which pins each supported version in turn, and in its
`inferred range` row, which pins the oldest and the newest ([§10.5](#the-inferred-range-row)). A
`compile` whose target the file's floors refuse pins none: it checks no id and is refused on the
floor instead ([§10.4](#the-declared-floor-is-enforced)), while `check --target` and `lower
--target` are not held to the floors and pin the target regardless. The language server pins a
target once the client's settings name one, and holds it to the floors as `compile` does
([Lint](/spec/lint/#materials-and-targets)). A `compile` held to a floor also lowers once at the
newest version, whatever its target, to weigh the floors against the registry
([below](#a-floor-is-weighed-against-the-registry)); that pin reports nothing but
`E_REQUIRES_CONFLICT`. The `buildable targets` row reports each version's `E_UNKNOWN_ID` under that
version and leaves the exit code alone ([§10.5](#the-buildable-targets-row)). The other rows of
`info` report across the whole range by design, and `cairn lower` without `--target` lowers with no
target, so neither pins a version: they skip the comparison rather than pick one on the author's
behalf. A `cairn check` with no `--target` lowers with no target at all, which pins no version and
leaves each abstract token to the pack of the target that builds it, so neither this check,
`E_UNKNOWN_ABSTRACT_TOKEN` nor `W_ABSTRACT_TOKEN_DEFERRED` reaches it ([Lint
§11.3](/spec/lint/#113-error-vs-warning)).

Checking against *every* version the edition ships and refusing only the ids valid in none of them
would need no flag, and would answer a different question: `pale_moss_block` is valid somewhere on
Bedrock, so a build pinned to 1.21.0 would still be told nothing. The pin is what makes the answer
true of the build being made.

The suggested fix depends on which of four ways a wrong ID arrived. A **typo** is answered by a
distance search over the same table: `oak_plank` is answered with `oak_planks`. A **rename** is not
a typo. Java spells Bedrock's `light_block_5` as `light`, eight edits away, and no threshold that
keeps the typo finder honest will ever connect the two. A rename the target's tables follow is
written rather than refused; the rest, such as another edition's spelling or a split no one spelling
succeeds, are answered from the Bedrock state map or the registry pack's `aliases` component
instead, and only where one of them pairs the ID with a block; where neither does, and no other
target of the edition writes the ID, the message says it has no candidate rather than offering the
nearest unrelated block. A Java block the state map writes, in every form of it, only as a block it
writes another Java block's form as too, as every dyed bed is `bed` ([Materials and Themes
§7.3](/spec/materials-themes/#73-mappings-across-version-and-edition)), has no ID of its own there
to name: the message says which block it is written as, and names each material token whose catalog
entry stands for it and builds an ID the target declares, `@bed.black` for `black_bed`, or says that
none does. Only a `bed` member writes the block entity that tells one dyed bed from another, so the
message says a `bed` member builds the block from that token. Where a slot bound the ID it asks for
the token in its place; on a `raw_block` or `raw_fill`, which takes no token, it says the raw line
cannot build the block; and where the pack chose the ID, it asks no fix of the source. An `aliases`
spelling that is one of the blocks it is written as names no one block, and is no answer: every
floor head on Bedrock 1.21.0 is `skull` in its alias row as in the state map, and is answered as
written as `skull`, never with `skull` as its spelling, which would build a head of no kind. A state
map pairing of the block's own, or an alias of its own, still answers first, and a target that
writes the ID is named after this answer as after any other.

A rename can also be older than any target. `grass` was Java's grass block before 1.13 and its short
grass until 1.20.2, `wood` was the wood of every tree on Bedrock, stripped or not, and no version of
either edition the packs carry declares them, so no pack's table pairs them with a block and the
nearest ID is another block's: `glass` and `loom`. The compiler holds one hand-written table of such
**retired** IDs for both editions, each with every block it named, spelled for both. The error is
answered with the spellings the pinned target declares, `grass_block` and `short_grass` for `grass`,
or says that no ID of the target replaces it, and no distance search runs. The set is never written
in the ID's place, as a target's own rename is. It decides nothing but this answer, so no hash
covers the table.

An `aliases` row is a **group of spellings**: the names one block has worn, across editions and
across one edition's own range, including the several IDs one old spelling split into.

```json
{ "spellings": ["light", "light_block", "light_block_0", "light_block_1"] }
```

Nothing in the row says which spelling belongs to which `(edition, version)`. The `blocks` component
already knows that, per version, so a lookup is "take the group, keep the members the pinned target
declares". That is what lets one set of rows answer Bedrock → Java (`standing_sign` → `oak_sign`)
and Bedrock 1.21.40 → 1.21.0 (`skeleton_skull` → `skull`) alike, and what writes a renamed token
under the pinned target's spelling. An answer is the closed set §10.4 asks for, never a pick from
it: `@stonebrick` on Bedrock 1.21.60 is answered with the four blocks 1.21.40 split it into, because
choosing one would be the silent substitution this section forbids.

Another edition's spelling of a block's states needs no row, since the Bedrock state map
([§10.3](#103-backend--data-tables)) already pairs each Java block with the Bedrock ID it writes
each of its states as, and the map answers before the rows do. On Bedrock, a Java ID the pinned
version does not declare is answered with the Bedrock ID that version writes the line's states as,
spelled with them: `raw_block mat=minecraft:redstone_wall_torch[facing=north,lit=false]` is answered
with `minecraft:unlit_redstone_torch[facing=north,lit=false]`. Where those states would read as
another block under that ID, the answer spells every state of the block, so a bare
`minecraft:redstone_wall_torch` is answered with `minecraft:redstone_torch[facing=north,lit=true]`,
since a bare `redstone_torch` is the standing torch. A pair outside the Java block's states is left
out of the answer, so `minecraft:redstone_wall_torch[facing=up]` is answered as the bare ID is. A
block no state of its Bedrock ID tells apart, such as a bed, whose colour Bedrock keeps in its block
entity, gets no answer from the map. On Java, a Bedrock ID is answered with each Java block the
target declares that a Bedrock version's map writes as it, keeping those that take the most of the
line's states at any version, each of which may be the Java block's or Bedrock's. Each is spelled
with the states that pick that ID among the block's Bedrock forms, which include a state the block's
family holds only away from the block's default, and with those of the line's states it takes, or
the Java states its Bedrock states fix, and is kept only where that version's map writes the
spelling as the ID: `minecraft:oak_double_slab` is answered with `minecraft:oak_slab[type=double]`,
`minecraft:flowing_water` with `minecraft:water[level=1]`, since a bare `water` is the source block
Bedrock writes as `water`, and `minecraft:unlit_redstone_torch` with
`minecraft:redstone_torch[lit=false]` and `minecraft:redstone_wall_torch[lit=false]`, but
`minecraft:unlit_redstone_torch[torch_facing_direction=north]` with
`minecraft:redstone_wall_torch[facing=south,lit=false]` alone. Java reads the map of the Bedrock
pack Cairn ships. The map's answer stands in the note in place of an alias row's, which names the
same block without its states; unlike an alias, it also keeps the distance guess out of the payload.

The third kind is a real block at the wrong version: one a later release adds, or one a later
release drops. A version **writes** an ID when its table declares the ID and, on Bedrock, its state
map also has a form for the block. A Bedrock version whose palette declares the ID while its map has
none refuses the block as `E_STATE_UNMAPPED`
([§10.4](#a-state-is-checked-against-its-blocks-states-at-the-target)), so it does not write the ID.
The block tables and state maps answer this kind, so the error names the targets of the edition
nearest the pinned one on either side that write the ID: the first after it and the last before it.
They are the versions the pack carries a table for, not the releases that changed the block: the
built-in Java tables carry 1.20.4, 1.21, 1.21.4, 26.3 and 26.4.1, so `@leaf_litter`, which 1.21.5
added, is first written at 26.3 as far as they say. The fix offered is a `--target` among them. For
an ID the author named that no earlier target writes, it also offers an `@requires <edition>
version>=` floor at the first release that writes it, with the first target as that release's upper
bound, so a target that does not write the block is refused at the floor instead; an ID the pack
chose is the pack's to fix and gets no floor. `cairn check --target` is not held to the floors, so
it keeps reporting the ID at an older target once the floor is declared, where `cairn compile`
refuses the target at the floor. Such an ID is no typo, so no distance search runs for it:
`@pale_oak_planks` on Java 1.21 is answered with 1.21.4, not with `dark_oak_planks`. An alias answer
still stands beside it, and comes first, since both are true: `@skeleton_skull` on Bedrock 1.21.0 is
answered with both `skull`, the spelling 1.21.0 declares, and 1.21.60, the first target that writes
`skeleton_skull`. The palette of 1.21.40 lists the block too, but its state map has no form for it.

An ID no target of the edition writes, even one some version's palette lists, is answered as an ID
no version declares: no target is named, and the distance search runs, since no `--target` would
build the block.

The fourth is a block only the other edition has, which the pinned edition's pack lists as
`absent` ([§10.7](#a-block-only-the-other-edition-has)). It is not a typo, a rename or a version,
so it gets none of these answers: its note gives the reason the pack writes for it, and the fix is
a block this edition has, or a build for the other edition.

What the key cannot express is a spelling both editions declare meaning different blocks: Bedrock's
`snow` is Java's `snow_block` while Java's `snow` is Bedrock's `snow_layer`. Such a pair gets no
row, and the typo search still runs behind it.

The same per-version scoping applies to a pack's own material mappings. The block an entry maps is
read through the pinned version's alias and state-map tables as a canonical token's is, which is
what lets one `@floor.stone.smooth` resolve across a range containing a rename: Bedrock 1.21.0
writes its `stone_bricks` as `stonebrick[stone_brick_type=default]`, as it writes `@stone_bricks`.
An entry's `overrides` name the versions that build another block instead.

The first target that writes an ID is where the build's **inferred range** starts, unless another ID
it paints starts later ([§10.5](#the-inferred-range-row)). That lower edge is the minimum version
the title of [§10.4](#104-fail-loud-and-minimum-version-inference) promises, and it is reported
rather than enforced: no target is refused for lying below it, other than by the finding that target
raises for the ID: `E_UNKNOWN_ID`, which names the first target itself, or, on Bedrock where the
target's palette declares the ID and its state map has no form for it, `E_STATE_UNMAPPED`. No floor
is inferred from it either, so the `E_VERSION_CAP` example above is an `@requires` floor the file
declares rather than one the registry inferred. What the registry's answer does decide is whether a
declared floor can hold at all ([below](#a-floor-is-weighed-against-the-registry)).

### A part may declare its own floor

`def` and `theme` may declare `requires version>=X` on a line of their own, and the minimum version
of a composite is the max of its parts:

```
def cottage size=9x7:
  requires version>=1.21.4
  walls mat_slot=wall height=4
```

The expression is the one `@requires` takes, edition scope and all. The two spellings differ in what
they constrain, not in what they say. A module-level `@requires` is a floor on the *file*; this one
is a floor on the *part*, so a `place use=cottage` inherits it and a library of templates carries
its own requirements instead of every consumer restating them.

**Which parts a build inherits from.** A `def` a `place use=` names, and a `theme` a scope binds. A
part nothing instantiates contributes nothing: a `def` no `place` names builds no voxels (and is
already `W_UNUSED_DEF`), so refusing a target over it would be refusing over a template the author
left in the file. A body's `place` builds the def its `use=` names once every `edit` is applied, so
an `edit` that sets `use=` moves the floor with the def. `E_VERSION_CAP` then points at the
`requires` line and, for each `place` an edit moved to that def from another, at the last `edit`
that set its `use=`.

**A theme's floor applies when the theme is bound**, whether or not a member reads a slot from it.
Binding a theme is the act of taking on what it declares. Charging the floor only once one of its
rules fires would make the floor depend on which selectors matched and which variant the pin picked,
so one source could require `1.21` on Java and nothing on Bedrock for a reason that is not about
editions. It would also err in the unsafe direction. An over-applied floor is reported against the
line that set it and is one edit away, while an under-applied one certifies a build the file itself
rules out.

Two things bind a theme, and both of them are a scope a build lowers. One is a `place ...
theme=NAME` reference, which also instantiates the `def` it places, since `theme=` is required on a
`place`. The other is the module-level auto-pick, read for a `struct`, the one scope a build lowers
without a placement. The auto-pick also binds the sole theme to every `def` scope, and a floor does
*not* follow it there: a `def` no `place` names builds nothing, so charging a theme's floor because
such a `def` exists would read one `def` as instantiated enough to take on a theme's floor and not
instantiated enough to be charged its own. A `def` that is placed reaches the theme through its
placement's own `theme=` instead.

`struct` and `site` take no such line. Neither is instantiated by anything, since each *is* the
build, so a floor written inside one constrains exactly the file it is in, which is what `@requires`
already says. The same goes for a member's own indented children: the floor belongs to the part, and
a `walls` line is not a part. That is three refusals with three messages for two repairs: one points
at `@requires`, the other at a dedent. A member's children inside a `def` get the dedent; inside a
`struct` or a `site` a dedent lands the line in a body that refuses it too, so they get `@requires`,
as the `struct` or `site` itself does. A floor is recognised by its expression before anything after
the line is read, so one with an indented line under it is refused as a floor rather than read as a
member. None of the three refuses on the word alone: `requires` is an ordinary keyword in a body
that reads no floors, so a member line spelled that way parses in a `struct`, a `site`, or under a
member like any other member line.

A `def` or `theme` body is the other half of that, and takes the word whatever follows it: the line
is a floor, and an expression that reads as none is `E_INVALID_REQUIRES` rather than a member. That
costs nothing: `requires` is not a member keyword, so the same line would otherwise be
`E_UNKNOWN_KEYWORD`.

`E_VERSION_CAP` names the part that imposed the floor, not only the number. A target refused by a
floor written inside a template is not actionable as a bare version, because the repair is at the
other end of the `place use=` that inherited it.

### The declared floor is enforced

A module's floors compose by intersection. `cairn compile --target` is held to every `@requires`
line that applies to the build, and a target below any of them is `E_VERSION_CAP`. The refusal names
the first floor in source order that the target is below. When no target of the edition meets every
floor, it names the first floor none of them meets instead, since no target builds until that one is
lowered. The refusal comes before any artifact is prepared, so a refused build leaves no structure
file and no lock. That ordering matters: a lock records what was verified, and it must never say
`verified: true` for a target the source itself rules out.

A target below a floor usually also lacks a block the file uses, since a block introduced after the
target is the common reason to declare one. So `cairn compile` pins no version for a target the
floors refuse: one below a floor, and every target when a floor names a version this edition's
table cannot place ([§10.4](#ordering-is-by-dataversion-per-edition)). Any id the source names goes
unchecked, including one no version declares, until the target clears every floor. The build is
refused on the floor instead, with `E_VERSION_CAP` or `E_REQUIRES_UNORDERABLE`, and no
`E_UNKNOWN_ID` tells the author to replace the block the floor was declared for. What needs no
version is still reported ahead of that refusal: the check pass's findings, such as
`E_INVALID_REQUIRES`, lowering's, such as `E_UNKNOWN_ABSTRACT_TOKEN`, and `E_REQUIRES_CONFLICT`,
which no target repairs ([§10.4](#a-floor-is-weighed-against-the-registry)). An error among them
stops the build before the refusal is reached. `cairn check --edition E --target V` is not held to
the floors, so at a target they refuse it reports the ids that target lacks, where `compile` reports
the floor ([Lint](/spec/lint/#materials-and-targets)). The language server, at a target its settings
pin, is held to them as `compile` is: it pins no version for a target they refuse, and reports the
refusal beside the findings that need none.

### The hint is weighed against the floor

`@intended_targets` ([§5.3](/spec/syntax/#53-headers)) is a wish rather than a verification record,
and the floor above it is a constraint. A file may state both in a way that cannot hold, such as
`@requires version>=1.21` beside `@intended_targets ["1.20.4"]`. If only the floor were checked, one
of them would decide a build and the other would not. That is the worst arrangement, because the
header that reads like an instruction would be the ignored one.

So each version the header names is placed in the target edition's table and answered in one of
three ways:

| The version | The finding |
|---|---|
| No `--target` of the edition names it: a release the pack ships no block data for (`1.19` on Java), or a label the table cannot place at all (`1.21.40` on Java) | `W_INTENDED_TARGET_UNSUPPORTED` |
| A version the edition builds, below a floor the file declares | `E_INTENDED_TARGET_CAP` when *every buildable* one is, `W_INTENDED_TARGET_CAP` when only some are |
| A version the edition builds, at or above every floor | Nothing |

The order is deliberate. A version the compiler cannot build is reported as that whatever the floors
say, because `--target 1.19` not existing is what the author acts on. A cap beside it would ask them
to edit a floor that is not what stops the build. The split between the two cap codes is reach
rather than kind. "Nothing the file says it is for can be built" is the strongest reading a
contradiction between two declarations gets, and no author meant it. A list that reaches past the
floor at one end is a wish stated too widely, and what it names above the floor still builds.

**"Every" counts the versions the edition can build.** A name no `--target` of it carries answers
for none of the list, so `@intended_targets ["1.20.4", "1.19"]` under `version>=1.21` is the first
case and not the second: Java builds exactly one of the two, and the floor refuses it. Counting
`1.19` would let a version that was never buildable report a file nothing can build as half a
problem. It is reported separately as the unsupported case, which is where its own repair is.

Labels in the list that name one version ([§10.1](#101-the-target-is-a-compile-time-parameter)) are
one entry, weighed once and quoted as first written.

Which floors count is the composite fold [§10.4](#a-part-may-declare-its-own-floor) already defines:
the file's `@requires` lines plus every part the build instantiates. So a `def` in a library can
refuse the intent of the file that places it, and the finding names the part. A floor scoped to the
other edition is inert here as everywhere, and a floor this edition's table cannot place refuses
nothing: that is `E_REQUIRES_UNORDERABLE`, whose repair is on the `requires` line rather than on the
intent.

Every command that gates on `cairn check` (`check`, `info`, `lower`, `compile`, `synth`) reports the
two cap codes, and each weighs the header in the tables of the editions it is about: the one
`--edition` names, the ones `cairn info --editions` lists, or both where the command names none. A
finding either edition reaches is reported, since the contradiction is between two lines of the file
however it is later built. One span carries one cap finding: two editions disagreeing about how far
it reaches report the error, because one of them finding part of the list still buildable does not
make the other's "none of it is" less true.

`W_INTENDED_TARGET_UNSUPPORTED` waits until exactly one edition is in scope, because a version Java
cannot build is routinely the Bedrock target the author means. `cairn info --editions bedrock` is
one edition in scope, and is weighed in Bedrock's table alone. A report scoped to one edition is not
refused by the other's answer.

### A floor is weighed against the registry

A floor says which versions the file admits, and the inferred range
([§10.5](#the-inferred-range-row)) runs from the latest version that first writes a block the build
paints to the earliest that last writes one. A floor above the range's upper edge admits only
versions that do not write one of those blocks. `@requires bedrock version>=1.21.40` on a build that
paints `@stonebrick`, which Bedrock writes last at 1.21.0 before 1.21.40 split it four ways, is a
file no Bedrock target can build, and no `--target` repairs it. That is
`E_REQUIRES_CONFLICT`:

```text
$ cat shed.crn
@requires bedrock version>=1.21.40

theme t:
  slot wall -> @stonebrick

struct shed size=3x3
  walls mat_slot=wall height=2

$ cairn compile shed.crn --edition bedrock --target 1.21.0
error[E_REQUIRES_CONFLICT]: shed.crn:1:1: this file requires bedrock version>=1.21.40, but no bedrock target it admits writes `minecraft:stonebrick`, which this build paints.
  note: shed.crn:4:16: the last bedrock target that writes `minecraft:stonebrick` is 1.21.0
  fix: lower the `@requires` floor to 1.21.0 or below, or replace `minecraft:stonebrick` with a block a bedrock target at or above 1.21.40 writes
```

It is weighed per edition, in that edition's table, against every floor a build of the edition is
held to: the composite fold [§10.4](#a-part-may-declare-its-own-floor) defines, so a floor a placed
`def` or a bound `theme` declares conflicts on its own line and the finding names the part. One
finding per floor names, in the primary, the ID that bounds the range: of the IDs last written below
the floor, the one last written earliest. A note per ID follows, earliest first, naming the last
target that writes it and where the source first names it, and the fix is the floor lowered to the
earliest of those targets or a block that a target the floor admits writes.

Only the upper edge is weighed. A floor below the lower edge, such as `@requires version>=1.20.4` on
a build that paints `@pale_moss_block`, is weaker than the registry rather than contrary to it. The
build is held to the floor alone, and a target between the floor and the lower edge is refused by
its own finding on the block: `E_UNKNOWN_ID`, which names the first target that writes it, or, on
Bedrock where the target's palette declares it and its state map has no form for it,
`E_STATE_UNMAPPED`. `@requires bedrock version>=1.21.40` on a build that paints `@skeleton_skull` is
such a floor: 1.21.40 lies between it and the lower edge, 1.21.60, and refuses the block as
`E_STATE_UNMAPPED`. Floors compose by taking the strictest, so two `@requires` lines never conflict
either: their intersection is never empty. A constraint needing an upper bound, such as
`version<1.20`, is not a shape the language accepts; that is `E_INVALID_REQUIRES`. An ID no target
of the edition writes bounds no edge, so it conflicts with no floor, and every target refuses it, as
`E_PARITY_UNSUPPORTED` does a semantic member's block only the other edition has. A floor the
edition's table cannot place is `E_REQUIRES_UNORDERABLE`'s and is not weighed. Nor is a floor above
every version the edition's pack carries: no target meets it, whatever the build paints, so it is
`E_VERSION_CAP`'s ([§10.4](#the-declared-floor-is-enforced)), and replacing a block would not repair
it. A floor scoped to the other edition is inert here as everywhere.

`cairn compile --target` raises the conflict whatever the target, since no target repairs it. It is
reported with the lowering's findings, ahead of the refusal on the floor
([§10.4](#the-declared-floor-is-enforced)), and stops the build there. So a target below the floor
reports the conflict rather than `E_VERSION_CAP`, whose fix of raising `--target` would lead only
to the `E_UNKNOWN_ID` the conflict foretells. `cairn info` prints the same finding on stderr for
each edition it reports and carries it in `inferred_range[].conflicts`, without refusing
([§10.5](#the-inferred-range-row)). `cairn check` does not raise it: it weighs no floor, even with
`--edition` and `--target` pinned ([§10.4](#which-labels-a-floor-may-use)).

### Ordering is by DataVersion, per edition

[§10.1](#101-the-target-is-a-compile-time-parameter) makes `DataVersion` the canonical ordering key,
and `@requires` uses it. A floor is placed in the **target edition's** version table
(`registry-data/{java,bedrock}/data_versions.json`) and weighed against the target's own key in
it: its `DataVersion` on Java, and on Bedrock the integer the table packs from the release's
numbers. Either is above zero, and the registry pack loader refuses a row whose key is not.

That table names the **release lines** of its edition that it carries, which is a different set
from the versions the pack can *build* for, the ones it ships block and material data for. A row says which it is (`targetable`). Java's rows are its releases from `1.14` on.
Bedrock's are its release lines, numbered in tens (`1.21.0`, `1.21.20`, `1.21.40`), without the
hotfixes between them. Keeping the two sets apart is what lets "inside the table's span, naming no
row" mean "no release this table can order": a floor of `1.21.1` is a Java release the pack cannot
build for and can order perfectly well, while `1.21.4` names no Bedrock row, and neither does the
hotfix `1.21.42`.

A floor may still name something no table carries, so placing one is not a bare lookup. Four
answers, and only the first is exact:

| The floor | Placed as | Because |
|---|---|---|
| Names a row (a missing trailing component is zero, and a leading zero in a numeric component is padding: `1.21` is Bedrock's `1.21.0`, `1.020` is Java's `1.20`) | That row's key | Exact. |
| Names a pre-release of a row (`1.21.4-rc1`, `26.3-rc-1`, `26.3-snapshot-1`) | That row's key | Targets are releases, and no other release's key lies between a release and its own pre-releases or snapshots. |
| Sits below every row, or above every one | Met by every target, or by none | Reached by comparing the floor's label against the first and last rows' *labels*, while which rows those are is decided by their *keys*, so it holds exactly when the table's labels sort the same way by text as by key. The registry pack loader checks that at load time. The floor's own label must be a dotted decimal to be compared at all. |
| Anything else: inside the table's span, naming no row | Not placed at all | It has no key, and there is none to give it. `E_REQUIRES_UNORDERABLE`. |

The last row is a refusal, not a guess. `@requires version>=1.21.4` against Bedrock is exactly it:
Java's release names no Bedrock release and sits between `1.21.0` and `1.21.20`. Comparing the
labels would read it as satisfied on `40 > 4` and certify a Bedrock build against a version below
the floor: the same defect enforcing the floor exists to remove, one edition to the left.

The refusal can say more than "no". A label this edition cannot place but the *other* edition
names (a row of its table, or the pre-release of one) is a floor written in the other's numbering,
and `E_REQUIRES_UNORDERABLE` names it and offers the scope. A label the other edition does not name
gets no scope offered, because recommending one would be recommending a guess: scoped to an edition
that does not name it either, the floor goes inert there and the constraint disappears. That covers
a label neither edition can place, such as the snapshot `24w14a`, and also one the other edition
places only below or above every row. Those two placements are comparisons rather than releases:
they say nothing about which numbering the author meant, and scoped there the floor is met by every
target of that edition or by none. A floor that no build of the other edition inherits, such as one
on a `theme` that only this edition binds, gets no scope offered either: it would hold no build.

### A floor may name its edition

Java releases run `1.20.4 / 1.21 / 1.21.4 / 26.3 / 26.4.1` and Bedrock `1.21.0 / 1.21.40 / 1.21.60 /
1.26.60 / 1.26.70`. The two are different scales, and a floor written in one of them means nothing
in the other. So a floor may say which it is written in:

```
@requires java    version>=1.21.4
@requires bedrock version>=1.21.40
```

A **scoped** floor constrains its own edition's build and is inert in the other's. Inert is not
violated, so the pair above builds on both. An **unscoped** floor is a floor on whatever is being
built, and is resolved in that edition's table like any other. That makes `@requires version>=1.21`
a floor both editions can honour (Java's `1.21`, Bedrock's `1.21.0`), and makes a floor that names
one edition's release and not the other's the error above rather than a silent pass.

The `registry compatibility` row of `cairn info` ([§10.5](#the-registry-compatibility-row))
reads only the unscoped floors. It is one row for a file that may be reported against both editions
at once, and a floor in Java's numbering says nothing about the file's Bedrock range; the
per-edition answer is the `buildable targets` row.

A floor a `theme` declares is held to the same test, and for the *part* it is inherited through
rather than for the words on the line. Per-edition theme variants
([§10.7](#107-java--bedrock-portability)) mean the two editions can bind different themes for one
`theme=` reference, so a theme feeds this row only when both bind the same one; otherwise the floor
is a per-edition fact wearing no edition scope. A `def` needs no such test: a `place use=NAME` names
one def and not a family of variants. Whatever the row leaves out is named on stderr with the
reason, so a `0.0` beside a `buildable targets` row that refuses versions is never left to be
inferred.

### Which labels a floor may use

Every label shape [§10.1](#101-the-target-is-a-compile-time-parameter) says will exist is accepted
by the directive: the semver-ish `1.21.4`, the pre-release `1.21.4-rc1`, a snapshot `24w14a`, and
whatever a date-based scheme spells, such as `26.3-rc-1`, `26.3-pre-1` and `26.3-snapshot-1`. The
shape rule is dot-separated components that each begin with a digit and carry only letters and
digits, with an optional `-` and a pre-release tag: runs of letters and digits, each separated from
the next by a `.` or a `-`. `1.a`, `x` and `26.3-rc-` name no version in any scheme and are
`E_INVALID_REQUIRES`. A registry pack's version table spells its labels the same way, and the pack
loader refuses one that does not, `latest` among them, so a floor can name every release a table
holds.

A tag after a release's number makes the label a pre-release of that release, whatever the tag
says: `26.3-snapshot-1` is placed at `26.3`, as `26.3-rc-1` is
([§10.4](#ordering-is-by-dataversion-per-edition)). A snapshot spelled without a release's number,
such as `24w14a`, names no release and is placed by no table.

Accepting a label is not claiming it can be ordered. Whether a given label has a `DataVersion` is
the table's answer, and it is asked per edition: `cairn compile --target` refuses the build, and
`cairn info --editions` reports the edition as having no buildable target and says why. `cairn
check` does not ask: it never weighs a floor against its target, even with `--edition` and
`--target` pinned ([§10.4](#the-declared-floor-is-enforced)).

## 10.5 "Which version is it for?" has three answers

There is no single "for-version". `cairn info` reports three axes:

1. **Registry range `[Vmin, Vmax]`**, declared and inferred. The declared range is the floors the
   file declares without naming an edition, composed, against an open upper edge: a reading of
   what the source and the parts it instantiates declare, not a fact derived from the blocks they
   use. See [the `registry compatibility` row](#the-registry-compatibility-row). The inferred range
   is that fact, per edition: from the latest version that first declares an ID the build paints
   to the earliest that last declares one. See [the `inferred range` row](#the-inferred-range-row).
2. **Semantic-sensitive members**: cases where the ID stays valid but meaning, behaviour, or
   appearance changes. This matters more than the range: behaviour changes far more often than IDs
   disappear, so deciding Vmax from the registry alone is dangerous. The constraint catalog carries
   a `semantic_sensitivity` (boundary version + reason) separate from `since`/`until`, and a compile
   crossing one warns. Examples: the cauldron split at 1.17, wall connections going bool →
   `none/low/tall` at 1.16, the item format at 1.20.5, the three the built-in catalog ships. See
   [the `semantic-sensitive` row](#the-semantic-sensitive-row).
3. **The verified lock target** ([§10.6](#106-provenance-and-lock)): the `(edition, version,
   data_version)` the source's lockfile records, whether the source still hashes to that lock's
   `source_hash`, and the Cairn release that wrote it. See [the `verified target`
   row](#the-verified-target-row). `cairn compile` compares the same target with the one it builds,
   and reports a change as `W_PREVIOUSLY_VERIFIED_TARGET`.

```text
$ cairn info build.crn --editions java,bedrock
registry compatibility:    1.21.40 .. latest
inferred range:            Java: 0.0 .. latest   Bedrock: 1.21.40 .. latest
edition portability:       Java: portable: 42  degraded: 0  unsupported: 0   Bedrock: portable: 38  degraded: 3  unsupported: 1
respelled:                 Java: none   Bedrock: minecraft:oak_sign
buildable targets:         Java: none (1.20.4, 1.21, 1.21.4, 26.3, 26.4.1 all refuse)   Bedrock: 1.21.40, 1.21.60, 1.26.60, 1.26.70 (1.21.0 refuses)
intended targets:          1.21.40, 1.21.60
semantic-sensitive:        Java: yard_water(cauldron split @1.17), yard_wall(wall connections @1.16)   Bedrock: (none)
recommended test targets:  Java: (none)   Bedrock: 1.21.40, 1.26.70
verified target:           bedrock 1.21.60/block version 18168865, source unchanged, written by Cairn 2026.11.0
```

Every version named, other than the open edge `0.0`, is one the built-in packs declare. The file
behind this output carries `@requires version>=1.21.40`, which is what puts every Java target below
the floor, and Bedrock 1.21.0 with them, and its last compile built it for Bedrock 1.21.60. Its
Bedrock build paints a block Bedrock's table first declares at 1.21.40, which is why the floor was
declared and where Bedrock's inferred range starts; nothing the Java build paints bounds Java's.
Bedrock writes the `@oak_sign` it paints as `standing_sign`, which the `respelled` row names. The
`semantic-sensitive` row names Java members alone, since the built-in catalog's boundaries are all
Java's. The `recommended test targets` row names no Java version, since none builds, and the oldest
and newest Bedrock versions that do, since no Bedrock boundary lies between them.

`intended targets` is the versions the file's own `@intended_targets` line names, in source order,
and the one row that is a declaration rather than an answer. It sits beside `buildable targets`
because that is the row it can contradict. [§10.4](#the-hint-is-weighed-against-the-floor) automates
the comparison for the half that is decidable, and the reader makes it for the rest. A file
declaring none gets `(none declared)` rather than a missing row. `--format json` carries the row as
`intended_targets`, the versions the line names, verbatim and in source order, or an empty list.

A row that prints a string the source wrote, here a version and in the `semantic-sensitive` row a
member's `id=`, escapes it as a finding does ([Lint §11.1](/spec/lint/#quoting-source-text)), and
`--format json` carries it as written.

The rows go to stdout, one line each; what each figure is made of goes to stderr as `note:` lines.
A pipeline reading the rows sees the same rows in the same order every time `cairn info` runs to
completion. A run that does not complete is a different case: a finding refuses the command before
any row is computed, so stdout is empty rather than short a line.

`--format json` writes the report as one object with a key for each row: `registry_compat`,
`inferred_range`, `edition_portability`, `respelled`, `semantic_sensitive`, `buildable_targets`,
`intended_targets`, `recommended_test_targets` and `verified_target`. Each row's section gives the
shape of its key. A run a finding refuses writes the `{"diagnostics": [ ... ]}` document in its
place ([Lint §11.2](/spec/lint/#112-machine-readable-payload)).

### The `registry compatibility` row

The row reads declarations back; it never looks at the blocks the source uses. `Vmin` is the
strictest floor the file is bound by with no edition named, or `0.0` when there is none. The
candidates are the `@requires version>=X` headers, plus the `requires version>=X` line of every
`def` and `theme` the build instantiates that feeds this row
([§10.4](#a-part-may-declare-its-own-floor)); a theme feeds it only when both editions bind the same
one. Working out *which* parts a build instantiates is real work over the source; reading which
blocks they paint is not part of it.

"Strictest" is a comparison of the labels, so it is exact only while they are all dotted decimals. A
label the comparison cannot read as a number sorts above every one it can, which is fixed rather
than meaningful: a file declaring both `version>=1.21.4` and `version>=24w14a` reports the snapshot.
That order decides no build: every gate that does weighs each floor against the target edition's
table separately ([§10.4](#ordering-is-by-dataversion-per-edition)).

The row is edition-agnostic, which is why it reads only the unscoped floors, for the reasons and
with the stderr notes [§10.4](#a-floor-may-name-its-edition) gives. So `0.0` has two causes, a file
that declares no floor and one whose every floor names an edition, and the row cannot tell them
apart. The note on stderr can.

`Vmax` is the literal `latest`. An upper edge is the half of a *derived* range and this row carries
the declaration, so the edge the packs' `since` / `until` imply is the `inferred range` row's
rather than this one's.

`--format json` carries the row as `registry_compat`, an object whose `min` and `max` are the edges
as the text row spells them: `Vmin`'s label, or `0.0`, and `latest`.

**The row is a declaration, not an answer about which versions build.** Those are easy to read as
one thing, and a source can make them look identical. This one declares a floor every supported
version clears, and uses a block Java gained in 1.21.4:

```text
$ cat hut.crn
@cairn 2026.06
@requires version>=1.20.4

theme pale:
  slot floor -> @pale_moss_block
  slot wall  -> @cobblestone

struct hut size=5x5
  floor mat_slot=floor
  walls mat_slot=wall height=3

$ cairn info hut.crn --editions java
registry compatibility:    1.20.4 .. latest
inferred range:            Java: 1.21.4 .. latest
edition portability:       Java: portable: 2  degraded: 0  unsupported: 0
respelled:                 Java: none
buildable targets:         Java: 1.21.4, 26.3, 26.4.1 (1.20.4, 1.21 refuse)
intended targets:          (none declared)
semantic-sensitive:        Java: (none)
recommended test targets:  Java: 1.21.4, 26.4.1
verified target:           (no lock)
```

`1.20.4 .. latest` reads as an answer, and the row below disproves it: Java's table first declares
`minecraft:pale_moss_block` at 1.21.4, and `buildable targets` puts `1.20.4` itself in the refusal
list. The declared floor is not wrong; it is answering a different question. The block arriving in
1.21.4 is a fact about the pack, and this row reads only what the file declares. Nor do the two
conflict: the floor lies below the inferred range rather than above it
([§10.4](#a-floor-is-weighed-against-the-registry)).

**The derivation is two rows: `inferred range` and `buildable targets`.** The first reads the
packs' `since` / `until` for the IDs the build paints. The second weighs the source against every
supported version and reports which ones a build would accept, reached by asking rather than by
inferring. They are not the same answer. `buildable targets` need not be contiguous, and an
interval cannot see a gap, so an inferred `[Vmin, Vmax]` can hold a version that refuses: one whose
table lacks an ID the versions on either side declare, or one refused for a reason other than an
ID. Which versions build is the `buildable targets` row's answer; the inferred range is what a
declared floor is compared with.

The declared floor stays a row of its own because it is a different kind of fact: an **input** the
author wrote, which bounds what `cairn compile --target` accepts and what the file promises a
reader, where the two derived rows are **outputs** about the packs that happen to ship.
`E_REQUIRES_CONFLICT` ([§10.4](#a-floor-is-weighed-against-the-registry)) is where the input and
an output meet: a declared floor above the inferred range's upper edge.

### The `inferred range` row

Per requested edition, the row gives an interval of the versions the edition's pack carries: from
the latest that first writes an ID the build paints to the earliest that last writes one
([§10.4](#which-registry-an-unknown-id-is-unknown-to)). The hut above paints `@pale_moss_block`,
which Java first writes at 1.21.4 and Bedrock at 1.21.60, so with `--editions java,bedrock` the row
reads:

```text
inferred range:            Java: 1.21.4 .. latest   Bedrock: 1.21.60 .. latest
```

It is read off two lowerings, pinned to the oldest and the newest version the pack carries, the same
pass `cairn compile --target` runs at each. An ID the oldest version lacks starts the range at the
first version that writes it, and an ID the newest lacks ends it at the last version that writes it.
Those are the `since` and `until` the `E_UNKNOWN_ID` at that pin carries
([§10.4](#which-registry-an-unknown-id-is-unknown-to)). The range is their intersection: the latest
start and the earliest end. The IDs counted are the ones the pinned lowering checks against the
version's table, as that pin spells them: a member's block, a raw block and a walkway's `path=`,
whether the author wrote the ID or the pack's materials catalog chose it. A token a pin writes
under another spelling, canonical or a catalog token's block, is counted as that spelling
([§10.4](#which-registry-an-unknown-id-is-unknown-to)), so `@chain`, which Java 26.3 writes as
`iron_chain`, bounds nothing, nor does `@floor.stone.smooth` at Bedrock 1.21.0; a block an
`overrides` row picks is counted at the version it names. A circuit's components are not checked
against the table and do not count. Each pin resolves the edition's theme variants, so the
two editions can paint different IDs for one slot.

An edge no ID sets is open: `0.0` below, as the `registry compatibility` row writes it, and `latest`
above. The tables say nothing about a release before the first version the pack carries or after
the last, so an open edge is the absence of a bound rather than a claim about those releases. The
range is `none` when no version can lie in it: an ID no carried version writes, or one ID's start
above another's end.

The range is reported, not enforced. No target is refused for lying outside it: one that does not
write an ID raises its own finding on it, `E_UNKNOWN_ID`, which names the nearest targets that write
it, or `E_STATE_UNMAPPED` ([§10.4](#which-registry-an-unknown-id-is-unknown-to)). The interval does
not say that every version inside it builds, for the reasons
[above](#the-registry-compatibility-row); `buildable targets` does. What the range decides is
whether a declared floor can hold, `E_REQUIRES_CONFLICT`, which `cairn info` prints on stderr for
each edition it reports, with the exit code left alone as for every other figure. A run refused by
an edition's own findings, such as a palette the edition cannot carry, still prints the notes and
the finding, as it does those of `buildable targets`, and its `--format json` failure document
carries only the findings that refused it.

Each ID that sets an edge is named on stderr, at the first place the source names it and once
however often it is painted:

```text
note: hut.crn:5:17: java's inferred range starts at 1.21.4, the first java target that writes `minecraft:pale_moss_block`
```

An ID that sets the upper edge is named the same way, as `ends at V, the last java target that
writes` it, and an ID no carried version writes as `java has no inferred range: no java target
writes` it. Edges that cross add a note with no position, `java has no inferred range: it would
start at X and end at Y`, after the two that set them.

`--format json` carries the row as `inferred_range`, one object per requested edition in the
`--editions` order:

| Field | Carries |
|---|---|
| `edition` | The edition. |
| `min`, `max` | The edges as the text row spells them: a version label, or `0.0` and `latest` when open. |
| `empty` | Whether no version can lie in the range, which the text row prints as `none`. The edges are given either way. |
| `min_ids`, `max_ids` | The IDs that set each edge, as `{id, line, col}` at the first place the source names each. Omitted for an open edge. |
| `undeclared` | The IDs no carried version writes, in the same shape. Omitted when there are none. |
| `conflicts` | One `{floor, ids}` per floor the build is held to that lies above `max` and at or below the newest version the pack carries, in source order: `floor` as [the `buildable targets` row](#why-the-list-is-empty) shapes one, and `ids` as `{id, last_declared, line, col}`, the earliest `last_declared` first. Omitted when there are none. |

### The `edition portability` row

The row counts palette entries, all but `minecraft:air`, which every palette starts with, and
`minecraft:structure_void`, which leaves a cell as the world has it. `minecraft:cave_air` and
`minecraft:void_air` are counted: a palette holds them only where the source names them, and an
edition without them cannot write them. An entry is `unsupported` for one of two reasons:

| Reason | The repair |
|---|---|
| The edition has no such block at all. | Change the material, or the pack's mapping for it. |
| It has the block, but no version's state map has a form for the states the intent carries ([§10.7](#107-java--bedrock-portability)). | Bind the slot to another block, or build for the other edition. |

The first is a question about IDs and the second about states. Only the second can produce
`degraded`: a block that does not exist has nothing to lose detail from.

Because two different repairs hide behind one figure, each counted entry is named on stderr, as
`id[states]` where it has states, with its reason. The ID case is answered as `E_UNKNOWN_ID` answers
an ID no other version of the edition declares: the Bedrock state map where it pairs the ID with a
block, so an entry this edition writes under another ID is reported as that ID with its states
(`unlit_redstone_torch` on Java is `redstone_torch[lit=false]` or `redstone_wall_torch[lit=false]`),
else the `aliases` component where it has a row, or the retired spellings
([§10.4](#which-registry-an-unknown-id-is-unknown-to)), so an entry this edition has under another
name is reported as that name rather than as a dead end, else the block the map writes it as
together with other blocks, where it writes no form of it apart, so `red_bed` on Bedrock is reported
as written as `bed`, without the tokens the pinned answer names, and a `did you mean` where none of
them has one. They are alternatives, not a sequence: a pairing or a row is the pack's word about
which block this is, and printing a distance guess beside it would ask the reader to choose between
them. An entry the edition's `absent` component lists is answered with that row's reason instead,
and none of them runs: the block is the other edition's, so the repair is a block this edition has
or a build for the other ([§10.7](#a-block-only-the-other-edition-has)). Its JSON `reason` is
`no_counterpart`, with the sentence as `detail`. The map and the `aliases` component are asked of
the edition here too: a block or spelling *some* supported version declares is an answer, where a
pinned build would keep only its own version's, and on Bedrock the answer is the newest version's
whose map has one. `--format json` carries them as `edition_portability[].unsupported_entries`, one
element per unit of the count, in palette order. Each carries its `id`, its `states` as `key=value`
pairs, comma-joined, and its `reason`; an element for an ID the edition does not declare also
carries the state map's answers as `mapped` and `shared`, beside `aliases` and `suggestion`.

Both questions are asked of the *edition* rather than of a version, because this row reports across
a whole compatible range. An ID valid for only part of that range is therefore not `unsupported`, as
`stonebrick`, which Bedrock split four ways at 1.21.40. Nor is a canonical token some version writes
under another spelling ([Materials and Themes
§7.3](/spec/materials-themes/#73-mappings-across-version-and-edition)): `@oak_sign` is portable on
Bedrock, which writes it as `standing_sign`. A raw block names the ID it writes ([Materials and
Themes §7.4](/spec/materials-themes/#74-raw-blocks)), so it is asked only of the versions that
declare that ID, and a raw `minecraft:oak_sign` is `unsupported` on Bedrock, where none does.
Whether the version being built has it is what a pinned target answers, as `E_UNKNOWN_ID`, from
`cairn compile --target` or `cairn check --edition E --target V` for the same answer without a build
([§10.4](#104-fail-loud-and-minimum-version-inference)). States are asked the same way, of every
version that writes the block: `cherry_wood[axis=x]` is portable because three versions write it,
although 1.21.40's palette has no form for it, and a build pinned there answers `E_STATE_UNMAPPED`.

#### Which entries degraded, and what they lost

`degraded` is the other figure over entries the command can name, and it is named the same way. The
case is weaker than `unsupported`'s: an entry degrades only where a version drops one of its states,
and the repair is the same each time, a version that keeps it or a material that does not need it,
so a reader is not choosing between repairs. What is identical is "which of the N": `roof-hip`
reports `degraded: 4`, and the only other place that is answered is the build, as
`W_INTENT_DEGRADED`, which is the run this command exists to be read *before*.

The figure weighs each entry alone, so it leaves out the one loss the build reports that turns on
the blocks beside a cell rather than on the entry: a chest half that stands single on Bedrock, its
other half not beside it ([Entities §8.1](/spec/entities/#block-entities)). One entry can stand
paired in one cell and single in another, so only the build, which writes each cell, can say.

Each counted entry is named on stderr and carried in `--format json` as
`edition_portability[].degraded_entries`, one element per unit of the count, in palette order. An
entry is `{id, states, dropped}`:

| Field | Carries |
|---|---|
| `id` | The palette entry's block ID, verbatim as the lowering interned it. |
| `states` | The entry's `key=value` pairs, comma-joined, the same spelling an `unsupported_entries` element uses. |
| `dropped` | One `{key, value, mc_versions}` per intent some version has no form for: the canonical property, the value asked for, and the versions that lose it, oldest first. `key` is a property the pack's `sensitivity` classifies as `missing_state`, or as `derived` where a member wrote it. |

Two lists rather than one under a category tag, and `states` rather than the ID alone. Degradation
is a fact about the *state combination*, not about the block: one ID reaches this list once per
combination that loses something, and `roof-hip`'s four entries are four spellings of
`minecraft:spruce_stairs`. A list keyed by the ID alone would print the same line four times. The
build's `W_INTENT_DEGRADED` names each entry the same way, once per line, as `id[states]` after
the structure's scope, so each warning is distinct and matches the note about the same entry.

`dropped` carries the property and the value rather than the sentence about them, for the reason the
`unsupported` reasons do: a consumer that reads this should not have to parse English to learn which
state was lost. A value the edition *can* express is not a loss and does not appear: a dropped
property at its Java default loses nothing, so `shape=straight` drops without an entry, and neither
does a `derived` one the lowering derived. One a member's material or line wrote is lost at any
value, since Bedrock works it out again from the blocks around it. The prose both the note and
`W_INTENT_DEGRADED` print is the `sensitivity` row's `reason`, written per `key` and the blocks it
covers rather than over the pair, because the sentence for a dropped `shape` talks about stairs and
the one for a shulker box's `facing` about its block entity; for a written `derived` one it follows
``the written `key=value` is not kept:``. The note adds the versions that lose it; the build names
its own target already.

#### A blockstate the pack should have refused is not a figure

Two further failures can reach the state translator: a property the Java block does not have, and a
value outside its domain (`facing=up` on a stair). Neither is an answer about the edition. No
validated registry pack produces either, so each comes from a state literal in the source, which
`E_STATE_DOMAIN` refuses at every pinned target but the range-wide lowering this row reads does not
check ([§10.4](#a-state-is-checked-against-its-blocks-states-at-the-target)), or from a defect in
the pack or in Cairn. A value one version's map holds is no such leak at a version whose map lacks
it, as `instrument=trumpet` is not before 1.26.60: it is canonical vocabulary the older map has no
form for, and counts there like any other state without one.

So they are not a third and fourth reason for `unsupported`. `cairn info` reports **no** portability
figures for an edition whose palette carries one. The counts would still be computable, and they
would read as ordinary portability. A `facing=up` counted as `unsupported: 1` is indistinguishable
from a state no Bedrock version has a form for, which is the one conclusion the reader must not
draw. The command names every such entry on stderr with the translator's own message, whose fix is
to the source blockstate, notes that each is either a state literal in the source or a leak in the
pack or Cairn, and exits non-zero without a row, the way any other finding that refuses the command
does.

The state translator is the only place this can be observed, so the rule is stated for the states
question alone. It is not a licence to answer `unsupported` for a validation gap elsewhere: a figure
computed over a palette a validated pack could not have produced is not a portability answer,
whatever produced it.

### The `respelled` row

Per requested edition, the row names each canonical token that a version the file's floors admit
writes under an ID other than the token's own ([Materials and Themes
§7.3](/spec/materials-themes/#73-mappings-across-version-and-edition)): a rename the pack's
`aliases` follow, a Java block Bedrock's state map writes as one of its own, or the block a meaning
token picks. Each ID is listed once, in source order, or the edition reads `none`. A build whose
theme binds `@chain`, `@oak_sign` and `@cauldron[fluid=water]` reads:

```text
respelled:                 Java: minecraft:chain, minecraft:cauldron   Bedrock: minecraft:chain, minecraft:oak_sign
```

Each token is named on stderr where a theme slot, a selector row or a `path=` binds it, once per ID
written and table, with the versions that write that ID:

```text
note: shop.crn:2:17: `minecraft:chain` is written `minecraft:iron_chain` at java 26.3, 26.4.1, per the registry pack's alias table
note: shop.crn:4:16: `minecraft:cauldron` is written `minecraft:water_cauldron` at java 1.20.4, 1.21, 1.21.4, 26.3, 26.4.1, per the registry pack's meaning table
note: shop.crn:2:17: `minecraft:chain` is written `minecraft:iron_chain` at bedrock 1.26.60, 1.26.70, per the registry pack's alias table
note: shop.crn:3:16: `minecraft:oak_sign` is written `minecraft:standing_sign` at bedrock 1.21.0, 1.21.40, 1.21.60, 1.26.60, 1.26.70, per the registry pack's state map
```

The ID is the one the structure file names, so a token Bedrock writes back under its own ID is not
listed: `@cauldron[fluid=water]` is Bedrock's `cauldron`, with the water in a state. A raw block
names the ID it writes, and a catalog token is the pack's choice rather than the author's, so
neither is listed. A version below a floor is not weighed, since no build writes it, and nor is a
version that refuses the token's states, as `@oak_sign[rotation=99]` is refused by every Bedrock
version.

A lockfile records no spelling: the target and the pack hash it records
([§10.6](#106-provenance-and-lock)) fix every such choice, and this row reads them back for each
version at once.

`--format json` carries the row as `respelled`, one `{edition, tokens}` object per requested edition
in the `--editions` order. A token is `{id, line, col, written}`, and `written` lists each version
that writes another ID, in release order, as `{version, id, through}`, where `through` is `aliases`,
`state_map` or `meanings`. An edition with none has an empty `tokens`.

### The `buildable targets` row

Counters cannot say everything: two entries can be declared by *disjoint* sets of versions and each
answer "the edition has it", leaving the row clean while no single version declares both.

`buildable targets` is the per-version answer. Per requested edition, it lists the supported
versions whose pinned lowering raises no error, with the refusing ones named beside them. It is a
set rather than a `[Vmin, Vmax]` range, because two IDs whose version sets interleave leave a gap a
range would claim.

It is derived by lowering once per supported version, the same check `cairn compile --target` runs.
An entry the `edition portability` row counts `unsupported` for its states is one the edition's
writer cannot carry, so it refuses every version of that edition here as it refuses the compile. An
entry only some versions' maps carry refuses the others alone, through their pinned lowering's
`E_STATE_UNMAPPED`. It
is **not** derived by intersecting the range-wide palette's ID sets, which is unsound: with no
target pinned every material takes its *default* mapping, so a token the target respells is
compared as the wrong ID.

Like the counters, this row reports and does not refuse. `cairn info` exits 0 even for a source no
supported version can build, because the build is the command that refuses it. Each refusing
version's own findings are printed under that version, so an `E_UNKNOWN_ID` never stands without the
target that raised it.

`--format json` carries the row as `buildable_targets`, one object per requested edition in the
`--editions` order: `edition`; `considered`, every version the edition's pack carries, in release
order; `buildable`, those of them whose pinned lowering raises no error, in the same order; and
`reason` beside an empty `buildable` ([below](#why-the-list-is-empty)).

#### Why the list is empty

An empty `buildable` has five causes, and they are not all repaired by the same edit: the
`@requires` line answers two of them, the member that produced no voxels a third, the material the
writer cannot carry a fourth, and whatever the pinned lowering named the fifth. The list alone
cannot tell them apart, so under `--format json` a `reason` accompanies it. The key is **absent**
whenever a version builds, so an ordinary report is unchanged.

`reason` is an object, and every cause that holds is reported. Three of the five are facts about
the **edition**, identical under every release and settled before any release is weighed, so they
are its own fields. The other two differ between releases and sit in a per-version list beside them.
Each field is omitted when it carries nothing.

| Field | Carries | What the author edits |
|---|---|---|
| `unplaceable_floors` | Floors | The `@requires` line. The floor names no release of this edition, so no version can be weighed against it and none is certified. |
| `dropped_scopes` | Scope keys, and `site::SITE::FROM ↔ TO` for a walkway | The member or `connect` row that produced no voxels. It refuses every version before its ID table is consulted, since a partial build is not certified. |
| `states_unmapped` | Palette entries, as `id[states]` | The theme slot bound to that material. The edition's writer cannot carry those states, so it refuses the build at every version. |
| `versions` | Refused targets | One entry per version that refused for a reason of its own. |

Beside rather than instead: a file can declare a floor this edition cannot place *and* use an ID
one of its releases has never had. A shape that reported the first alone would send the author back
for the second after the repair, one cause per run, which is the loop this row exists to close.

`versions` is a **subsequence** of `considered`, not a parallel array. A release with nothing
against it but an edition-wide answer above contributes no entry, so a consumer joins on `version`
rather than by position. Each entry carries its `version` and a `refusal` tag:

| `refusal` | Carries | What the author edits |
|---|---|---|
| `below_floor` | `floors` | The `@requires` line. Only the floors that refuse *this* version: a file declaring several is a file where the repair is one line rather than all of them. |
| `lowering_refused` | `findings` | Whatever the findings name, usually a material or an ID, and it differs per version. |

The two are exclusive, because a version below a floor is never lowered: a floor is a relation
between the source and the target and no ID table changes it.

A floor is `{declared, line, col, declared_by?}`: the floor as the author wrote it, scope and all,
and where it is written. `declared_by` is `{keyword, name}` with `keyword` one of `def` or `theme`,
for a floor a build inherited from a part; it is absent for a floor on the file itself, because the
position already points at the line and the line is the file's.

`findings` are rendered the way [Lint §11.2](/spec/lint/#112-machine-readable-payload) renders a
finding, and are the same findings the run prints under that version on stderr. That section is
unchanged by this row: these ride inside the report rather than in the `{"diagnostics": [ ... ]}`
document, and a report is not a refusal.

The text rows say none of this. `buildable targets: Bedrock: none (1.21.0, 1.21.40, 1.21.60,
1.26.60, 1.26.70 all refuse)` is true for every one of the five causes. Each cause is reported on
stderr as well, though not in the same shape: the two floor causes print a `note:` carrying the
position of the line, a dropped scope prints a `note:` naming the scope and no position, an entry
the writer cannot carry prints a `note:` naming the entry, and a refused lowering prints the
findings themselves under the version, each with its own position. Only the JSON lacks them, and
`reason` fills that gap.

### The `semantic-sensitive` row

The row answers the second axis per requested edition, as `Java: <members>   Bedrock: <members>`:
each member as `name(reason @boundary)`, or `(none)` where the edition has none. A member is listed
when a block it builds is one a `semantic_sensitivity` row of that edition names ([Lint
§11.4](/spec/lint/#114-constraint-catalog)), once for each such row, in the order of the members.
Its name is its `id=`, or its address ([Syntax §5.5](/spec/syntax/#55-ids-classes-addresses)) where
it carries none, so two members that build one block are two entries. The blocks are the ones the
range-wide lowering builds, which the `edition portability` row reads too, so a Bedrock block is
read as every canonical block a version's state map makes of it. `--format json` carries the row as
`semantic_sensitive`, one `{edition, member, reason, boundary_version}` per entry, edition by
edition in the order requested.

The row lists what may change, not where it does. A member is listed whichever side of its boundary
the versions it builds for lie: the row reads the source, and which versions that source is built
for is the other rows' answer. The boundaries are the edition's own versions, so a member is never
listed under an edition for another's boundary; the built-in catalog's are all Java's.

A compile records its target's own answer in the lock's `member_version_sensitivity`, reading the
blocks as that version does, and warns on a recompile for another version of the edition whose
boundary lies between the two ([§10.6](#106-provenance-and-lock)).

### The `recommended test targets` row

The row answers which versions are worth loading a build in to test it, per requested edition, as
`Java: <versions>   Bedrock: <versions>`. It picks from the edition's [buildable
targets](#the-buildable-targets-row), the supported versions whose pinned lowering raises no error:

- the oldest and the newest of them;
- for each boundary of the edition's [`semantic-sensitive`](#the-semantic-sensitive-row) entries,
  the newest of them before the boundary and the oldest at or after it, where some lie on each side.

Each version is listed once, oldest first, in the order of the edition's version table. A source
with no semantic-sensitive member gets its oldest and newest buildable versions alone, and so does
one whose buildable versions lie on one side of every boundary. An edition no version builds gets
`(none)`. `--format json` carries the row as `recommended_test_targets`, one `{edition, versions}`
per requested edition, in the order requested.

The oldest and newest buildable versions are the ends of what the build claims. A boundary between
them is where one source is read two ways, so the row adds the two buildable versions nearest it,
one on each side: the closest pair that shows both readings. A boundary outside them changes nothing
a build of this source meets, and the row leaves it out though the `semantic-sensitive` row lists
the member. A source that builds at every supported version and holds a chest, whose item format
changes at Java 1.20.5, gets `Java: 1.20.4, 1.21, 26.4.1   Bedrock: 1.21.0, 1.26.70`: 1.20.4 and
1.21 lie either side of 1.20.5, and 1.21.4 shows nothing that 1.21 and 26.4.1 do not.

Like the other rows, it reports and refuses nothing. A buildable version it leaves out builds all the
same.

### The `verified target` row

The row reads the lockfile `--lock` names, or `<source>.lock` beside the source when the flag is
absent: the path `cairn compile` writes ([§10.6](#106-provenance-and-lock)). It reports what that
lock records, not what a build would verify today. A lock certifies the build that wrote it, and
reading one builds nothing.

A lock the schema accepts prints its target, whether the source still hashes to its `source_hash`,
and its `cairn_version`:

```text
verified target:           java 1.21.4/DataVersion 4189, source unchanged, written by Cairn 2026.11.0
```

The target is spelled as `W_PREVIOUSLY_VERIFIED_TARGET` spells the lock's side, always led by the
edition, with `block version` in place of `DataVersion` on Bedrock. `source changed` in place of
`source unchanged` means the target was verified for another revision of the file, so the build it
certifies is not this one's. A note on stderr says so, and the next compile that writes this path
rewrites the lock. A lock whose `verified` is `false` names a target nothing verified, and the row
adds `(not verified)` after the target. The compiler never writes one.

A lock valid but for an identifier the current rule refuses, as one an earlier Cairn wrote can be,
is reported all the same: the release that wrote it verified its target. A note names the
identifier, and the next compile that writes this path replaces the lock, as `cairn compile` says
when it reads one.

The compile a note names is `cairn compile` for `<source>.lock`, and `cairn compile --lock <path>`
for a lock `--lock` names: a compile without the flag writes `<source>.lock` and leaves any other
path alone. The path is written as an argument the shell reads back as that path, quoted as
`cairn install` quotes a world it offers ([Cross-version application](#cross-version-application)),
and where no quoting keeps it the note says to compile with that lock path as `--lock`.

A lock the row cannot read prints a placeholder in place of the target, with a `note:` on stderr
naming the path and the cause:

| The lock | Row | JSON `status` |
|---|---|---|
| No file at the path | `(no lock)` | `missing` |
| A `lock_schema_version` above the one this release reads | `(lock schema N, newer than this Cairn reads)` | `newer_schema` |
| A file that cannot be read as UTF-8 text, or a document the schema refuses for any other reason ([§10.6](#106-provenance-and-lock)) | `(unreadable lock)` | `unreadable` |

A note promises only what a compile does. A compile writes a missing lock, so that note names the
compile. A compile replaces a document the schema refuses, so that note names the compile too. A
file that cannot be read can stop the compile from writing there as well, so that note names the
cause alone. A compile refuses a lock one of whose paths names the source, a `--lock` whose file
name ends in `.crn`, a lock path the file system cannot tell from the source or does not take, one
that is or asks for a directory, one whose directory does not exist or is a file, and one with an
entry at either scratch path ([§10.6](#106-provenance-and-lock)), rather than write or replace
anything there, so no note names a compile for such a path: each says what it says of the lock and
stops there, and one more note says why the compile refuses the path and gives the fix the compile's
own refusal gives. Two scratch paths in the way get a note each. For a `--lock` whose fix is another
path, the note also offers leaving the flag out to read `<source>.lock`, unless the compile refuses
that path too.

None of them refuses the command. A lock is the record of an earlier build rather than an input to
this report, so `cairn info` exits 0 with the placeholder in the row, as it does for an edition with
no buildable target. A `--lock` naming a file that does not exist is `(no lock)`, like the default
path, and so is a path through a directory that does not exist or through a file, on every
platform. A lock path a compile refuses is read as any other path is, so one that names the source
reads a document the schema refuses, `(unreadable lock)`. A newer schema is read no further than
its version, because its field names need not mean what this release's do
([§10.6](#106-provenance-and-lock)).

`--format json` carries the row as `verified_target`, an object that always has `status` and
`path`, the lock path as the note prints it, and by `status` also:

| `status` | Also carries |
|---|---|
| `read` | `target` (`edition`, `mc_version`, `data_version`), `verified`, `source_unchanged`, `cairn_version`, and `refused_identifier`, the refusal as the note words it, when the lock records one |
| `newer_schema` | `lock_schema_version`, the version the document declares, and `supported`, the one this release reads |
| `unreadable` | `kind`, `io` for a file that cannot be read as UTF-8 text and `invalid` for a document the schema refuses, and `error`, the cause as the note words it |
| `missing` | nothing more |

### The report in an editor

The language server gives the same answer for a document the editor has open, as the
`workspace/executeCommand` command `cairn.info`. Its one argument is an object: `uri`, the open
document's `file:` URI, and optionally `editions`, the list `--editions` takes, which defaults to
`["java", "bedrock"]` as the flag does. The result is the document `cairn info --format json`
prints for the file at that path: the report, or the `{"diagnostics": [ ... ]}` document where a
finding refuses the run ([Lint §11.2](/spec/lint/#112-machine-readable-payload)). Two inputs come
from the editor rather than a command line:

- The source is the text the editor holds, saved or not, so `source_unchanged` compares the lock
  with that text.
- The lock is `<source>.lock` beside the file, the path `cairn info` reads without `--lock`.

What `cairn info` writes on stderr is not sent: a response has no place for it, and the stderr of a
JSON run is prose outside the contract. Arguments other than that one object, an object the command
cannot read, a document the editor does not have open, a URI that names no file path, or an
`editions` list `--editions` would refuse is answered with an `InvalidParams` error that says which.
A `file:` URI with a host names a UNC path on Windows and no path elsewhere. A run a palette alone
refuses has a document with no element ([Lint §11.2](/spec/lint/#112-machine-readable-payload)),
and no exit code to say it was refused, so it is answered with a `RequestFailed` error carrying the
lines `cairn info` writes on stderr about the palette instead.

### The report in a browser

The [playground](/playground/)'s module gives the same answer for a source held in memory, as the
JavaScript function `info(source, editions)`, where `editions` is the list `--editions` takes. The
source has no path, so no lock lies beside it: `verified_target` is
`{"status": "missing", "path": ""}`, the `(no lock)` of a path that names no file. As in an editor,
what `cairn info` writes on stderr is not answered. An `editions` list `--editions` would refuse,
or an empty one, throws an `Error` that says which.

## 10.6 Provenance and lock

The `.crn` carries the language version it is written against (`@cairn`) and, about targets, only
`@intended_targets`, a hint. `verified: true`, the DataVersion, and the hashes exist only in the
lock, written by the compiler on a successful build. They are never hand-written.

```yaml
# yard.crn.lock (compiler-generated)
lock_schema_version: 1        # revision of this document's own schema
source_hash: sha256:...
cairn_version: 2026.11.0      # the Cairn release that wrote it, as `cairn --version` prints it
target: { edition: java, mc_version: 1.20.4, data_version: 3700 }
inputs: { registry_pack_hash: sha256:..., constraint_catalog_hash: sha256:... }
resolved_ir_hash: sha256:...
verified: true
member_version_sensitivity:
  - { id: yard_water, reason: "cauldron split at 1.17" }
  - { id: pantry, reason: "item format at 1.20.5" }
```

A compile writes the lock next to its source as `<source>.lock` unless `--lock` names another
path, and `cairn info` reads the same path back as its [`verified target`
row](#the-verified-target-row). `constraint_catalog_hash` is the sha256 of the constraint
catalog's text ([§10.3](#103-backend--data-tables)). `member_version_sensitivity` lists what [the
`semantic-sensitive` row](#the-semantic-sensitive-row) finds for the target's edition, reading the
blocks as the target does, and each `reason` is the row's reason and boundary as `<reason> at
<boundary>`.

A compile writes each of its files, every artifact and the lock, through two scratch paths beside
it: the file is written at its path with `.tmp` added and renamed into place, and a file already at
its path is moved aside to the path with `.bak` added until the new one is there. A build that
fails partway puts the directory back as it was. Neither scratch path may already hold an entry,
whether a file, a directory or a symbolic link, since the compile would write through it or delete
it: once lowering has said where each file goes, such an entry refuses the compile, exit 1, before
any artifact or lockfile is written, and the refusal names each entry to move aside. A scratch path
the file system cannot answer for refuses it the same way.

A compile never writes over the source it compiles. No path it writes a file through, the file's
own or either scratch path, may name the source, and every path that reaches the source's file
names it: relative or absolute, through a symbolic link or a hard link, or spelled in another case
or another Unicode normalization where the directory takes it as the same name. The file system
says which file a path reaches, by its device and inode, or on Windows by its volume and file index,
so every link to one file is that file. A path names the source by name when it is the source's own
entry in the source's directory, however it is spelled, and through a link when it is another entry
for the same file.

A `--lock` one of whose paths names the source, such as the source itself, or `notes` when the
source is `notes.tmp`, is a usage error, exit 2, refused before the source is read. Where each
artifact goes is known only once the source is lowered, so an artifact one of whose paths names the
source, such as `hut.nbt` when the source is `hut.nbt` and builds `struct hut`, is refused then,
exit 1, as is `<source>.lock` when a link makes one of its paths the source. Either way the
compile writes no artifact and no lock, and the source is left as it was.

A path that reaches nothing, because a component is missing or is a file, does not name the source.
One the file system cannot answer for, such as a loop of symbolic links or a file it refuses to
open, is never taken for another file: the compile is refused with exit 1 where a path naming the
source would be, before the source is read for a `--lock` and once it is lowered for an artifact or
`<source>.lock`, and the refusal names the path and the file system's answer. A path the file system
does not take, as one whose name is too long, refuses the compile the same way, and the note asks
for one it takes: a shorter `.lock` path for a lock, and for an artifact a shorter name for the
struct, site or place it holds, or an `--out` naming a directory it fits in.

Each refusal's note gives a fix that works for the way the path names the source. A path that names
it by name takes another name: a `.lock` path for a `--lock`, and for an artifact an `--out` naming
another directory, or a source name ending in `.crn`, which no artifact has. A path a link makes the
source has such a name already, so its note says that a link makes them one file and gives a path
elsewhere: a `.lock` path elsewhere for a lock, an `--out` naming another directory for an artifact.
A note under a `--lock` offers leaving the flag out only when the compile would write
`<source>.lock`.

A `--lock` whose file name ends in `.crn`, in any case and with any trailing dots and spaces, which
Windows drops from a file name, is the same usage error, exit 2 before the source is read, whatever
file it names or none: a lock is never a source, and `other.crn` is most likely `other.crn.lock`
that a shell completed only as far as the source's name. Its note gives that path with the trailing
dots and spaces dropped and `.lock` added.

A compile makes the `--out` directory when it is missing, with each missing directory above it,
before it works out where its files go. A compile refused or failed at any later step removes the
directories it made, so it leaves no empty directory behind. An `--out` that is a file, or lies
under one, is refused with exit 1 before any directory is made. A compile makes no other directory,
so a lock whose directory does not exist once `--out` is made, or is a file, refuses the compile
with exit 1 before any file is written. Where that directory is a file or lies under one, the note
says to give `--lock` a path in a directory; otherwise it says to create the directory, or to give
`--lock` a path in one that exists. A lock path that is a directory, ends in a separator or names no
file is refused the same way. The note gives a `.lock` path inside the directory, or the path
without its separator when that ends in `.lock`, and for a directory at `<source>.lock` it says to
move it aside.

`resolved_ir_hash` is the core of reproducibility: it fixes the IR after macro expansion, default
filling, and address assignment. The `members` record of each member that built a cell or placed an
entity, a struct's `circuit` included, carries the address the compiler gave its line ([Syntax
§5.5](/spec/syntax/#55-ids-classes-addresses)) and its geometry ([Entities
§8.2](/spec/entities/#82-anchor-conventions)). A change that moves one of those addresses, such as a
member added ahead of others of its role on its wall, moves the hash as a change to what is built
does. The address of a member that builds no cell and places no entity, such as a `level`, is not
recorded, and reaches the hash only as a step of the addresses of the members under it.

`lock_schema_version` leads the document so a reader can decide whether it understands the rest
before parsing it. Version `1` is the shape above plus two keys written only when they are
non-empty: `placements`, each `place` row's resolved origin and extent, and `walkways`, each
`connect` row's resolved strip and path material. A document omitting `lock_schema_version` is
version `1`. A document declaring a higher version is refused rather than read as if the field
names still meant the same thing. Keys the schema does not declare are refused wherever they
appear.

Versions count from `1`, so a document declaring `0` is refused. So is a value no compile writes: a
`cairn_version` that is not a release (`YYYY.M` or `YYYY.M.PATCH`), an `mc_version` that is empty or
holds a character outside printable ASCII (the space to `~`), a `path_material` that is not a block
ID, or a hash whose hex digits are not lower case. Every version table spells its labels as versions
([§10.4](#which-labels-a-floor-may-use)), so in printable ASCII, and the registry pack loader
refuses a table with a label that does not. A lock is often received rather than written locally,
and `cairn info` prints both versions inside one row of its report, where a line break would let the
lock add a row of its own and a bidirectional control would reorder what the row shows. For the same
reason, the note `cairn info` and the warning `cairn compile` print for a document the schema
refuses quote the key or value they name with each control, format and whitespace character other
than a space written as its escape, such as `\n` or `\u{202e}`. An identifier the lock records is
refused when it holds a format character, as `E_INVALID_PLACE_ID` refuses one in a source, and a
`def` or `theme` when it is not a name a source can spell: ASCII letters, digits and `_`, no digit
first, and neither `true` nor `false`. `source_hash` is compared as text, so one spelled in upper
case would read as a source that changed.

When the reader refuses a document for one of its values, the refusal names that value by its path
in the document, such as `target.data_version` or `placements[0].origin[1]`, and the line and column
where the value starts. A value under one of YAML's own tags is read as the tag types it, so
`!!int "5"` is a whole number and `!!str 5` is text, and a tag the value cannot carry, such as
`!!bool 5`, is refused as YAML refuses it. An unquoted value is typed as YAML types it too, so
`mc_version: 26.3` holds a number where text belongs; a compile quotes such text. Any other value of
the wrong kind, one under a tag of the document's own such as `!foo 5` included, is refused saying
what the field holds in the terms of this section: an edition is `java` or `bedrock`, a hash
`sha256:` followed by 64 lower-case hex digits, a `cairn_version` a release, an `mc_version`
printable ASCII, a `verified` `true` or `false`, a `lock_schema_version` or `data_version` a whole
number, and an `origin` or `dims` three whole numbers, each number with the range it is read in. A
mapping or a list under a tag of the document's own is refused as well. A tag written whole, as
`!<foo>`, or through a `%TAG` prefix is the document's own unless it names one of YAML's. A hash,
which is read as text, is refused for the first thing it breaks: the prefix, the count of digits, or
the first digit that is not lower-case hex.

Recompiling for a different target shows the difference from the verified one loudly:

```text
$ cairn compile yard.crn --edition java --target 1.21.4 --lock yard.crn.lock
W_PREVIOUSLY_VERIFIED_TARGET: verified for 1.20.4/DataVersion 3700, now 1.21.4/4189.
W_SEMANTIC_SENSITIVITY: 1 member may resolve differently: pantry (item format at 1.20.5)
```

The second warning names the members of this build whose boundary lies between the version the lock
records and the target, each with the boundaries it crosses. 1.20.4 and 1.21.4 lie either side of
1.20.5 alone, so `yard_water`'s 1.17 is not named. It reads this build rather than the list the lock
recorded: that list carries no boundary to weigh, and may name members the source no longer builds.
Across editions it names no member, since two editions' versions are not ordered against each
other. A lock whose version is neither a row of the edition's table nor a pre-release of one has
every sensitive member named, since where it stood cannot be told.

A lock whose `verified` is `false` names a target nothing verified, so
`W_PREVIOUSLY_VERIFIED_TARGET` words it as [the `verified target` row](#the-verified-target-row)
does:

```text
W_PREVIOUSLY_VERIFIED_TARGET: recorded for 1.20.4/DataVersion 3700 (not verified), now 1.21.4/4189.
```

The second warning still names the members whose boundary lies between the version that lock
records and the target.

## 10.7 Java / Bedrock portability

Derivation rules are edition-specific: **`intent_state` is neutral, and the blocks it resolves to
differ by edition**. The contract is "from the same intent, resolve the nearest legal representation
per edition", not "guarantee the same result".

```yaml
intent_state: { facing: east, shape: inner_left }                       # edition-neutral
written:
  java:            { facing: east, half: bottom, shape: inner_left }
  bedrock 1.21.60: { weirdo_direction: 0, upside_down_bit: false }      # no shape → corners don't join
  bedrock 1.26.60: { minecraft:corner: inner_left, weirdo_direction: 0, upside_down_bit: false }
```

Lowering records each member's `resolved_state` for the target it lowers at
([Blockstate Model §6.2](/spec/blockstate/#62-intent_state-and-resolved_state)): its block IDs are
the ones that target resolved, a theme's edition variant included, and its state names and values
are the canonical vocabulary's, which are Java's
([Materials and Themes §7.2](/spec/materials-themes/#72-canonical-vocabulary)). The Bedrock rows
are what the Bedrock writer maps those states to as it writes, through the pack's state map for the
target version ([Folding the matrix](#folding-the-edition-version-matrix)), so the record never
shows them. A property the entry leaves out takes its Java block's default. A waterlogged entry
holds water in the `.mcstructure`'s second layer, and so does a block the map lists `in_water`, such
as `kelp`, which Bedrock keeps only under water.

When a resolved difference becomes a visual or functional one, the build says so. `themed-tower`'s
eave stair is `shape=outer_left`, which Bedrock 1.21.60 has no state for:

```text
$ cairn compile examples/themed-tower.crn --edition bedrock --target 1.21.60
warning[W_INTENT_DEGRADED]: struct::keep: minecraft:dark_oak_stairs[facing=south,half=top,shape=outer_left]: this Bedrock version has no stair `shape` state; its stairs render straight, so corners show visual gaps
```

A state the target's map has no form for at all, rather than one it drops, refuses the build with
`E_STATE_UNMAPPED` at the member or walkway that built it ([Lint](/spec/lint/)): writing it bare
would silently become the block's default. A pair the version's `refused` list names is refused
this way even written bare, and the note names the versions whose maps carry the states. A value
only another version's map holds, as `noteblock[instrument=trumpet]` is before 1.26.60, whose maps
follow Java releases without it, is outside the block's states there, so it is `E_STATE_DOMAIN`
naming those versions instead ([§10.4](#a-state-is-checked-against-its-blocks-states-at-the-target)).
On a raw block, a property or value the ID's own Java block lacks but another Java block written
under the same ID holds is in the block's states there, so states that mix the two blocks', as
`oak_hanging_sign[rotation=0,facing=north]` mixes the standing hanging sign's `rotation` with the
wall hanging sign's `facing`, are `E_STATE_UNMAPPED`, naming the blocks that hold that property or
value. A canonical token's literal is still checked against its own Java block's states
([§10.4](#a-state-is-checked-against-its-blocks-states-at-the-target)), so
`@oak_hanging_sign[rotation=0,facing=north]` is `E_STATE_DOMAIN`.

The canonical vocabulary absorbs only ID, state, and serialization differences. **Concept absence
and game-behaviour differences are not absorbed.** The cases that cannot be:

- blocks only one edition has ([below](#a-block-only-the-other-edition-has))
- display entities (absent on Bedrock; [below](#a-block-only-the-other-edition-has))
- stairs `shape` on Bedrock before 1.26.60 (no such state there)
- armor_stand pose
- redstone propagation
- item components ↔ Bedrock item NBT
- light block internal behaviour

### A block only the other edition has

Some blocks of one edition have no counterpart in the other under any ID: Bedrock's world-building
blocks (`allow`, `deny`, `border_block`), its Education Edition blocks and chemistry, its
item-frame blocks, which Java places only as entities, its technical placeholders (`info_update`,
`unknown`) and the unused variants it keeps as blocks of their own (`deprecated_anvil`), and Java's
test-framework blocks (`test_block`, `test_instance_block`). They are not renames, which the
Bedrock state map or `aliases` answers ([§10.4](#which-registry-an-unknown-id-is-unknown-to)), and
the block tables cannot tell them from one: Java's `snow_block` is Bedrock's `snow`, and Java's
`comparator` is Bedrock's `powered_comparator` and `unpowered_comparator`, so a diff of the two
tables would call each of them absent. Each pack therefore lists the other edition's blocks it
lacks by hand, in an `absent` component, each row with the sentence a diagnostic prints for it:

```json
{ "ids": ["border_block"],
  "reason": "the border block, which Bedrock uses to wall players in; Java has no such block" }
```

The loader refuses an `absent` ID that the pack's own `blocks` declare at some version, under that
spelling or another of its `aliases` group, since the edition then has the block.

The component's `entities` lists the other edition's entities a member places that the edition has
no counterpart for, in the same rows: Bedrock's lists the display entities. A member that places
one is `E_PARITY_UNSUPPORTED` at its line in a build of that edition, pinned or not, with the
pack's reason, and the notes ask for the next step down the hierarchy below: a `hologram` for
floating text, or a block or an `item_frame`, which both editions have ([Entities
§8.1](/spec/entities/#displays)). A `spawn` whose `type=` names one is such a member. It is already
the escape hatch, the last step of that hierarchy, so a further note asks for the `@edition` guard
of the edition that has the entity ([below](#an-edition-guard-holds-the-escape-hatch)).

A semantic member whose `mat_slot=` resolves to such a block, a key a `theme` selector row binds to
one, and a `connect … path=` that does, is `E_PARITY_UNSUPPORTED` ([Lint](/spec/lint/)) at the
token, at a pinned target of the edition that lacks it. The block is no typo, so no nearest ID is
offered. The notes give the pack's reason and what to write instead. For a member, that is a step
down the hierarchy [below](#writing-an-alternative): a per-edition theme that binds the slot to a
block each edition has, or a `raw_block` under the other edition's `@edition` guard. Neither is open
to a walkway, since `path=` names its block with no slot to bind and nothing a guard holds builds in
a `site` body ([§10.7](#an-edition-guard-holds-the-escape-hatch)). So for a `path=`, the note asks
for a block both editions have, or an abstract token each edition's materials catalog maps. For a
selector row, it asks for the row in a per-edition theme that binds the key to a block each edition
has, or for a block both editions have. For a slot a furniture library def reads, it asks for the
per-edition theme alone, since none of the def's lines is in the file for a guard to hold
([Components, Editing, and Multi-building
§9.1.2](/spec/components-editing-sites/#912-the-furniture-library)).

A `raw_block` or `raw_fill` that names such a block is `E_UNKNOWN_ID`, since a raw ID is
edition-specific by nature, with a note giving the pack's reason and naming the guard that would
keep the line. An ID the pack's own mapping reached stays `E_UNKNOWN_ID` too, with the reason and
no guard: the mapping is the pack's to fix, and no line of the source is.

Like `E_UNKNOWN_ID`, the finding needs a pinned target
([§10.4](#which-registry-an-unknown-id-is-unknown-to)). `cairn info`'s `edition portability` row
answers an entry the edition's `absent` lists with the same reason
([§10.5](#the-edition-portability-row)).

### Writing an alternative

`@edition` conditionals in the semantic layer are forbidden. When an alternative is needed, work
down this hierarchy:

1. Use a closed semantic primitive (neutral). If it is not representable, fail loud with
   `E_PARITY_UNSUPPORTED`.
2. Fall back via **slot + per-edition theme**, resolving a `floating_text` slot to `text_display`
   on Java and a glowing sign on Bedrock.
3. Only at the escape-hatch layer, guard with `@edition`. Raw IDs and NBT are edition-specific by
   nature.

```
@requires bedrock version>=1.21.40   # the Bedrock branch below is spelled for the flattened ids

theme shop_java:
  slot stone         -> @cobblestone
  slot floating_text -> text_display scale=2.0

theme shop_bedrock:
  slot stone         -> @cobblestone
  slot floating_text -> sign glowing=true   # Bedrock fallback

struct shop size=9x7
  floor    mat_slot=stone
  walls    mat_slot=stone height=4
  hologram id=shop_sign at=4,1,2 text="Weapon" mat_slot=floating_text   # a neutral semantic line
  @edition java
    raw_block mat=minecraft:light[level=15] at=4,3,4
  @edition bedrock
    raw_block mat=minecraft:light_block_15 at=4,3,4
```

A `hologram` is floating text that each edition builds its own way: it is built as the member
form its `mat_slot=` binds. A `slot` row binds a member form by its bare word, `text_display` or
`sign`, with the keys the form takes after it, `billboard=` and `scale=` for a text display and
`glowing=` for a sign ([Materials and Themes
§7.1](/spec/materials-themes/#71-slots-as-dependency-injection)). The hologram's line writes its
`text=` and places it, and its `at=`, `offset=`, `y=` and `facing=` place it as they place the
member it is built as: a text display stands where its line says ([Entities
§8.1](/spec/entities/#displays)), and a sign stands on the block under it or hangs on a wall as a
`sign` line's does ([Blockstate Model
§6.1](/spec/blockstate/#61-derive-by-default-promote-on-override)). A key the form does not take
is `E_UNKNOWN_ARGUMENT` at the slot row. A hologram whose slot binds a block is `E_INVALID_MEMBER`,
and so is a member of another keyword whose slot binds a member form, since only a hologram is
built as one. A hologram built as a text display in a Bedrock build is `E_PARITY_UNSUPPORTED`,
and its note asks the Bedrock theme to bind the slot to `sign`.

The snippet builds on both editions. Java's build stands a text display at 2 scale on the floor and
lays the light block its guard holds; Bedrock's stands a glowing sign there, the text on its front,
and lays Bedrock's light block. `E_PARITY_UNSUPPORTED` is raised where a member is bound to a block
only the other edition has, or places an entity only the other edition has
([above](#a-block-only-the-other-edition-has)). The `edition-fallback` example takes the second step
for a block, a per-edition theme binding a sign each edition has, and `trading-post` takes it for a
hologram.

### An `@edition` guard holds the escape hatch

A guard is a line of its own: `@edition`, then `java` or `bedrock`, and nothing after it. The lines
it guards are indented one level under it, and it stands in a `struct`, `def` or `site` body, or in
the body of a member there. It shares the sigil with the file directives but is not one. The items
of a file are edition-neutral, so a guard at top level is `E_PARSE`, and so is one in a `theme`
body, where the `NAME_java` and `NAME_bedrock` variants say what differs
([below](#the-build-picks-the-variant-not-the-source)). A guard that names no edition or another
word, takes anything after its edition, holds its lines in braces or has nothing indented under it
is `E_PARSE` too. A guard does not nest: the one around it already picks the edition, so a guard
directly under a guard is `E_PARSE`. Deeper down, a line is judged by the line it stands under, as
it would be outside the guard: a member under a line of the escape-hatch layer, guarded again or
not, is `E_UNSUPPORTED_NESTING`, and anything under a refused line goes with that line. A guard
further down, under a line that is not refused, judges its own lines as any guard does.

A guard opens no scope. Its lines are read as if written where the guard stands, so one under a
`level` takes the level's `y=`, and a line of the escape-hatch layer gets every check under a guard
that it would get outside one. What the guard adds is the edition whose build keeps the line.

What it may hold is the escape-hatch layer: `raw_block`, `raw_fill` and `raw_repeat` ([Materials and
Themes §7.4](/spec/materials-themes/#74-raw-blocks)), `spawn`, which places any entity by its id
([Entities §8.1](/spec/entities/#standing-entities)), and the Tier 0 parts of [Redstone
§14.1](/spec/redstone/#tier-0-parts): `repeater`, `comparator`, `redstone_torch` and
`redstone_dust`. An entity's line that writes an `nbt={...}` compound belongs to that layer too, and
stands under the guard of the edition whose fields the compound spells ([Entities
§8.1](/spec/entities/#81-two-tiers)); the same line without one is a semantic member. Any other
member, and a `logic` or `assert` line, is `E_SEMANTIC_IN_EDITION_GUARD` ([Lint](/spec/lint/)), once
at the outermost such line, taking anything indented under it along. So is a `logic` or `assert`
line under a guarded line of that layer, which outside a guard would still reach redstone synthesis.
No build and no other check reads a refused line or what goes with it, so it draws that finding
alone. An edit that selects no member, and would select such a line or one indented under it were
every guard's lines written outside it, is not `E_EDIT_UNMATCHED` either: the finding carries a note
at the edit ([Components, Editing, and Multi-building
§9.2](/spec/components-editing-sites/#92-editing-model)). A `connect` end whose port id is on such a
door or window, and on no member a build reads, is noted the same way in place of
`E_UNRESOLVED_PORT` ([§9.3.5](/spec/components-editing-sites/#935-ports-and-connect)). A line of
that layer in a `site` body is `E_MISPLACED_MEMBER`, with a guard around it or not, so a guard there
holds nothing that builds.

A pinned build keeps the lines under its own edition's guards and drops the other edition's, with
the `trade` lines of each villager it drops ([Entities §8.1](/spec/entities/#standing-entities)),
and each `raw_repeat` whose raw members it all drops, since that repeat has nothing to write there.
`cairn compile --edition java` builds the snippet's `minecraft:light` and never builds
`light_block_15`. Lowering that pins no edition keeps neither: `cairn lower` without `--edition`
prints the edition-neutral pivot, so it leaves every guarded line out, with what goes with it, and a
note says how many guarded lines it leaves out. It still reports what each edition's branch finds on
the lines it leaves out, and exits 1 on an error there.

Two lines under guards for different editions never build together, so they may share an `id=`.
A guarded line and an unguarded one, or two under guards for one edition, are both built by that
edition and are `E_DUPLICATE_ID`.

A `cairn check` that pins no edition checks both branches. Each edition's resolution and lowering
keep that edition's guards, and a finding whose span, or one of whose notes' spans, is on a line
under that edition's guard is that edition's verdict, reported as it is for a line only one
edition's theme variant reads ([Lint §11.3](/spec/lint/#113-error-vs-warning)). Resolution pins no
variant on either branch, so it binds each theme as it would in a source with no guard.
`cairn info`'s portability and buildable-target rows ([§10.5](#105-which-version-is-it-for-has-three-answers))
are per edition already, so each counts its own edition's branch and none of the other's.

### `@edition` pins an edition, not a version

The guard settles which branch is built and nothing else. The id inside it is still checked against
the one `(edition, version)` the compile pinned
([§10.4](#104-fail-loud-and-minimum-version-inference)), so where an edition respells a block
inside its own supported range, `@edition bedrock` names the branch and the file's floor names the
spelling.

Bedrock's light block is that case, and it is why the snippet above carries a floor. 1.21.0 spells
the block `light_block` and carries the level beside it as a `block_light_level` state; 1.21.40
promoted the level into the id, so 1.21.40 and 1.21.60 spell the same block `light_block_0` …
`light_block_15` and have no id named `light_block` at all. The `aliases` row holding all of those
spellings together ([§10.4](#104-fail-loud-and-minimum-version-inference)) answers the diagnostic
and not the source. Its answer is the closed set the pinned target declares: a raw `light_block`
against Bedrock 1.21.60 comes back as all sixteen levels. A set of sixteen is not a spelling.
Picking one of them is the silent substitution that section forbids, so it stays the author's to
do. Writing the branch for one of the two shapes is doing it, and the floor is what says which shape
that is. Being scoped, it is inert on the Java build ([§10.4](#a-floor-may-name-its-edition)),
which the other branch serves. A slot bound to the canonical token `@light[level=15]` needs neither
guard nor floor, since each version's state map writes it as that version spells the block
([Materials and Themes §7.3](/spec/materials-themes/#73-mappings-across-version-and-edition)); a
raw block is the escape hatch from that mapping, so it names one spelling and is checked as written.

Leaving the floor off is loud rather than wrong: `light_block_15` against Bedrock 1.21.0 is
`E_UNKNOWN_ID`, since the check is per version. The floor adds two things. One is a different
refusal: with it, the same command is `E_VERSION_CAP`, which points at `--target` and the floor
rather than at the block, since a compile checks no id at a target its floors refuse
([§10.4](#the-declared-floor-is-enforced)). The other is a declaration: the version half of what the
branch is for, written where the rest of the file's constraints are, and the half the other headers
can be read against. A file floored at 1.21.40 whose `@intended_targets` names 1.21.0 is
`E_INTENDED_TARGET_CAP` at `cairn check` ([§10.4](#the-hint-is-weighed-against-the-floor)), before
any target is picked; the same file without the floor says nothing until one is. A build that must
serve both spellings is two builds: there is no version conditional to pair with `@edition`.

### The build picks the variant, not the source

`theme NAME_java` and `theme NAME_bedrock` declare two variants of the logical theme `NAME`. A
`--edition` pin binds that edition's variant, falls back to an unsuffixed `NAME`, and stops there.
Binding the *other* edition's variant would route its slot values into this edition's output, which
is the silent substitution [§10.4](#104-fail-loud-and-minimum-version-inference) forbids. When
neither exists the compile stops with `E_THEME_VARIANT_MISSING` rather than building the requested
extent out of air.

`place ... theme=NAME` names the **logical** theme and follows exactly that rule, so one site places
the same def under whichever variant the build needs. Naming a variant there
(`theme=shop_bedrock`) still resolves: the pin binds the variant it selects, and
`W_THEME_VARIANT_REBOUND` says which was bound instead. The neutral spelling is still what the
semantic layer is meant to carry.

With no `--edition` pin, nothing re-picks a variant the author named. A declared name binds
verbatim. A name written *without* a suffix resolves through the same unpinned order the
module-level pick uses ([Materials and Themes
§7.1](/spec/materials-themes/#71-slots-as-dependency-injection)). A name written *with* a suffix
the module does not declare is `E_UNRESOLVED_THEME_REF`.

### Cross-version application

Asymmetric by design:

- **Downgrade** (new-version NBT → old-version world) is a hard error. Unknown components cause
  crashes and corruption.
- **Upgrade** (old-version NBT → new-version world) is a loud warning plus a DataVersion stamp, and
  depends on DFU. It requires an explicit `--allow-cross-version`.

`cairn install` is the command that applies a structure file to a world, and it enforces both
rules. It compares the `DataVersion` a Java structure file is stamped with against
`Data.DataVersion` in the world's `level.dat`, and names the world's release by
`Data.Version.Name`. A structure newer than the world is `E_CROSS_VERSION_DOWNGRADE`, and
`--allow-cross-version` does not change that. One older than the world is `E_CROSS_VERSION_UPGRADE`
unless `--allow-cross-version` is given; with it the file is installed, and
`W_CROSS_VERSION_UPGRADE` says that the game will upgrade it. The fix either refusal names is the
one [§10.2](#102-language-contract-recompile-dont-transcode) gives: recompile the source at the
newest target no newer than the world, and install what that builds with `--allow-cross-version`
when the target is still older than the world. Where no target fits, the fix says what does. For a
world older than every target Cairn builds for, it is to open the world in the oldest target's
release, which upgrades the world, and install again. For an older structure with no target after
its version and no newer than the world, recompiling gains nothing, so the fix is
`--allow-cross-version` alone, and with the flag given the warning names no fix.

The stamp is the file's own `DataVersion`, the one its build wrote, and the file is installed byte
for byte. The game reads the stamp to learn which version the blocks were written for, and
DataFixerUpper upgrades them from there as the game loads them. Stamping the world's version
instead would tell the game that nothing needs upgrading, and a block renamed in between would load
as air. A file with no integer `DataVersion` is refused as `E_STRUCTURE_UNREADABLE`, since the game
would read it as older than any release Cairn targets.

`cairn install STRUCTURE... --world WORLD` copies each file into the folder the world's version
loads generated structures from, where `/place template <namespace>:<name>` and a structure block
load it: `generated/<namespace>/structure/<name>.nbt` in a world saved at `DataVersion` 4774
(26.1 Snapshot 6) or later, and `generated/<namespace>/structures/<name>.nbt` in one saved before.
The name is the file's name without `.nbt`, or `--name` for a single file, and may hold `/` between
folders. The namespace is `--namespace`, by default `minecraft`, the one the game reads an id
without a namespace in. The game loads an id only when neither part is empty and both hold only
`a`–`z`, `0`–`9`, `_`, `-` and `.`, with `/` in the name, and it refuses an empty folder name, a
folder name that ends in `.`, and a folder or file name that Windows reserves for a device, so any
other id is `E_INVALID_STRUCTURE_ID`: `Cottage.nbt` installs with `--name cottage`. A name that
ends in `.nbt` is `E_INVALID_STRUCTURE_ID` too: the game adds `.nbt` to a name itself, so
`--name cottage.nbt` would be loaded as `minecraft:cottage.nbt`. A world open in the game keeps
each structure it has looked up until `/reload`, so a file installed under an id it has already
looked up is read after that.

A file already at the path is `E_STRUCTURE_EXISTS` unless `--replace` is given, and a folder there
is `E_STRUCTURE_EXISTS` even with it. The file is written beside the path with `.tmp` added, and a
file it replaces is moved aside with `.bak` added until the new one is in place, so a file at either
of those paths is `E_STRUCTURE_EXISTS` too, with or without `--replace`. A path the world cannot
take, because a file stands where one of its folders goes or a folder on it cannot be read or
written, is `E_WORLD_UNWRITABLE`, whether the checks find it or the write does. The checks try each
path by making the first entry its write makes, the outermost folder missing on it or, when every
folder is there, the file with `.tmp` added, and removing that entry again, so they find a folder
the install may not write; an entry they make but cannot remove again is refused too. A write that
fails once they pass, as on a full disk, is found by the write alone, and is `E_WORLD_UNWRITABLE` as
well. A world folder with no `level.dat`, or one whose `level.dat` cannot be read, does not decode
or records no `DataVersion`, is `E_WORLD_UNREADABLE`, and a file that is no Java structure is
`E_STRUCTURE_UNREADABLE`, whose fix for a `.litematic` or `.schem` is to compile its source to the
`.nbt` the game loads, at the newest target no newer than the world where there is one. For a folder
with no `level.dat`, the world the refusal offers, the first one inside the folder or the one beside
it spelled nearly as it is, is written as a `--world` argument the shell reads back as that folder:
bare when it holds only letters, digits and `/._-` (and `\` and `:` on Windows), and otherwise in
single quotes, with each `'` written `'\''`, or on Windows in double quotes. A path that starts with
`-`, which `cairn` would read as a flag, is written from the current folder, as `./-castle`, or
`.\-castle` on Windows. PowerShell and `cmd` both read a Windows path back from double quotes unless
it holds `$`, a backtick, `%` or a curly double quote, or ends in `\`, and no quoting they share
keeps one that does. Such a path, and one that is not UTF-8 text, which a message cannot spell, is
offered as the folder alone, not as an argument. A world is often received rather than made locally,
so every message quotes the release its `level.dat` names and the paths in its folder as a finding
quotes an id ([Lint](/spec/lint/)), and in a path writes `\` as `\\`, so that no folder's name reads
as another's escape; on Windows, where `\` separates folders, only a path that holds an escape
doubles it. A path that would change the line it is written in, by a control character, a line or
paragraph separator (U+2028, U+2029) or a bidirectional control, is no argument either. Its escape
names no folder, so the fix is to rename the folder. A `--world` that names a `level.dat` is offered
the folder it is in on the same terms. Every file is checked before any is written, and the run
reports each refusal it finds. The files are written together, so a run that refuses one installs
none, and `--dry-run` checks the same, exits as the run would on what the checks find, and installs
nothing.

`cairn install` installs into Java worlds only: a Bedrock world, which its `level.dat` header marks,
and a `.mcstructure` file are `E_INSTALL_EDITION_UNSUPPORTED`. A Bedrock world keeps the structures
it saves in its database, not as files in its folder, so there is no file to place, and there is
no `DataVersion` to compare. The block-state version a `.mcstructure` carries is shared by several
releases ([§10.1](#101-the-target-is-a-compile-time-parameter)), so it cannot say whether a
structure is newer than a world. A `.mcstructure` reaches a Bedrock world through a structure
block's Import button, which the Windows game has, or through a behavior pack's `structures` folder,
which `/structure load` reads ([Put it in your world](/worlds/#bedrock-edition)).

#### Installing a site

With `--lock LOCK`, the lockfile the site's structure files were written with, the run also installs
a function for each site the lock records. The function `<namespace>:<site>` holds one `place
template` line for each of the site's files, placements before walkways, each at the origin the lock
records, relative to where the function is run ([Components
§9.3.6](/spec/components-editing-sites/#936-placing-a-site)). `/reload` loads it into an open world,
and `/function <namespace>:<site>` builds the site. The game places no structure in chunks it has
not loaded, so the chunks of a site wider than the view distance are loaded first, as `/forceload
add` does.

Functions are kept in a data pack named `cairn`: `datapacks/cairn/data/<namespace>/function/` in a
world saved at `DataVersion` 3946 (24w21a) or later, and `functions/` in one saved before. Its
`pack.mcmeta` is written when the pack is not there, and left as it is when it is.

Every structure file of every site the lock records has to be given to the run, each spanning the
blocks the lock records for it. A file missing, or one of another size, is `E_SITE_FILE_MISMATCH`,
since the positions are those of another build. A lock that is missing or cannot be read is
`E_LOCK_UNREADABLE`, and `--lock` with the lock of a source that has no `site` is refused as a
misuse. A site whose name is no id the game loads is `E_INVALID_STRUCTURE_ID`. The function's path
is held to the rules a structure's is, and the files, the functions and the pack are written
together or not at all.

Not every build needs to be edition-portable. The compiler's job is to state what breaks
portability.

## 10.8 Compatibility tier of Cairn's own surfaces

The `(edition, version)` axis above covers what Cairn *emits*. The orthogonal axis is what Cairn
promises about its own evolution: `.crn` syntax, the lockfile, the CLI flags, the Rust API. CalVer
has no "major" axis to read those promises off, so they are spelled out in
[Compatibility Tiers](/spec/compatibility/). A `Stable` surface gives one release of `W_DEPRECATED` lead
time, a code reserved until the first deprecation adds it; an `Evolving` surface can change in any
monthly minor; `Internal` makes no promise.

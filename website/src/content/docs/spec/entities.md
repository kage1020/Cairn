---
title: "8. Entities"
description: Paintings, item frames, armor stands, villagers and displays, where an anchor puts them, and the constraint checks.
---

## 8.1 Two tiers

Opening up `nbt={}` for everything would destroy theming, editing, linting, and version tolerance.
So important entities are **structured**, which lets them ride the named-member editing model.

The promotion criterion: an entity with attributes you want to edit, or attributes that absorb
version differences, is structured. Only one-off special NBT escapes through `nbt={}`.

- **Structured, first-class**: `sign` and `bed`, which are blocks with a block entity, `painting`
  and `item_frame`, which hang on a face, `armor_stand` and `villager` (plus `trade`), which stand
  on a floor, and the displays `text_display`, `block_display` and `item_display`. A `hologram` is
  built as a text display or a sign, whichever its edition's theme binds ([Versioning and Editions
  §10.7](/spec/versioning-editions/#writing-an-alternative)).
- **Generic fallback**: `spawn type=<entity> at=... [nbt={...}]` for any other entity.

Each is a keyword. `sign` and `bed` are set as [Blockstate Model
§6.1](/spec/blockstate/#61-derive-by-default-promote-on-override) says, and the entities as the
sections below say. Every entity is placed by its line's `at=`, the way a fixture is: by a wall,
`at=<side>.outside` or `at=inside.<side>` with `offset=` and `y=`, or at a coordinate triple,
`at=x,y,z`. A line that places none, one whose `at=` is missing or of another form, is
`E_INVALID_MEMBER`, and an `at=` the wall or the struct cannot hold is refused or deferred as a
chest's is ([Blockstate Model §6.1](/spec/blockstate/#61-derive-by-default-promote-on-override)).
Each member places one entity, which a later member does not build over: an entity takes no cell
from a block, nor a block from it.

```
villager      id=trader at=inside.back offset=3 y=1 profession=librarian level=master
trade villager=trader buy=emerald count=24 sell=enchanted_book enchant=mending
text_display  id=holo   at=4,3,2 text="Inn" billboard=fixed scale=1.5
block_display id=model  at=2,2,2 mat_slot=lamp scale=0.5
item_display  id=trophy at=5,1,2 facing=east item=diamond_sword
@edition java
  spawn id=cat type=cat at=1,1,1 nbt={variant:"minecraft:black"}
```

The decimal a key such as `scale=` reads is written as a float or a double, whichever the NBT field
it fills holds.

An `nbt={...}` compound is edition-specific by nature. Java and Bedrock name an entity's and a block
entity's fields apart, and no registry pack holds those fields, so nothing checks a compound against
the target the way a raw id is checked ([Materials and Themes
§7.4](/spec/materials-themes/#74-raw-blocks)). A line that writes an `nbt={...}` compound therefore
stands under the `@edition` guard of the edition whose field names it spells, which holds it as it
holds a raw member ([Versioning and Editions
§10.7](/spec/versioning-editions/#an-edition-guard-holds-the-escape-hatch)). Outside a guard it is
`E_NBT_OUTSIDE_EDITION_GUARD`, at the compound. The keywords that read one are the entities',
`painting`, `item_frame`, `armor_stand`, `villager`, the three displays and `spawn`, and
`raw_block`; on any other line `nbt=` is `E_UNKNOWN_ARGUMENT`. The build that keeps the line puts
the compound over what it writes for the entity, key by key at the top level: a key the compound
names replaces the writer's own, and every other key is added. A `raw_block`'s compound is the block
entity of its block, written as given. The compiler checks the compound's syntax and nothing in it.
A string keeps every character it is written with, in the Modified UTF-8 of Java's NBT or the UTF-8
of Bedrock's. One longer than an NBT string holds, 65,535 bytes in that encoding, is
`E_INVALID_MEMBER` on the line that writes it, naming the cell it is kept at. So is a display's
text, an entity's `type=`, or an item or enchantment id of that length; one a `trade` writes is
refused on the `trade` line, naming its villager's cell. With no target pinned, one every target
refuses is reported ([Lint §11.3](/spec/lint/#113-error-vs-warning)).

A villager trading hall is a staple build and display entities are core to modern decoration.
Sending them to `nbt={}` would cost generation quality and edit stability, so they are structured.

Block entities (signs) and true entities (paintings) are different things in NBT but share one
selector grammar in the DSL. Telling them apart is the compiler's job: a block entity is kept beside
its block, and an entity is written into the structure's list of entities. Java writes each as an
entry of its `.nbt`'s `entities`: `pos`, the entity's point as three doubles, or for a painting [its
cell's](#hanging-entities), `blockPos`, its cell as three ints, and `nbt`, which holds its `id` and
the fields the sections below give. Bedrock
writes each in its `.mcstructure`'s `entities` with its `identifier`, its point as `Pos`, three
floats, `Rotation`, a still `Motion`, a `UniqueID` that is its place in the list counted from 1, and
`definitions` naming the entity, except an item frame, which Bedrock builds as a block. Each point
and cell is in the structure's coordinates, counted from its low corner, so the game moves them with
the structure as it places it. The list runs in the order of the entities' cells, x fastest, then z,
then y, and two in one cell in the order their lines are written.

No registry pack holds items or enchantments, and the only entity types a pack holds are the other
edition's that its own edition lacks ([Versioning and
Editions](/spec/versioning-editions/#a-block-only-the-other-edition-has)). An item's id, an
enchantment's and a `spawn`'s `type=` are written as given, each a word the build namespaces as
`minecraft:` or a namespaced id, and the game drops what it does not have when it places the
structure. Neither edition has an id of its own with an upper-case letter in it, so `Diamond`,
`minecraft:Cat` and `Minecraft:cat` are no ids, whichever key writes them. In a Java build an id of
any other namespace with one, such as `mymod:Golem`, is none either, since a Java identifier holds
no upper-case letter, while a Bedrock build writes it as given, so a source built for both holds
such a line under `@edition bedrock`. A `spawn` whose `type=` names an entity its edition's pack
lists as lacking is the exception: it is `E_PARITY_UNSUPPORTED`, as `spawn type=text_display` is in
a Bedrock build, and is not written.

### Hanging entities

A `painting` and an `item_frame` hang on the face of the block behind them. By a wall, an entity
takes the cell a chest with the same `at=`, `offset=` and `y=` would take, and hangs on the wall's
face, looking away from it, so nothing is left for a `facing=` to choose, and one on its line is
`E_INVALID_MEMBER`. At a coordinate triple it takes the cell a Tier 0 part would ([Redstone
§14.1](/spec/redstone/#tier-0-parts)), and its `facing=` MUST name the way it looks: it hangs on
the block on the other side of the cell, behind it. A painting looks `north`, `south`, `east` or
`west`, and an item frame also `up`, lying on the block under it, or `down`, under the block above
it. A missing `facing=` at a triple and any other identifier for it are `E_INVALID_MEMBER`, and a
value that is no identifier is `W_IGNORED_ARGUMENT`, read as if the key were not written. An
entity's point is its cell's middle moved 15/32 of a block toward the face it hangs on, where the
game keeps a hanging entity 1/16 of a block thick, and its cell is the one the game finds it by.
What the game requires behind it is the constraint checks' ([Lint §11.4](/spec/lint/#entity-aabb)).

```
painting   id=hall_art at=inside.front offset=2 y=1 variant=kebab
painting   id=mural    at=3,2,1 facing=south variant=pointer
item_frame id=relic    at=inside.back offset=4 y=2 item=diamond glowing=true
item_frame id=floor    at=2,1,2 facing=up
```

A `painting` MUST name its painting with `variant=`, the name the target's `paintings` table gives
it ([Versioning and Editions §10.3](/spec/versioning-editions/#103-backend--data-tables)), such as
`kebab`. A painting covers its variant's `width` by `height` cells: its line's cell is its
bottom-left one, seen from in front of it, and it runs right and up from there. The game keeps a
painting by one of those cells, `(width - 1) / 2` right of the bottom-left and `(height - 1) / 2`
above it, rounded down, so that cell is its cell. Its point is the middle of the face it covers,
where the game saves it: that cell's point, moved half a block right for an even width and half a
block up for an even height. A painting with a cell outside the body's block array is not hung. When
the struct as written would not hold every cell of it either, its own line is at fault and it is
`E_INVALID_MEMBER`, even where its line's cell waits on another member too; when only a `walls` that
paints nothing, a `roof` that draws nothing or a `level` that is not placed keeps it out, the repair
is on that member and it is `W_DEFERRED_MEMBER` ([Lint](/spec/lint/#lowering)). A `variant=` the
pinned target has no painting of is `E_INVALID_MEMBER`, with the paintings it has, or, where other
versions have it, those versions. With an edition and no version pinned, a variant some version has
hangs at the size every version that has it agrees on, and covers its one cell where they disagree,
and a variant no version has is `E_INVALID_MEMBER` with the paintings the versions have; with no
pack, the variant is not checked and the painting covers its one cell. A missing `variant=` and one
that is no identifier are `E_INVALID_MEMBER`.

An `item_frame` holds the item its `item=` names, one of it, and with none it hangs empty.
`glowing=true` makes it a glow item frame. An `item=` that is no id and a `glowing=` that is no
`true` or `false` are `W_IGNORED_ARGUMENT`.

Java writes a painting's `variant`, the spelling the target's `paintings` table gives, or with no
table its name in the `minecraft` namespace, and its `facing` as a byte, south 0, west 1, north 2
and east 3. The `pos` it writes is the point of the painting's cell, not the middle of the face: the
game hangs a loaded painting by the cell its `pos` lies in, and the middle of an even side lies in
the next cell. It writes an item frame, `item_frame` or `glow_item_frame`, with its `Facing` as a byte,
down 0, up 1, north 2, south 3, west 4 and east 5, and its `Item`. Bedrock writes a painting as
`minecraft:painting` with its `Motive`, the spelling the target's `paintings` table gives, and its
`Direction`, numbered as Java's `facing`, and refuses a painting no table spells, naming its cell.
Bedrock builds an item frame as a block, `frame` or `glow_frame`, whose `facing_direction` is
numbered as Java's `Facing`, with `item_frame_map_bit` and `item_frame_photo_bit` off. Its block
entity, `ItemFrame` or `GlowItemFrame`, holds its `Item`, an `ItemRotation` of 0 and an
`ItemDropChance` of 1, and takes the line's `nbt=`. The block takes the frame's cell, so a Bedrock
build refuses a frame in a cell a member has built a block in, or another frame an earlier line
hangs in, and leaves it out. That is `E_FRAME_CELL_TAKEN` at the frame's line, with a note at the
line that built the block or hung the first frame. The edition alone decides it, so a check with
`--edition bedrock` raises it with no version pinned. The writer refuses such a frame in an array
lowering did not build, and names the cell and what holds it.

### Standing entities

An `armor_stand`, a `villager` and a `spawn` stand on their cell's floor, at the middle of it. By a
wall, an entity takes the cell a chest would and looks away from the wall, so a `facing=` on its
line is `E_INVALID_MEMBER`. At a coordinate triple it takes the cell a Tier 0 part would, and looks
the way its `facing=` names, `north`, `south`, `east` or `west`, or `south` without one. Any other
identifier for `facing=` is `E_INVALID_MEMBER`, and a value that is no identifier is
`W_IGNORED_ARGUMENT`. Each writer turns the entity by its `Rotation`, a yaw of 0 looking south, 90
west, 180 north and 270 east.

An `armor_stand` takes no key of its own, and is written without arms.

A `villager` takes a `profession=`, one of `none`, `armorer`, `butcher`, `cartographer`, `cleric`,
`farmer`, `fisherman`, `fletcher`, `leatherworker`, `librarian`, `mason`, `nitwit`, `shepherd`,
`toolsmith` and `weaponsmith`, and a `level=`, one of `novice`, `apprentice`, `journeyman`, `expert`
and `master`. Without them it is a `none` villager, a `novice`. Any other value of either is
`E_INVALID_MEMBER`, and no villager is placed. A villager is from the plains. Its experience is
the least its level holds, 0, 10, 70, 150 and 250 from `novice` up, and 1 for a `novice`, since a
villager with none loses its profession to the first job site it finds.

A `trade` line is one offer of the villager whose `id=` its `villager=` names, in the same body; its
villager offers its trades in the order their lines are written. It buys `count=` of the item its
`buy=` names and sells `sell_count=` of the item its `sell=` names, each a whole number from 1 to
64 and 1 without one. `enchant=` puts an enchantment on the item it sells, at `enchant_level=`, a
whole number from 1 to 255 and 1 without one: an enchanted book stores it, and any other item
carries it. A `villager=` that names no villager of the body, and a missing or malformed `buy=`
or `sell=`, are `E_INVALID_MEMBER`, and the trade is not offered. A villager that stands under an
`@edition` guard takes the trades that name it along: a build that drops it drops them without a
finding, unless a villager the build keeps has its `id=` ([Versioning and Editions
§10.7](/spec/versioning-editions/#an-edition-guard-holds-the-escape-hatch)). A count or a level out
of range or of another kind, an `enchant=` that is no id, and an `enchant_level=` without an
`enchant=`, are `W_IGNORED_ARGUMENT`. A trade sells 12 times before its villager restocks, and its
price moves 0.05 with demand. A `trade` places nothing of its own.

```
villager id=smith at=inside.left offset=2 y=1 profession=weaponsmith level=expert
trade villager=smith buy=emerald count=12 sell=iron_sword enchant=sharpness enchant_level=3
armor_stand id=stand at=4,1,2 facing=west
```

A `spawn` places the entity its `type=` names, which it MUST write, with what its `nbt=` gives.
`spawn` is the escape hatch for the entities no keyword structures, so an `@edition` guard holds it
whatever its line writes ([Versioning and Editions
§10.7](/spec/versioning-editions/#an-edition-guard-holds-the-escape-hatch)). In a build of an
edition that lacks the entity it names, the line is refused ([§8.1](#81-two-tiers)), and a note
asks for the guard of the edition that has it.

Java writes a villager's `VillagerData`, its `type`, its namespaced `profession` and its `level`
from 1, its `Xp`, and its trades under `Offers` as `Recipes`, each with its `buy`, its `sell`, a
`maxUses` of 12, `rewardExp`, an `xp` of 1 and a `priceMultiplier` of 0.05. Bedrock writes a
villager as `minecraft:villager_v2`, its profession as the `Variant` the game numbers it by and as
its `PreferredProfession`, its level as a `TradeTier` from 0 with the `TradeExperience` Java's `Xp`
gives, its trades under `Offers` as `Recipes`, each with its `buyA`, `buyCountA`, `sell`, `tier`
and `maxUses`, and its profession in its `definitions` beside the entity's own.

Each writer saves an item as an item stack in the shape the target reads. Java before 1.20.5 saves
a `Count` byte and the enchantment in its `tag`, under `Enchantments`, or `StoredEnchantments` for a
book, as an `id` and a `lvl`; from 1.20.5 a `count` and data components, `minecraft:enchantments`
or `minecraft:stored_enchantments`, which map each enchantment's id to its level, under a `levels`
map before 1.21.5. Bedrock saves an item's `Name`, `Count`, `Damage` and `WasPickedUp`, and its
enchantment under `tag` as `ench`, by the number Bedrock gives it, so the writer refuses an
enchantment it has no number for, naming the entity that holds or trades the item, its cell and the
enchantments it has numbers for.

### Displays

A `text_display`, a `block_display` and an `item_display` draw text, a block or an item where they
stand, and stand as an armor stand does: on their cell's floor, looking the way their wall or their
`facing=` says. Each takes a `scale=`, a number that is above 0 as the float it is saved as, and 1
without one, which scales what it draws along each axis; any other value is `W_IGNORED_ARGUMENT`,
one too large for a float or too near 0 among them.

- A `text_display` shows its `text=`, a string, one line, or a list of strings, its lines from the
  top, and turns to the viewer as its `billboard=` says: `fixed`, which it does without one, never;
  `vertical` about the vertical axis; `horizontal` about the horizontal one; and `center` about
  both. A value of another kind for `text=` and any other `billboard=` are `W_IGNORED_ARGUMENT`.
- A `block_display` shows the block its `mat_slot=` binds, as a `floor` takes its block from its
  slot.
- An `item_display` shows the item its `item=` names, which it MUST write: a missing `item=` and
  one that is no id are `E_INVALID_MEMBER`, and no display is placed.

Java writes each display's `Rotation`, its `billboard`, and a `transformation` that turns nothing,
scales by `scale=` and moves what the display draws onto the middle of its cell's floor. The game
draws a block from the display's position out toward its own +x, +y and +z, so a block display moves
its block by half its scaled size toward its own -x and -z. The game draws an item centred on that
position, in the display's default `none` item context, so an item display lifts its item by half
its scaled size, which stands an item whose model fills a block, such as a full block's item, on the
floor at any scale. A text display moves nothing. A text display's `text` is its lines joined by
line breaks, a JSON string before 1.21.5 and a plain string from it, as each release reads one; a
block display's `block_state` is its block, as the structure's palette writes it; and an item
display's `item` is its item stack.

Bedrock has no display entity. At a Bedrock target each display is `E_PARITY_UNSUPPORTED`, with the
notes [Versioning and Editions](/spec/versioning-editions/#writing-an-alternative) gives for an
alternative, and the Bedrock writer refuses one that reaches it, whichever line placed it. A
`spawn` whose `type=` names a display is refused the same way ([§8.1](#81-two-tiers)). Floating text
that both editions build is a `hologram`.

### Block entities

A build writes a block entity for each block that keeps there something the build sets: a sign's
text, a bed's colour, and the strength a circuit comparator outputs ([Redstone
§14.5](/spec/redstone/#145-place-and-route)), which only a Java circuit lays. The block array holds
each beside its block's cell: a sign's text and a bed's colour in no edition's shape, and a
comparator's strength under the id and field Java gives it, which the Bedrock writer maps to
Bedrock's. It lists them in the order of their cells, x fastest, then z, then y. Each writer saves
them in its own edition's shape: Java as the `nbt` of the block's entry in the `blocks` of its
`.nbt`, and Bedrock under the `block_position_data` of its `.mcstructure`, keyed by the block's place
in `block_indices`. A block entity is kept only while the member that set it holds its block's cell,
so a member that builds over a sign later takes the sign's text with it.
A member of the same phase that builds the same block over it with another block entity, such as a
sign of the same wood with other text, is a contest as one that builds another block is
([Compilation Model §4.8](/spec/compilation/#48-within-phase-conflicts-and-the-palette)). Every
other block that has a block entity, such as the one a `chest`, a `dispenser` or a `daylight` sets
([Blockstate Model §6.1](/spec/blockstate/#61-derive-by-default-promote-on-override), [Redstone
§14.2](/spec/redstone/#142-signal-binding)), is placed with no data, and the game gives it an empty
one, unless a `raw_block` that places it writes its `nbt=`.

```
sign id=menu at=front.outside offset=1 y=2 text=["The Inn", "rooms"] glowing=true
sign id=shut at=2,1,2 facing=north back="Closed"
bed  id=cot  at=inside.back offset=1 y=1 mat_slot=quilt
```

A sign's `text=` writes its front, the face toward the way the sign faces, and `back=` its back.
Each is a string, one line, or a list of up to four strings, its lines from the top. A face its line
does not write is blank, and `glowing=true` lights the text of both. A face of more than four lines
is `E_INVALID_MEMBER`, whatever its lines hold, and no sign is built; a value of another kind, an
item of a list included, is `W_IGNORED_ARGUMENT`, which leaves that face blank or its text unlit.
Text is black. Java saves each face as four messages with `has_glowing_text`, each message a JSON
string before 1.21.5 and a plain string from it, as each release reads one. Bedrock saves each face
as one `Text`, its lines joined by line breaks, with `IgnoreLighting` for glowing. Text keeps every
character it is written with. A sign whose text is longer than the 65,535 bytes an NBT string holds
is `E_INVALID_MEMBER` on its line, naming the sign's cell. Java counts each message as it saves it,
in Modified UTF-8, so before 1.21.5 the count takes in the JSON string's quotes and escapes; Bedrock
counts the joined `Text`, in UTF-8.

Java names a bed's colour in its block, as `blue_bed`, and keeps nothing for it in a block entity.
Bedrock has one bed block, `bed`, and keeps the colour in the block entity of each half, as the
number the game gives the dye. Bedrock's `@bed.default` and `@bed.<colour>` tokens resolve to `bed`
and record the Java bed each stands for ([Versioning and Editions
§10.3](/spec/versioning-editions/#103-backend--data-tables)), whose colour the writer saves. A
Bedrock bed no such token names is saved white, as the game saves one that names no colour.

A Bedrock writer also fills the block entity of a block whose Java states Bedrock keeps there rather
than in the block's own. Each half of a chest pair names its other half's cell, in the structure's
coordinates as its own position is, and the right half leads the pair. A half whose other half, the
same block facing the same way, does not stand beside it stands single, and `W_INTENT_DEGRADED` says
that its `type` is lost. A note block keeps its `note` there, where it is not 0. On a `raw_block`
that writes its own block entity, the compound is put over what the writer fills, key by key at the
top level, as it is over an entity's: a key the compound names stays as written, and the writer adds
the others, so a paired chest keeps its `Items` and its pairing both.

## 8.2 Anchor conventions

Paintings, item frames, stairwells, and overhanging roofs have a declared size that differs from the
AABB they occupy. Left ambiguous, edit stability, theme swapping, and cross-implementation
compatibility all break.

Every primitive therefore carries four things in the IR: an `anchor` (reference point), a declared
bbox, an actual bbox, and a host face. Lowering derives the four for every member that builds a
cell or places an entity, and records them beside its `resolved_state` ([Blockstate Model
§6.2](/spec/blockstate/#62-intent_state-and-resolved_state)):

- The **anchor** is the cell the member's line places it by.
- The **declared bbox** is the box around every cell the line names, before any other member
  paints.
- The **actual bbox** is the box around every cell the member holds once its body is painted. It is
  smaller than the declared bbox where another member took cells at its edge, and larger where the
  member builds past what its line names, as a roof's overhang does. An entity takes no cell from a
  block, so its actual bbox is its declared one.
- The **host face** is the face of the wall or wall top the member is set against, named for the way
  it looks: `north` is `-z`, `south` is `+z`, `west` is `-x`, `east` is `+x`, and `up` is the wall
  top's. A member set against no face has none.

Each is a cell, or a box of cells with both corners included, of the body's block array, counted
from the array's low corner. An overhang moves them as it moves the member, and a `circuit` laid
under the base plane raises them with the struct ([Redstone
§14.5](/spec/redstone/#145-place-and-route)).

| Member | Anchor | Declared bbox | Host face |
|---|---|---|---|
| `floor` | the low corner of its box | the `size=` footprint on row 0 | none |
| `walls` | the low corner of its box | the footprint over every row the walls fill, the rows `to_roof=true` gains included | none |
| `roof` | the low corner of its box | its `footprint=` from the row above the walls to its apex | `up` |
| `door` | its lower half | both halves | the outer face of its wall |
| `window` | the cell `offset=` and `y=` place | every rectangle its line places | the outer face of its wall |
| eave `stair` | the band's cell nearest the wall's left end | the band | the outer face of its wall |
| `beam` | the run's cell at the wall's left end | the run | the outer face of its wall |
| `chest`, `trapdoor`, `sign`, sensor, actuator, Tier 0 part, standing entity or display by a wall | its one cell | its one cell | the face of its wall it stands by |
| `bed` | its head | both halves | the face of its wall its head is against, none at a coordinate triple |
| `trapdoor`, `sign`, `note_block`, Tier 0 part, standing entity or display at a coordinate triple, `raw_block` | its one cell | its one cell | none |
| `item_frame` | its one cell | its one cell | the face it hangs on |
| `painting` | its bottom-left cell | every cell it covers | the face it hangs on |
| `fill`, `raw_fill` | the low corner of its box | the box `from=` and `to=` span | none |
| `column`, `arch` | the low corner of its first copy | the box from its first copy to its last | none |
| `staircase`, `ladder` | its first step | the box from its first step to its last | the face of the wall it climbs along |
| `place` in a body | the low corner of its turned footprint, on its lowest row | the box around every cell its def's `fill` lines name, turned | the face of its wall it stands by, none at a coordinate triple |
| `circuit` | the low corner of its box | every layer it reserves | none |

A window's rectangles are each one a `repeat=` series stamps and, with `sym=true`, the mirror, so a
mirror skipped for overlapping the window stays in the declared bbox, and its cells outside the
window stay out of the actual one ([Syntax §5.4](/spec/syntax/#54-selectors)). A frame a theme binds
on a door or window is that member's, so its cells are in the member's actual bbox and out of its
declared one ([Materials and Themes](/spec/materials-themes/#selector-bindings)). A raw member under
a `raw_repeat` is anchored by its first copy and declares every copy the `raw_repeat` writes
([Materials and Themes §7.4](/spec/materials-themes/#74-raw-blocks)). A fixture by a wall stands
against its outer face from outside the wall (`at=front.outside`) and its inner face from inside
(`at=inside.front`). A `circuit` holds the cells it lays a block in, not the air it writes over the
rest of the layers it reserves, and one that lays no block holds every layer it reserves, since a
bbox holds at least one cell. A painting's cells run right from its anchor as seen from in front of
it, so one inside the front wall runs toward `-x` and one outside it toward `+x`
([§8.1](#hanging-entities)). A `trade` places nothing, so it has none of the four.

**`anchor=` on a window** names the cell of the window that `offset=` and `y=` place, seen from
outside the wall: one of `bottom_left`, `bottom_center`, `bottom_right`, `middle_left`, `center`,
`middle_right`, `top_left`, `top_center` and `top_right`. Without it they place `bottom_left`, the
window's first column and lowest row ([Syntax §5.4](/spec/syntax/#54-selectors)).

**`footprint=` and `bounds=` on a roof** name the cells the roof covers and what its overhang does
to its body. Each takes one value: `footprint=struct`, the `size=` footprint of the struct, or of
the `level` the roof stands under where that has its own, and `bounds=expand`, which widens the
body's block array past the footprint by `overhang=` on every side ([Compilation Model
§4.7](/spec/compilation/#47-level-grouping-and-volume-derivation)). Writing either builds what the
line builds without it. Any other value is `E_INVALID_MEMBER`, and the roof draws nothing, while the
struct as written still rises as its shape does ([Lint](/spec/lint/#lowering)).

**Overlapping AABBs** resolve by priority merge inside one body, and are an error between bodies.
The members of a body paint one block array, so a cell two of them name goes to the later phase, and
inside one phase to the line written later, which `W_PHASE_CONFLICT` reports when the later line
changes the cell ([Compilation Model
§4.8](/spec/compilation/#48-within-phase-conflicts-and-the-palette)). The member that loses the cell
keeps its declared bbox, and its actual bbox is what it still holds. An entity is not merged: what
its box reaches into, a block, a door or another entity, is the constraint checks'
`W_ENTITY_CLIPPING` ([Lint §11.4](/spec/lint/#entity-aabb)). Two `place` rows share no array: each
body is its own structure, written with air in the cells it does not fill, so placing one over the
other erases what was there and there is nothing to merge. Once the coordinate solver has placed
every row of a site, two rows whose boxes share a cell are `E_PLACEMENT_OVERLAP` on the later row
([Lint](/spec/lint/#sites-and-placements)). A walkway is a structure of its own too, and its strip
lays no cell inside the box of a placement other than the two it joins ([Components, Editing and
Sites §9.3.5](/spec/components-editing-sites/#935-ports-and-connect)). Its two ends are left out:
the strip starts one block outside each port's wall, which an `overhang=` puts inside that
placement's box. So a strip that runs on under the eaves of a placement it joins is not reported.
On the ground row that placement's file leaves the cells under its eaves as the world has them, so
the strip stays; above it, the file writes air there too. The cells of the walkway's box that its
strip does not lay are structure voids, which placing its file leaves as the world has them
([Lint](/spec/lint/#sites-and-placements)).

Neighbour-dependent blockstate (stairs, fences) breaks when overwritten without interference
detection: an inner-corner stair left as an outer corner, hanging in mid-air. Re-resolving boundary
blockstate is the IR layer's responsibility.

In the example below, the window's `shape=arch` leaves the two ends of its top row to the wall
([Syntax §5.4](/spec/syntax/#54-selectors)), and its declared bbox is still the 3 by 3 its `size=`
names. The painting's bottom-left cell is the one `offset=2` and `y=2` place inside the front wall,
the window's `anchor=bottom_center` puts its first column at 3, and the roof's `footprint=` and
`bounds=` name what it builds without them.

```
painting id=hall_art at=inside.front offset=2 y=2 variant=kebab
window   id=arch1    side=front anchor=bottom_center offset=4 y=2 size=3x3 shape=arch
roof     id=roof     kind=gable footprint=struct overhang=1 bounds=expand
```

## 8.3 Where the line is drawn

Signs, paintings, item frames, and beds contribute to a build's architectural feel, so they are
adopted. Chest contents, villager inventory, and other information that does not contribute to
architectural precision is not structured. It goes to the generic `spawn` `nbt={}` or the escape
hatch.

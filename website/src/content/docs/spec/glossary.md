---
title: "Glossary"
description: The specification's terms, each with the section that defines it.
---

Defined terms used throughout the specification. Where a term is defined in detail in a chapter,
that chapter is linked.

This page is **not normative on its own**, since the linked chapter is the source of truth, but
implementations and authors SHOULD use these exact spellings. The vocabulary is closed by design
([Design Principles P3](/spec/principles/)); inventing parallel terminology defeats the lint loop.

## Architecture and IR

- **Block-array IR.** The universal pivot at the bottom of the three-layer IR: a voxel grid +
  palette + block entities + entities, neutral to format, edition, and version. Every format's
  frontend/backend, plus diff/IoU/serialization, meet here. See [Architecture
  §3.1](/spec/architecture/#31-the-block-array-ir-is-the-universal-pivot).
- **Intent IR.** The top layer: named members carrying `id` / `class` / `role` / `mat_slot` /
  `intent_state` / `resolved_state`. Independent type with invariants; not produced directly by
  schematic ingestion. See [Architecture
  §3.2](/spec/architecture/#32-the-intent-ir-is-rich-and-carries-invariants).
- **Semantic / Component-Theme IR.** The middle layer that resolves themes, components (`def`), and
  multi-building (`site`) into the Intent IR. See [Components, Editing, and
  Multi-building](/spec/components-editing-sites/), [Materials and Themes](/spec/materials-themes/).
- **Logic IR / Netlist IR / Edition Netlist IR / Placement IR.** The four redstone sub-layers
  between Intent IR and block-array IR. Delay is **not** carried in Logic/Netlist, and the Edition
  Netlist IR has only each cell's own ticks; the Placement IR determines the delay. See [Redstone
  §14.8](/spec/redstone/#148-connection-to-the-ir-and-phases), [Architecture
  §3.3](/spec/architecture/#33-redstone-sub-layers).
- **`semantic_level`.** An imported artifact's progress label: `raw` (one voxel per line) →
  `grouped` (L1 spatial compression) → `lifted` (L2 semantic naming). The compiler reaches L1; L2 is
  the LLM's job. See [Ecosystem Interop
  §12.3](/spec/ecosystem-interop/#123-three-tiers-of-transliteration).

## Members and blockstate

- **Member.** A named element of the Intent IR. Types: `block`, `block_entity`, `entity`. The IR
  carries the type, but the author writes one selector grammar across all of them ([Design
  Principles P4](/spec/principles/)). Today a member carries the `role` its keyword classifies to
  and no type. A `sign` and a `bed` are block members whose blocks keep block entities, a
  `painting`, an `item_frame`, an `armor_stand`, a `villager`, a display and a `spawn` place
  entities ([Entities §8.1](/spec/entities/#81-two-tiers)), and `type` will sit beside `role`.
- **`id` / `class` / `role`.** Identity, group, and architectural function tags on a member. Used
  for selectors and stable addresses.
- **Address.** The name the compiler gives every member of a `struct` or `def` body from where it
  stands, `ROLE@SIDE[N]` per step, such as `level[1].window@front[0]`. Line order decides one only
  between members that tie at every step of the count, so otherwise reordering lines or appending a
  member elsewhere moves none. See [Syntax §5.5](/spec/syntax/#55-ids-classes-addresses).
- **`edit`.** A top-level line, `edit TARGET set key=value …`, that changes the members a selector
  (`window[class=vent]`) or an address (`window@front[0]`) selects, as their lines write them,
  without rewriting those lines. A member it does not select whose `resolved_state` it changes is
  `W_EDIT_RIPPLE`. See [Components, Editing, and Multi-building
  §9.2](/spec/components-editing-sites/#92-editing-model).
- **`mat_slot`.** A material injection point on a member; bound by a `theme`. Structure carries
  slots, themes carry block bindings. See [Materials and Themes
  §7.1](/spec/materials-themes/#71-slots-as-dependency-injection).
- **`intent_state`.** The author's blockstate intent: the blockstate keys a member's keyword names,
  such as a `stair`'s `facing`. The line's other keys are the member's arguments. An edit's AST diff
  looks **only** at what the line writes, these and the arguments, while its NBT diff also counts
  the states the compiler derives ([Evaluation Framework
  §13.1](/spec/evaluation/#131-primary-metrics)). See [Blockstate Model
  §6.2](/spec/blockstate/#62-intent_state-and-resolved_state).
- **`resolved_state`.** Compiler-derived blockstate (orientation, connections, waterlogged). Never
  hand-written. Lowering records each member's beside the block array it builds, with the block ids
  its target resolved and the canonical vocabulary's state names; `cairn lower --format json` prints
  it under `members`.
- **Override-promotion.** Writing a blockstate that *could* be intent promotes it from
  `resolved_state` to `intent_state`. The spec rule is "derive by default; any blockstate that can
  be intent is overridable." See [Blockstate Model
  §6.1](/spec/blockstate/#61-derive-by-default-promote-on-override).
- **Anchor / bbox.** Every primitive carries an `anchor` (reference point), a declared bbox, an
  actual bbox, and a host face in the IR. Primitives like paintings and item frames have a declared
  size that differs from the occupied AABB, and these four resolve it. Lowering records the four for
  every member that builds a cell, beside its `resolved_state`. See [Entities
  §8.2](/spec/entities/#82-anchor-conventions).

## Materials and themes

- **Canonical token.** The value bound to a slot or theme selector: a *meaning* token, not a raw
  block ID. The backend resolves the per-`(edition, version)` ID and state names, across a rename, a
  split and a merge. See [Materials and Themes
  §7.2](/spec/materials-themes/#72-canonical-vocabulary).
- **Canonical block token.** A specific block meaning: `@oak_planks`, `@water_cauldron`,
  `@oak_log[axis=x]`. Silent meaning-breaking downgrades (`@water_cauldron` → an empty `cauldron`)
  are forbidden.
- **Meaning token.** A property a canonical block token carries that its block does not have, whose
  value picks one of the blocks the block split into: `fluid` in `@cauldron[fluid=water]`. The
  registry pack's `meanings` table lists them. See [Materials and Themes
  §7.3](/spec/materials-themes/#73-mappings-across-version-and-edition).
- **Abstract material token.** An aesthetic choice: `@floor.wood.broadleaf`, `@roof.dark_wood`.
  Theme policy MAY downgrade these (e.g. oak↔birch).
- **Tier-1 token.** An abstract material token the built-in `materials` catalogs declare, Stable
  from `2027.1`. The block it resolves to is tier-2, and Evolving. See [Materials and Themes
  §7.2](/spec/materials-themes/#tier-1-tokens).
- **`theme`.** A CSS-like binding of slot/selector values to canonical tokens. Separates
  *structure* (where the walls are) from *style* (which blocks).
- **`def`.** A slot-bearing Component definition (a reusable struct). Recursion forbidden;
  parameterization allowed, though until a mechanism for it is specified the header takes only
  `size=`. The minimum version of a composite is the max of its parts. See [Components, Editing, and
  Multi-building §9.1](/spec/components-editing-sites/#91-def-the-component-construct).
- **Furniture library.** The `def`s the compiler ships for furnishing a room, such as `table`,
  `chair` and `fireplace`, with a theme of their own that builds any slot the body's theme leaves
  unbound. A body's `place use=table` builds one inside it, turned to face away from the wall it
  stands by. See [Components, Editing, and Multi-building
  §9.1.2](/spec/components-editing-sites/#912-the-furniture-library).
- **`site`.** A multi-building container that places `def`-derived structures by topological
  relations (`east_of`, `gap=`, `connect`), not absolute coordinates. See [Components, Editing, and
  Multi-building §9.3](/spec/components-editing-sites/#93-multi-building-with-site).

## Compilation

- **Phase.** A fixed evaluation slot the compiler sorts each command into: `massing` → `envelope` →
  `openings` → `fixtures` → `fluids` → `logic_synth` → `logic_place` → `logic_route` → `raw`. Source
  order is irrelevant; phases enforce semantics ([Compilation Model
  §4.1](/spec/compilation/#41-phase-evaluation)).
- **Last-wins (local).** Within the same phase, a later command overrides an earlier one. The old
  whole-program last-wins ("paint model") is dropped. See [Design Principles P2](/spec/principles/).
- **Target axes.** `(edition, version)`: the only layer that knows them is the backend. The DSL
  source never names them. `--edition` is required, `--target` alone is forbidden. See [Compilation
  Model §4.2](/spec/compilation/#42-target-axes), [Versioning and
  Editions](/spec/versioning-editions/).
- **Lowering.** The pass that turns a scope's members into the block-array IR: walls, openings,
  roofs, walkways, and materials become a palette and an index array. `cairn compile`,
  `cairn lower`, `cairn info`, and `cairn check` all run it. See [Architecture
  §3.1](/spec/architecture/#31-the-block-array-ir-is-the-universal-pivot).
- **Writes (a version writes an ID).** Its block table declares the ID and, on Bedrock, its state
  map has a form for the block. The versions that write an ID are the ones `E_UNKNOWN_ID` offers as
  `--target` and the ones that bound the inferred range. See [Versioning and Editions
  §10.4](/spec/versioning-editions/#which-registry-an-unknown-id-is-unknown-to).
- **DataVersion.** Mojang's monotonically increasing integer key for a Java version. Cairn uses it
  as the canonical ordering key so the semver→date-based version transition does not break
  `since/until` or `@requires`. See [Versioning and Editions
  §10.1](/spec/versioning-editions/#101-the-target-is-a-compile-time-parameter).

## Headers and provenance

- **`@cairn`.** Header declaring the **Cairn language version** the file was written against
  (CalVer `YYYY.M[.PATCH]`). Provenance only; optional.
- **`@requires`.** A capability floor on the Minecraft target (e.g. `version>=1.20`). Hard error on
  conflict with the inferred range: a floor above the last version that writes a block the build
  paints, and at or below the newest version the pack carries, is `E_REQUIRES_CONFLICT`. A
  `cairn compile --target` below the floor is `E_VERSION_CAP`. See [Versioning and Editions
  §10.4](/spec/versioning-editions/#104-fail-loud-and-minimum-version-inference).
- **`@intended_targets`.** A hint about which Minecraft versions the file was designed for. Not a
  verification record, since the record lives in the lock. Still weighed against the file's own
  floor: an intent the floor refuses is reported rather than left to be discovered at compile time.
- **Lock (`*.crn.lock`).** Compiler-generated reproducibility record, written next to the source as
  `<source>.lock` (`cottage.crn.lock`) unless `--lock` names another path, which may neither reach
  the source nor have a file name ending in `.crn`. Carries `lock_schema_version`, `source_hash`,
  `cairn_version`, `target` (`edition`, `mc_version`, `data_version`), `inputs`
  (`registry_pack_hash`, `constraint_catalog_hash`), `resolved_ir_hash`, `verified: true` and
  `member_version_sensitivity`, plus `placements` and `walkways` for a source with a `site`.
  `cairn info` reports the target a lock records as its `verified target` row. See [Versioning and
  Editions §10.6](/spec/versioning-editions/#106-provenance-and-lock).
- **Provenance stamp.** `(edition, version)` an import stamps onto the source it writes: the edition
  the format's (`.nbt`, `.litematic` and `.schem` → java, `.mcstructure` → bedrock), and the shipped
  target at or nearest after the version the file was saved at. See [Ecosystem Interop
  §12.4](/spec/ecosystem-interop/#124-import-stamping-and-pitfalls).

## Redstone

- **Tier 0 part.** A redstone part placed by hand, `repeater`, `comparator`, `redstone_torch` or
  `redstone_dust`, whose blockstate is derived and whose behaviour is not modeled. See [Redstone
  §14.1](/spec/redstone/#tier-0-parts).
- **Logical cell / edition cell / physical tile.** The three-tier cell library. The Logic IR selects
  logical cells; the per-edition cell library lowers them to physical tiles. Confines the
  Java/Bedrock difference to the library. See [Redstone
  §14.6](/spec/redstone/#146-edition-differences).
- **Combinational vs sequential.** v1 ships closed-set combinational gates and curated sequential
  macros (`latch` / `pulse` / `delay` / `edge_rising` / `edge_falling` / `counter`). Arbitrary FSMs
  / CPUs are out of scope for v1. A `logic` line accepts both: the combinational primitives `and`,
  `or`, `not`, `xor`, `nand`, `nor` and `mux`, and the macros, each one cell, a `latch` or `counter`
  keeping its feedback inside it. See [Redstone §14.4](/spec/redstone/#144-time-model).
- **Tick.** A redstone tick: two game ticks, 0.1 s at 20 game ticks a second, the delay of a torch
  or a one-tick repeater. A stage of `delay` or `pulse` is two, and the bounds of `assert latency`
  and `assert always` count them. See [Redstone §14.4](/spec/redstone/#144-time-model).
- **Truth / latency / temporal assertion.** The three verification kinds. See [Redstone
  §14.7](/spec/redstone/#147-verification). Temporal is bounded `eventually within N` only, not full
  LTL. `assert latency` is checked against the ticks counted on the legalized circuit, and the other
  two by running it from rest through every combination of the sensors they depend on.
- **QC / BUD.** Quasi-connectivity / block-update-detector behaviors. **Not absorbed** by the cell
  library; a circuit that depends on update-order semantics is an `E_NO_PORTABLE_IMPL` compile
  error: an observer that watches what the circuit drives, and on Java a piston or dispenser a
  block outside the circuit powers through the cell above it. See [Redstone
  §14.6](/spec/redstone/#146-edition-differences).

## Lint and evaluation

- **Self-correction loop.** The compile → diagnostics → patch → recompile cycle that lifts precision
  out of one-shot generation ([Design Principles P5](/spec/principles/)). Diagnostic messages MUST
  be in "what is wrong / valid candidates in the target / suggested fix" form ([Lint](/spec/lint/)).
- **Fail-loud.** Silent substitution and implicit dropping of unknown IDs / out-of-domain states are
  forbidden. Errors return the closed set of valid candidates plus a suggested DSL fix. See
  [Versioning and Editions
  §10.4](/spec/versioning-editions/#104-fail-loud-and-minimum-version-inference).
- **Constraint catalog.** The hand-written tables of how the game treats a block once it stands in
  the world, beside the extracted registry packs: what a block hangs on or stands on, what falls,
  and where a meaning changes between versions. A pinned build checks what it builds against them.
  See [Lint §11.4](/spec/lint/#114-constraint-catalog).
- **Sturdy face.** A face of a block that the shape by which it supports others covers whole: a full
  block's every face, a bottom slab's bottom, an upright stair's bottom and back, and no face of
  leaves. What a pane, fence or wall joins, and what an attached block hangs on. See [Blockstate
  Model](/spec/blockstate/#connections).
- **`semantic_sensitivity`.** A constraint-catalog table distinguishing "the ID stays valid but
  meaning/behavior/appearance changed at this version" from `since/until`, one row per edition,
  boundary version and reason. Cauldron split @1.17, wall connection bool→none/low/tall @1.16, item
  format @1.20.5 are the built-in catalog's. See [Versioning and
  Editions](/spec/versioning-editions/#the-semantic-sensitive-row).
- **Block IoU.** `block_iou`, the voxel intersection-over-union `cairn diff-blocks` scores a lift
  by: the cells where a structure file and a build hold the same block id, over the cells either
  holds a block at. A lift converges at ≥ 0.985, with `state_accuracy` ≥ 0.995 (matched cells whose
  states agree) and residual raw ≤ 5% (`residual_ratio`, built cells a raw member builds). See
  [Ecosystem Interop §12.2.1](/spec/ecosystem-interop/#1221-diffing-a-lift), [Evaluation Framework
  §13.2](/spec/evaluation/#132-reverse-conversion-auxiliary-metrics).
- **Zero-shot Compile Rate / Fix Convergence Rate / Token Efficiency / Edit Stability.** The four
  primary spec-iteration metrics. See [Evaluation Framework
  §13.1](/spec/evaluation/#131-primary-metrics).

## Editions and versions

- **Edition.** `java` or `bedrock`. Compile-time only; never present in the DSL semantic layer. See
  [Versioning and Editions §10.7](/spec/versioning-editions/#107-java--bedrock-portability).
- **`@edition` guard.** A line in a body that keeps the escape-hatch layer indented under it, the
  raw members, `spawn`, the Tier 0 parts and an entity's line that writes `nbt=`, to one edition's
  build. It is the one line inside a body that keeps lines to one edition's build, and it never
  holds the semantic layer. See [Versioning and Editions
  §10.7](/spec/versioning-editions/#an-edition-guard-holds-the-escape-hatch).
- **Cairn version vs MC target.** Two **separate axes** distinguished by field/flag/keyword, never
  by format. `cairn:2026.06` vs `mc:1.21.4` in disambiguating prose. See [Specification
  overview](/spec/), [Versioning and Editions](/spec/versioning-editions/).
- **Recompile, don't transcode.** The language spec does **not** guarantee NBT portability across
  version or edition. To target a new version, recompile the DSL; do not convert the NBT. See
  [Versioning and Editions
  §10.2](/spec/versioning-editions/#102-language-contract-recompile-dont-transcode).
- **Cross-version application.** Putting a structure file built for one version into a world saved
  by another. A structure newer than the world is refused; an older one goes in only with
  `--allow-cross-version`, keeping its own `DataVersion` so the game upgrades it as it loads.
  `cairn install` enforces both. See [Versioning and
  Editions](/spec/versioning-editions/#cross-version-application).
- **Structure id.** The `namespace:name` that `/place template` and a structure block load a
  structure by, from `generated/<namespace>/structure/<name>.nbt` in a Java world saved at
  `DataVersion` 4774 (26.1 Snapshot 6) or later, and from `generated/<namespace>/structures/` in one
  saved before. `cairn install` takes the name from the file's name or from `--name`, and the
  namespace from `--namespace`, `minecraft` by default. See [Versioning and
  Editions](/spec/versioning-editions/#cross-version-application).

## Ecosystem interop

- **Raw / L1 / L2.** The three tiers of faithful transliteration on import. The compiler reaches L1
  (spatial compression, no naming); L2 is the LLM's job (naming → `wall`, `mat_slot`, `theme`). See
  [Ecosystem Interop §12.3](/spec/ecosystem-interop/#123-three-tiers-of-transliteration).
- **`raw_fill` / `raw_block` / `raw_repeat`.** Escape-hatch primitives that name a block id
  directly, skipping slot and theme; a `raw_repeat` writes the `raw_block` and `raw_fill` lines
  under it again at a fixed step. Faithful transliteration writes them, and its instances carry
  `origin=imported` so they are not treated as first-class design DSL: an imported raw member takes
  the connection states it leaves out from its neighbours. See [Materials and
  Themes §7.4](/spec/materials-themes/#74-raw-blocks).
- **Region.** Cells a voxel diff finds missing, extra, replaced or in another state, of one block
  and standing together, reported with the member that likely caused them and, when building with
  one closes them, an `edit` line. See [Ecosystem Interop
  §12.2.2](/spec/ecosystem-interop/#1222-regions-and-their-causes).

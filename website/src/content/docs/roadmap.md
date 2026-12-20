---
title: Roadmap
description: Date-driven, small-and-frequent releases. Monthly minor with patches as needed, and six named milestones from "source parses" to "redstone simulates", four of them reached.
---

Cairn ships **monthly minor releases** under
[date-based versioning](/spec/versioning-editions/#101-the-target-is-a-compile-time-parameter)
`YYYY.M[.PATCH]`. Each month delivers what is ready; nothing is held back for an arbitrary "1.0".
Six named milestones sit across the monthly schedule, so contributors and consumers can plan
against something more durable than a calendar date.

> The schedule is a plan, not a promise. The compiler is implemented in the open, and slips happen.
> The [CHANGELOG](https://github.com/kage1020/Cairn/blob/main/CHANGELOG.md) is the source of truth
> for what shipped.

## Where things stand

The compiler ran well ahead of the first plan. What M1, M2, M4 and M5 ask the compiler to do had
all landed by 2026.8.0, three of them months before their dates, and the releases since have
hardened it against the spec. M2 also makes the lockfile format Stable, and the lockfile kept
changing after M2's build landed: 2026.9.0 added `lock_schema_version` and reframed the registry
pack hash, and 2026.10.0 canonicalised the palette, which moved every `resolved_ir_hash`. So M2
counts as reached with 2026.11.0, the release its Stable contract starts from. Two milestones
remain.

- **M3** is where the language leaves draft. Every example already compiles clean for Java and
  builds for Bedrock. What M3 still needs is listed under [Leaving draft](#leaving-draft).
- **M6** is where redstone reaches the structure file. `cairn compile` builds each struct's circuit
  under its floor and checks its `truth`, `latency` and `always` assertions against it, so the
  redstone DSL turns Stable with 2026.12.0, a release ahead of the rest of `.crn` syntax.

## Release cadence

- **Monthly minor** (`YYYY.M.0`) on the first of the month. A cron job opens the PR that promotes
  `canary` to `main`; its merge opens the release PR on `main`, which is merged after human review.
- **Patches** (`YYYY.M.N`, `N ≥ 1`) are cut on demand: a maintainer starts the same promote by hand,
  or merges a hotfix into `main`, and either opens a release PR on `main`. Typical triggers:
  registry/constraint pack updates, regressions, and security fixes. No upper bound on patches per
  month.
- **Channel:** there is only one, `stable`. Cairn does not run a separate nightly or beta train.
  Behaviour that is not yet stable is gated by [compatibility tier](/spec/compatibility/), not by
  release channel.
- **Backports:** none. The latest release is the supported release. Older `YYYY.M.*` lines do
  not receive further patches.

## Milestones

Each milestone is a "the project can credibly do X" gate, hit when the release that does X ships.
A milestone that turns a surface Stable is reached when that surface's Stable contract starts.
Naming the gates separately from version numbers gives the roadmap a stable vocabulary even when
the monthly schedule shifts.

| Milestone | Status | The thing it earns |
|---|---|---|
| **M1, source parses** | Reached in 2026.7.1 | `cairn parse` produces an AST for every example in `examples/` |
| **M2, minimal build** | Reached in 2026.11.0; the build landed in 2026.7.1 | `cairn compile` writes a Java `.nbt` for a single-room structure with floor and walls, plus a lockfile, and the lockfile format turns Stable |
| **M3, examples work** | Planned for 2027.1.0 | Every example in `examples/` compiles clean with `--edition java` and loads in Minecraft; the specification leaves draft, and the surfaces the [compatibility tiers](/spec/compatibility/#c2-tier-of-each-surface-by-milestone) list for M3 turn Stable |
| **M4, Java/Bedrock parity** | Reached in 2026.8.0 | Same DSL source emits valid output for both editions; parity table populated; per-edition theme fallbacks work |
| **M5, developer experience** | Reached in 2026.8.0 | `cairn-lsp` provides diagnostics and completion in at least one editor (VS Code) |
| **M6, redstone simulates** | Planned for 2026.12.0 | `cairn compile` lays a `logic` graph into the structure file, and a tick simulator verifies `redstone-door`'s assertions against the circuit it built |

## Shipped so far

Each minor release by its headline. The patches and the full lists are in the CHANGELOG, which
files the first release under `2026.7.0`; its tag and GitHub release are `v2026.7.1`.

| Release | What it brought |
|---|---|
| **2026.7.1** | The first release. `cairn parse`, `check`, `info`, `lower` and `compile`; the Intent IR, the semantic layer and the block-array pivot; Java `.nbt` output with a lockfile; registry pack ingest and nearest-valid suggestions; `gable`, `shed`, `hip` and `flat` roofs; `site` placements joined by walkways. **M1**. |
| **2026.8.0** | Bedrock `.mcstructure` output, with the parity table and per-edition theme fallbacks. `themed-tower`, `village` and `redstone-door` compile clean, through `level` grouping and eave stairs, walkways routed around structures, and pressure plates, circuit region markers and door actuator patches. `cairn-lsp` with diagnostics and completion, and a VS Code extension; the tree-sitter grammar, on npm as `tree-sitter-cairn`; redstone synthesis, placement, routing, delay insertion and crossing legalization behind `cairn synth --experimental-logic-synth`. **M4**, **M5**. |
| **2026.9.0** | Hardening. A source that does not parse gets a diagnostic like any other; the lockfile is read back, so a rebuild for another target says so; the floor `@requires` declares is enforced; nesting and extents are bounded, so hostile input is refused instead of exhausting the compiler. |
| **2026.10.0** | Version floors in full: `@cairn` is read, `@requires` floors order by DataVersion and may name an edition, a `def` or a `theme` declares its own floor, and `@intended_targets` is weighed against them. A renamed block id is answered from the pack's alias table, and an `assert truth` row may use `-` as a don't-care. |
| **2026.11.0** | `cairn docs` prints the documentation built into the binary, offline, and the site serves each page as Markdown with an `/llms.txt` index. `cairn check` with no target reports the lowering findings that need none, a truth table may be written one row per line, and an even-span hip roof's apex faces away from its ridge. A member its own line cannot place, a pressure plate among them, is the error `E_INVALID_MEMBER`, `redstone-door`'s plates sit where a player can step on them, a name Windows reserves is refused on every host (`E_INVALID_PLACE_ID`, `E_INVALID_STRUCT_NAME`), and `and` / `or` / `not` come from a built-in logic library, which changes the expression shape `cairn parse --format json` prints. The coordinate system is settled on a corner origin and `front = +z`, and the language-evolution policy on announcing changes per release, with no year-based opt-in. Syntax the specification describes but the compiler does not build yet is flagged subject to change, so it stays Evolving when `.crn` syntax turns Stable. The specification lists the tier-1 tokens, the abstract tokens the built-in catalogs declare. The compatibility chapter fixes what `W_DEPRECATED` and `E_BREAKING` mean, which codes are reserved, and which findings are placeholders, raised only until what they stand in for is built. The lockfile format turns Stable. **M2**. |

## Monthly scope

The table below is the working plan, month by month, for the releases still ahead. It is denser
than the milestone table because a monthly minor can ship without crossing a milestone gate.

| Release | Scope added |
|---|---|
| **2026.12.0** | What M3 waits on ([Leaving draft](#leaving-draft)): the diagnostic codes settled. Every member of a `struct` or `def` body gets a stable address from where it stands, such as `window@front[0]`, rather than from line order; `cairn parse --format json` and `cairn lower` show it, and a lock's `resolved_ir_hash` covers it. A top-level `edit` line changes the members a selector or an address selects, such as `edit window[class=vent] set y=2`, before lowering: an edit that selects nothing is `E_EDIT_UNMATCHED`, a key its keyword does not take `E_EDIT_UNKNOWN_KEY`, and a member an edit changes without selecting it, as a chest the edit parts from its pair, `W_EDIT_RIPPLE`. The built-in packs are extracted from each edition's `--reports` / registry dumps with each block's states, so `E_STATE_DOMAIN` checks a state literal against the target and `E_UNKNOWN_ID` names the first target that declares an id. Java 26.3 and Bedrock 1.26.60 are targets. The Bedrock writer writes every block's states through a state map per version, and `E_STATE_UNMAPPED` refuses a state the target's map has no form for. A canonical token is read through the target's pack, so a block a version renames is written as that version spells it, `@chain` as Java 26.3's `iron_chain`. A `door` places its door block in the column its `at=` anchor or its `offset=` names, with its facing, half and hinge derived from where it stands, panes, fences and walls take their connections from the blocks beside them, a `chest` stands against a wall and pairs with the chest beside it, a `trapdoor` hangs by a wall or sits at a coordinate triple, open or shut, a `beam` lays a run of logs along a wall top or over a door or window, a `note_block` takes the note and instrument its line writes, a `sign` hangs on a wall or stands on a block, holding the text its line writes, a `bed` lays its two halves with its head to a wall, each writer saves what a sign, a bed, a Bedrock chest pair and a Bedrock note block keep in their block entities, and `fill`, with the coordinate triples it takes (`from=1,1,1`), fills a box with a material or with water, setting `waterlogged` on the blocks the water overlaps. An eave `stair` takes `shape=inner_left` and `shape=inner_right`, so it can name any of a stair's five shapes. A `column` stands a run of blocks upright from a cell, an `arch` cuts a box to air and sets an upside-down stair at each end of its top row, and a window's `shape=arch` leaves the two cells at the ends of its top row to the wall. A `place` line in a `struct` or `def` body builds a `def` inside it, against a wall or at a cell and turned by quarter turns, and a furniture library of ten pieces, such as `table`, `chair` and `bookcase`, builds one the file does not declare. The `raw` escape hatch (`raw_block`, `raw_fill`) puts a block id in a cell or a box after every other member, and an `@edition` guard keeps a raw member to one edition's build. The Tier 0 parts, `repeater`, `comparator`, `redstone_torch` and `redstone_dust`, are placed by hand with their blockstates derived, dust joining what stands beside it, and a guard may hold them too. A member bound to a block only the other edition has is `E_PARITY_UNSUPPORTED`. Decimals (`scale=1.5`) and `nbt={...}` compounds parse, each checked at the literal. A bare value on a header, a `theme` rule or an `assert` line, and a `logic` line without its `=`, is `E_UNEXPECTED_POSITIONAL` where it stands, and the parse goes on to the rest of the file; a `struct` or `def` header takes `size=` and nothing else. A theme's selector rows bind the block of a part of the members they select, corner posts on `walls` with `trim=` and a frame round each `door` or `window` with `frame=`, and a key no part takes is refused. The built-in logic library gains `xor`, `nand` and `nor`, and `mux`, called with its operands named, each with a cell on both editions. The sequential macros join it: `latch`, called as `mux` is, and `delay`, `pulse`, `edge_rising`, `edge_falling` and `counter`, applied to one operand and a stage count where one is counted, each one cell of torches and repeaters on both editions, a `latch` or `counter` keeping its feedback inside it. The remaining sensors and actuators, `lever`, `button`, `daylight`, `observer`, `lamp`, `piston` and `dispenser`, stand against a wall as a plate does and bind to the logic layer, an actuator through a patch too. `cairn compile` builds each struct's circuit at full size in the layers its `circuit` line reserves under the floor, wiring every sensor and actuator from below, and the struct rises over it. `assert latency` bounds the ticks from one signal to another, checked per edition against the laid circuit, a tick simulator checks `assert truth` and `assert always` against it, the sequential macros included, so `redstone-door` verifies, and `E_NO_PORTABLE_IMPL` refuses a circuit that depends on update order: an observer reading back what the circuit drives, and on Java a piston or dispenser a sensor powers through the cell above it. `cairn compile --structure-format litematic` writes Litematica `.litematic` schematics, a site as one file with a region per placement and per walkway, so a site named after a device Windows reserves is refused too (`E_INVALID_SITE_NAME`). The structured entities, `painting`, `item_frame`, `armor_stand`, `villager` with the `trade` lines it sells, and the displays `text_display`, `block_display` and `item_display`, stand or hang where the anchor model places them and are written into the entity lists of `.nbt` and `.mcstructure`, while `.litematic` and `.schem`, which write none, have `cairn compile` note how many they leave out, `spawn` places any other entity by its id, and an entity's `nbt={...}` stands under an `@edition` guard. A display on Bedrock is `E_PARITY_UNSUPPORTED`, and a `hologram` is built as the member form its theme's slot binds, such as a text display on Java and a sign on Bedrock. The first constraint catalog ships beside the registry packs: a pinned build warns on a block the game would drop or let fall, or an entity hung on nothing (`W_NO_ATTACHMENT_FACE`, `W_UNSUPPORTED_BLOCK`), on water that runs out of it (`W_WATER_SPILL`) and on an entity a block, a door or another entity clips (`W_ENTITY_CLIPPING`), `cairn info` reports semantic-sensitive members and the versions worth testing a build in, and a lock records the members and the catalog's hash. `cairn info` also reports per edition the `inferred range` of versions that declare every block a build paints, which an `@requires` floor above it contradicts with `E_REQUIRES_CONFLICT`, and the `respelled` canonical tokens a version writes under another id; its `verified target` row names the target the source's lockfile records. The evaluation harness asks a model the prompt set of the [evaluation framework](/spec/evaluation/), checks each reply with `cairn check` and `cairn compile`, and records the four primary metrics of each run, so a proposal cites a baseline run and its own. Lowering records each member's anchor, declared and actual bboxes and host face beside its `resolved_state`, a window's `anchor=` names the cell its `offset=` and `y=` place, and a roof's `footprint=` and `bounds=` are read. Two `place` rows of a site whose boxes overlap, or a walkway laid inside a placement it does not join, are `E_PLACEMENT_OVERLAP`. A door or window under a `level` is a `connect` port on that level's base row, and two such ports on one row are joined by a strip on it. `--structure-format schem` writes Sponge Schematic version 3 `.schem` files, each placement and walkway offset by its origin in the site. `cairn import` reads a `.nbt`, `.litematic`, `.schem` or `.mcstructure` file back as a `.crn` of raw members, its boxes folded into `raw_repeat` where they repeat, that compiles back to the file's blocks at the target it is stamped with, and warns with `W_SEMANTIC_LOSS` of what no raw member carries. `cairn diff-blocks` builds a lift of an import at the file's stamp and compares the two cell by cell: the block IoU, `state_accuracy` and residual raw share, the regions that differ with their likely causes, and up to three `edit` lines, each verified by building with it, that bring the lift nearer the file, with `E_DECOMPILE_DIFF` until it converges, and `cairn-lsp` runs it on the text an editor holds as `cairn.diffBlocks`. `cairn-lsp` also answers hover from the keyword reference and the IR, quick-fixes built from each diagnostic's payload, and the diagnostics a client pulls; it checks against the edition and target its `cairn.edition` and `cairn.target` settings pin, completes every canonical block id the built-in packs declare, and runs `cairn.info` for the report `cairn info` prints. `cairn install` puts compiled Java structures into a world, where `/place template` loads them, and enforces cross-version application: a structure built for a newer version than the world is refused, and one built for an older version goes in only with `--allow-cross-version`. The documentation site's playground compiles a source in the browser as it is typed, through `cairn-lang-wasm`, and offers its structure files to download, and a request that prefers `text/markdown` gets a page's Markdown at the page's own URL. Each release attaches the VS Code extension as a `.vsix`, and the extension is on the Marketplace. The redstone DSL turns Stable. **M6.** |
| **2027.1.0** | Every example compiles clean on Java and loads in Minecraft. The specification leaves draft as `2027.1`, and `.crn` syntax, the `compile` / `check` / `info` interface, the diagnostic codes and the tier-1 vocabulary turn Stable. **M3.** |
| **2027.2.0** | Flowing water: the `water` keyword, with the `flow=` and `level=` that make it explicit. |

Beyond `2027.2.0` the schedule is not drawn yet. The spec describes more than this plan reaches: the
lift that turns an import into walls, windows and themes, which the reverse direction leaves to an
LLM, and the open questions that wait on the data of the [evaluation framework](/spec/evaluation/),
which shapes to promote to primitives next and interiors. The roadmap will be redrawn around those,
and around feedback from real use, as 2027.2.0 approaches.

## Leaving draft

The specification is titled `2026.06 (draft)`. The label comes off at M3, when the surfaces the
[compatibility tiers](/spec/compatibility/#c2-tier-of-each-surface-by-milestone) list for M3 turn
Stable: `.crn` syntax (chapters 5 to 9 and §10.7), the flags, JSON schemas and exit codes of
`cairn compile`, `check` and `info`, the diagnostic codes, and the tier-1 material vocabulary. From
then on the specification carries the version of the release that ships it, starting with
`2027.1`, and a break to any of those surfaces waits out a `W_DEPRECATED` window.

What stands between today and that point:

- **The diagnostic codes settle.** After M3, adding a code breaks nothing and changing what an
  existing code means does, so changes of the second kind land before 2027.1.0.
  [Compatibility "How a break is communicated"](/spec/compatibility/#c3-how-a-break-is-communicated)
  says which kind a change is, including a placeholder replaced by the behaviour the spec already
  defines.

## How the schedule is enforced

The release strategy itself is automated:

1. **Monthly promote PR** from `canary` to `main` is opened by a GitHub Actions cron at `04:17 UTC`
   on the first of each month. The time is deliberately off the hour, because GitHub Actions crons
   are most likely to be delayed or skipped on the hour. A patch runs the same job by hand, or lands
   a hotfix on `main`. Only `main` is published, so nothing on `canary` reaches users before it is
   promoted.
2. **Version is computed** when the promote or the hotfix lands on `main`, from existing tags: no
   `vYYYY.M.*` tag yet → next is `YYYY.M.0`, otherwise the next in-month patch. The job writes it
   into the workspace `Cargo.toml`, unless a maintainer running it by hand gives the version.
3. **release-plz** writes the changelog section from the commits and opens the release PR against
   `main`. The job then brings the tree-sitter and VS Code manifests to the same version,
   regenerates the parser, and folds the `changelog.d/` fragments into `CHANGELOG.md`.
4. **Human review** merges the release PR into `main`, for a patch as for a minor.
5. **Publish** runs on that merge: `cargo publish` every crate except `xtask` and `eval` to
   crates.io and tag `vYYYY.M.N`; build binaries for Linux, macOS, and Windows on `x86_64` and
   `aarch64`, each target on a runner of its own, and attach every archive with its SHA-256 checksum
   to a GitHub Release, beside a sigstore bundle for each archive except the Windows `aarch64` one,
   and a signed CycloneDX SBOM; package the VS Code extension, attach the `.vsix` with its checksum
   and sigstore bundle, and publish that file to the Visual Studio Marketplace and Open VSX; publish
   the tree-sitter grammar to npm; and open a PR that merges `main` back into `canary`. The
   release run waits for these builds and fails when one of them does not succeed.

Compatibility expectations across this schedule are defined separately by
[compatibility tier](/spec/compatibility/): the lockfile format is **Stable** from 2026.11.0, where
M2 is reached, and the LSP wire protocol from M5; the redstone DSL follows from 2026.12.0, where M6
is reached, and `.crn` syntax at M3; the Rust API stays **Internal** throughout, and most other
surfaces sit at **Evolving** for now.

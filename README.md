# Cairn

> Language: **English** ([日本語](README.ja.md))

Cairn is a description language for Minecraft builds. You write what you want — a 9×7 cottage with cobblestone walls, a gable roof, windows across the front — and the compiler works out the blocks: which way each roof stair faces, where the openings land, the coordinate math, and the block IDs each edition and version actually uses.

A cairn is a stack of stones raised to mark a place. So is a Minecraft build.

## Install

Every [release](https://github.com/kage1020/Cairn/releases/latest) attaches a prebuilt archive for Windows, macOS and Linux, and the [install page](https://cairn.kage1020.com/install/) has the commands that fetch the one for your system and put `cairn` on your `PATH`. With Rust installed, one command builds it:

```sh
cargo install cairn-lang-cli
```

Each archive, for `x86_64` or `aarch64`, contains `cairn` and the `cairn-lsp` language server. All but the Windows `aarch64` archive carry a sigstore bundle; cosign ships no binary for that platform. From 2026.12.0, each release also attaches the [VS Code extension](editors/vscode/) as `cairn-lang-<version>.vsix` and publishes that file to the Visual Studio Marketplace and Open VSX.

From a checkout, `cargo build --release` puts both binaries in `target/release/`.

## Quick start

Write `cottage.crn`:

```
@cairn 2026.09
@requires version>=1.20

theme medieval:
  slot floor -> @oak_planks
  slot wall  -> @cobblestone
  slot roof  -> @spruce_stairs
  slot glass -> @glass_pane
  walls[class=outer]  -> trim=@spruce_log
  window[class=small] -> frame=@spruce_wood

struct cottage size=9x7
  floor  mat_slot=floor
  walls  class=outer mat_slot=wall height=4
  door   side=front at=center
  window class=small side=front offset=2 y=2 size=1x2 sym=true mat_slot=glass
  roof   kind=gable mat_slot=roof overhang=1
```

Compile it:

```sh
cairn compile cottage.crn --edition java --target 1.21.4
```

You get two files:

- `cottage.nbt`, a vanilla structure file a structure block can load.
- `cottage.crn.lock`, which records the source hash, the resolved target, and the registry pack the build used.

Put the structure into a Java world saved by 1.21.4, and `/place template minecraft:cottage` builds it there:

```sh
cairn install cottage.nbt --world ~/.minecraft/saves/MyWorld
```

That is where Linux keeps worlds. On Windows they are in `%APPDATA%\.minecraft\saves`, and on macOS in `~/Library/Application Support/minecraft/saves`.

Into a world saved by another release, `cairn install` refuses the file and names the `--target` to recompile at, where one fits: the game cannot read a structure newer than itself, and upgrades an older one only with losses, so an older one goes in only with `--allow-cross-version`.

The same file builds for Bedrock:

```sh
cairn compile cottage.crn --edition bedrock --target 1.21.60
```

This writes `cottage.mcstructure`, which a structure block or a behavior pack [takes into a Bedrock world](https://cairn.kage1020.com/worlds/#bedrock-edition). Nothing in the source changed — the edition is a flag, not a dialect. Where Bedrock genuinely cannot express something (stair corner shapes, for one), the compile says so rather than quietly dropping it.

## Before you build

`cairn check` runs the same analysis without writing anything. Give it an edition and a target and it checks block IDs too, naming the block you probably meant:

```
$ cairn check cottage.crn --edition java --target 1.21.4
cottage.crn:6:17: error[E_UNKNOWN_ID]: `minecraft:cobblestoen` is not a block in `java 1.21.4`
  note: `java 1.21.4` spells the nearest block `minecraft:cobblestone`
…
```

Diagnostics name what is wrong and what a valid value looks like, so a failed build tells you what to type next. `--format json` emits the same findings in machine-readable form, so the write-check-fix loop works as well for tools as it does by hand.

`cairn info` tells you which versions a file builds for before you pick a target, and which one its lockfile says the last compile verified:

```
$ cairn info cottage.crn
registry compatibility:    1.20 .. latest
inferred range:            Java: 0.0 .. latest   Bedrock: 0.0 .. latest
edition portability:       Java: portable: 10  degraded: 0  unsupported: 0   Bedrock: portable: 10  degraded: 0  unsupported: 0
respelled:                 Java: none   Bedrock: none
buildable targets:         Java: 1.20.4, 1.21, 1.21.4, 26.3, 26.4.1   Bedrock: 1.21.0, 1.21.40, 1.21.60, 1.26.60, 1.26.70
intended targets:          (none declared)
semantic-sensitive:        Java: (none)   Bedrock: (none)
recommended test targets:  Java: 1.20.4, 26.4.1   Bedrock: 1.21.0, 1.26.70
verified target:           bedrock 1.21.60/block version 18168865, source unchanged, written by Cairn 2027.1.0
```

## What works today

- `cairn parse`, `check`, `info`, `lower`, `compile`, `import`, `diff-blocks`, `install`, and `docs`.
- Java `.nbt`, Litematica `.litematic` or Sponge Schematic `.schem`, and Bedrock `.mcstructure`, output from one source.
- `cairn import`, which reads any of those four files back as a `.crn` of raw members that compiles back to the same blocks. It recovers blocks and their regularity, not intent, and says so with `W_SEMANTIC_LOSS`.
- `cairn diff-blocks`, which compares a structure file with what a `.crn` builds at the file's target: the block IoU, the regions that differ with their likely causes, and `edit` lines that close them, until a lift converges.
- `cairn install`, which puts Java structure files into a world for `/place template` to load, refusing one built for a newer version than the world, and one built for an older version unless `--allow-cross-version` is given.
- Members: floors, walls, doors, windows square or arched (`shape=arch`), roofs (`gable`, `shed`, `hip`, `flat`), stairs, staircases and ladders between levels, beams, columns, arches, chests, trapdoors, note blocks, signs with their text, beds, the redstone sensors and actuators (pressure plates, levers, buttons, daylight detectors, observers, lamps, pistons, dispensers), redstone parts placed by hand (`repeater`, `comparator`, `redstone_torch`, `redstone_dust`), fills of a material or of water, raw blocks that name a block id (`raw_block`, `raw_fill`, `raw_repeat`), and `level` grouping.
- Furniture: a library of `def`s (`table`, `chair`, `fireplace`, `bookcase` and more) that a `place` line in a body builds against a wall or at a cell, turned to face into the room, and the file's own `def`s placed the same way.
- Entities: paintings, item frames, armor stands, villagers with the trades they sell, the displays (`text_display`, `block_display`, `item_display`), any other entity by its id (`spawn`), and a `hologram` a theme builds per edition, a text display on Java and a glowing sign on Bedrock.
- Themes with slots, per-edition variants, and selector rows that bind the block of a part: the corner posts of `walls` and the frame round each door and window.
- `edit` patches that change the members a selector or an address selects, without rewriting their lines.
- A per-source lockfile, and registry packs carrying per-version block IDs, rename aliases and meaning tokens, so a canonical token is written the way each target spells it.
- A constraint catalog beside the packs: a build pinned to a target warns on a lever or torch with nothing to hold it, sand over air, water that runs out of the structure, and an entity a block, a door or another entity clips, and `cairn info` and the lockfile name the members whose meaning changes at a Java version.
- Redstone described as logic: `cairn compile` builds each struct's circuit at full size under its floor, wired to its sensors and actuators, and checks its `assert truth`, `latency` and `always` lines against it per edition.
- `cairn-lsp` with diagnostics against the target the editor pins, completion, hover, quick-fixes, and the `cairn info` and `cairn diff-blocks` reports, plus a [VS Code extension](editors/vscode/).
- A tree-sitter grammar, for editors that want highlighting without the language server.
- A [playground](https://cairn.kage1020.com/playground/) on the documentation site, where `cairn-lang-wasm` compiles a source in the browser as it is typed and offers its structure files to download.

**Experimental.** `cairn synth --experimental-logic-synth` prints each stage of the redstone pipeline as JSON: synthesis, netlist construction, edition selection, placement, routing, delay insertion, and legalization. The output shape is free to change.

**Not yet.**

- Flowing water, the `water` keyword with its `flow=` and `level=`.
- Lifting an import into walls, windows and themes, which the reverse direction leaves to an LLM and `cairn diff-blocks` checks.

## Key ideas

- **Declare intent, not blockstate.** A gable roof knows which way its stairs face and whether each one sits top or bottom half; you never write `facing=` for it. Blockstate is derived, and you override only when the value *is* the intent.
- **Order doesn't matter.** Write members in any order; the compiler sorts them into fixed phases (massing → envelope → openings → fixtures → fluids → redstone → raw).
- **Themes separate "where" from "what".** Structure carries `mat_slot`s; a theme binds those slots to materials, the way a stylesheet binds classes. A selector row details the members it selects: in the cottage above, `walls[class=outer] -> trim=@spruce_log` stands spruce log posts at the walls' corners, and `window[class=small] -> frame=@spruce_wood` frames both windows in spruce wood. Delete the two rows and the cottage is cobblestone to the corners.
- **Recompile, don't transcode.** The portable artifact is the `.crn` source. Structure files are build output for one edition and version, like a binary.
- **Fail loud.** An unknown block, an unresolvable slot, or a target that cannot express your intent is an error or a named degradation, never a silent substitution.

## Documentation

The project's prose lives at <https://cairn.kage1020.com/>. A Japanese translation lives under `/ja/<path>/`.

- [Tutorial](https://cairn.kage1020.com/tutorial/) — the shortest path from install to a structure file in your world.
- [Write your own house](https://cairn.kage1020.com/authoring/) — every member with its keys, and recipes for storeys, rooms, furniture and lights, on one page.
- [Examples](examples/) — whole builds such as `farmhouse`, `manor`, `vault` and `farmstead`, the tutorial's `cottage`, `themed-tower`, `bungalow`, `redstone-door` and `village`, and the smaller files that cover one member each.
- [Specification](https://cairn.kage1020.com/spec/) — the normative reference, with a [glossary](https://cairn.kage1020.com/spec/glossary/) that cuts across all of it.
- [Developer Guide](https://cairn.kage1020.com/development/) — workspace layout, dependency rules, build/test/lint commands.
- [Roadmap](https://cairn.kage1020.com/roadmap/) — what each month is aiming at.

Site source lives in [`website/src/content/docs/`](website/README.md) and is reviewed like code.

The same pages ship with the compiler, and the site also serves them in a form language models read well:

- `cairn docs` lists the site's pages, all but the home page and the playground, as they were when the installed `cairn` was built. `cairn docs spec/syntax` prints one page as Markdown, and `cairn docs spec/lint "Error vs warning"` prints only the section a citation names. It needs no network, and the pages always match what that release implements.
- [`/llms.txt`](https://cairn.kage1020.com/llms.txt) indexes the site for language models. The same pages are also served as Markdown at their URL followed by `index.md` ([`/spec/syntax/index.md`](https://cairn.kage1020.com/spec/syntax/index.md)), and [`/llms-full.txt`](https://cairn.kage1020.com/llms-full.txt) holds every English page in one file.

## Versioning

Releases use date-based versioning, `YYYY.M[.PATCH]`, and version the language, the compiler, and the registry packs together as one bundle. This is a separate axis from the Minecraft version you pass to `--target`. The two are always told apart by flag or keyword, never by format.

[Compatibility Tiers](https://cairn.kage1020.com/spec/compatibility/) set what a version bump may break. Every surface is **Stable**, **Evolving**, or **Internal**. Only a monthly minor release may break an `Evolving` surface, and a `Stable` surface warns with `W_DEPRECATED` for one release before it breaks.

## Contributing

Bug reports, examples that expose a gap, spec critique, and code are all welcome. See [CONTRIBUTING.md](CONTRIBUTING.md) and the [Code of Conduct](CODE_OF_CONDUCT.md).

## License

[Apache License 2.0](LICENSE) © kage1020 and the Cairn authors.

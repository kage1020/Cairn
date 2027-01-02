---
title: "Developer Guide"
description: The Rust workspace, how the crates split, and how to build, test and land a change.
---

This guide covers the Rust workspace and the day-to-day contributor flow. If you are working on the
language spec rather than the compiler, start at the [Specification](/spec/) and
[CONTRIBUTING.md](https://github.com/kage1020/Cairn/blob/main/CONTRIBUTING.md).

> The spec is the source of truth, and the Rust workspace implements it chapter by chapter: what it
> does not cover yet, the spec marks as not implemented.

## Workspace layout

| Path | Contents |
|---|---|
| `Cargo.toml` | Workspace root: shared lints, release profile, MSRV. |
| `.cargo/config.toml` | The `cargo eval` and `cargo xtask` aliases, and the optimized dependencies of the dev profile. |
| `rust-toolchain.toml` | The exact Rust version CI runs, with `rustfmt` and `clippy`. |
| `rustfmt.toml` | Edition 2024, `max_width = 100`. |
| `crates/` | The Rust workspace (below). |
| `eval/` | The evaluation harness and its prompt set ([below](#the-evaluation-harness)). |
| `xtask/` | `cargo xtask lint`: the rules that hold files to each other. |
| `editors/vscode/` | VS Code extension. |
| `examples/` | Worked `.crn` examples. |
| `website/` | This site: Astro + Starlight, including the specification, and the `cairn-lang-docs` crate that embeds its pages. |

Each crate maps back to the spec chapter it implements:

| Crate | Role | Kind |
|---|---|---|
| [`cairn-lang-core`](https://github.com/kage1020/Cairn/blob/main/crates/cairn-lang-core/README.md) | Parser, IR, resolver, lint | lib |
| [`cairn-lang-cli`](https://github.com/kage1020/Cairn/blob/main/crates/cairn-lang-cli/README.md) | The `cairn` binary | bin |
| [`cairn-lang-nbt`](https://github.com/kage1020/Cairn/blob/main/crates/cairn-lang-nbt/README.md) | Java / Bedrock NBT codec | lib |
| [`cairn-lang-formats`](https://github.com/kage1020/Cairn/blob/main/crates/cairn-lang-formats/README.md) | `.nbt` / `.litematic` / `.schem` / `.mcstructure` writers and readers, the importer, registry packs, portability, the build every front end runs, the `cairn info` report and the `cairn diff-blocks` run built on it, and the Java world a structure is installed into | lib |
| [`cairn-lang-redstone`](https://github.com/kage1020/Cairn/blob/main/crates/cairn-lang-redstone/README.md) | Logic synthesis, place-and-route, and the tick simulator that checks a circuit against its assertions | lib |
| [`cairn-lang-lsp`](https://github.com/kage1020/Cairn/blob/main/crates/cairn-lang-lsp/README.md) | Language Server Protocol | lib + bin |
| [`cairn-lang-wasm`](https://github.com/kage1020/Cairn/blob/main/crates/cairn-lang-wasm/README.md) | WebAssembly bindings, which run the [playground](/playground/) | cdylib + rlib |
| [`cairn-lang-tree-sitter`](https://github.com/kage1020/Cairn/blob/main/crates/cairn-lang-tree-sitter/README.md) | Grammar for editor highlighting, also published to npm | lib |
| [`cairn-lang-docs`](https://github.com/kage1020/Cairn/blob/main/website/rust/README.md) | This site's Markdown pages, embedded for `cairn docs` | lib |
| `eval` | The harness the [Evaluation Framework](/spec/evaluation/) calls for, run as `cargo eval` | lib + bin, unpublished |
| `xtask` | The repository's own lint rules, run as `cargo xtask lint` | bin, unpublished |

## Dependency rules

`cairn-lang-core` sits at the root. `cairn-lang-cli`, `cairn-lang-lsp`, and `cairn-lang-wasm` are
leaf integrations that nothing depends on. `cairn-lang-formats` is the only crate that pulls in
`cairn-lang-nbt`, and it depends on `cairn-lang-redstone` too, since the build it runs lays each
struct's circuit. `cairn-lang-docs` depends on nothing. Its manifest is `website/Cargo.toml`, so the
pages it embeds are the site's own sources, with no copy to drift. `eval` reads the spec pages from
`cairn-lang-docs` and lexes and parses with `cairn-lang-core`, but checks every program by running
the `cairn` binary, so it measures what an author sees; nothing depends on it.

- **`cairn-lang-core` knows nothing about NBT, file formats, redstone simulation, or editor
  protocols.** The block-array IR is the universal pivot ([Architecture](/spec/architecture/));
  everything beyond it lives in a sibling crate.
- **`cairn-lang-nbt` is the byte codec and nothing more.** Litematica regions, schematic palettes,
  and Bedrock's `.mcstructure` quirks belong in `cairn-lang-formats`.
- **`cairn-lang-redstone` reads sensors, actuators, and `circuit` reservations from core's Intent
  IR**, then lays its own pads and owns its own IR layers
  ([Redstone §14.8](/spec/redstone#148-connection-to-the-ir-and-phases)).
- **What the front ends report is built in a library.** `cairn-lang-formats`' `build` module holds
  what a front end runs over a source for a build: the gate `cairn check` applies and everything it
  reports, the lowering at a target, the circuits, laid or only synthesized, and the run-level
  refusals. Its `info` module builds the `cairn info` report on those
  passes, and its `diff_blocks` module the `cairn diff-blocks` run. `cairn`, the language server and
  the playground all call them, so they report the same findings in the same words, and neither
  `cairn-lang-lsp` nor `cairn-lang-wasm` depends on `cairn-lang-cli`.

## Toolchain

| Tool | Pinned by | Notes |
|---|---|---|
| Rust | `rust-toolchain.toml` | An exact version, not a channel. With `rustfmt` and `clippy`. |
| Edition 2024, MSRV | `Cargo.toml` | Workspace package metadata, inherited by every crate. |
| Formatting | `rustfmt.toml` | `max_width = 100`, Unix line endings. |
| Lints | `[workspace.lints]` in `Cargo.toml` | `unsafe_code = forbid`, `missing_docs = warn`, `clippy::all` + `clippy::pedantic`. |

The Rust version is exact because CI treats every clippy finding as fatal. On a channel, a Rust
release would turn every open branch red by itself, with findings in files the branch never
touched. The pin decides when new lints arrive, not whether they do: bumping it is a pull request of
its own, carrying whatever the new release found.

The pin is not the MSRV. `rust-version` is the floor a consumer needs, and raising the pin does not
raise it. That number lives only in `Cargo.toml`. CI's `MSRV` job reads it back out with
`cargo metadata` and checks the workspace with that compiler, so a change that reaches for a newly
stabilised API goes red in CI rather than for a consumer.

Every crate except the tree-sitter one inherits these with `[lints] workspace = true` and writes no
`[lints.*]` table of its own; the next paragraph explains why the tree-sitter crate carries a copy.
Inheritance is opt-in per crate and all-or-nothing. A crate without that line receives none of the
workspace lints, so a lint added to the workspace later would silently skip it.

`unsafe_code` is forbidden everywhere except one module: `ffi` in the tree-sitter crate's Rust
binding, which is the only way to reach the generated C parser. `forbid` cannot be lifted, so that
crate alone carries a copy of the workspace lints with `unsafe_code` at `deny`, and `ffi` lifts it
with `#![expect(unsafe_code)]`. `cargo xtask lint` keeps the exception that narrow:

- its `manifest` rule fails if the workspace level is anything but `forbid`, if a crate does not
  inherit the workspace lints, or if the tree-sitter copy differs from them in anything else. It
  also holds every published crate to the workspace `homepage`, the documentation site, which
  cargo would flag as redundant if it named the repository;
- its `unsafe-code` rule fails if an `allow`, `expect`, `warn` or `cfg_attr` attribute names
  `unsafe_code` outside that module.

If another use case ever needs `unsafe`, it lifts the lint on a single module with documented
invariants and adds that file and module to the rule's `ALLOWED` list. It never uses `#[allow]` at a
call site.

## Build, test, lint

CI runs these on Linux, macOS, and Windows, checks the workspace once more at the
declared MSRV, and builds the API docs on Linux (below). Run them before opening a PR.

```sh
export RUSTFLAGS="-D warnings"
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked --no-fail-fast --all-targets -- --include-ignored
cargo test --workspace --locked --no-fail-fast --doc
```

CI sets the same `RUSTFLAGS`, so any new warning fails a build of any target, the tests and benches
included.

`--all-targets` adds the bench targets, which `--workspace` alone does not select, and runs each
bench once, as an untimed test. It also leaves out the doctests, which the last command runs.
`-- --include-ignored` adds the tests marked `#[ignore]` as too slow for a plain `cargo test`, such
as the walk over every entry of the built-in Bedrock pack. `--no-fail-fast` runs every test target
after one fails, so one run reports every failing crate.

CI's `Lint` job runs `cargo fmt --all -- --check` once, since formatting does not depend on the
platform. It also runs `cargo xtask lint`, which compares files with each other rather than testing
behaviour: README inventories, spec citations, the diagnostic catalog, the copies of the
version, and the lint configuration. `cargo xtask lint --list` names the rules, and each rule's
module in `xtask/src/rules/` explains why it exists.

CI also builds the API docs twice on Linux, with rustdoc's warnings fatal, because clippy does not
see a doc link to a private item or to a path that no longer resolves. The first run covers the
public surface, and it is the only one that flags a public doc linking to a private item. The
second also covers the docs only a contributor reads:

```sh
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked --all-features --document-private-items
```

Two benches time the passes a build spends most of its time in: `lowering` in `cairn-lang-core`
and `place_and_route` in `cairn-lang-redstone`. They call the passes in-process, since timing the
CLI over an example would mostly time process startup. They generate their sources, since an
example-sized source goes through a pass faster than the timer can tell a change apart. They take
their settings from the release profile, except `panic`: Cargo builds benches with unwinding, as it
does tests.

CI runs the benches once as tests, as above, but never times them. They exist to measure a change to
`[profile.release]`, above all to `opt-level`, before it is made.
[CONTRIBUTING.md](https://github.com/kage1020/Cairn/blob/main/CONTRIBUTING.md) walks through
comparing two profiles with them. To run both:

```sh
cargo bench -p cairn-lang-core -p cairn-lang-redstone --bench lowering --bench place_and_route
```

### The playground's module

The [playground](/playground/) runs `cairn-lang-wasm` built for the browser by `wasm-pack`. With
the `wasm32-unknown-unknown` target and the `wasm-pack` that `WASM_PACK_VERSION` in
`website/scripts/build-wasm.sh` names installed, build it into the site from `website/`:

```sh
pnpm run build:wasm
```

The script, `website/scripts/build-wasm.sh`, writes the module to `src/playground/pkg/`, which git
ignores, and prints the size of the module. `--install` installs rustup, the target and `wasm-pack`
first where they are missing, as the deploy does. `pnpm build` bundles the module when it is there;
without it the site still builds, and the playground says it was built without one.

CI's `WebAssembly` job builds the module, and runs the tests that only a wasm32 build compiles, in
Node:

```sh
wasm-pack test --node crates/cairn-lang-wasm
```

### The examples in Minecraft

`cargo test` holds what Cairn writes to Cairn's own reading of each format. Whether the game reads
a file the same way is the job of the `Minecraft` workflow, whose check is
`Examples load in Minecraft Java`. It runs weekly, and on a pull request or a push to `canary` that
touches the examples, `cairn-lang-core`, `cairn-lang-nbt`, `cairn-lang-formats` and its registry
packs, `cairn-lang-redstone`, which picks the blocks and states of each circuit, `cairn-lang-cli` or
`Cargo.lock`.

For each targetable row of the built-in Java pack, the job compiles every example and has that
version's server jar load each `.nbt` through its data generator. `--dev` turns the files into
SNBT, and `--server` turns them back into structures through the DataFixer and the template loader.
Unlike a running world, that loader does not filter blocks by enabled features, so a block behind an
experiment passes here and still loads as air in a world without the experiment. Block-entity NBT
is kept as written until a structure is placed, so the job does not check it.

The job fails when:

- An example does not compile clean, meaning exit 0 with nothing on stderr, at every shipped
  target. An example with `@requires version>=1.21` fails at 1.20.4 with `E_VERSION_CAP`, and so
  does one that raises any warning.
- A written file uses a key the game does not read, gives `pos` or `size` as anything but three
  `Int`s, or puts two blocks at one position.
- The game reads a block, a property, the `DataVersion`, the `size`, the block count or the entity
  count differently from what was written, or writes no copy of a file. A block's line names the
  file and the cell.
- The data generator logs an exception. It still exits 0 then, so the job reads its log.

To run it locally, with Java 25 and network access to Mojang:

```sh
cargo build -p cairn-lang-cli
python3 .github/scripts/minecraft_load.py --cairn ./target/debug/cairn --target 1.21.4
```

Leave out `--target` to check every shipped version. 26.3 needs Java 25 and 1.21 needs Java 21, so
when the `java` on the `PATH` is older, pass a newer one with `--java <path>`. The script downloads
each server jar from Mojang, checks it against the SHA-1 Mojang publishes, and keeps it under
`~/.cache/cairn-minecraft`. The jars are used under the Minecraft EULA and are never committed. The
data generator writes no world, so it needs no `eula.txt`.

### The registry tables

The built-in packs' block tables are extracted from the game, never written by hand.
`.github/scripts/extract_registry.py` reads each targetable row of an edition's
`data_versions.json`: for Java it runs that version's server jar with `--reports` and reads
`reports/blocks.json`, and for Bedrock it reads the release's block palette as GeyserMC ships it,
pinned in the script by commit and SHA-256. For Bedrock it also derives `states.json`, the state
maps, from GeyserMC's Java-to-Bedrock mappings, pinned the same way, and reads the `--reports` of
the Java release each mapping follows to name its states, so the Bedrock run needs Java 25 as well.
For both editions it derives `connections.json`, what each block is to the rules that join panes,
fences and walls, from the block tags in the server jar of the Java release each version's states
follow, the version itself on Java and the release its state map follows on Bedrock, and from what
that server says of every block state: which of its faces are sturdy and what it covers of a wall
below it. For Java it derives `conductors.json` too, which block states conduct redstone power, from
the same answers. To ask, it boots the server jar with `.github/scripts/BlockStateProbe.java`, which
it runs from its source with the jar's classes on the class path, so both runs need a JDK rather
than a bare Java runtime, and for a release that obfuscates its names it reads the names from the
server mappings Mojang publishes beside the jar. Bedrock's `conductors.json` is written by hand, by
the rule [Versioning and Editions §10.3](/spec/versioning-editions/#103-backend--data-tables) gives,
and `cargo xtask lint bedrock-conductors` fails when a regenerated `states.json` names a Java
conductor it leaves out: give the block a row, conducting or `"unsettled": true`, or record in
`xtask/src/rules/bedrock_conductors.rs` the source that shows Bedrock makes it pass no power. For
Java it also writes `defaults.json`, each block's default state, from the same
`reports/blocks.json`, which marks one state of each block as its default. It rewrites the edition's
`blocks.json`, each targetable row's `data_version` on Java or `block_version` on Bedrock and
`latest` in `data_versions.json`, Bedrock's `states.json`, `connections.json`, Java's
`conductors.json` and `defaults.json`, and the `extracted` record in `pack.json`.

```sh
python3 .github/scripts/extract_registry.py java --java <path to a JDK 25>
python3 .github/scripts/extract_registry.py bedrock --java <path to a JDK 25>
```

With `--check` it writes nothing and fails when a committed file differs from what the game says,
which is the `Minecraft` workflow's `Registry tables match the game` check. To add a target, add its
row to `data_versions.json` (and, for Bedrock, the pins of its palette and its state map to the
script), run the extraction, and rerun the load check above. A Java property a state map drops needs
a row in Bedrock's hand-written `sensitivity.json`, saying what dropping it costs, and the run
refuses until it has one. The edition's hand-written `absent.json` lists the other edition's blocks
it lacks, so a new version that adds one of them makes the pack refuse to load until that row goes.
The pack refuses to load too when no version writes a token or a block a row of the hand-written
`meanings.json` names, or a version gives the token's block a state named as the row's meaning
token. Java's hand-written `renames.json` needs a row for each block or state the game's data fixer
respells on the way to the new release, which an import reads an older file by, and the pack tests
fail while an older target's block has none. The pack hash moves with every table, so the
`builtin_*_pack_hash` snapshots in `cairn-lang-formats` move too.

`.github/scripts/pack_releases.py` compares both packs with the releases Mojang lists. It fails when
a release since an edition's first row has no row in `data_versions.json`, or when `latest` is not
the newest one. The `Minecraft` workflow runs it weekly, and the release workflow writes what it
says into the promote-to-main PR. A release that no target needs gets a row with `"targetable":
false`, unless it is the newest.

The constraint catalog, `registry-data/constraints.json`, is written by hand for both editions
([Lint §11.4](/spec/lint/#114-constraint-catalog)), and no script regenerates it. Its loader refuses
an id no Java version's `blocks.json` declares and a state value none gives the block, so a renamed
or removed block fails the catalog's load test until its row follows. Its hash is its own, outside
the pack hashes, and the `the_builtin_catalog_loads_and_hashes_its_text` snapshot moves with every
edit.

The retired spellings, the table in `src/registry/retired.rs` of `cairn-lang-formats`, are written
by hand too: the ids releases older than any target used, each with the ids its blocks go by since
([Versioning and
Editions](/spec/versioning-editions/#which-registry-an-unknown-id-is-unknown-to)). Its tests refuse a
listed id some version's `blocks.json` declares and a spelling none does. When a target is dropped,
add a row for each id only it declared.

### The evaluation harness

`cargo eval` runs the loop of the [Evaluation Framework](/spec/evaluation/) over the prompt set in
`eval/prompts/`. `cargo test --workspace` covers the whole loop and every metric through recorded
replies, so CI makes no request. A live run asks the Anthropic Messages API with the key in
`ANTHROPIC_API_KEY`, and names its model, edition and target on the command line, since the harness
has no default for any of them:

```sh
export ANTHROPIC_API_KEY=<key>
cargo eval run --model <model id> --edition java --target 1.21.4 --out baseline.json
cargo eval compare baseline.json proposal.json
```

`run` builds this checkout's `cairn` and checks every reply with it, so run it at the commit you
measure; the record names that commit. It reports each prompt on stderr as it ends, and each wait
before it asks the API again, and writes the [run record](/spec/evaluation/#135-run-record) to
`--out`, or to stdout without it. It checks that `--out` can be written before it sends a request. A
run the API or `cairn` stops partway still writes the prompts that ended, names where it stopped,
and exits 1. Other flags:

- `--only <id>` runs that prompt, and an edit prompt's base with it; repeat it for several. A run of
  one prompt is a cheap first check of a key and a model.
- `--page <page>` gives the model that page in place of the specification, named as `cairn docs`
  names it; repeat it for several. `--page authoring` measures what the [authoring
  page](/authoring/) teaches by itself.
- `--max-tokens <n>` caps each reply, 16000 by default.
- `--prompts <dir>` reads another prompt set, as a baseline does for a proposal that changes the
  set, and `--cairn <path>` checks with a `cairn` already built, whose `--version` the record names.
- `--replay <file>` answers from recorded replies instead of the API: `[[conversation]]` tables,
  each with an `id` and its `replies` in order. The record's `backend` is then `replay`.

Each conversation makes one to four requests, and an edit prompt whose base did not converge makes
none, so the 55 prompts, 42 of them generation prompts, cost between 42 and 220 requests. Every
request carries the English spec pages, or the `--page` ones, as a system prompt marked for caching,
and the record's `usage` counts the input tokens written to the cache, read from it and sent
uncached. A reply cut off at `--max-tokens` or declined ends its conversation, and the rates leave
that prompt out.

`compare` takes a baseline record, then a proposal record, and refuses a record that stopped, one
another harness format wrote, and two that did not ask the same model through the same backend
with the same prompt set, edition, target and `max_tokens`. It prints each metric for both runs and
the change, taking token efficiency and edit stability over the prompts both runs converged on.

A prompt is a file `eval/prompts/<id>.toml` holding its `topic` and `prompt`, and for an edit prompt
the `base` it edits, which must be a generation prompt. A change to a prompt, or to the messages the
harness sends around one, changes the record's `prompt_set` hash, so the record no longer compares
with one made before it. `eval/tests/harness/prompts.rs` pins how many prompts each topic holds.

## Conventions for Rust code

- **The spec is the source of truth.** When spec and implementation disagree, fix the
  implementation. If the spec is wrong, send a spec PR first.
- **No linter-ignore directives.** `#[allow(clippy::…)]`, `#[allow(dead_code)]`, and friends are not
  allowed. If a lint fires, the design is the bug. Where a lint is wrong for one item, put
  `#[expect(lint, reason = "…")]` on that item alone.
- **Lift the spec's terms verbatim.** `IntentState`, `MatSlot`, `CanonicalToken`,
  `BlockArrayIr`. Do not invent parallel vocabulary.
- **`missing_docs` is a warning everywhere.** Every public item gets a `///` line, and every crate a
  `//!` block.
- **No Minecraft target constants.** The `(edition, version)` pair is a CLI parameter and must never
  appear in the language semantics ([Compilation Model §4.2](/spec/compilation#42-target-axes)).
- **Errors carry the self-correction triple:** what is wrong / valid candidates / suggested fix
  ([Lint](/spec/lint/)).

## TDD discipline

1. **Design.** Read the relevant spec chapter and restate the slice you are implementing in plain
   prose.
2. **Acceptance criteria.** Write them as bullets, before any code.
3. **Tests.** Translate the ACs into `#[test]` functions.
4. **Implementation.** Make them pass.
5. **Iterate.** Keep tests and implementation in lockstep until green.

A slice is small enough when its acceptance criteria fit in a few lines. Where they do not, land it
in parts.

## Adding a format backend

Format support lives in `cairn-lang-formats`. A new file type needs a writer from the block-array IR
to bytes, streamed so its peak memory does not grow with the volume (`tests/writer_memory.rs`).
Importing it, the reverse direction, needs two more things:

1. A reader from bytes to voxels, built on `cairn-lang-nbt`'s pull reader so one region or one
   list item is in memory at a time and a list or array longer than the format can need is refused
   before it is read. Each of the four formats has one, returning each region or structure as a
   `BlockVolume`, which holds its voxels to its palette and its block entities to its box, or a
   `.mcstructure` as a `BedrockVolume`.
2. An arm in `import::decode_structure`, which turns what the reader returns into block grids and
   reads the version the file was saved at, the `(edition, version)` provenance stamp is chosen
   from ([Ecosystem Interop §12.4](/spec/ecosystem-interop#124-import-stamping-and-pitfalls)).
   Core's `transliterate` writes the `.crn` from the grids whatever the format, so nothing past
   the decode is per format.

If you find yourself reaching into `cairn-lang-core` to add format-specific fields, format concerns
are leaking into the block-array IR. Discuss it before merging.

## Adding redstone primitives

The v1 vocabulary is closed ([Redstone §14.1](/spec/redstone#141-two-tiers-and-the-v1-boundary)):
combinational gates plus `latch`, `pulse`, `delay`, `edge_rising`, `edge_falling`, and `counter`.
Adding to it is a **spec change**. Open a spec PR with:

- the new primitive's signal-graph semantics,
- whether it is combinational or sequential,
- the per-edition cell library entry it lowers to,
- the truth-table, latency, and temporal assertions it must satisfy in the headless simulator
  ([Evaluation Framework §13.4](/spec/evaluation#134-redstone-verification)).

## Where to ask

Open an issue against the relevant spec chapter. A question about implementation alone can point
at the crate README instead. Design questions about vocabulary, IR shape, or error message wording
belong against the spec.

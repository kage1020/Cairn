---
title: Roadmap
description: Date-driven, small-and-frequent releases. Monthly minor with patches as needed, and six named milestones from "source parses" to "redstone simulates", all of them reached.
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
counts as reached with 2026.11.0, the release its Stable contract starts from.

M6 followed with 2026.12.0, when `cairn compile` began building each struct's circuit under its
floor and checking its `truth`, `latency` and `always` assertions against it, and the redstone DSL
turned Stable a release ahead of the rest of `.crn` syntax. M3 completes the set with 2027.1.0.
Every example compiles clean for Java, builds for Bedrock and loads in Minecraft Java, and the
specification leaves draft as `2027.1`. From then on the specification carries the version of the
release that ships it, and a break to a surface the
[compatibility tiers](/spec/compatibility/#c2-tier-of-each-surface-by-milestone) make Stable at M3
waits out a `W_DEPRECATED` window.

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
| **M3, examples work** | Reached in 2027.1.0 | Every example in `examples/` compiles clean with `--edition java` and loads in Minecraft; the specification leaves draft, and the surfaces the [compatibility tiers](/spec/compatibility/#c2-tier-of-each-surface-by-milestone) list for M3 turn Stable |
| **M4, Java/Bedrock parity** | Reached in 2026.8.0 | Same DSL source emits valid output for both editions; parity table populated; per-edition theme fallbacks work |
| **M5, developer experience** | Reached in 2026.8.0 | `cairn-lsp` provides diagnostics and completion in at least one editor (VS Code) |
| **M6, redstone simulates** | Reached in 2026.12.0 | `cairn compile` lays a `logic` graph into the structure file, and a tick simulator verifies `redstone-door`'s assertions against the circuit it built |

## Shipped so far

Each minor release by its headline. The full lists are in the CHANGELOG, which files the first
release under `2026.7.0`; its tag and GitHub release are `v2026.7.1`. Of the patches it lists only
2026.8.2: the commits between the tags are the record of
[2026.7.2](https://github.com/kage1020/Cairn/compare/v2026.7.1...v2026.7.2) and
[2026.9.2](https://github.com/kage1020/Cairn/compare/v2026.9.0...v2026.9.2).

| Release | What it brought |
|---|---|
| **2026.7.1** | The first release. `cairn parse`, `check`, `info`, `lower` and `compile`; the Intent IR, the semantic layer and the block-array pivot; Java `.nbt` output with a lockfile; registry pack ingest and nearest-valid suggestions; `gable`, `shed`, `hip` and `flat` roofs; `site` placements joined by walkways. **M1**. |
| **2026.8.0** | Bedrock `.mcstructure` output, with the parity table and per-edition theme fallbacks. `themed-tower`, `village` and `redstone-door` compile clean, through `level` grouping and eave stairs, walkways routed around structures, and pressure plates, circuit region markers and door actuator patches. `cairn-lsp` with diagnostics and completion, and a VS Code extension; the tree-sitter grammar, on npm as `tree-sitter-cairn`; redstone synthesis, placement, routing, delay insertion and crossing legalization behind `cairn synth --experimental-logic-synth`. **M4**, **M5**. |
| **2026.9.0** | Hardening. A source that does not parse gets a diagnostic like any other; the lockfile is read back, so a rebuild for another target says so; the floor `@requires` declares is enforced; nesting and extents are bounded, so hostile input is refused instead of exhausting the compiler. |
| **2026.10.0** | Version floors in full: `@cairn` is read, `@requires` floors order by DataVersion and may name an edition, a `def` or a `theme` declares its own floor, and `@intended_targets` is weighed against them. A renamed block id is answered from the pack's alias table, and an `assert truth` row may use `-` as a don't-care. |
| **2026.11.0** | `cairn docs` prints the documentation built into the binary, offline, and the site serves each page as Markdown with an `/llms.txt` index. `cairn check` with no target reports the lowering findings that need none, a truth table may be written one row per line, and an even-span hip roof's apex faces away from its ridge. A member its own line cannot place, a pressure plate among them, is the error `E_INVALID_MEMBER`, `redstone-door`'s plates sit where a player can step on them, a name Windows reserves is refused on every host (`E_INVALID_PLACE_ID`, `E_INVALID_STRUCT_NAME`), and `and` / `or` / `not` come from a built-in logic library, which changes the expression shape `cairn parse --format json` prints. The coordinate system is settled on a corner origin and `front = +z`, and the language-evolution policy on announcing changes per release, with no year-based opt-in. Syntax the specification describes but the compiler does not build yet is flagged subject to change, so it stays Evolving when `.crn` syntax turns Stable. The specification lists the tier-1 tokens, the abstract tokens the built-in catalogs declare. The compatibility chapter fixes what `W_DEPRECATED` and `E_BREAKING` mean, which codes are reserved, and which findings are placeholders, raised only until what they stand in for is built. The lockfile format turns Stable. **M2**. |
| **2026.12.0** | Redstone in the structure file: `cairn compile` builds each struct's `logic` graph under its floor, wiring every sensor and actuator from below, checks `assert latency` against the laid circuit, and a tick simulator checks `assert truth` and `assert always` against it, so `redstone-door` verifies and the redstone DSL turns Stable. Members get stable addresses such as `window@front[0]`, which a top-level `edit` line selects to change them before lowering. The built-in packs carry each block's states, extracted from each edition's reports; Java 26.3 and Bedrock 1.26.60 are targets, and the Bedrock writer writes every state through a map per version. Doors, chests, signs, beds, `fill`, `column`, `arch`, furniture built by `place`, entities and the `raw` escape hatch join the members, `.litematic` and `.schem` join the writers, and `cairn import` and `cairn diff-blocks` read a structure file back and compare the rebuild cell by cell. **M6**. |
| **2027.1.0** | Every example compiles clean on Java and loads in Minecraft. The specification leaves draft as `2027.1`, and `.crn` syntax, the `compile` / `check` / `info` interface, the language server's `cairn.info` and `cairn.diffBlocks`, the diagnostic codes and the tier-1 vocabulary turn Stable. **M3**. |

## Monthly scope

The table below is the working plan, month by month, for the releases still ahead. It is denser
than the milestone table because a monthly minor can ship without crossing a milestone gate.

| Release | Scope added |
|---|---|
| **2027.2.0** | Flowing water: the `water` keyword, with the `flow=` and `level=` that make it explicit. |

Beyond `2027.2.0` the schedule is not drawn yet. The spec describes more than this plan reaches: the
lift that turns an import into walls, windows and themes, which the reverse direction leaves to an
LLM, and the open questions that wait on the data of the [evaluation framework](/spec/evaluation/),
which shapes to promote to primitives next and interiors. The roadmap will be redrawn around those,
and around feedback from real use, as 2027.2.0 approaches.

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
   `main`. The job then brings the tree-sitter and VS Code manifests and the READMEs' `cairn info`
   sample to the same version and the specification's title to its minor, regenerates the parser,
   and folds the `changelog.d/` fragments into `CHANGELOG.md`.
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

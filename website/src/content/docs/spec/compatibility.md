---
title: "Compatibility Tiers"
description: "What a release may change: the Stable, Evolving and Internal tiers, and the deprecation window."
---

Cairn ships a single release train under [date-based versioning](/spec/#two-version-axes)
(`YYYY.M.PATCH`). Because CalVer has no semver-style "major" axis, the **scope of what is and is
not safe to break in a release** is set by this document rather than by version numbers.

Every public surface of the project sits in exactly one of three tiers: **Stable**, **Evolving**, or
**Internal**. The tier sets the rules; the version number only records when something happened.

## C.1 Tier definitions

### Stable

The contract is: **breaking changes are announced one release in advance with a `W_DEPRECATED`
warning, and made in the following monthly minor at the earliest.** What the warning says is in
[§C.3](#c3-how-a-break-is-communicated). A surface that no source or command line spells, such as a
JSON output field or an exit code, has nothing to carry the warning, and is announced in the
CHANGELOG's `Deprecations` section alone.

- A breaking change reaching `Stable` MUST be referenced from the next month's CHANGELOG.
- Renames MUST keep the old name working for the deprecation window.
- A default value, and what a spelling builds, MAY change after a release that warns of it, and the
  warning MUST name a spelling that builds the same in both releases. Neither MUST change without
  that warning.
- Downstream consumers can pin a minor version (`cairn ~= 2026.7`) and expect at least the
  next monthly minor to compile their inputs unchanged.

Stable surfaces:

- `.crn` syntax that is normative in the spec (keywords, headers, block kinds, blockstate
  primitives, theme/material primitives, edition guards), except what a section flags
  [subject to change](#subject-to-change).
- The redstone DSL of [chapter 14](/spec/redstone/) (the `logic`, `circuit` and `assert` lines, the
  built-in logic library, signal bindings and the sensors and actuators they bind, Tier 0 parts),
  except what a section flags [subject to change](#subject-to-change).
- The lockfile format (`<source>.lock`: fields, hash inputs, the `verified` semantics defined in
  [§10.6](/spec/versioning-editions/#106-provenance-and-lock)).
- `cairn compile`, `cairn check`, and `cairn info`: their flag names, argument shapes, JSON
  output schemas ([Lint §11.2](/spec/lint/#112-machine-readable-payload), and for `cairn info`'s
  report [§10.5](/spec/versioning-editions/#105-which-version-is-it-for-has-three-answers)), and
  process exit codes ([Compilation Model §4.9](/spec/compilation/#49-exit-codes)), apart from a
  flag or flag value in its first three monthly minors.
- The language server's commands, such as `cairn.info`: their names and argument shapes, apart
  from a command in its first three monthly minors. What one returns takes the tier of the CLI
  output it carries.
- The tier-1 material vocabulary: the abstract tokens the built-in `materials` catalogs declare,
  listed in [§7.2](/spec/materials-themes/#tier-1-tokens). Adding one is not a break.
- The error and warning codes (`E_*`, `W_*`) [Lint §11.1](/spec/lint/#111-diagnostic-codes) lists,
  but for the ones only an Evolving subcommand raises, and the meaning the spec states for a
  reserved code ([§C.3](#c3-how-a-break-is-communicated)).

### Evolving

The contract is: **breaking changes ship in any monthly minor and are listed in the CHANGELOG.**
No deprecation window is promised.

- Consumers SHOULD read the CHANGELOG before bumping the minor.
- Patches MUST NOT introduce Evolving-tier breaks; only monthly minors may.
- A surface MAY graduate from Evolving to Stable by being moved in this document plus CHANGELOG.
  Demotion (Stable → Evolving) is forbidden short of a spec amendment.

Evolving surfaces:

- Spec chapters or sections explicitly marked as draft (the [Open Issues](/spec/open-issues/)
  list), and the syntax a section flags [subject to change](#subject-to-change).
- New flags and flag values of `cairn compile`, `cairn check` and `cairn info`, and new language
  server commands such as `cairn.info`
  ([§10.5](/spec/versioning-editions/#the-report-in-an-editor)) and `cairn.diffBlocks`
  ([§12.2.5](/spec/ecosystem-interop/#1225-the-report-in-an-editor)), during their first three
  monthly minors after introduction. What a language server command returns is the JSON document
  of the subcommand it runs, at that document's tier.
- Every `cairn` subcommand but the three Stable ones and `cairn synth`, which is Internal: `parse`,
  `lower`, `import`, `diff-blocks`, `install` and `docs`, and each one added later. A subcommand's
  flags, output and exit codes are Evolving with it, but for what the Internal tier lists, and so
  are the codes [Lint §11.1](/spec/lint/#111-diagnostic-codes) lists that only such a subcommand
  raises. A subcommand stays Evolving after its first three monthly minors, until this document
  moves it among the Stable surfaces, so the JSON document of `cairn diff-blocks`, which
  `cairn.diffBlocks` returns, is Evolving as well.
- The registry pack and constraint catalog file layout (their *hashes* feed Stable lock semantics,
  but the *internal structure* is Evolving), and which blocks the built-in catalog lists, so a
  release may raise a constraint check or a `semantic-sensitive` entry on a source an earlier one
  passed ([Lint §11.4](/spec/lint/#114-constraint-catalog)).
- The tier-2 material vocabulary: the block each tier-1 token resolves to at a target
  ([§7.2](/spec/materials-themes/#tier-1-tokens)).
- The block the furniture library's theme binds each of its slots to
  ([§9.1.2](/spec/components-editing-sites/#912-the-furniture-library)). Its defs, their sizes and
  the slots they read are `.crn` syntax, at that row's tier.
- Canonical block tokens: the names a target accepts, which follow its registry pack, and the
  block each names there ([§7.3](/spec/materials-themes/#73-mappings-across-version-and-edition)).
- The CLI's human-readable diagnostic format and prose (the *codes* are Stable; the *prose*
  is not).
- The `--features` set on `cairn-lang-cli` (cargo features) and `[features]` on workspace crates.
- The JavaScript API of the module `cairn-lang-wasm` builds for the [playground](/playground/):
  the names and arguments of `cairn_version`, `compile`, `info` and `targets`, and the fields of
  what `compile` and `targets` answer. A finding in it takes the shape
  [Lint §11.2](/spec/lint/#112-machine-readable-payload) gives, and the `ir` `compile` carries is
  the block-array IR, which is Internal. What `info` answers is `cairn info`'s JSON document for a
  source with no lock beside it ([§10.5](/spec/versioning-editions/#the-report-in-a-browser)), at
  that document's tier.

#### Subject to change

The flag is for the syntax the `.crn` syntax and redstone DSL rows of
[§C.2](#c2-tier-of-each-surface-by-milestone) cover: chapters 5 to 9,
[§10.7](/spec/versioning-editions/#107-java--bedrock-portability), which writes the edition guards,
and [chapter 14](/spec/redstone/). A section there that specifies syntax the compiler does not build
yet opens with a **Subject to change.** paragraph naming that syntax. What the flag names stays
Evolving whatever tier the row gives, and the flag says nothing about the rest of its section. The
change that builds the syntax takes the flag off. The syntax then takes the row's tier, and when
that tier is Stable, the CHANGELOG entry says it graduates. No flag is added to syntax that is
already Stable, since that would be a demotion.

### Internal

The contract is: **no promise. Any release may change anything. Consumers depending on Internal
surfaces are responsible for their own pinning.**

Internal surfaces:

- The Rust API of every workspace crate with a library: `cairn-lang-core`, `cairn-lang-nbt`,
  `cairn-lang-formats`, `cairn-lang-redstone`, `cairn-lang-lsp`, `cairn-lang-wasm`,
  `cairn-lang-tree-sitter` and `cairn-lang-docs`. `cairn-lang-cli` has none, only the `cairn`
  binary. These crates are published to crates.io from the first monthly minor that contains them.
  Each published one opens its crate-level `//!` doc, which docs.rs shows first, and its README,
  which crates.io shows, with the same sentence: that its Rust API is in the Internal tier and
  carries no promise, linked to this definition.
- `cairn synth`, which runs only behind `--experimental-logic-synth`, and the JSON it prints.
- The compiler's intermediate representation (the AST, Intent IR, Semantic IR, block-array pivot
  layouts), and what `cairn parse` and `cairn lower` print of it, in every `--format`: the AST and
  the block-array IR.
- The on-disk shape of incremental build caches (`target/`-equivalents inside the project
  workspace).
- The internal protocol of the language server (its on-wire LSP protocol with VS Code etc. is
  Stable; the way `cairn-lang-lsp` decomposes work internally is not).

## C.2 Tier of each surface, by milestone

The tier of a given surface is not fixed for all time. A surface earns its way to Stable as the
project matures along the [roadmap](/roadmap/). The table is the canonical record.

| Surface | Through M1 | At M2 (minimal build) | At M3 (examples work) | At M5 (DX) | At M6 (redstone) |
|---|---|---|---|---|---|
| `.crn` syntax (chapters 5-9, §10.7) | Evolving | Evolving | **Stable** | Stable | Stable |
| Lockfile format | Evolving | **Stable** | Stable | Stable | Stable |
| `cairn compile/check/info` flags, JSON and exit codes | Evolving | Evolving | **Stable** | Stable | Stable |
| Other `cairn` subcommands (`parse`, `lower`, `import`, `diff-blocks`, `install`, `docs`) | Evolving | Evolving | Evolving | Evolving | Evolving |
| Language server commands (`cairn.info`, `cairn.diffBlocks`) | Evolving | Evolving | **Stable** | Stable | Stable |
| Diagnostic codes (`E_*`, `W_*`) | Evolving | Evolving | **Stable** | Stable | Stable |
| Tier-1 material vocabulary | Evolving | Evolving | **Stable** | Stable | Stable |
| LSP wire protocol (LSP std) | — | — | — | **Stable** | Stable |
| Redstone DSL (chapter 14) | Evolving | Evolving | Evolving | Evolving | **Stable** |
| Tier-2 material vocabulary, canonical block tokens, registry pack layout | Evolving | Evolving | Evolving | Evolving | Evolving |
| Rust API (every crate) | Internal | Internal | Internal | Internal | Internal |

Reading the table: **the column where a row first turns Stable is the soft commitment.** Until that
milestone lands, the project reserves the right to change the surface without a deprecation window.
The columns run in milestone order, which is not the order the milestones are reached in: M5 came
before M2, and M6 before M3. A row is Stable from the release that reaches the milestone
of its first Stable column, even when that milestone comes before one to its left, and a cell to the
left of that column describes the surface only until that milestone is reached.

The Rust API row never graduates within the planned roadmap. Cairn is consumed through the `cairn`
CLI binary and the language server, not as a Rust library. If a downstream consumer wants a stable
embedding API, the project will treat that as a new, separately tracked surface.

## C.3 How a break is communicated

Regardless of tier, every breaking change MUST appear in the CHANGELOG in a section named
`Breaking changes`. For Stable surfaces this is the second appearance, the first being the
preceding release's `Deprecations` section. The sketch below shows the two sections; its version,
date and entries are placeholders, not a release's.

```text
## YYYY.M.0 — YYYY-MM-DD

### Breaking changes
- `cairn compile --java-target` removed (deprecated in an earlier release). Use `--target` with
  `--edition java`.

### Deprecations
- `slot` keyword without an arrow form is now deprecated; emits `W_DEPRECATED`.
  Will be removed no earlier than the next release.
```

A break reaches every file at once. Cairn has no per-file opt-in to a revision of the language,
such as Rust's editions: `@cairn` records the language version a file was written against and
selects no rules ([§5.3](/spec/syntax/#53-headers)), and "edition" names Java or Bedrock
([Glossary](/spec/glossary/#editions-and-versions)). What a release may break is bounded by the
tier of the surface instead, and a Stable surface's `W_DEPRECATED` window gives a file at least one
release to move.

`E_BREAKING` is a reserved code: it does not exist yet, and is added with the first break that needs
it, with the meaning this chapter fixes for it before then. Adding a new code is not a breaking
change; changing the meaning of an existing code is.

`W_DEPRECATED` warns on a source or command line that uses a Stable form inside its deprecation
window, and names the replacement and the earliest release that removes the form. It warns too on a
source whose build a later release changes, by a new default for a key the source leaves out or by
moving what a spelling stands for, and then names the change, the earliest release that makes it and
the spelling to write in its place. Every deprecation raises the one code, and its message says
which form it is about. `E_BREAKING` refuses a source or
command line that uses a form a release has removed from a Stable surface, in place of the error the
form would otherwise earn, and names that release and the replacement. It stays on that form in
every later release, so a removed form never falls back to that other error. A form removed from an
Evolving surface has no deprecation window and gets no `E_BREAKING`: it earns the error any source
spelling it earns, and the CHANGELOG entry names the replacement.

**Reserved codes.** The codes a stable command raises are the ones [Lint
§11.1](/spec/lint/#111-diagnostic-codes) lists, the redstone pipeline's among them. Any other code
the spec names, such as `E_BREAKING`, is a reserved code: no command raises it yet. A
reserved code lands with the meaning the spec states for it, where it states one, and its row
landing is adding a code.

**What a code means.** A code's severity, and the payload
[Lint §11.2](/spec/lint/#112-machine-readable-payload) gives it, are part of what it means.
Adding a field to a payload, a payload to a code that had none, or a value to a field the payload
gives as one of a list is still adding. Removing or retyping a field, renaming a `kind`, or leaving
out a field that was always present changes what the code means.

**Placeholders.** A placeholder is a finding that stands in for what the compiler does not build
yet, and stops being raised there once it is built. That is a bug fix that aligns behaviour with
the spec, which [§C.4](#c4-what-is-not-covered-by-tier) never counts as a break, and the
placeholder's code still means what it meant. A placeholder stands in only for what a
[subject to change](#subject-to-change) flag names, what another chapter says the compiler does not
build yet, or what the spec reserves for a later extension. Source the spec itself refuses keeps its
code. The placeholders today include:

- `E_UNKNOWN_KEYWORD`, on a keyword the spec specifies that the compiler does not know yet, such as
  `water`;
- `W_IGNORED_ARGUMENT`, on an unreached key, which [Lint §11.3](/spec/lint/#113-error-vs-warning)
  lists;
- `W_DEFERRED_MEMBER`, on a member whose line writes what the block-array pass does not lower yet
  ([Lint](/spec/lint/#lowering)), such as a `roof` over a lower storey and a `window` with `repeat=`
  above 1 and `sym=true`.

A placeholder that nothing raises any more keeps its row in
[Lint §11.1](/spec/lint/#111-diagnostic-codes), which says from which release nothing raises it,
and its name is never given another meaning.

## C.4 What is not covered by tier

Two classes of change sit outside this matrix:

- **Bug fixes** that align behaviour with the spec are never breaking, even if a consumer was
  depending on the buggy behaviour. The spec, not the implementation, defines the contract.
- **Output bit-equality** of emitted `.nbt` / `.litematic` / `.schem` / `.mcstructure` is not
  promised at any tier. Two releases may produce structurally-different files for the same source;
  what matters is that the result is valid for the target `(edition, version)` and matches the
  lockfile's `resolved_ir_hash`. See [§10.6](/spec/versioning-editions/#106-provenance-and-lock).

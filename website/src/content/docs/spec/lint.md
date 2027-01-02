---
title: "11. Lint and Constraint Validation"
description: Every diagnostic code with what raises it, which are errors and which warnings, and how findings are reported.
---

The compiler reports warnings and errors with line numbers. Every message MUST carry the
self-correction triple: **what is wrong / valid candidates in the target / a suggested fix**. That
shape is what feeds the loop in [Evaluation Framework](/spec/evaluation/).

## 11.1 Diagnostic codes

This section is the catalog: every code a stable command can raise has a row here, and a code a
stable command raises with no row is a bug in this section rather than a code outside it. A code
another chapter names that no command raises yet, such as `E_BREAKING`, is a reserved code
([Compatibility Tiers §C.3](/spec/compatibility/#c3-how-a-break-is-communicated)). Where a code's
rule belongs to another chapter, the row states what the code means and links there for the rule.
The row is what a reader with a code in hand needs to find, and the chapter is where the behaviour
is defined.

### Duplicates

| Code | Meaning |
|---|---|
| `E_DUPLICATE_SIZE` | A header declares more than one `size=`. |
| `E_DUPLICATE_SLOT` | A `theme` body declares the same slot twice. |
| `E_DUPLICATE_ARG` | A `key=` is repeated in one argument list. |
| `E_DUPLICATE_ID` | Two members share an `id=` in the same body scope. |
| `E_DUPLICATE_SELECTOR` | Two selector rows in one `theme` select the same members and bind the same key. |
| `E_DUPLICATE_ITEM` | Two top-level items of the same kind share a name. |
| `E_DUPLICATE_HEADER` | A single-valued `@directive` is declared more than once. |
| `E_DUPLICATE_CIRCUIT` | A `struct` or `def` body has more than one `circuit` line. |

`E_DUPLICATE_ID` leaves two `place` rows of one `site` body to `E_DUPLICATE_PLACE_ID`
([Sites and placements](#sites-and-placements)), which names the site. That holds for an id
refused as `E_INVALID_PLACE_ID` too: the second row sharing it gets `E_DUPLICATE_PLACE_ID` beside
its own `E_INVALID_PLACE_ID`, so renaming both rows to one usable id raises nothing new. A `place`
row sharing its `id=` with any other row of that body, such as a `connect`, is still
`E_DUPLICATE_ID`. So are two `place` rows indented under one row, which are not in that body.

`E_DUPLICATE_SELECTOR` compares selectors by meaning, not by text: attribute order does not count,
nor does how the attributes are split over brackets, and `class=` / `id=` / `mat_slot=` / `level=`
compare as label text, so `small` and `"small"` are one value.
Rows that bind *different* keys compose and are not reported. Neither are rows whose attributes
partly overlap (see [Materials and Themes §7.1](/spec/materials-themes/#71-slots-as-dependency-injection)).
Every key both rows write counts, one their keyword does not bind as well. Why
`E_DUPLICATE_SELECTOR` is an error is in [§11.3](#113-error-vs-warning).

`E_DUPLICATE_ITEM` treats `theme` / `def` / `struct` / `site` as four separate namespaces, so one
name may appear once in each. For the first three the first declaration resolves and the rest bind
nothing. Two `site` blocks of one name instead merge into a shared `site::NAME::PLACE_ID`
namespace: every place with a distinct `id=` still builds, only a repeated `id=` collides, and
`east_of=` does not reach across the blocks.

`E_DUPLICATE_HEADER` covers `@cairn` and `@intended_targets`. The first declaration is the one read,
and deleting a repeat is its whole repair, so a repeat earns `E_DUPLICATE_HEADER` alone: a repeated
`@cairn` is not also weighed as a language version, nor a repeated `@intended_targets` against the
file's floors. `@requires` is excluded: its floors compose to the strictest across every line, so a
second one adds a constraint ([§5.3](/spec/syntax/#53-headers)).

### Syntax and structure

| Code | Meaning |
|---|---|
| `E_PARSE` | The source did not parse. |
| `E_UNKNOWN_KEYWORD` | The statement keyword, or the member keyword an `edit` line's target names, is not in the known-keyword table. |
| `E_UNKNOWN_ARGUMENT` | A `key=` outside the vocabulary of the member's keyword, written as an argument or inside the member's own `[key=value]`, or outside the `size=` a `struct` / `def` header takes, or a `key=` a `theme` selector row binds that its keyword does not ([Materials and Themes](/spec/materials-themes/#selector-bindings)). |
| `W_IGNORED_ARGUMENT` | A `key=` inside that vocabulary that no pass read on the line it was written on, an `edit` line included. |
| `W_DEPRECATED` | The line builds something else from the release the message names on: `walls` with no `to_roof=` that end below the roof over them ([§4.3](/spec/compilation/#43-gable-roof-voxel-rules)), or a door with `at=left` or `at=right` ([§5.4](/spec/syntax/#54-selectors)). The note gives the spelling both releases read alike. |
| `E_MISPLACED_BINDING` | A `-> value` tail on a member whose keyword cannot emit a signal ([§14.2](/spec/redstone/#142-signal-binding)). |
| `E_MISPLACED_MEMBER` | The keyword is known, but the enclosing body has no reader for it, or it is a `circuit` line under a `level`. |
| `E_UNEXPECTED_POSITIONAL` | A bare value on a line that reads none ([§5.1](/spec/syntax/#51-lexical)). |
| `E_UNSUPPORTED_NESTING` | A member carries an indented body that nothing reads, or a `level` with nothing under it stands inside another `level`. |
| `E_SEMANTIC_IN_EDITION_GUARD` | A known member outside the escape-hatch layer under an `@edition` guard, one other than a raw member, a `raw_repeat`, a `spawn`, a Tier 0 part ([Redstone §14.1](/spec/redstone/#tier-0-parts)) or an entity's line that writes `nbt=`, or a `logic` or `assert` line under one, directly or under a guarded line of that layer ([§10.7](/spec/versioning-editions/#an-edition-guard-holds-the-escape-hatch)). |
| `E_NBT_OUTSIDE_EDITION_GUARD` | An `nbt={...}` compound on a line that reads one, an entity's or a `raw_block`'s, that no `@edition` guard holds ([Entities §8.1](/spec/entities/#81-two-tiers)). |
| `E_TYPE_MISMATCH_LABEL` | A label-typed key's value is not an identifier or string. |
| `E_TYPE_MISMATCH_SIZE` | A `size=` value is not a `WxH` literal, on any line but a `chest`'s, where `size=` is a blockstate ([Blockstate Model §6.1](/spec/blockstate/#61-derive-by-default-promote-on-override)). |
| `E_CONNECT_ARITY` | A `connect` row's shape is not `FROM.PORT to TO.PORT`. |
| `E_INVALID_REQUIRES` | A `requires` expression that is not a version floor, written as the `@requires` header or as a `def` / `theme` body line ([§5.3](/spec/syntax/#53-headers)). |
| `W_INVALID_CAIRN_VERSION` | An `@cairn` value that is not a `YYYY.M[.PATCH]` language version ([§5.3](/spec/syntax/#53-headers)). |
| `W_FUTURE_CAIRN_VERSION` | An `@cairn` value naming a language version later than the compiler reading it. |

`E_MISPLACED_MEMBER` fires on a `connect` inside a `struct` or `def`, or a geometry keyword among a
`site`'s rows. A `place` is read in both bodies, so it draws none ([Components, Editing, and
Multi-building §9.1.1](/spec/components-editing-sites/#911-a-def-placed-in-a-body)). It is reported
once at the offending row, and anything indented under it goes with it.

It also fires on a `circuit` line under a `level`, directly or through `level`s nested in it. A
reservation spans the whole scope, so place-and-route reads a `circuit` line only among the
`struct`'s or `def`'s own members ([§14.5](/spec/redstone/#145-place-and-route)), and one under a
`level` reserves nothing. `E_DUPLICATE_CIRCUIT` counts only the body's own members, so it does not
report that line as well. A `level` that groups nothing, such as one inside another, is
`E_UNSUPPORTED_NESTING` as well: that finding is about the blocks its members lose, and a `circuit`
line writes none.

`E_UNSUPPORTED_NESTING`: only a `level` inside a `struct` or `def` groups members, a `raw_repeat`
holds only the `raw_block` and `raw_fill` lines it writes again, and a `site` body is a flat list. A
line under a `raw_repeat` that is neither is reported on its own, with a note at the `raw_repeat`.
Reported once per dropped subtree, at its root. A `level` directly in a `struct` or `def` body that
writes neither `y=` nor `at=`, or a value in one that gives no row, groups nothing either. The
members under it are reported once, in a finding that names that key and notes the `level`, and the
`level`'s own line draws no `E_INVALID_MEMBER`, since one `y=` or `at=` repairs both. One whose row
reads and whose footprint does not ([Compilation Model
§4.7](/spec/compilation/#a-level-on-its-own-footprint)) is `E_INVALID_MEMBER` at its own line. One
with nothing under it has no members to report, so its line is `E_INVALID_MEMBER` instead
([Lowering](#lowering)). A `level` inside another `level` with no member, `logic` or `assert` line
under it groups nothing and builds nothing. When the outer `level` groups its members, the inner one
is `E_UNSUPPORTED_NESTING` at its own line, whatever its `y=` or `at=`; when the outer one is
dropped too, the inner one is among the members that finding reports. A line under it that an
`@edition` guard refuses counts as none, since no other check reads a refused line.

`E_SEMANTIC_IN_EDITION_GUARD`: the semantic layer is edition-neutral, so a guard holds only the
escape hatch. Reported once at the outermost refused line, with a note at the guard and one at each
edit that would select the line, or one indented under it, were every guard's lines written outside
it; anything indented under that line goes with it. A `connect` end is noted too, when its port id
is on a door or window that is the line or goes with it, and on no member a build reads. No other
check reads the refused line or what goes with it, so it draws no other finding. An unknown keyword
under a guard is `E_UNKNOWN_KEYWORD` instead, offered the keywords a guard may hold: `raw_block`,
`raw_fill`, `raw_repeat`, `spawn`, the Tier 0 parts and the entities that read `nbt=`, or nothing in
a `site` body, where none of them builds.

`E_NBT_OUTSIDE_EDITION_GUARD`: a compound spells one edition's field names, so it stands under that
edition's guard, as a raw id does ([Entities §8.1](/spec/entities/#81-two-tiers)). Reported at the
compound, once per line that writes one.

`E_TYPE_MISMATCH_LABEL`: the label-typed keys are `id=`, `class=`, `mat_slot=`, `use=`, and
`theme=`. A `struct` / `def` header takes none of them, so one written there is `E_UNKNOWN_ARGUMENT`
alone. For `use=` and `theme=` a mistyped value looks the same as an absent key to the resolver.
This code says the key is on the line but unusable; `E_INCOMPLETE_PLACE` says it is missing.

`E_CONNECT_ARITY`: `connect FROM.PORT to TO.PORT` is the one form that reads positionals. The code
covers a missing half, a missing or replaced `to` keyword, extra trailing positionals, and an
endpoint that is not a one-dot `PLACE.PORT` reference. The two endpoints are reported separately,
since they are independent fix sites.

`E_INVALID_REQUIRES`: the accepted shape is an optional edition, `version`, `>=`, and a version
label, with whitespace optional. The code covers a word before `version` that is not an edition, any
other operator, a missing version, a component that does not begin with a digit, holds a character
other than an ASCII letter or digit, or does not fit in a `u32`, a `-` with no readable pre-release
tag after it, and text after the version. It does *not* cover a well-formed label the target edition
has no `DataVersion` for; that is `E_REQUIRES_UNORDERABLE`, and it is not a syntax fact. Both
spellings of the floor are checked, and by the same rule: the `@requires` header, and the
member-level `requires` line a `def` or a `theme` may carry
([§10.4](/spec/versioning-editions/#a-part-may-declare-its-own-floor)). A part no build instantiates
is checked too, because the mistake is in the line, not in whether anything reads it.

`W_INVALID_CAIRN_VERSION`: the accepted shape is `YYYY.M` or `YYYY.M.PATCH`: a four-digit year, a
month `1 … 12`, and an optional patch, every component decimal digits. A leading zero on the month
is accepted and does not change it: `2026.06` and `2026.6` are one version, the first being
calver.org's `YYYY.0M` and the second the `YYYY.M` a Cargo `version` field can carry. The code
covers a value that is not two or three components, a component that is empty or not digits, a year
that is not four digits, a month outside the calendar, a patch past `u32`, and a second word after
the version. The header value is a whole line, so `@cairn 2026.6 draft` names a version and then
something else. `E_INVALID_REQUIRES` and `W_INVALID_CAIRN_VERSION` quote what the line holds with
each control, format and whitespace character other than a space written as its escape, such as
`\u{7f}`, so a character that prints as nothing still shows in the message.

This is deliberately stricter than `@requires`, which reads a Minecraft label out of Mojang's
namespace and only has to order it, so a component there need only *begin* with a digit and a
pre-release tag is a label too. `@cairn` names Cairn's own version, so every component is digits,
`2026.13` is a month that does not exist and `1.2` is a semver rather than a year.

`W_FUTURE_CAIRN_VERSION` is the one thing a compiler can usefully say about a file written against a
language newer than itself: a keyword or argument added after this build is reported as
`E_UNKNOWN_KEYWORD` or `E_UNKNOWN_ARGUMENT`, and only the header knows those findings may be about
the version gap rather than about the lines they name. That reaches what a later language adds
*within* the shapes this one has. A whole new syntactic form, such as a directive or a top-level
item, is `E_PARSE`, and parsing precedes every check pass ([§11.3](#113-error-vs-warning)), so this
finding cannot appear in the case the version gap explains best.

There the header is read out of the text as one line, matched by a leading `@cairn` and read to end
of line, and `E_PARSE` carries a note saying the file declares a later language than the build
reading it. A note rather than a second finding, because a source that does not parse reports
`E_PARSE` alone and that stays true. Only a value that reads as a version earns it: a malformed one
is `W_INVALID_CAIRN_VERSION`'s business, and repeating that on an unrelated parse failure would be
noise.

The two codes never both fire on one directive: a value that is not read as a version has no version
to compare.

### Materials and targets

| Code | Meaning |
|---|---|
| `E_UNKNOWN_ID` | A resolved block ID the pinned target does not declare: a canonical token, or the ID a catalog entry maps, that none of the target's meaning, alias and state-map tables answers ([Materials and Themes §7.3](/spec/materials-themes/#73-mappings-across-version-and-edition)), or a raw block's ID. |
| `E_PARITY_UNSUPPORTED` | A semantic member's `mat_slot=`, the value of a key a `theme` selector row's keyword binds, or a `connect … path=`, resolved to a block only the other edition has, which the pinned target's pack lists as absent ([Versioning and Editions](/spec/versioning-editions/#a-block-only-the-other-edition-has)), or a member places an entity only the other edition has, such as a display on Bedrock ([Entities §8.1](/spec/entities/#displays)). |
| `E_STATE_UNMAPPED` | A block state a member or a walkway's `path=` built that the pinned target's state map has no form for ([Versioning and Editions §10.7](/spec/versioning-editions/#107-java--bedrock-portability)). |
| `E_STATE_DOMAIN` | A property or value of a block state a member resolves to that its block does not take at the pinned target, from a state literal, from a state a member's line writes, or from a state lowering derived ([Versioning and Editions](/spec/versioning-editions/#a-state-is-checked-against-its-blocks-states-at-the-target)). |
| `E_VERSION_CAP` | `--target`, or the target the language server pins, is below an `@requires` or `requires` floor the source declares ([Versioning and Editions §10.4](/spec/versioning-editions/#the-declared-floor-is-enforced)). |
| `E_REQUIRES_UNORDERABLE` | An `@requires` or `requires` floor names a version the target edition's `DataVersion` table cannot place ([Versioning and Editions §10.4](/spec/versioning-editions/#ordering-is-by-dataversion-per-edition)). |
| `E_REQUIRES_CONFLICT` | An `@requires` floor lies above the edition's inferred range, and at or below the newest version the edition's pack carries: every version it admits lacks a block the build paints ([Versioning and Editions](/spec/versioning-editions/#a-floor-is-weighed-against-the-registry)). |
| `E_INTENDED_TARGET_CAP` | Every version `@intended_targets` names is below a floor the same file declares. |
| `W_INTENDED_TARGET_CAP` | Some, not all, of them are. |
| `W_INTENDED_TARGET_UNSUPPORTED` | `@intended_targets` names a version no `--target` of the edition can build. |
| `E_INCOMPATIBLE_MATERIAL` | A member whose geometry attaches blockstates is bound to a material that cannot carry them, or a `pressure_plate` to a block that is no pressure plate. |
| `E_MISSING_MATERIAL` | A member whose only route to what it builds is `mat_slot=` was written without one. |
| `E_UNRESOLVED_SLOT` | A member whose role reads a `mat_slot=` names a slot the bound theme does not declare. |
| `E_UNKNOWN_SLOT_TARGET` | A `slot NAME -> VALUE` whose value is neither a canonical nor an abstract material token nor a member form a `hologram` is built as, or a key a `theme` selector row's keyword binds ([Materials and Themes](/spec/materials-themes/#selector-bindings)) whose value is neither a canonical nor an abstract material token ([Materials and Themes](/spec/materials-themes/)). |
| `E_THEME_SELECTOR_UNMATCHED` | A `theme` selector row that matches no member of the scopes the theme is bound to. A theme no scope binds is not checked. |
| `E_THEME_VARIANT_MISSING` | The pinned edition can bind none of a theme's per-edition variants. |
| `E_INCOMPLETE_PLACE` | A `site`'s `place` row omits `id=`, `use=`, or `theme=` ([§9.3](/spec/components-editing-sites/#93-multi-building-with-site)). |
| `E_UNKNOWN_ABSTRACT_TOKEN` | A `mat_slot=`, or the value of a key a `theme` selector row's keyword binds, resolves to an abstract material token the offered pack's catalog does not declare ([Materials and Themes](/spec/materials-themes/)), or a struct's circuit is built of a circuit token it does not declare ([Redstone §14.5](/spec/redstone/#145-place-and-route)). |
| `W_ABSTRACT_TOKEN_DEFERRED` | The same token with no catalog offered at all, so there is nothing to lift it against. |
| `W_STATE_LITERAL_UNCHECKED` | A canonical token's state literal (`@oak_log[axis=x]`) was taken as written, since the pinned target's pack records no states for its block to check it against ([Versioning and Editions](/spec/versioning-editions/#a-state-is-checked-against-its-blocks-states-at-the-target)). |
| `W_NO_THEME_BOUND` | A scope that reads a `mat_slot=` has no theme bound to it, so no `mat_slot=` it reads resolves to a block. |
| `W_THEME_VARIANT_REBOUND` | A `site`'s `place theme=` names one edition's variant and the pinned edition bound a different one ([Versioning and Editions](/spec/versioning-editions/)). |
| `W_INTENT_DEGRADED` | A palette entry lost an intent the pinned version has no form for, such as a stair's `shape` on Bedrock before 1.26.60, or a state a member wrote that the version works out itself, such as a dust's `connect=` there, in the words of the pack's `sensitivity`, or a Bedrock chest half's `type` where its other half does not stand beside it ([Entities §8.1](/spec/entities/#81-two-tiers)); one line per intent lost ([Versioning and Editions §10.7](/spec/versioning-editions/#107-java--bedrock-portability)). |
| `W_PREVIOUSLY_VERIFIED_TARGET` | The lock being replaced records a different `(edition, version, data_version)`; the line names both ([Versioning and Editions §10.6](/spec/versioning-editions/#106-provenance-and-lock)). A lock whose `verified` is `false` verified nothing, so the line says `recorded for` in place of `verified for`, with `(not verified)` after its target. |
| `W_SEMANTIC_SENSITIVITY` | After `W_PREVIOUSLY_VERIFIED_TARGET`, the members of this build that may resolve differently at the new target: those whose block a `semantic_sensitivity` row lists at a boundary version lying between the version the lock records and the target ([§10.6](/spec/versioning-editions/#106-provenance-and-lock)). |

None of the last three carries a span, since each is about the artifact or its lock rather than a
line. `W_INTENT_DEGRADED` is raised by the commands that run the target's backend, `cairn compile`
and `cairn diff-blocks` ([Ecosystem Interop §12.2.4](/spec/ecosystem-interop/#1224-the-report)).
`W_PREVIOUSLY_VERIFIED_TARGET` and `W_SEMANTIC_SENSITIVITY` are about the lock `cairn compile`
replaces, and no other command raises them.

`E_UNKNOWN_ID`, `E_PARITY_UNSUPPORTED`, `E_STATE_DOMAIN`, `E_STATE_UNMAPPED` and
`E_INCOMPATIBLE_MATERIAL` are raised during block-array lowering, which `cairn compile`, `cairn
lower`, `cairn info` and `cairn check` all run, as does the language server. `E_UNKNOWN_ID`,
`E_PARITY_UNSUPPORTED` on a block, `E_STATE_DOMAIN` and `E_STATE_UNMAPPED` further need a pinned
target, so four commands raise them: `cairn compile --target`, `cairn check --edition E --target
V`, `cairn lower --edition E --target V`, and `cairn info`, which lowers once per supported version
for its `buildable targets` row and prints each refusing version's findings under `note: <edition>
<version> refuses this source`, exiting 0 all the same ([Versioning and
Editions](/spec/versioning-editions/#the-buildable-targets-row)). The language server raises them as
well, once the client's settings pin a target (see below). A `lower` with no `--target` lowers
against no version, as does the rest of `info`'s report, and so does a `compile` whose target the
file's floors refuse ([Versioning and
Editions](/spec/versioning-editions/#the-declared-floor-is-enforced)). A `cairn check` with no
`--target`, and a language server that pins no target, lower with no target at all, so they raise
`E_INCOMPATIBLE_MATERIAL` only on a canonical token some shipped version declares or writes under
another ID, `E_PARITY_UNSUPPORTED` only on an entity the edition lacks, and never
`E_UNKNOWN_ID`, `E_STATE_DOMAIN` or `E_STATE_UNMAPPED` ([§11.3](#113-error-vs-warning)).

`W_STATE_LITERAL_UNCHECKED` is raised by the same lowering at a pinned target, in place of the
`E_STATE_DOMAIN` check, on a state literal it reads from a theme slot or a `connect … path=` whose
block the target's pack records no states for. A property the block lacks or a value outside its
domain would then be written into a Java structure file unchanged, and the warning is what keeps
that from being silent. Both built-in packs record every block's states, so no command raises it
with them.

`cairn check --target` exists so a CI job can gate on the check command and still see the
lowering-stage findings a compile would refuse on. Without it, an id the target does not declare
passes `check` at exit 0 and stops `cairn compile` at exit 1, because the information that decides
it, the one `(edition, version)` pair, is not on `check`'s command line. It requires `--edition` for
the reason [Compilation Model §4.2](/spec/compilation/#42-target-axes) refuses `--target` alone, and
runs the same lowering pass against the same table `compile` does at any target the file's floors
let through, so a lost scope earns the same `E_PARTIAL_BUILD`. What it does not do is anything
`compile` writes: no artifact, no lockfile, and no `@requires` floor enforcement. A lock certifies a
build, so of the two commands only `compile`, which produces one, holds `--target` to the floors
(`E_VERSION_CAP`). The language server shows what `compile` would refuse, so it holds the target it
pins to them as well. So at a target the floors refuse, the two commands name different causes:
`check` pins the target and reports the ids it lacks, with `E_PARTIAL_BUILD` for a scope the missing
ids leave empty, while `compile` checks no id and reports the floor ([Versioning and
Editions](/spec/versioning-editions/#the-declared-floor-is-enforced)). Leaving the flag off still
lowers, with no target, and reports the findings every target that reads their line raises, and with
no `--edition` either, each edition's errors when every edition refuses the source
([§11.3](#113-error-vs-warning)). See [Versioning and Editions
§10.4](/spec/versioning-editions/#104-fail-loud-and-minimum-version-inference).

The language server lowers against what the client pins in its `cairn.edition` and `cairn.target`
settings, which each `workspace/didChangeConfiguration` carries. With neither set it pins nothing
and reports what a `cairn check` with no flag does. An edition alone reports what `cairn check
--edition E` does. An edition and a target report what `cairn compile --edition E --target V`
refuses on before it writes anything: the target, which may be `latest`, is held to the floors, so a
target below one is `E_VERSION_CAP`, a floor the edition's table cannot place is
`E_REQUIRES_UNORDERABLE`, and a target either refuses pins no version ([Versioning and
Editions](/spec/versioning-editions/#the-declared-floor-is-enforced)). The fix note of an
`E_VERSION_CAP` names the setting, `cairn.target`, where the command line's names `--target`. Each
state weighs `@intended_targets` as its command does: in the pinned edition, or in both with none
pinned. Where `compile` stops at the first error, the server reports every pass's findings together,
since an editor shows them all at once. A setting the server cannot read is refused rather than
reported at a span: a `cairn` section that is not an object, a value that is not a string, a target
with no edition, a name that is no edition and a target the edition does not ship are shown to the
client as a message (`window/showMessage`), and the server pins what the rest of the settings name,
the edition alone or nothing. Three kinds of the commands' findings stay with the command line.
`E_PARTIAL_BUILD` is a verdict on a build, so the server does not raise it. The server lays no
circuit, so of the [Redstone](#redstone) codes it raises only those of synthesis, the first of the
circuit's passes, which reads the `logic` lines and the bindings, takes no edition and lays nothing
([Redstone §14.8](/spec/redstone/#148-connection-to-the-ir-and-phases)): the `E_LOGIC_` and
`W_LOGIC_` codes, and the `E_SIM_ASSERTION_FAILED` of an `assert latency` whose end does not depend
on its start. It reports them where the passes before synthesis report no error, as a command
reports the findings of its circuits, so beside an `E_VERSION_CAP` too: `cairn compile` lays its
circuits whatever the floors say of the target. Nor does it weigh a floor against the blocks the
build paints, so it raises no `E_REQUIRES_CONFLICT`: such a floor still shows at the pinned target,
as `E_VERSION_CAP` below it, or at or above it as the `E_UNKNOWN_ID` of a block the target lacks. A
new pin re-reports every open document: published again, or, for a client that pulls diagnostics,
asked for again with `workspace/diagnostic/refresh` where the client takes it, and otherwise
answered in full at its next pull.

`E_INCOMPATIBLE_MATERIAL` today means a sloped roof or an eave `stair` bound outside the stair
family ([Compilation Model §4.3](/spec/compilation/#43-gable-roof-voxel-rules)), a `door` bound
outside the door family ([Syntax §5.4](/spec/syntax/#54-selectors)), a `chest` bound outside the
chest family ([Blockstate Model §6.1](/spec/blockstate/#61-derive-by-default-promote-on-override)),
a `button` bound outside the button family, a `pressure_plate` bound outside the pressure plate
family ([Redstone §14.2](/spec/redstone/#142-signal-binding)), a `trapdoor` bound outside the
trapdoor family, a `beam` bound to a block whose `axis` does not take `x`, `y` and `z`, an `arch` or
a `staircase` bound outside the stair family, a `sign` bound to a block that is no standing sign
with a wall sign at the target, or a `bed` bound outside the bed family ([Blockstate Model
§6.1](/spec/blockstate/#61-derive-by-default-promote-on-override)).

`E_THEME_VARIANT_MISSING` fires only under `--edition`, and is reported **once per logical theme**
however many scopes read it, since they all want the same edit in the same `theme` block. Every
placement naming it is still refused, whatever its `def` reads: a `place`'s `theme=` binds the
theme, the lockfile records the bound theme for the placement, and the theme's floor applies once it
is bound ([Versioning and Editions](/spec/versioning-editions/#a-part-may-declare-its-own-floor)).
A module that names such a theme in no `place`, and whose `struct` and `def` members read no
`mat_slot=` from it, is not reported: the build is byte-identical with or without the pin. A
`mat_slot=` on a keyword that reads none, such as a `level`'s, is not such a read
([§11.3](#113-error-vs-warning)).

`E_THEME_SELECTOR_UNMATCHED` is a warning despite its prefix. A rule that matches nothing overrides
nothing, so every member keeps the material it would have had with the rule deleted; the finding is
about the author's intent rather than about what was built. The prefix is part of the code string,
which is Stable ([Compatibility Tiers](/spec/compatibility/)), so it stays as written. Read severity
from the `severity` field rather than from the first letter.

`E_UNKNOWN_SLOT_TARGET` is an error on the opposite test: no `mat_slot=` pointing at a slot bound to
something other than a material token resolves. A `floor` that names it is left air; a `fill` that
names it paints none of its box; a `walls` that names it is not built and takes up no rows, so a
`door` or `window` cut into it, or a `beam` laid on it, is deferred; a `window` that names it is not
cut, so its wall stays; and a `roof`, eave `stair`, `beam`, `column`, `arch`, `staircase`, `door`,
`pressure_plate`, `button`, `chest`, `trapdoor`, `sign` or `bed` that names it is built from its
default block. A selector row's key bound to such a value lays no part, and its member is built
without it. Were it a warning, a theme whose slots are all mistyped would still build at exit 0
every scope that keeps something to draw, such as a `roof`: shorter than asked, with no floor and no
walls, and only default blocks, less any eave `stair`, `chest`, `trapdoor`, `sign`, `bed`, sensor or
actuator set higher than the shorter structure reaches.

`E_MISSING_MATERIAL` and `E_UNRESOLVED_SLOT` are the two halves of one split, and no member earns
both: the key is absent for the first and present-but-unusable for the second. They have different
repairs, which is why they are different codes: the same division `E_INCOMPLETE_PLACE` and
`E_TYPE_MISMATCH_LABEL` draw on a `place` row. The split is drawn on the keywords that read a
`mat_slot=`. On one that reads none, neither half applies: nothing would read the key, so its
absence is not reported, and its name is not looked up, so a label written there is
`W_IGNORED_ARGUMENT` whatever slot it names ([§11.3](#113-error-vs-warning)).

`E_MISSING_MATERIAL` applies to the roles that put nothing anywhere without one. `floor`, `walls`
and a `fill` with no `fluid=` reach the palette through the applied theme's slot map and have no
default block, so a bare one contributes no voxel. A `fill` with a `fluid=` pours that fluid and is
not reported. A `block_display` shows the block its slot binds, and a `hologram` is built as the
member form its slot binds, so a bare one shows nothing. A `window` without a `mat_slot=` is an
**opening**, carved to air, and is not reported; that is how a narrow slit is punched through a wall
without choosing a species for it. A `roof`, `stair`, `beam`, `column`, `arch`, `staircase`, `door`,
`pressure_plate`, `button`, `chest`, `trapdoor`, `sign` or `bed` paints a default block and is not
reported either, and a `raw_block` or `raw_fill` names its block with `mat=`, whose absence is
`E_INVALID_MEMBER`. `cairn check` raises it, before any lowering, and it needs no theme: a module
that declares none is still told which of its members name no material.

`E_UNRESOLVED_SLOT` is reported **at most once per member per bound theme**. A `def` body is
resolved once as its own scope and once again for every `place` that instantiates it, and each of
those resolutions binds a theme; a repeat against a theme already reported for that member is
dropped. Two placements naming two themes are two findings: each names the theme it is about and
each is a separate edit. Two resolutions can also bind the same theme and judge the slot
differently, as the softening below makes them; the finding of the softened one is then the one
kept, since the fix it names covers the other's.

The difference is edition-variant softening. Without an `--edition` pin, a slot that any sibling
variant of the picked theme declares counts as known and is not reported: the concrete binding is
edition-specific and comes into scope only once a pin narrows the theme to one variant ([Versioning
and Editions §10.7](/spec/versioning-editions/#107-java--bedrock-portability)). A `place ...
theme=NAME` is softened the same way only when `NAME` names the logical theme, because naming a
variant asks about that variant's slots alone. Two placements can therefore bind one theme and
disagree about one slot. The softening does not let through a source every edition refuses: when no
other error is reported but every edition raises one, as when each variant lacks a slot the source
reads and only the other declares, each edition's errors are reported, its `E_UNRESOLVED_SLOT` among
them ([§11.3](#113-error-vs-warning)). Under the softening, a slot no variant declares is reported
against the logical theme, and its fix names the variant each edition's build binds, since adding
the slot to only one of them leaves the other edition's build refusing it. For the same reason its
nearest-match suggestion offers only a slot the variant of some edition declares, not one only the
logical theme beside its variants does, and of slots equally near prefers one the variant of every
edition declares. When the slot it offers is one only some of those variants declare, the note names
them and the variants it still needs adding to:
``did you mean `glow`? (`shop_bedrock` declares it, so add it to `shop_java` too)``.

A `def` nothing places is still resolved, against the theme the module picks, so a file of defs and
no `site` is checked as long as the module has a single logical theme to pick. Where it declares
more than one, or none at all, no theme binds to the def's own scope and its `mat_slot=` names are
not judged until a `place` chooses one.

`E_INCOMPLETE_PLACE` names every key the row is short of, and the row is dropped from the build.

`E_UNKNOWN_ABSTRACT_TOKEN` and `W_ABSTRACT_TOKEN_DEFERRED` differ on whether anything could have
answered. A pack was offered and does not declare the token, so the build stops with a suggestion
towards the closest one it does declare; no pack was offered, so nothing was asked and the member
degrades with a warning. The second is the path only a library caller reaches, by lowering with no
pack at all, and it is a warning for that reason: refusing there would refuse every source read
without a pack. A front end with no target (a language server that pins none, or a `cairn check`
with no `--target`) raises neither, and leaves the token to the pack of the target that builds it
([§11.3](#113-error-vs-warning)).

The warning says how the member degrades. A `floor` leaves its cells air, a `fill` paints none of
its box, and a `roof`, eave `stair`, `beam`, `column`, `arch`, `staircase`, `door`,
`pressure_plate`, `button`, `chest`, `trapdoor`, `sign` or `bed` is built from its default block. A
`walls` is not built and takes up no rows, so a `door` or `window` cut into it, or a `beam` laid on
it, is deferred. A `window` is not cut, so its wall stays, and a port on it is refused with it
([§9.3.5](/spec/components-editing-sites/#935-ports-and-connect)). A furniture library def builds no
block from a slot it reads ([Components, Editing, and Multi-building
§9.1.2](/spec/components-editing-sites/#912-the-furniture-library)).

`W_NO_THEME_BOUND` is the same shape one level up: a `mat_slot=` that resolves against no theme at
all has no slot map to read, so the member degrades the same way. With no theme no `walls` is built
or takes up rows, so no `door` or `window` is cut, no `beam` is laid, and the structure is shorter
than asked. A `floor` leaves its cells air, a `fill` with a `mat_slot=` paints none of its box, and
a `roof` is still built from its default block, as is an eave `stair`, `column`, `arch`,
`staircase`, `pressure_plate`, `button`, `chest`, `trapdoor`, `sign` or `bed` that still fits the
shorter structure. Any other sensor or actuator, a `note_block`, a `raw_block` and a `raw_fill` need
no theme and are built where the shorter structure still holds them. A `place` builds nothing of a
`def` of the file, and builds a def of the furniture library from the library's theme ([Components,
Editing, and Multi-building §9.1.2](/spec/components-editing-sites/#912-the-furniture-library)). Any
of these set higher than it reaches is deferred. It is judged per scope: a scope with no theme bound
that reads no `mat_slot=` is not reported, whatever the rest of the module reads, and a `place` that
names a `def` of the file reads the slots of that def. A `mat_slot=` on a keyword that reads none,
such as a `level`'s, is not a read. Nor, for this warning, is one on a member a `level` drops
([Compilation Model §4.7](/spec/compilation/#47-level-grouping-and-volume-derivation)), which paints
nothing whatever the theme: a `floor` or `roof` above `y=0`, or any member of a `level` whose body
is `E_UNSUPPORTED_NESTING`.

The three `@intended_targets` codes weigh the file's stated intent against its own floor
([Versioning and Editions §10.4](/spec/versioning-editions/#the-hint-is-weighed-against-the-floor)).
A version the edition cannot build is `W_INTENDED_TARGET_UNSUPPORTED` and is not also weighed
against a floor: "this target does not exist here" is what the author acts on, and a cap beside it
would send them to edit a line that is not what stops the build. The rest, the versions the edition
*can* build, are counted among themselves. *Every* one of them below a floor is
`E_INTENDED_TARGET_CAP`, since the file can then be built for nothing it says it is for and the
first `cairn compile --target` naming any of them is `E_VERSION_CAP`. *Some* of them is
`W_INTENDED_TARGET_CAP`, because the header is a hint ([§5.3](/spec/syntax/#53-headers)) and the
versions above the floor still build. A version that was never buildable is not in that count either
way: it answers for none of the list, and letting it would report a file nothing can build as half a
problem. One header can earn a cap code and the unsupported code at once; the versions it names are
not all wrong in the same way.

All three are per-edition answers, since a floor and a target label are ordered in one edition's
`DataVersion` table. Every command that gates on `cairn check` (`check`, `info`, `lower`, `compile`,
`synth`) reports the two cap codes, each weighing the header in the tables of the editions it is
about: the one `--edition` names, the ones `cairn info --editions` lists, or both where the command
names none. A finding either edition reaches is reported, because the contradiction is between two
lines of the file however it is later built; one span carries one cap finding, and two editions
disagreeing about how far it reaches report the error. `W_INTENDED_TARGET_UNSUPPORTED` waits until
exactly one edition is in scope: a version Java cannot build is routinely the Bedrock target the
author means, so with both in scope the question has not been asked.

### Edits

| Code | Meaning |
|---|---|
| `E_EDIT_UNMATCHED` | An `edit` line whose selector or address matches no member of a `struct` or `def` body as its lines write them ([Components, Editing, and Multi-building §9.2](/spec/components-editing-sites/#92-editing-model)). |
| `E_EDIT_UNKNOWN_KEY` | A `key=` after an `edit` line's `set` that a line of the edited keyword does not take, or an `id=`, which no edit sets ([§9.2](/spec/components-editing-sites/#92-editing-model)). |
| `W_EDIT_RIPPLE` | A member no `edit` line selects whose `resolved_state` the edits change ([§9.2](/spec/components-editing-sites/#92-editing-model)). |

`E_EDIT_UNMATCHED` and `E_EDIT_UNKNOWN_KEY` are the check pass's, so `cairn check` and the language
server raise them with or without a target, and every command that builds refuses them. Each edit
selects among the members as their lines write them, so an edit is never unmatched because an
earlier edit changed the attribute it selects on, and never matches a member only another edit gave
that attribute. An edit that names a keyword not in the known-keyword table, as its selector's or at
any step of its address, is `E_UNKNOWN_KEYWORD` alone at that keyword, with the keywords of a
`struct` or `def` body as its candidates. An edit that would select only lines refused under an
`@edition` guard, were every guard's lines written outside it, is not `E_EDIT_UNMATCHED`: the
refused line's `E_SEMANTIC_IN_EDITION_GUARD` notes the edit. The rest of an edit is checked as a
line is: a key it writes twice is `E_DUPLICATE_ARG` and a value of the wrong type is a type
mismatch. A finding about a value an edit wrote, its type or a name in it that names nothing, is
reported once at that value, however many members the edit selects. A finding that refuses a member,
such as `E_INVALID_MEMBER`, is reported on the line of each member it refuses, and any finding on a
member's line carries a note at each edit that set a key of that member
([§9.2](/spec/components-editing-sites/#92-editing-model)).

`W_EDIT_RIPPLE` is raised by block-array lowering, which builds each body with its edits and as
written and compares them member by member. It leaves out the members an edit selects and those
under them, which move with them, and every cell one of them holds in either build, where a cell of
a `def` placed in a body counts as held by the def's `fill` that painted it last
([§9.2](/spec/components-editing-sites/#92-editing-model)). One finding names one member of one
structure, the first cell where it changed ([Naming a cell](#naming-a-cell)), and the edits that set
a key of a member of that body or of a def placed in it. Which ripples a command reports follows
what its lowering derives. `cairn compile`, `cairn lower`, `cairn info`, `cairn synth` from its
`edition` stage on, and `cairn check --edition E --target V` read the blocks beside a member from a
registry pack, so a chest's pairing or a pane's sides count. A `cairn check` with no `--target`, and
the language server, derive no connection, so they report a ripple only in where a member's blocks
stand, such as the roof that taller walls lift.

### Sites and placements

| Code | Meaning |
|---|---|
| `E_INVALID_PLACE_ID` | A `site`'s `place id=` is empty, carries `.`, `:`, `/`, `\`, `*`, `\|`, `?`, `<`, `>`, `"`, whitespace, a control character or a format character, or is a device name Windows reserves (`CON`, `NUL`, `COM1`, …) in any letter case. |
| `E_INVALID_STRUCT_NAME` | A `struct` is named after a device Windows reserves (`CON`, `NUL`, `COM1`, …) in any letter case. |
| `E_INVALID_SITE_NAME` | A `site` is named after a device Windows reserves (`CON`, `NUL`, `COM1`, …) in any letter case. |
| `E_DUPLICATE_PLACE_ID` | Two `place` rows in one site share an `id=`. |
| `E_OUTPUT_NAME_COLLISION` | Two artifacts a build would write share a file name, ignoring case and Unicode normalization: a `struct` and a `place` of one name, one `id=` placed in two sites, or two walkways whose names flatten alike. |
| `E_OUTPUT_NAME_TOO_LONG` | An artifact a build would write, or a site, which `--structure-format litematic` writes as a file, has a name longer than 239 bytes in UTF-8, which leaves no room for the longest extension and scratch suffix a build adds, `.mcstructure.tmp`. |
| `E_INVALID_PLACE_ORIGIN` | A `site`'s `place` carries no origin selector or more than one, an `at=` other than `origin`, or an `east_of=` / `north_of=` that is not a label ([§9.3](/spec/components-editing-sites/#93-multi-building-with-site)). |
| `E_PLACEMENT_OVERLAP` | Two `place` rows of one site resolve to boxes that share a cell ([Entities §8.2](/spec/entities/#82-anchor-conventions)). |
| `E_UNRESOLVED_PLACE_REF` | A `place use=`, an `east_of=` / `north_of=`, or a `connect` endpoint names a place or def that does not exist. A body's `place use=` may name a def of the furniture library as well ([§9.1.2](/spec/components-editing-sites/#912-the-furniture-library)). |
| `E_UNRESOLVED_THEME_REF` | A `site`'s `place theme=` names a theme the module does not declare. |
| `W_DEFERRED_PLACE` | An `east_of=` / `north_of=` names a `place` refused for its id, so the row naming it is not placed either. |
| `W_UNUSED_DEF` | A `def` no `place use=` references, in a `site` or in a body. |

`E_INVALID_PLACE_ID` is about round-tripping rather than taste. The scope key
`site::SITE::PLACE`, and every walkway key parsed back out of one, is built with `.` and `:` as
separators, so an id carrying one cannot be read back. The id is also the name of the file the
placement is written to in the output directory, and a `/` or `\` would make that name a path: a
relative id with one lands in a subdirectory, and an absolute id replaces the output directory
altogether. `*`, `|`, `?`, `<`, `>`, `"` and the control characters U+0000 to U+001F cannot appear
in a Windows file name, so an id carrying one would build on Linux and fail to be written on
Windows. Microsoft's naming rules also reserve a set of device names, whatever extension follows:
`CON`, `PRN`, `AUX`, `NUL`, `COM0` to `COM9`, `LPT0` to `LPT9`, and `COM¹`, `COM²`, `COM³`, `LPT¹`,
`LPT²` and `LPT³`, whose superscripts count as digits, each in any letter case. A Windows release
that applies those rules opens `CON.nbt` as the console rather than as a file. Both are refused on
every platform, so whether an id is accepted does not depend on the host that checks it. The other
control characters, U+007F to U+009F, are legal in a Windows file name and are refused on their own
ground: they print as nothing or move the terminal cursor, so a finding that quotes the id could
not show it. The format characters, Unicode's category `Cf`, such as U+200B ZERO WIDTH SPACE and
U+202E RIGHT-TO-LEFT OVERRIDE, are refused on the same ground: many print as nothing, and some
reorder the text around them. `id=` accepts a string literal, which is what let the value through.
A finding that quotes such an id writes each control, format and whitespace character other than a
space as its escape, such as `\u{202e}` or `\n`.

A `struct` is written under its own name ([§9.3.4](/spec/components-editing-sites/#934-output-naming)),
so one named after a device is `E_INVALID_STRUCT_NAME`, for the same reason and in any letter case.
`cairn compile --structure-format litematic` writes a site under its own name too, so one named
after a device is `E_INVALID_SITE_NAME`. `check` refuses it whatever format a build would write, as
it refuses a place id on every host: whether a name is accepted depends on the name alone. A struct
or site name is a bare identifier, so none of the characters above can reach it. A port id is not
refused for spelling a device name: it is only ever one part of a walkway's file name, such as
`hamlet_walkway_home1_entry__home2_entry`, and Windows reads a file as a device only when the part
of its name before the extension is the device's whole name.

A later `east_of=` / `north_of=` naming the id of a row refused with `E_INVALID_PLACE_ID` still
means that row, so it is not `E_UNRESOLVED_PLACE_REF`, which would send the author looking for a
typo. It is `W_DEFERRED_PLACE`: the row naming the refused one is not placed either, since what it
is placed against has no position, and the note points at the refused row, where the repair is.
Renaming that row's id means renaming the reference with it. It is a warning for the reason
`W_DEFERRED_CONNECT` is: the build already fails on the refused row, and a second error would send
the author to a line that names the row it means. A `connect` endpoint naming the refused row is
`W_DEFERRED_CONNECT`, whose note likewise points at the refused row. A reference above the refused
row names no prior place, as it would for any other id, and is `E_UNRESOLVED_PLACE_REF`.

`E_DUPLICATE_PLACE_ID` names both spans. The first row wins for everything that references the id
and the duplicate is dropped, so a reference resolving to "the other one" is not a second finding.

`E_PLACEMENT_OVERLAP` compares every pair of rows of one site by the boxes the coordinate solver
gives them, each from its origin to `origin + dims - 1`. `east_of=` and `north_of=` keep a row clear
of the row it names and of no other: a second `at=origin` lands on the first, and a chain of
relative rows can come back onto a row placed along another chain. The finding is on the later
row, with a note at the earlier one, and names both boxes and the box they share. Its fix is the
`gap=` that moves the later row clear along the axis its selector steps, which moves every row
placed relative to it too, or for an `at=origin` row, which no `gap=` moves, a relative selector.
A walkway lays no cell inside the box of a placement of its site it does not join, so it overlaps
none: its strip goes round the box, or skips the cells inside it under `W_WALKWAY_BLOCKED`
([§9.3.5](/spec/components-editing-sites/#935-ports-and-connect)). Each site is a layout of its own
whose first row stands at the world origin, so rows of two sites are not compared, and a walkway
routes around the placements of its own site only.
Inside one body, overlapping members merge by phase; between two structure files there is nothing
to merge. A placement's file writes air in the cells its body does not fill, but for the ground row
under its eaves ([Compilation Model
§4.7](/spec/compilation/#47-level-grouping-and-volume-derivation)), so which of two overlapping
files holds a shared cell depends on the order they are placed in, and the source names no order.
That is why the overlap is an error. Lowering raises it once every row is placed, so
`cairn check` reports it without a `--target` too. A walkway's file leaves every cell of its box
that its strip does not lay as a structure void, which placing it does not touch
([§9.3.5](/spec/components-editing-sites/#935-ports-and-connect)), so only the cells its strip lays
can overlap.

Two overlaps between structure files are not compared yet:

- a strip that crosses the box of a placement it joins above the ground row, as a bridge between
  upper floors does under the eaves, is not reported, though that placement's file writes air there
  too. On the ground row the file leaves the cells under its eaves as the world has them, and the
  strip stands whichever file is placed first;
- two walkways are not compared with each other, so where two strips cross, which one's block
  stands at the cell both lay depends on the order their files are placed in.

`W_UNUSED_DEF` counts every `place` row in a `site` body whose `use=` names the def, including a row
refused for its id or its origin. That row does reference the def, and the finding with the repair
is the one on the row: removing the def, as the warning would advise, only brings it back as
`E_UNRESOLVED_PLACE_REF` once the row is fixed. A `use=` that is not an identifier or string
(`use=3`) names no def, so it is not counted.

`E_OUTPUT_NAME_COLLISION` follows from how artifacts are named
([§9.3.4](/spec/components-editing-sites/#934-output-naming)): a `struct` by its name, a `place` by
its `id=` alone, and a walkway by its site and ports. Every one of them lands in the same output
directory, so two can name one file, and if both are built, a build can keep only one of them. The
check runs before lowering. It leaves out a sizeless `struct` and a `place` of a sizeless `def`,
which lowering drops, and counts two `connect` rows for one pair of ports, in either order, as one
walkway, which is what lowering lays. It still counts a struct or placement that
`W_STRUCTURE_TOO_LARGE` drops, and a walkway whose search area is past the router's cap, which
`W_WALKWAY_BLOCKED` reports and does not lay, so the finding says the two files *would* be one.
Names are compared ignoring case and Unicode normalization, because `Hut` and `hut` are one file on
the case-insensitive file systems macOS and Windows use by default, `café` spelled with `é` or with
`e` and a combining accent is one file on macOS's, and a file system that ignores case may join
more, such as `σx` and `ςx`; whether a source builds should not depend on the host that builds it.
Two names are one when Unicode's canonical caseless match finds them equal: each is decomposed, case
folded and decomposed again. The finding is raised with the other site findings, before lowering, so
`cairn check` reports it without a `--target`. A name declared twice is not this code: a second
`struct hut` is `E_DUPLICATE_ITEM`, and a second `id=` in one site is `E_DUPLICATE_PLACE_ID`.

`E_OUTPUT_NAME_TOO_LONG` holds each of those names, and the name of every site, which
`cairn compile --structure-format litematic` writes as a file, to 239 bytes in UTF-8. A file name
holds at most 255 bytes on the file systems Linux and macOS use, and 255 UTF-16 code units, which
255 bytes never pass, on Windows. A build writes each file under its name with an extension and then
the `.tmp` or `.bak` of the scratch path it goes through
([§10.6](/spec/versioning-editions/#106-provenance-and-lock)), at most 16 bytes in
`.mcstructure.tmp`, so a name `check` accepts can be written for either edition, in every format, on
the default file systems of Linux, macOS and Windows. It is an error even where the format being
built has room, because `check` does not know which format a build will write, and whether a source
builds should not depend on it. Every site is held to it, one that places nothing as well, and a
site declared twice is reported once, beside its `E_DUPLICATE_ITEM`. The limit counts bytes, not
characters, so a place id past ASCII reaches it sooner: `é` takes two.

`E_UNRESOLVED_PLACE_REF` and `E_UNRESOLVED_THEME_REF` each carry a nearest-match suggestion when one
fits the spell cap ([did you mean](#did-you-mean)). Both are errors because substituting something
for the name would build a site the source did not describe. A `site`'s `place` row that its id and
its origin do not refuse has its `theme=` judged whatever its `use=` holds, a name no def has, a
value of another type or nothing at all, so a row whose `use=` and `theme=` both name nothing gets
both errors. `W_THEME_VARIANT_REBOUND` says what a build bound, so only a row whose `use=` names a
def gets it.

An `east_of=` / `north_of=` naming the id of a row further down its site is `E_UNRESOLVED_PLACE_REF`
as well, since a row is placed only beside one above it. The id is spelled as that row writes it,
so the finding carries no nearest-match suggestion but a note at that row, saying to move it above
the row that names it. One naming no row of the site has no row to move, and one closing a cycle
has no order to move it into: following each row's `east_of=` / `north_of=` on from the row it
names comes back to the row naming it, as naming its own row does at once. Both carry only the
suggestion, when one fits. A `connect` endpoint naming the id of a `place` row further down is
`E_UNRESOLVED_PLACE_REF` too, with a note at that row in place of the suggestion: a `connect` joins
only places declared above it, so the note says to move the `connect` row below that row. These
findings point at the value they are about, as do `E_UNRESOLVED_PLACE_REF` on the `use=` of a
`place` row, in a site or in a body, and `E_UNRESOLVED_THEME_REF`, `E_THEME_VARIANT_MISSING` and
`W_THEME_VARIANT_REBOUND` on a site row's `theme=`.

### Connections and walkways

| Code | Meaning |
|---|---|
| `E_UNRESOLVED_PORT` | A `connect A.PORT to B.PORT` names a port id that no door or window of the referenced def's body, or of a `level` directly in it, carries. A member under a `level` inside a `level` builds nothing, and any other member is no port: the finding says so when the id is on one. When no member a build reads carries the id, and a door or window refused under an `@edition` guard does, the end is noted on the refused line's `E_SEMANTIC_IN_EDITION_GUARD` instead. |
| `E_AMBIGUOUS_PORT` | The port id matches more than one door or window of the referenced def's body or of a `level` directly in it. |
| `E_SELF_CONNECT` | A `connect` names one port at both ends, as `connect a.door to a.door`, so its walkway joins nothing. |
| `E_MISSING_PATH_MATERIAL` | A `connect` row carries no `path=`, or a `path=` that is not a material token (`path=gravel` for `path=@gravel`), so the walkway has no material to lay. |
| `W_DUPLICATE_WALKWAY` | A `connect` joins the same two ports, in either order, as an earlier row in the same site that already laid them. |
| `W_INVALID_WALKWAY_IDENT` | A site, place or port identifier in a `connect` contains `__`, or a place or port identifier starts or ends with `_`. |
| `W_DEFERRED_CONNECT` | A `connect` targets a `place` that was itself refused, so there is nothing to connect. |
| `W_WALKWAY_BLOCKED` | Cells of the fallback path overlapped an existing structure and were dropped, or the straight L alone is past the router's 4,000,000-cell search-area cap and the walkway was not laid. |

`E_UNRESOLVED_PORT` is the port half of the `place.port` shape alone; the place half is
`E_UNRESOLVED_PLACE_REF`. `E_AMBIGUOUS_PORT` drops the row, which lays no walkway, rather than lower
it with one of the matches, since the repair is to rename one of the colliding members rather than
to pick for the author.

`E_SELF_CONNECT` is an error, where `W_DUPLICATE_WALKWAY` is a warning. A duplicate's walkway is laid
by the earlier row, so dropping the duplicate loses nothing. No row lays the walkway a self-connect
asked for: the port written twice is most likely a typo for the other end, and the compiler does not
pick that end for the author.

`E_MISSING_PATH_MATERIAL` is an error, as `E_MISSING_MATERIAL` is, where `W_NO_THEME_BOUND` and
`W_ABSTRACT_TOKEN_DEFERRED`, a material named with nothing to resolve it against, are warnings: a
walkway that degrades to air leaves two buildings looking connected in the source and unconnected in
the world, with nothing in the report to say so.

`W_INVALID_WALKWAY_IDENT` is the same round-trip rule as the `.` / `:` half of
`E_INVALID_PLACE_ID`, on a different separator. `__` joins the `from` and `to` halves of a walkway's scope key, so `b__c` in one half and
`c__home2` in the other encode to one string. A `_` next to that separator merges into it the same
way: `a.p_ to b.p` and `a.p to _b.p` both encode to `a.p___b.p`, and a port named `_` leaves a key
that splits back into an empty port. Only the end of the `from` port and the start of the `to` place
touch the separator. A `connect` can be written in either direction, so the start of every place
and the end of every port can end up there. The other four edges, the end of a place and the start
of a port, sit next to a `.` whichever way the row is written and cannot merge; they are refused
too, so the rule stays one sentence: no place or port id starts or ends with `_`. The site is exempt
from the edge rule, since `::` separates it from both neighbours. The row is dropped and the finding
names the segment to rename. The walkway it asked for is lost, so at a shipped target `cairn
compile` refuses the build with `E_PARTIAL_BUILD`, as it does for every row that lays nothing.

`W_DEFERRED_CONNECT` follows whatever refused the `place`: an incomplete row, a mistyped key, an id
refused with `E_INVALID_PLACE_ID` (the note then points at that row), a failed origin selector, an
origin naming a row refused for its id (`W_DEFERRED_PLACE`, whose note leads on to that row), an
unresolved `use=` or `theme=`. It is a warning because the finding that has the repair is the one on
the `place`, or the one its note points at, and reporting the `connect` as a second error would send
the author to a line that is correct.

### Lowering

| Code | Meaning |
|---|---|
| `W_DEFERRED_MEMBER` | A member, or part of one, the block-array pass leaves out because another member did not build or because the pass does not lower what its line writes yet, or, with no `--edition` pin, a member it builds from its default block, or does not build, because only a sibling variant of its theme binds the member's slot. |
| `E_INVALID_MEMBER` | A member its own line keeps the block-array pass from building, whatever the rest of its struct builds. |
| `E_FRAME_CELL_TAKEN` | In a Bedrock build, an `item_frame` hangs in a cell a member has built a block in, or another frame an earlier line hangs in, where Bedrock builds the frame as a block of its cell ([Entities §8.1](/spec/entities/#hanging-entities)). |
| `W_STRUCT_NO_SIZE` | A `struct` declares no `size=WxH`, so lowering can derive no extent and skips it. |
| `W_DEF_NO_SIZE` | The same on a `def`, so every `place use=` of it is skipped. |
| `W_STRUCTURE_TOO_LARGE` | A scope's derived extent exceeds the volume the block-array pass will allocate for. |
| `W_PALETTE_TOO_LARGE` | A scope paints more than 65,535 distinct block states besides air, past what one palette can index. |
| `W_PHASE_CONFLICT` | Two members in one phase wrote one voxel to different blocks, or to one block with different block entities, or a member of a later phase other than `raw` took one of the two cells of a `door` ([§4.8](/spec/compilation/#48-within-phase-conflicts-and-the-palette)). |
| `E_PARTIAL_BUILD` | At least one requested scope, or a walkway a `connect` row asked for, did not lower, so the run produced less than was asked for. |

`W_STRUCT_NO_SIZE` and `W_DEF_NO_SIZE` are one rule split by what carries it, so a filter matching
on `code` can tell a struct that will not build from a template that will not instantiate.

`W_STRUCTURE_TOO_LARGE` fires on a *combination*: `size=`, `walls height=`, `roof overhang=`, a
`level`'s `y=` or `at=` and the rows a member names itself are each range-checked on their own, and
this is the product of them being out of reach ([Compilation Model
§4.7](/spec/compilation/#47-level-grouping-and-volume-derivation)). The finding gives the extent
exactly, however far past `u32` an axis reaches, or only the footprint when the base row alone holds
more voxels than the maximum. Its notes name what sets each axis: `size=` and the roof with the
largest `overhang=` for X and Z, and for Y the walls whose top row is highest, with their `level`
and the roof that rises most over them, the `column` that roof seats on or the roof alone when no
walls stand, or the member whose own rows reach highest, with the last of its copies when they step
up. It is a warning rather than an error, matching the two above: the scope is skipped and the rest
of the build is unaffected.

`W_PALETTE_TOO_LARGE` is the same kind of limit on what a scope paints rather than where. Every
state a member writes counts, including one a later member covers, so the limit is on the states
written rather than the states the finished scope keeps. A vanilla registry has far fewer states, so
a source reaches it only through block ids or state literals no pinned target checks. Both go
unchecked wherever lowering runs with no version pinned: in a `cairn lower` with no `--target`, the
range-wide lowering behind `cairn info`'s report, a language server that pins no target and a `cairn
check` with no `--target`, in a `cairn compile` or `cairn check --edition E --target V` naming a
version the edition does not ship, and in a `cairn compile` or a language server whose target the
file's floors refuse ([Versioning and
Editions](/spec/versioning-editions/#the-declared-floor-is-enforced)). A pinned target checks both,
save a literal on a block its pack records no states for, which `W_STATE_LITERAL_UNCHECKED` names,
so the note asks a build that pins one to split the scope rather than to pin a target. A warning,
for the reason above.

`W_DEFERRED_MEMBER` keeps a partial build inspectable rather than failing the module: the rest of
the scope lowers, and the finding names what is missing from it. In a struct body it covers four
things, and in none of them does the member's own line keep it from being built. A member another
member keeps out: a `door` or `window` in a course whose `walls` paint nothing or beside `walls`
under a `level` that is not placed, or an eave `stair` beside a `roof` that draws nothing. A member
whose line writes what the pass does not lower yet: a `roof` over a lower storey
([Compilation Model §4.7](/spec/compilation/#47-level-grouping-and-volume-derivation)), a `window`
with `repeat=` above 1 and a `sym=` that is `true` or unreadable, or a `pressure_plate` whose slot
binds a pressure plate's state literal. And part of a member that is built: the mirror of
a `sym=true` window that would overlap it, or the states a `mat_slot=` binding carries onto a roof,
door, chest or button that takes its own. And, in a lowering with no theme variant pinned, as
`cairn info` and a `cairn lower` with no `--edition` run, a member built from its default block, or
not built at all, because only a sibling variant of its theme binds the slot its `mat_slot=` names:
a `walls` that takes up no rows, a `floor` or `fill` that paints nothing, a `window` that is not
cut, or a `block_display` or `hologram` that is not placed. Under the softening in
[Materials and targets](#materials-and-targets) no other finding reports it. A check with no pin
lowers each edition's variants instead ([§11.3](#113-error-vs-warning)) and does not raise it. A
member that falls back or is left unbuilt after its slot's own finding, or under the scope's
`W_NO_THEME_BOUND`, draws no second one. The `place` and `connect` rows of a site it covers are in
[Components, Editing, and Multi-building](/spec/components-editing-sites/). A line the check pass
refuses for its keyword, as `E_UNKNOWN_KEYWORD` or as an `E_MISPLACED_MEMBER` such as a `connect` in
a `struct` or `def` body, is not deferred: lowering builds nothing for it and adds no finding.

`E_INVALID_MEMBER` is an error for the reason `E_MISSING_MATERIAL` is
([§11.3](#113-error-vs-warning)): the member is dropped with nothing in its place, and the
incomplete side is its own line rather than the compiler. A line does that with an argument the
member cannot be built without left out or unreadable (a `window` with no `y=`, a `level` written
directly in a `struct` or `def` body with nothing under it that gives no row, or one whose footprint
does not read or reaches past the struct's, `walls` with no positive `height=`, a `raw_block` whose
`mat=` is no block id, a `raw_repeat` with no `count=` or `step=` or with no raw member under it), a
value outside the ones its key takes (a `roof kind=` that names no kind, `side=middle`, an eave
`stair` whose `half=` is an identifier other than `top` or `bottom`, a `raw_repeat` `count=` below 1
or a `step=0,0,0` over more than one copy, a raw member's `origin=` other than `imported`), a string
longer than the target's NBT holds ([Entities §8.1](/spec/entities/#81-two-tiers)), or arguments
that put it outside its struct as written: a `window` past the end of its wall, a `door` or `window`
whose rows no course of the walls holds or where another footprint's room leaves its wall out
([Compilation Model §4.7](/spec/compilation/#overlapping-footprints)), an eave `stair` above the
struct or on one where no `roof` has an `overhang=` of at least 1, an `arch` above it, or a `fill`,
a `column`, a raw member or another line with a cell outside its footprint, by any copy a `repeat=`
or a `raw_repeat` writes ([Syntax §5.1.1](/spec/syntax/#511-literals-and-separators)). The struct as
written is every member at the size its line asks for, whether or not it builds: a `roof` that draws
nothing still rises and overhangs as its line says, and an unreadable value counts as the default
its `W_IGNORED_ARGUMENT` puts in its place. A `roof` whose `kind=` or `slope_to=` does not read may
rise as far as any roof on its footprint, and `walls` under a `level` that is not placed may hold
any row, so a member only they could hold is deferred to them. A `circuit` line that reserves no
region and an actuator patch that binds no component are refused the same way. [Redstone
§14.2](/spec/redstone/#142-signal-binding) lists the lines that put a `pressure_plate` nowhere,
which put a `chest`, a `trapdoor` set by a wall and every other sensor or actuator but `door`
nowhere too, and for a sensor or actuator the drop reaches past the block array as well: its binding
is still read, so its signal stays in the netlist with no component behind it, and the finding says
so in a note.

A member the struct would have held had another member built is `W_DEFERRED_MEMBER` instead, with a
note saying which member has the repair: a `walls`, `floor` or `fill` that paints nothing, a `roof`
that draws nothing, or a `level` that is not placed. That member's finding, or the scope's `W_NO_THEME_BOUND`, says why
it did not build. A member whose line is wrong too is `E_INVALID_MEMBER` all the same, and so is one
whose line also writes what the pass does not lower yet, so neither hides a line's own fault. A
`door`'s material is judged too, whatever refuses or defers it, so a refused material is not hidden
either. The members under a `level` that is not placed are the exception: `E_UNSUPPORTED_NESTING`
says that level produces no blocks, and their own lines are read once it is placed.

`E_PARTIAL_BUILD` is the run-level counterpart: a finding above says a scope builds without
something, and this says a scope the command was asked for did not build at all. A scope that lowers
to air and structure voids alone did not build either, whatever left it empty: every member deferred
or refused, no theme gave its `mat_slot=` members a block, or it declares no member. It is reported
once for the run, naming how many of the requested scopes were lost, by `cairn compile` and by a
`cairn check --edition E --target V` that runs the same lowering pass. A `--target` the edition does
not ship pins no version, so there is no build at a target to count: neither command raises
`E_PARTIAL_BUILD` there, and both refuse the run for the target after the file's findings and, in
`compile`, any `E_REQUIRES_CONFLICT`, even when one of them is an error.

`W_PHASE_CONFLICT` is last-wins reported rather than refused. [Compilation
Model](/spec/compilation/) grants last-wins to local overrides within one phase, which is what an
author restating a member is; two footprints that happen to intersect is not, and the grid cannot
tell the two apart. The resolution the spec mandates still happens, and the finding says which voxel
it happened at. Across phases it reports only a half `door` that a member other than a `raw` one
leaves, which the game removes once the structure loads, so the build would hold less than the
source says.

### Constraint checks

| Code | Meaning |
|---|---|
| `W_NO_ATTACHMENT_FACE` | A member or a `connect` row built a block that hangs on a face of the block behind, under or over it, such as a lever, a button, a wall torch or a ladder, where that face is not sturdy, or hung an item frame or a painting where a cell behind it holds air, water or lava, so the game drops it. |
| `W_UNSUPPORTED_BLOCK` | A member or a `connect` row built a block that needs the face of the block below or above it, such as a torch, a lantern, a pressure plate, redstone dust or a door, where that face does not hold it, or a block that falls, such as sand or gravel, over air or a fluid. |
| `W_WATER_SPILL` | A member or a `connect` row built water, from a water `fill`, a waterlogged block or a `path=@water`, that flows into air inside the structure, or inside the site of the `connect` row. |
| `W_ENTITY_CLIPPING` | A member placed an entity whose box reaches into a full block, a door's cells or the box of an entity an earlier line places ([§11.4](#entity-aabb)). |

The four are the checks of the constraint catalog ([§11.4](#114-constraint-catalog)). Attachment,
support and gravity read only the blocks its tables list, the entity check only the entities its
table lists, and the fluid check every block that holds water, which no table lists. They run in the
block-array lowering at a pinned target, the one `cairn compile --target`, `cairn check --edition E
--target V` and a language server with `cairn.edition` and `cairn.target` set run, on each `struct`
or `place` body once every member of it is painted and its connections are derived
([Blockstate](/spec/blockstate/#connections)). So a block is judged against what the build put
beside it, whichever member put it there. What a block needs of its neighbour is the catalog's
answer, and what the neighbour gives is the pinned version's, read from the registry pack the way
the connection rules read it: a face of a block is sturdy when the shape by which the block supports
others covers it whole, which a full block's every face is, glass among them, and a glass pane's
side or any face of leaves is not. A Bedrock target reads each block as the canonical states its
palette entry reads as ([Versioning and
Editions](/spec/versioning-editions/#folding-the-edition-version-matrix)): `oak_double_slab` is
`oak_slab[type=double]`, sturdy on every face, and `oak_slab` with no `type` a bottom slab. A cell
holds air when its block is `air`, `cave_air` or `void_air`, which every check reads alike, and
water or lava when its block reads as `water` or `lava`, as Bedrock's `flowing_water` and
`flowing_lava` do. With no version pinned, they are not raised ([§11.3](#113-error-vs-warning)).

- **Attachment** (`W_NO_ATTACHMENT_FACE`). A block of the `attachment` table hangs on the block its
  states point away from: a lever or button with `face=floor` on the block below it, with
  `face=ceiling` on the block above it, and with `face=wall` on the block behind its `facing`, as a
  wall torch, a ladder and a tripwire hook do. That block's face toward it must be sturdy.
- **Support** (`W_UNSUPPORTED_BLOCK`). A block of the `support` table stands on the block below it
  or hangs from the block above it, as its row says, and needs that block's face toward it to be
  sturdy, or only its centre to be. A centre is held by a sturdy face, by the top or bottom of the
  post of a pane, fence or wall, and by a face of the `center_support` table: the ends of an upright
  chain, the top of a closed fence gate, the bottom of a cactus or a honey block. A block the row
  names in `also_on` holds it whatever its faces, as a hopper holds redstone dust. So a torch stands
  on a fence post and a hanging lantern under a chain, and a repeater on neither.
- **Gravity** (`W_UNSUPPORTED_BLOCK`). A block of the `gravity` table falls where the cell below it
  holds air, water or lava.
- **Fluid** (`W_WATER_SPILL`). Water flows down and to the four sides, never up. From a cell of
  water it reaches each such neighbour that holds air, and from a waterlogged block each one through
  a face of the block that is not sturdy, except that leaves, which fill their cell, let none
  through. A block is waterlogged when its state writes `waterlogged=true`, or leaves `waterlogged`
  out where the target places it waterlogged, as a raw member's coral may ([Blockstate Model
  §6.3](/spec/blockstate/#63-waterlogged)). A neighbour holding any other block keeps it out, a
  glass pane as well as a full block.

A cell outside the body's array is not judged, nor is one that holds a structure void: what stands
there is the world's, which the build does not know. Nor is a neighbour the pack cannot answer for at the target, as when the canonical
blocks a Bedrock block may be disagree. A body is not judged at all when an error refuses one of its
members, whether its lowering raises it or the resolver does, as for a `mat_slot=` its theme does
not declare (`E_UNRESOLVED_SLOT`) or binds to no material (`E_UNKNOWN_SLOT_TARGET`): a refused
member may paint nothing, and the cells it would have filled read as air. The other bodies are
judged as they would be alone.

Each check reports a member once, at its line, however many of its blocks fail it. The message
names the block and its cell, and the neighbour it fails against, air or a block; for a member with
more than one, it gives their count and names the first its `resolved_state` records. A cell is
written as a member's `at=` would write it ([Naming a cell](#naming-a-cell)). `W_WATER_SPILL`
counts the cells of air the water reaches, each once, and names the first.

The strip a `connect` row lays ([§9.3.5](/spec/components-editing-sites/#935-ports-and-connect)) is
judged the same way, once every walkway is laid, against the layout of its site. From the ground row
of the site's placements up, a cell holds the first of these that applies:

- the strip's own block, where it lays one;
- the block another strip of the site lays there;
- what the file of a placement of the site writes there;
- air.

A cell below that row is the world's: a strip on the ground row is not judged for what stands under
it, while a bridge between upper floors stands only on what the site builds below it, so a
`path=@gravel` laid over air falls. A cell beside a strip is the site's on every row, so a
`path=@water` on the ground row spills into the air beside it. A strip is not judged when a
placement of its site is not judged, or when lowering or the resolver raises an error on a row of
its site or refuses one, as for a `theme=` that names no theme (`E_UNRESOLVED_THEME_REF`), a `path=`
whose block the target lacks (`E_UNKNOWN_ID`), or a theme with no variant for the pin, which is
reported once, on a row that can be another site's (`E_THEME_VARIANT_MISSING`): a refused row may
build or lay nothing, and the cells it would have filled read as air. Each check reports the strip
as it reports a member, at its `connect` row, taking its blocks by lowest `z`, then lowest `x`, and
writes a cell as a world cell, the frame the lockfile records a walkway's origin in.

### Truth tables

| Code | Meaning |
|---|---|
| `E_TRUTH_TABLE_EMPTY` | An `assert truth(...)` with no rows, or none whose output is `0` or `1`. |
| `E_TRUTH_TABLE_DUPLICATE_INPUT` | An `assert truth(...)` lists one signal as two or more of its inputs. |
| `E_TRUTH_TABLE_CONFLICT` | Two rows assign the same input combination different outputs. |
| `W_TRUTH_TABLE_DUPLICATE_ROW` | Two rows cover the same input combination without contradicting each other. |
| `W_TRUTH_TABLE_PARTIAL` | The rows leave input combinations unassigned. |

`E_TRUTH_TABLE_DUPLICATE_INPUT` is reported on the whole `assert`, once per repeated signal, and no
other truth-table code is raised for that table: every other one reads the rows against an input
list that is wrong, so the rest of the table is left until the list names each signal once.

`E_TRUTH_TABLE_CONFLICT` and `W_TRUTH_TABLE_DUPLICATE_ROW` are reported on the later row. A row is
compared with every earlier row that shares a combination with it, so whether a table is refused
does not depend on the order its rows are written in: `0- -> 1` after `00 -> 1; 01 -> 0` is
`E_TRUTH_TABLE_CONFLICT`, though it agrees with the first of the two. A conflict takes precedence
over a duplicate on the same row, and its note is at the first row assigning the combination it
names the other output. Any other finding's note is at the first row assigning the combination it
names, so every finding about one combination points at the same row. The spec does not say which of
two conflicting rows an evaluator would read, because the repair is to decide which row is wrong.

A `-` makes the same combination reachable from rows that do not look alike, so both codes are about
the combination rather than about the pattern: `0-` and `-1` both assign `01`. The fix differs with
the shape. A row inside an earlier one, such as `01` under `0-`, is deleted. Two rows that merely
cross are narrowed, because deleting either would lose the combinations only it assigns. When the
earlier row is itself reported for overlapping a row before it, the fix is to settle that row first
instead: in `0- -> 1; -0 -> 1; 10 -> 1`, `-0` is told to narrow away from `0-`, and deleting `10`
because `-0` stands for it would, together with that, leave `10` unassigned.

A `-` **output** is the one shape that is neither a conflict nor a repeat: the row declines to
constrain its combinations, so there is nothing for a concrete output to contradict, and nothing for
it to agree with either. The pair is `W_TRUTH_TABLE_DUPLICATE_ROW`, and its fix names the asymmetry:
whichever of the two rows is deleted, the table reads differently afterwards. A table with rows but
no `0` or `1` output among them constrains nothing, which is why `E_TRUTH_TABLE_EMPTY` covers it
too; the sentence differs from the no-rows one, because the repair is to change a row rather than to
add one.

The two warnings are warnings because every row present is still a real constraint. One table can
earn both `W_TRUTH_TABLE_DUPLICATE_ROW` and `W_TRUTH_TABLE_PARTIAL`: a repeated row, or one inside
an earlier one, fills no combination the table did not already have. Two rows that cross are the
exception: the coverage finding is withheld there, because a count taken without the later row would
name a combination the table does assign.

### Redstone

Every command that builds a struct's circuit reports these ([Redstone
§14.8](/spec/redstone/#148-connection-to-the-ir-and-phases)), and most depend on the edition, so a
command that pins none reports the ones every edition raises at the same place, once for each
wording the editions give it, and an edition's own by the rule for its guards
([§11.3](#113-error-vs-warning)). `cairn check` also reports each edition's errors when every
edition refuses the source and no error is reported otherwise, by the same section's rule. The
language server, which lays no circuit, reports the ones synthesis raises
([§11.1](#materials-and-targets)).

| Code | Meaning |
|---|---|
| `E_LOGIC_UNBOUND_SIGNAL` | A `logic` line, an actuator binding or an `assert` names a signal nothing in its scope drives. |
| `E_LOGIC_MULTIPLE_DRIVERS` | Two sensors or `logic` lines drive one signal. |
| `E_LOGIC_CYCLE` | A signal depends on itself through the `logic` lines that define it ([Redstone §14.3](/spec/redstone/#143-the-logic-layer-is-a-dependency-dag)). |
| `E_LOGIC_UNSUPPORTED_PRIMITIVE` | A `logic` expression takes a form the logic lowering has no cell for. |
| `E_LOGIC_NESTING_TOO_DEEP` | `logic` lines lowered one inside another, from a line that reads a line written after it, nest deeper than the logic lowering descends ([Redstone §14.3](/spec/redstone/#143-the-logic-layer-is-a-dependency-dag)). An expression nested too deep within one `logic` line is `E_PARSE`. |
| `W_LOGIC_UNUSED_SIGNAL` | A signal a `logic` line defines that nothing reads. |
| `E_LOGIC_INVALID_SIGNAL` | A place that names a signal holds something other than `sig.` and one segment, on an actuator patch only under `cairn synth` ([Redstone §14.2](/spec/redstone/#142-signal-binding)). |
| `E_LOGIC_MISPLACED_BINDING` | An actuator key inside its component's `[selector]`, under `cairn synth`, or on a member a `theme` selector made read it. |
| `E_LOGIC_UNKNOWN_BINDING_KEY` | A `sig.` value under a key the member reads that is not an actuator key. |
| `E_LOGIC_UNRESOLVED_PATCH` | An actuator patch whose selector picks no single component of its keyword, under `cairn synth`; a command that lowers the struct refuses the patch as `E_INVALID_MEMBER` first. |
| `E_LOGIC_DUPLICATE_BINDING` | A component carries a second binding under an actuator key it has. |
| `E_NO_CIRCUIT_REGION` | A scope with a cell to build or an actuator to drive has no `circuit` line that reserves layers for them ([Redstone §14.5](/spec/redstone/#145-place-and-route)). A line whose own `region=` or `void=` reserves nothing is `E_INVALID_MEMBER` instead, in every scope. |
| `E_ROUTE_CONGESTION` | A scope's circuit does not fit the layers its `circuit` line reserves, or those layers take the struct past what one structure holds, or a stage finds the circuit laid wrong by one before it ([Redstone §14.5](/spec/redstone/#145-place-and-route)). |
| `E_ROUTE_UNREACHABLE_COMPONENT` | A sensor or actuator the circuit wires stands where the circuit under the floor cannot reach it. |
| `E_ATTENUATION_LIMIT` | A macro has more stages than its dust carries, or an input's wire runs too weak with nowhere for a buffer repeater. |
| `E_NO_PORTABLE_IMPL` | A component of the built struct reads another through a block update, so what it does depends on update order ([Redstone §14.6](/spec/redstone/#146-edition-differences)). |
| `E_SIM_ASSERTION_FAILED` | An `assert latency` the legalized circuit takes longer than, or one whose end does not depend on its start, or an `assert truth` or `assert always` a run of the circuit breaks ([Redstone §14.7](/spec/redstone/#147-verification)). |
| `W_SIM_ASSERTION_UNCHECKED` | An `assert truth` or `assert always` no run of the circuit judges, so it is not checked: one in a scope that lays no circuit, one whose signals depend on more than 10 sensors, too many to run every combination of, or one a run is still changing at the end of; or a truth table with rows no run reaches ([Redstone §14.7](/spec/redstone/#147-verification)). |

### Import

`cairn import` raises the first ([Ecosystem Interop
§12.4](/spec/ecosystem-interop/#124-import-stamping-and-pitfalls)) and `cairn diff-blocks` the second
([§12.2.1](/spec/ecosystem-interop/#1221-diffing-a-lift)), and no other command raises either. Each
is about a structure file rather than a line of a source, so it carries no span and prints on stderr:
`warning[W_SEMANTIC_LOSS]: …` with the body it concerns first when it concerns one, and
`error[E_DECOMPILE_DIFF]: …` with each metric that misses its threshold. Under `--format json`,
`E_DECOMPILE_DIFF` is the report's `code` instead, and stderr does not carry it.

| Code | Meaning |
|---|---|
| `W_SEMANTIC_LOSS` | What the raw members an import writes do not carry. Every import raises it once for the author's intent, which no transliteration recovers, and then once for each kind of thing a body holds that the import does not write: block entity data, entities, structure voids, the palettes of a `.nbt` past its first, and on Bedrock a block with no canonical state and water or a second-layer block the written block does not hold. It is raised once more for each body that holds no block other than `minecraft:air` and `minecraft:structure_void`, which is not written at all, and once for the chunks of a body that hold none, which are not written either. |
| `E_DECOMPILE_DIFF` | A lift `cairn diff-blocks` compares with a structure file has not converged: its block IoU is below 0.985, its `state_accuracy` below 0.995, or its residual raw above 5%. The report names the regions that differ and the `edit` lines found to close them ([§12.2.2](/spec/ecosystem-interop/#1222-regions-and-their-causes), [§12.2.3](/spec/ecosystem-interop/#1223-the-suggested-patch)), and under `--format json` carries the code as its `code`. |

### Installing

`cairn install` reports these as it places structure files in a world ([Versioning and Editions
§10.7](/spec/versioning-editions/#cross-version-application)).

| Code | Meaning |
|---|---|
| `E_CROSS_VERSION_DOWNGRADE` | A structure file is stamped with a `DataVersion` newer than the world's, which that world's release cannot read; `--allow-cross-version` does not change that. |
| `E_CROSS_VERSION_UPGRADE` | A structure file is stamped with a `DataVersion` older than the world's, and `--allow-cross-version` was not given. |
| `W_CROSS_VERSION_UPGRADE` | The same with `--allow-cross-version` given: the file is installed, keeping its stamp, and the game upgrades it through DataFixerUpper as it loads. |
| `E_WORLD_UNREADABLE` | `--world` names a folder with no `level.dat`, or one whose `level.dat` cannot be read, does not decode or records no integer `Data.DataVersion`. |
| `E_INSTALL_EDITION_UNSUPPORTED` | `--world` names a Bedrock world, or a structure file is a `.mcstructure`: `cairn install` installs Java structure files into Java worlds. |
| `E_STRUCTURE_UNREADABLE` | A structure file cannot be read, or is not gzip NBT whose root holds `size`, `blocks`, a `palette` or `palettes` list and an integer `DataVersion`. |
| `E_INVALID_STRUCTURE_ID` | The namespace or name a file, or a site's function, would be installed under is not one the game loads: it is empty, or holds a character other than `a`–`z`, `0`–`9`, `_`, `-`, `.` and, in a name, `/`, an empty folder or file name, a folder name that ends in `.`, or a folder or file name that Windows reserves for a device. A name that ends in `.nbt`, which the game would load with the `.nbt` kept in its id, is this code too. |
| `E_LOCK_UNREADABLE` | The lockfile `--lock` names is not there, cannot be read or is no lockfile this build reads, so the positions of its site are unknown. |
| `E_SITE_FILE_MISMATCH` | The structure files given are not the ones `--lock` lays a site out from: one of the site's files is missing from the run, or one spans other blocks than the lock records. |
| `E_STRUCTURE_EXISTS` | The world already has a file at the path the id of a structure, or of a site's function, names, and `--replace` was not given; or it has a folder there, or a file at that path with `.tmp` or `.bak` added, which the install writes through, with or without `--replace`. |
| `E_WORLD_UNWRITABLE` | The path of a structure, a function or its data pack in the world cannot be written: a file stands where one of its folders goes or a folder on it cannot be read or written, whether the checks find it or the write does, or the write fails once the checks pass, as on a full disk. |

Each is a fact about a file or a folder rather than about a line of a source, so none carries a
span, and `install` takes no `--format json`. A run reports every refusal it finds across its files
before it exits, and installs nothing when it found one. `W_CROSS_VERSION_UPGRADE` is a warning
because the flag asked for what it reports; the same file without the flag is the error.

### Semantic categories

Beyond the codes above, lint covers:

| Category | Checks |
|---|---|
| **Geometry** | AABB expansion: a window outside the wall, a door hanging in mid-air. |
| **attachment** | A button, lever, wall torch, ladder or tripwire hook on a sturdy face; a frame, painting or sign on a solid one. |
| **entity_aabb** | Entities not clipping walls or paths, not blocking a door's swing, not cramming. |
| **support** | Torches, lanterns, hanging signs, pressure plates, redstone dust, repeaters, comparators and doors on the face they need, and gravity blocks such as gravel over air. |
| **fluid** | Water, and blocks with `waterlogged=true`, kept in by the blocks around them. |
| **version_caps / parity** | Whether a state or entity schema is usable in the target ([Versioning and Editions](/spec/versioning-editions/)). |
| **edit_stability** | Whether an `edit` changes the `resolved_state` of a member it does not select. |
| **redstone** | Per-tick simulation against the declared truth table and temporal assertions; latency bounds, QC dependence, routing congestion ([Redstone](/spec/redstone/)). |
| **AABB interference** | Members of one body that overlap priority-merge by phase; bodies of two `place` rows that overlap are an error ([Entities §8.2](/spec/entities/#82-anchor-conventions)). Boundary blockstate re-resolution is the IR layer's job. |

attachment, support and fluid run at a pinned target, as the [constraint
checks](#constraint-checks): attachment and support over the blocks the catalog lists, fluid over
every block that holds water, and entity_aabb with them, over the entities a build places
([§11.4](#entity-aabb)). A frame, a painting and a sign need a block the game counts as solid, which
no table records, so attachment holds a frame and a painting only to a block behind them, which air,
water and lava are not, and a sign, standing or on a wall, to nothing. AABB interference holds
inside a body, where the phase order merges the members and `W_PHASE_CONFLICT` reports a later line
of one phase that changes a cell an earlier one built ([Compilation Model
§4.8](/spec/compilation/#48-within-phase-conflicts-and-the-palette)). Between bodies it holds only
in part: two `place` rows of a site whose boxes share a cell are `E_PLACEMENT_OVERLAP`, and a
walkway lays no cell inside a placement it does not join, while a strip under the eaves of a
placement it joins and two walkways against each other are not compared yet
([Sites and placements](#sites-and-placements)). Geometry holds only in part: a
door, window, eave stair, chest, trapdoor, note block, sign, bed, entity, sensor or actuator its own
line puts outside its struct is not drawn and is reported as `E_INVALID_MEMBER`, and one that only a
member left unbuilt keeps out as `W_DEFERRED_MEMBER`. version_caps / parity runs only in part,
through codes of its own: `E_VERSION_CAP` holds `--target` to the `@requires` floors,
`E_REQUIRES_CONFLICT` holds the floors to the blocks the build paints, `E_UNKNOWN_ID` refuses a
block id the pinned target does not declare, `E_PARITY_UNSUPPORTED` a semantic member's block or
entity only the other edition has, `E_STATE_DOMAIN` a state its block does not take there,
`E_STATE_UNMAPPED` a block state its state map has no form for, and `W_INTENT_DEGRADED` names what a
version cannot carry, while no entity schema is checked: an `nbt={...}` compound is written as given
([Entities](/spec/entities/)). The redstone row runs through codes of its own: the truth-table codes
check a table against itself, and the codes of [Redstone](#redstone) check a truth table, a temporal
assertion and a latency bound against the circuit, and check its routing and its dependence on
update order. edit_stability runs through `W_EDIT_RIPPLE` ([Edits](#edits)).

### "did you mean"

A diagnostic that rejects a name against a closed vocabulary attaches the nearest candidate when one
sits within a length-scaled Damerau-Levenshtein cap of ≤ 1 edit for 1–3 characters, ≤ 2 for 4–6, and
≤ 3 beyond. The names are a keyword, an argument key, a `mat_slot=` name, a place, def, theme or
port reference, an abstract token, the side in the `at=` of a `pressure_plate`, `chest` or other
member set by a wall, the anchor in a `beam`'s `at=`, a block id, a block state's property or value,
and a `--target` version. A block id is measured by its path, the part after `namespace:`, and an
edit to its namespace counts against the cap as one to its path does; of two ids equally near, the
one in the namespace the line wrote is named. Under the edition-variant softening of
[Materials and targets](#materials-and-targets), a `mat_slot=` name is offered only from the slots
the variant of some edition declares, and of two equally near, one the variant of every edition
declares is named. The note reads ``did you mean `X`?``, with `X` written as the line would be
(`home1.entry` for a port, `at=front.outside` for a member set by a wall, `axis=x` for a state). An
`X` holding a backtick is in double quotes in its place, and one holding a double quote as well is
fenced, as Markdown fences a code span, by runs of backticks one longer than the longest it holds,
with a space inside each when it starts or ends with a backtick.
`E_UNKNOWN_ID` instead names the target's nearest block, or, when another target of the edition
writes the ID, that target. The nearest block answers a typo only: another edition's spelling, or
one only releases older than any target used, is answered as [Versioning and
Editions](/spec/versioning-editions/#which-registry-an-unknown-id-is-unknown-to) says, never with a
block that is merely near it. On a bare word or dotted name, `E_UNKNOWN_SLOT_TARGET` answers by the
lines that read the slot in a scope bound to the slot's logical theme, the unsuffixed theme and each
edition's variant alike, whether or not the build has a variant of it to bind. A slot only a
`hologram` reads takes a member form, a slot only members of other keywords read, or none, takes a
material token, and a slot both read takes either. Where the slot takes a token, the finding first
names what the value most likely meant, read by the built-in packs of both editions whatever the
target. That is the value as a token, as written or in lower case, when it is a canonical block some
version of the Java pack writes or an abstract token either pack's catalog maps, so `oak_planks` and
`Oak_Planks` are answered with `@oak_planks`; else the token Bedrock reads `minecraft:` and the
value as, as it reads a slot row's block id
([Syntax §5.1.1](/spec/syntax/#511-literals-and-separators)), so `acacia_standing_sign` is answered
with `@acacia_sign` and `lit_furnace` with `@furnace[lit=true]`. Failing that, where the slot takes
a member form, it names the form within the cap of the value, so `text_dispaly` is answered with
`text_display` on a slot a `hologram` reads. Failing that too, where the slot takes a token, it
names the nearest abstract token within the cap, so `floor.wood.broadleef` is answered with
`@floor.wood.broadleaf`. So `oak_planks` is answered with no value on a slot only a `hologram`
reads, and `text_dispaly` with none on a slot only other members read. No canonical block is offered
by distance, since a word that names none may be another name for a block rather than a typo of one:
the nearest blocks to `grass` and `wood` are `glass` and `loom`, which would build without a
finding, a meaning-breaking substitution
[Materials and Themes §7.2](/spec/materials-themes/#72-canonical-vocabulary) forbids, while an
abstract token is a choice a theme policy may downgrade anyway. So `stne` and `grass` are answered
with nothing, while the token `@grass` is an `E_UNKNOWN_ID` naming the blocks `grass` once was.
Its note lists what the slot takes as the values that would be valid, since a member
of another keyword whose slot binds a member form is refused, and so is a `hologram` whose slot
binds a token ([Materials and Themes](/spec/materials-themes/)). The nearest keyword, argument key
and block, and the nearest pair of `E_STATE_DOMAIN`, are carried as `data.suggestion` too
([§11.2](#112-machine-readable-payload)); on a state lowering derived, `E_STATE_DOMAIN` carries it
there alone, since the source has no literal to correct.

A word for a part that members under other keywords build is no typo, so on a line of a `struct` or
`def` body it is answered with how the part is written. `partition`, `room` and `wall` are answered
with a `fill` one cell thick and the `door` cut in it ([Syntax §5.4](/spec/syntax/#54-selectors)),
and of the three only `wall` is offered a keyword too, `walls`. `stairs`, `steps`, `stairway` and
`stairwell` are answered with the `staircase` and the `ladder` of [Blockstate Model
§6.1](/spec/blockstate/#61-derive-by-default-promote-on-override), and offered `staircase`.

An unknown keyword, argument key or `mat_slot=` name also prints the closed set (`expected one of:
...`), and an unknown `--target` the versions it could have named (`supported targets: ...`). A
reference, a token and a block id print no such list.

### Naming a cell

A finding or an error that names a cell of the array a `struct` or `place` body lowers to writes it
as an `at=` on a line directly in that body would: `x,y,z`, with `x` and `z` counted from the low
corner of the `size=` footprint and `y` up from the base plane
([§5.1.1](/spec/syntax/#511-literals-and-separators)). The largest `overhang=` of the body's roofs
widens the array by that many cells past each side of the footprint along x and z, and the array
counts from its widened low corner, so the name takes the overhang off `x` and `z`, and a cell
outside the footprint has an `x` or `z` below 0 or at least its `W` or `H`. A circuit's layers lie
under the base plane ([Redstone §14.5](/spec/redstone/#145-place-and-route)), so a cell of the
circuit has a `y` below 0, the layer right under the base plane `-1`. The constraint checks,
`W_EDIT_RIPPLE`, place-and-route's findings, and a structure writer's refusal of a sign, block
entity, entity or `nbt=` compound it cannot write all name cells this way. A writer's refusal of a
block entity or item frame outside the grid, which only an array built by hand reaches, names its
position in the array's own coordinates instead.

### Quoting source text

A finding that quotes text the source wrote, such as a member's `id=`, the value of any other key, a
selector or a version of `@intended_targets`, writes each control, format and whitespace character
other than a space in it as its escape, such as `\u{202e}` or `\u{a0}`. A string literal holds any
character but a line break, so a value may hold one that prints as nothing, reorders the text around
it or drives the terminal, and the escape keeps the finding legible and on one line. A `place id=`
holding such a character is refused besides, as "Sites and placements" says.

## 11.2 Machine-readable payload

Every command that takes `--format json` (`check`, `info`, `parse`, `lower` and `diff-blocks`)
writes exactly one JSON document to stdout under it, for every source it can read. `check`'s document is an array of
findings, so a source that does not parse is that array with one `E_PARSE` element. `info`'s is the
report; where there is no report, after a parse failure or any error-severity finding, it writes
`{"diagnostics": [ ... ]}` instead, told apart from a report by its keys and by the exit code. Which
pass raised the finding does not change that: the strict per-edition dry-run sees what the
edition-neutral gate unions away, and a refusal it raises writes the same document, after every
requested edition has been walked.

Which pass raised the finding does decide what the document carries, and this is the contract rather
than an accident. Where the edition-neutral pass refuses, its warnings are elements of the document
beside the errors. Where the per-edition pass refuses, the document carries the errors alone: the
neutral warnings have already been reported as text, and a per-edition warning belongs to a row the
run is about to discard, so it reads on stderr under the note naming its edition. Warnings on a run
that still has a report are reported as text on stderr in both formats.

A run-level refusal is not an element of `check`'s array: an unshipped `--target` and a lowering
that lost a scope (`E_PARTIAL_BUILD`) are facts about the command line and about the build rather
than findings at a span, so both are reported on stderr and by the exit code in either format, the
shape `compile` gives them. The array still carries every finding the run did reach, so it is a
report of what was checked rather than an empty document.

This is settled rather than pending: `check --format json` has no machine-readable form for a
run-level refusal, and a consumer reads the verdict from the exit code. Stderr is prose for a person
in either format. It is not part of this contract, and a consumer should treat it as unstructured
text rather than parse it. What the consumer can tell without it is *that* the run was refused at
the run level rather than by a finding: an exit of `1` over an array that holds no element with
`"severity": "error"` means exactly that, down to a `[]` over a source with nothing to report. A
refusal can also arrive on a run that has error-severity findings of its own, and then the array
reads like any other error failure; that the run was *also* refused at the run level is said only on
stderr. No other failure reads that way: a source that does not parse is an array carrying
`E_PARSE`, and a file that cannot be read writes no document at all. Which of the two refusals it
was, and what the build lost, is said only on stderr.

One `info` refusal is a run-level refusal of the same kind: a palette carrying a blockstate a
registry pack was expected to refuse costs that edition its portability row, and names no span in
the source. Such a blockstate is either a leak in the pack or the compiler, which the author cannot
repair, or a state literal in the source (a property the Java block does not have, or a value
outside its domain such as `@oak_stairs[facing=up]`), which `E_STATE_DOMAIN` refuses at every pinned
target but the range-wide lowering behind the row does not check. The refusal names both. It reads
as prose on stderr in both formats. The document is still written, since the promise is one document
per input, not one element per refusal, so a run refused by nothing else writes `{"diagnostics":
[]}` and says the rest with its exit code.

`parse`'s product is the AST and `lower`'s is the block-array IR. A dump is not a report, so a
failure is not the dump with a hole in it: each writes the same `{"diagnostics": [ ... ]}` document
`info` does, told apart from the dump by its keys and by the exit code. `lower` writes it for a
source that does not parse and for one that fails a later pass, since neither leaves an IR worth
dumping. Under every other `--format` the findings read as prose on stderr.

`diff-blocks`'s product is the report of [Ecosystem
Interop §12.2.4](/spec/ecosystem-interop/#1224-the-report). A source that does not build at the
structure's stamp writes the `{"diagnostics": [ ... ]}` document `lower` does. A refusal at the run
level (a dropped scope, a `@requires` floor the stamp falls short of, or a structure the target's
backend refuses) and a structure file that cannot be read as its format write `{"diagnostics": []}`
and say the rest on stderr. A lift that does not converge is not a failure of
this kind: its report is written, and carries `E_DECOMPILE_DIFF` as its `code`.

`--format json` renders one object per finding:

| Field | Type | Notes |
|---|---|---|
| `code` | string | Stable `E_*` / `W_*` identifier; same string as the gcc-style format. |
| `severity` | string | `"error"` or `"warning"`. |
| `line` | integer | 1-based line of the primary span's first byte. |
| `col` | integer | 1-based column of the same byte, in Unicode scalar values. |
| `end_line` | integer | 1-based line of the span's exclusive end boundary. |
| `end_col` | integer | 1-based column of the same boundary. |
| `primary` | string | The human-readable message. |
| `notes` | array | `[{line?, col?, message}]`. Omitted when empty. |
| `data` | object | Code-specific payload. Omitted when absent. |

`data` is an open object tagged with `kind`. Match on `(code, data.kind)` rather than parsing
`primary`. Additions are strictly additive, so ignore unknown `kind` values rather than failing on
them. A value added to a field the table below gives as one of a list is an addition too, so treat a
value you do not know as you would an unknown `kind`. Removing or retyping a field, renaming a
`kind`, or leaving out a field that was always present changes what the code means and is a break
([Compatibility Tiers §C.3](/spec/compatibility/#c3-how-a-break-is-communicated)). Codes not listed
below omit `data` entirely, so the JSON key is absent rather than `null`.

| Code | `data` payload |
|---|---|
| `W_WALKWAY_BLOCKED` | `{ "kind": "walkway_blocked", "skipped": <u64> }`. Cells along the fallback L-shaped path that overlapped an existing structure and were dropped. Present when cells were dropped; absent when the walkway was past the router's cap and not laid. |
| `E_DUPLICATE_SELECTOR` | `{ "kind": "duplicate_selector", "rebound": ["frame"] }`. The binding keys this row takes over from an earlier one, without the trailing `=`. Never empty. |
| `E_UNKNOWN_KEYWORD` | `{ "kind": "unknown_keyword", "keyword", "suggestion"? }`. The keyword as written, and the one of those the line's body takes that the `did you mean` note names; absent without that note. |
| `E_UNKNOWN_ARGUMENT` | `{ "kind": "unknown_argument", "key", "suggestion"? }`. The key as written, without the trailing `=`, and the nearest key the line takes, the one the note names; absent when none is within the threshold. The span is the argument's value, so the key is the word before the value's `=`. |
| `E_UNKNOWN_ID` | `{ "kind": "unknown_id", "id", "registry", "origin", "token"?, "suggestion"?, "aliases"?, "retired"?, "refused"?, "mapped"?, "since"?, "until"?, "declared_by"? }`. See below. |
| `E_PARITY_UNSUPPORTED` | `{ "kind": "parity_unsupported", "id", "registry", "declared_by", "reason" }`. The block or entity ID, the target that cannot build it as `"<edition> <version>"`, the edition that has it (`java` or `bedrock`), and the pack's sentence for what it is and why the target's edition has none. |
| `E_STATE_DOMAIN` | `{ "kind": "state_domain", "id", "key", "value", "registry", "reason", "valid", "origin", "suggestion"?, "valid_at"? }`. See below. |
| `E_STATE_UNMAPPED` | `{ "kind": "state_unmapped", "id", "states", "registry" }`. The block ID, its `key=value` pairs comma-joined, and the target whose state map has no form for them, as `"<edition> <version>"`. |
| `E_INCOMPATIBLE_MATERIAL` | `{ "kind": "incompatible_material", "id", "required", "slot"?, "token"? }`. The bound material, the family the geometry needs, and where the binding came from. |
| `E_INCOMPLETE_PLACE` | `{ "kind": "incomplete_place", "missing": ["id", "use", "theme"] }`. The keys the row does not declare. Never empty. |
| `E_INVALID_REQUIRES` | `{ "kind": "invalid_requires", "reason", "found" }`. `reason` is one of `not_a_version_requirement`, `unknown_edition_scope`, `unsupported_operator`, `empty_version`, `component_not_a_number`, `component_too_large`, `prerelease_not_a_tag`, `trailing_tokens`. `found` is empty when the failure names no fragment. |
| `E_VERSION_CAP` | `{ "kind": "version_cap", "edition", "target", "floor", "valid" }`. The edition, the refused target as a bare label, the floor that refuses it as its line renders it after the keyword (`version>=1.21.4`, `java version>=1.21.4`), and the targets of the edition every floor admits, oldest first; `valid` is empty when no target does. The span is the floor's line, from its keyword to its version label. |
| `W_INVALID_CAIRN_VERSION` | `{ "kind": "invalid_cairn_version", "reason", "found" }`. `reason` is one of `component_count`, `component_not_a_number`, `year_not_four_digits`, `month_out_of_range`, `patch_too_large`, `trailing_tokens`. `found` is the component the reason is about, and is empty when the failure names no fragment: `component_count`, and `component_not_a_number` on a value whose component is itself empty (`2026.`). |
| `W_FUTURE_CAIRN_VERSION` | `{ "kind": "future_cairn_version", "declared", "compiler" }`. Both verbatim: `declared` is the string in the file, `compiler` is the build that reported it. |
| `W_TRUTH_TABLE_PARTIAL` | `{ "kind": "truth_table_partial", "inputs": 2, "covered": 1, "missing": ["01","10","11"] }`. See below. |
| The three `@intended_targets` codes | `{ "kind": "intended_targets", "edition", "targets": ["1.20.4"], "floor"? }`. The versions this finding is about, in source order, and the edition that weighed them. `floor` is the first one that refuses them, as written; absent for `W_INTENDED_TARGET_UNSUPPORTED`, which is not about a floor. |

**`E_UNKNOWN_ID.origin`** says who chose the ID, because the repair differs:

| `origin` | Meaning | Where the fix goes |
|---|---|---|
| `authored` | The source names the ID. | The author's line. |
| `catalog` | The registry pack maps a token onto it. | The pack's mapping. |
| `builtin` | The pack declares no row for a member default, so the compiler's own ID was used. | The pack, which has to grow the row. |

`token` accompanies `catalog` and `builtin` and is absent for `authored`. `suggestion` is absent
when no declared ID is within the typo threshold, and when another version of the edition declares
the ID, `mapped` names a block, or the Bedrock state map writes the ID as a block it writes other
IDs as too or writes the ID's canonical token apart, or the ID is a retired spelling, any of which
makes it no typo. A rename is normally past the threshold, and a renamed ID near its replacement
carries both only when no version of the edition declares it.

`aliases` is the other half, and the two are different claims about the same ID. A suggestion is a
guess from a string distance; an alias is the registry pack's `aliases` component stating that two
names are one block, so a quick-fix may apply an alias unasked when it is the only one, and should
not apply a suggestion. For a retired spelling, one only releases older than any target used, it is
the IDs of the blocks that spelling named, from the table of retired IDs instead, and `retired` is
`true`, absent otherwise. Such a block may take a state the spelling carried, as
`stickyPistonArmCollision` was `piston_head[type=sticky]`, so a quick-fix should not apply even an
only one unasked. It holds every ID the target declares for that block, the closed set, never a pick
from it, in the pack's own order, and is absent when the pack names none. An ID the Bedrock state
map writes other IDs as too names no one block, so it is left out, as `skull` is for a floor head on
Bedrock 1.21.0, which would build a head of no kind. Where the state map writes the ID's canonical
token apart, under an ID with a state a raw block's literal cannot name, every alias is left out,
and the rendered note names the token instead: on Bedrock 1.21.0 `mossy_stone_bricks` is
`stonebrick[stone_brick_type=mossy]`, and its alias `stonebrick` would build plain stone bricks. A
set of two or more is a block the target split, or the several a retired spelling named, and picking
one of them is the author's choice. The rendered note prints the first few and counts the rest; the
payload is where the whole set lives. See [Versioning and Editions
§10.4](/spec/versioning-editions/#104-fail-loud-and-minimum-version-inference).

`refused` says what a state literal written after an `authored` ID would lose: each of the
`aliases` and the `suggestion` that does not take every pair of the literal at the target
([Versioning and
Editions](/spec/versioning-editions/#a-state-is-checked-against-its-blocks-states-at-the-target)),
as a state literal of the pairs it does not take. For `@stonebrick[stone_brick_type=mossy]` on
Bedrock 1.21.60 it lists all four aliases, the first as
`minecraft:stone_bricks[stone_brick_type=mossy]`. The pairs are read as they would be after the
replacement: `@cauldren[fluid=water,level=3]` lists nothing, since `@cauldron[fluid=water,level=3]`
means a `water_cauldron`, which takes `level`. A block the Bedrock state map has no states for takes
no pair. It is absent when every one takes the whole literal.

`mapped` is the Bedrock state map's word on the same question, with the block's states: each block
the map pairs with the ID, as a state literal whose ID the target declares, such as
`minecraft:unlit_redstone_torch[facing=north,lit=false]` for a raw
`redstone_wall_torch[facing=north,lit=false]` on Bedrock, or `minecraft:redstone_torch[lit=false]`
and `minecraft:redstone_wall_torch[lit=false]` for a raw `unlit_redstone_torch` on Java. States
written on the ID leave only the blocks that take the most of them. It is absent when the map pairs
the ID with no block, and for an ID the target's pack lists as a block only the other edition has.
When it is present, the rendered note names it in place of `aliases`, which the payload still
carries ([Versioning and
Editions](/spec/versioning-editions/#which-registry-an-unknown-id-is-unknown-to)).

`since` and `until` are the targets of the edition nearest the pinned one that write the ID, as bare
version labels: `since` the first after it and `until` the last before it. A target writes an ID
when its table declares it and, on Bedrock, its state map has a form for the block. They are the
versions the pack carries a table for, so `since` bounds the first release that writes an ID rather
than naming it. Each is absent when no such target is carried, so an ID no target writes has neither
([Versioning and Editions](/spec/versioning-editions/#which-registry-an-unknown-id-is-unknown-to)).

`declared_by` is the other edition, present when the target's pack lists the ID as a block only that
edition has. Such an ID is no typo either, so it carries no `suggestion`. A semantic member that
reaches one is `E_PARITY_UNSUPPORTED` instead, so `declared_by` appears on a `raw_block` or
`raw_fill`, whose repair is the `@edition` guard its note names, and on an ID the pack's own
mapping reached ([Versioning and
Editions](/spec/versioning-editions/#a-block-only-the-other-edition-has)).

**`E_STATE_DOMAIN`** is about one pair of one state, so a literal with two faults is two findings.
`key` and `value` are the pair as the state carries it. `reason` is `unknown_property` when the
block has no such property, and `valid` then lists the properties it has, or `value_outside` when it
has the property but not the value, and `valid` lists the values the property takes; both are the
pinned target's, in its table's order, except that a Bedrock property's values are in the order
Java's table lists them, since the state map may split them over several blocks. `origin` is
`literal` for a state literal, `argument` for a state a member's own `key=` wrote, such as a
`note_block`'s `instrument=`, and `derived` for a state lowering wrote itself, which is a defect in
Cairn or the pack rather than in the source. `suggestion` is the nearest of `valid` within the typo
threshold, and `valid_at` lists the other versions of the edition whose tables take the pair, oldest
first; each is absent when it is empty.

`E_INCOMPATIBLE_MATERIAL` follows the same idea: `slot` is the `mat_slot=` name the member read and
is absent when it carries no binding, and a dotted `token` (`roof.dark_wood`) means the pack's
mapping is what to correct rather than the source line. `required` is `stair`, `door`, `chest`,
`button`, `trapdoor`, `pillar`, `sign`, `bed` or `pressure_plate`, named rather than implied so that
a further family is a new value here, not a new code.

`W_TRUTH_TABLE_PARTIAL.missing` is a **sample** rather than the set: twenty inputs have a million
combinations. Take the count from `2^inputs - covered`, never from `missing.len()`. `inputs` is
carried instead of that total because the grammar puts no ceiling on the input list and no integer
holds `2^130`.

**Quick-fixes** in the language server are built from these payloads and from nothing else:
`primary` and the notes are prose for a person. An `authored` `E_UNKNOWN_ID` offers each of its
`mapped`, which replaces the ID together with any state literal written after it, preferred only
when it is the only one and its own literal holds every pair the written one does, or, with no
`mapped`, each of its `aliases`, preferred only when it is the only one and the ID is not `retired`,
then its `suggestion`, which is not preferred. Either replaces the ID alone and keeps a literal it
takes whole; where `refused` lists it, it replaces the literal too, leaving out the pairs listed
there, names them in its title and is not preferred. A `catalog` or `builtin` one offers nothing,
since the repair is in the pack. `E_UNKNOWN_KEYWORD` and `E_UNKNOWN_ARGUMENT` offer their
`suggestion`, not preferred. `E_VERSION_CAP` offers lowering `floor` to `target` on the floor's line
and, alongside it, to a client that says it runs the `cairn.setTarget` command, pinning the first of
`valid`. That command's arguments are the `edition` and the version, and the client pins the version
only while it still pins that edition. A fix rewrites only the text its payload names, spelled as
the line spells it, with or without the `minecraft:` namespace, so a finding whose span no longer
holds that text, or a pair `refused` lists, or holds the ID with only part of a state literal after
it, offers none.

## 11.3 Error vs warning

- **Errors** are things that, left alone, produce unintended results: concept absence, unknown IDs,
  out-of-domain states. Silent substitution and implicit dropping are forbidden.
- **Warnings** are semantic drift across versions and editions, the non-guarantee of redstone
  behaviour, and the partial-build degradations the block-array pass reports. In those the compiler
  rather than the source is the incomplete side.

The `E_` / `W_` prefix is not the severity, in either direction. Most `W_` codes mark a
partial-build degradation, but some are warnings without being one, among them `W_UNUSED_DEF`, the
two truth-table warnings, the two `@cairn` codes, `W_INTENDED_TARGET_CAP`,
`W_INTENDED_TARGET_UNSUPPORTED`, `W_THEME_VARIANT_REBOUND`, `W_DUPLICATE_WALKWAY`, `W_EDIT_RIPPLE`,
`W_STATE_LITERAL_UNCHECKED`, whose literal is written unchanged, and the four constraint checks;
and two `E_`-prefixed codes are decided by the rule above rather than by their name:

- `E_UNKNOWN_SLOT_TARGET` is an **error**, because the fault is in the source: the slot is written
  with a value that is not a material token. Its members degrade as they would with no theme bound,
  so what is built does not set it apart from `W_NO_THEME_BOUND`.
- `E_THEME_SELECTOR_UNMATCHED` is a **warning**, because a rule that matches nothing overrides
  nothing.

`W_NO_ATTACHMENT_FACE`, `W_UNSUPPORTED_BLOCK`, `W_WATER_SPILL` and `W_ENTITY_CLIPPING` are warnings
by the second rule. The structure file holds the blocks the source asked for, and what the game does
with them once they are placed is the behaviour [Versioning and Editions
§10.2](/spec/versioning-editions/#102-language-contract-recompile-dont-transcode) does not
guarantee. The catalog is written by hand and lists the blocks it knows, so a build it passes may
still lose a block it does not list, and one it warns on may be meant: a lever its author will hang
a wall behind once the structure is placed.

`E_PARSE` is one code for every shape a parse fails in (a stray character, an odd indent, an integer
past `i64`, a keyword where an item was expected), with the message saying which. A code per shape
would make every future one a line of this table, for a distinction nothing branches on; what that
costs is that a consumer reads the message to tell them apart. It is also the only code no check
pass raises: parsing precedes them all, and a source that does not parse reaches none of them, so it
is the one finding a build reports alone.

A finding of block-array lowering is reported wherever a source is checked, whether a target is
pinned or not. With no `--target`, in a plain `cairn check` and in a language server that pins no
target, lowering runs with no target and reports the findings every target that reads their line
raises, with the code, span and text a pinned check gives them. It weighs the source as if every
block id some shipped version of the edition declares were declared, and every canonical token some
shipped version writes under another ID too, as Bedrock writes `@oak_sign` ([Materials and
Themes](/spec/materials-themes/#73-mappings-across-version-and-edition)). An abstract token, a
canonical token no shipped version writes, the wall sign a `sign` hangs as where no shipped version
writes it ([Blockstate Model §6.1](/spec/blockstate/#61-derive-by-default-promote-on-override)), and
a raw block whose id no shipped version declares are not deferred: each stands in for the block a
target's pack names for it, and no verdict on that block is given. So there is no
`E_INCOMPATIBLE_MATERIAL` on it, nor on the sign whose wall sign it is, no `W_PHASE_CONFLICT`
between it and another block, and no `W_PALETTE_TOO_LARGE` that only it could cause, since the
palette is counted without it. A stand-in overwritten by air, or air by a stand-in, is still a
`W_PHASE_CONFLICT`, since no pack names air. A `beam`, `column`, `arch`, `staircase`, `door`,
`chest`, `trapdoor`, `note_block`, `sign`, `bed`, sensor or actuator built from its default block
takes the block the pack names for it, so it is such a block too, and a `W_WALKWAY_BLOCKED` note and
an `E_FRAME_CELL_TAKEN` say "a block" where a pinned check would name it. `E_UNKNOWN_ID`,
`E_STATE_DOMAIN`, `E_STATE_UNMAPPED`, `E_PARITY_UNSUPPORTED` on a block and
`E_UNKNOWN_ABSTRACT_TOKEN` are the pack's verdicts and are not raised, nor are
`W_STATE_LITERAL_UNCHECKED`, which is about a pinned target's tables, the four [constraint
checks](#constraint-checks), which read the pinned version's blocks, and `E_PARTIAL_BUILD`, which
counts what a build at a target loses. An edition's paintings and the entities it lacks are weighed
across its versions: a painting hangs at the size its edition gives it, or is `E_INVALID_MEMBER` for
a `variant=` no version has ([Entities §8.1](/spec/entities/#hanging-entities)), and an entity the
edition lacks is `E_PARITY_UNSUPPORTED` ([Versioning and Editions
§10.7](/spec/versioning-editions/#a-block-only-the-other-edition-has)). Since each edition answers
these apart, a source with a painting, a display, a `hologram` or a `spawn` is lowered once for each
edition, as one with an `@edition` guard is. A string longer than NBT holds is `E_INVALID_MEMBER`
when every version of the edition refuses it, with the bytes the version that saves it shortest
counts ([Entities §8.1](/spec/entities/#81-two-tiers)). `--edition` alone picks that edition's theme
variants and keeps its `@edition` guards, and a check with it raises `E_FRAME_CELL_TAKEN` as a
pinned check of the edition does, since the rule behind it reads no version ([Entities
§8.1](/spec/entities/#hanging-entities)). With neither flag, each edition's variants are lowered,
with that edition's guards: a finding whose span is on a line only one edition's variant reads, or
whose span or one of whose notes' spans is on a line only that edition's build reads, is that
edition's verdict and is reported, and any other finding is reported when every edition raises it
with the same code at the same span, once for each wording the editions give it. The lines only an
edition's build reads are those under its guards, with the lines indented under them, and each line
its build keeps only along with them: a `trade` of a villager only its guards hold, and a
`raw_repeat` whose raw members all stand under its guards ([Versioning and
Editions](/spec/versioning-editions/#an-edition-guard-holds-the-escape-hatch)). When no error is
reported otherwise but every edition raises one, so that a check or build pinned to either edition
fails, each edition's errors are reported too, each with a note naming its edition, and `cairn
check` counts its circuit findings among them: a line two editions refuse for different reasons, or
a source they refuse at different lines, fails the check as it fails the build for each edition.
Each edition's findings also hold the `E_UNRESOLVED_SLOT` and `E_UNKNOWN_SLOT_TARGET` its variants
raise on a member's `mat_slot=` where resolution with no variant pinned reports none at that span,
so a slot every edition's variant refuses is reported whether or not another error is. Where some
line stands under a guard, resolution's findings are kept by the same rule, each edition's branch
resolved with no variant pinned, so the edition-variant softening of `E_UNRESOLVED_SLOT`
([§11.1](#materials-and-targets)) holds on every line as it does in a source with no guard. Each
branch judges a slot's value by the lines that read it in either branch, so `E_UNKNOWN_SLOT_TARGET`
answers a row alike in each. A check with `--target` lowers once, against the target, so no finding
is reported twice.

`E_MISSING_MATERIAL` is an **error** by the first rule above rather than the second: the member is
dropped from the build and nothing is put in its place, which is implicit dropping and not a
partial-build degradation. The incomplete side is the source, which named no material, and not the
compiler. The drop does not stop at the member either: a dropped `walls` lowers the wall height the
volume is derived from, so the structure shrinks and every `door` and `window` that was to be cut
into it is deferred as well.

`E_DUPLICATE_SELECTOR` is an **error** on the same test. Every member the earlier row selects is
selected by the later row too, so each of them keeps the later value of a key both rows bind, and
the earlier value is built for none of them: a block the source asks for, dropped with nothing but
this finding to say so. The fault is the source's, and no edit to the members brings the earlier
value back, where adding a member revives a row `E_THEME_SELECTOR_UNMATCHED` reports. A key both
rows write that their keyword does not bind is the same text written twice, so it counts too,
beside the `E_UNKNOWN_ARGUMENT` on each binding. The code also gives two rows the verdict
`E_DUPLICATE_ARG` gives one. The same key written twice inside one row is refused, and rows that
select the same members are one binding list split over two lines
([Materials and Themes §7.1](/spec/materials-themes/#71-slots-as-dependency-injection)), so where
the line breaks does not decide whether the build is refused.

`E_EDIT_UNMATCHED` is an **error**, where `E_THEME_SELECTOR_UNMATCHED` is a warning. A theme row is
style for whichever members the theme is bound to, and a member a later line adds may match it. An
edit is a change asked of the members written now, and one that selects none of them builds
something other than what was asked for, with nothing said: implicit dropping. The repair is in the
source, since the target names a member that is not there, or one only another edit would have made.

`E_EDIT_UNKNOWN_KEY` is an **error** for the reason `E_UNKNOWN_ARGUMENT` is: the key names nothing
the edited keyword reads, so the member is built without what the edit asked for. It is a code of
its own because what is refused differs: the key is not applied, and the edit's other keys are,
where `E_UNKNOWN_ARGUMENT` is about a line's own key. A `theme` selector widens what an edit may set
as it widens a line's vocabulary. `id=` is refused too, though every keyword takes it, because an id
is what edits, theme selectors and actuator patches name a member by. An edit that renamed one would
change what the other lines select, so a member's `id=` is written on its own line.

`W_EDIT_RIPPLE` is a **warning** without being a degradation. The build is what the edited source
says, since a member's `resolved_state` is derived from the blocks around it ([Blockstate Model
§6.1](/spec/blockstate/#61-derive-by-default-promote-on-override)), so nothing is dropped or
substituted. What the warning reports is an edit reaching further than the members it names, which
is the edit-stability question ([Semantic categories](#semantic-categories)), and whether that was
meant is the author's to say.

The two `@cairn` codes are **warnings** by the same rule read the other way. The header is
provenance: no pass branches on it, no palette entry comes from it, and the lockfile's
`cairn_version` records the compiler rather than the file. `@cairn banana` builds byte-for-byte what
`@cairn 2026.06` builds, so nothing about the result is unintended. What is lost is the header's own
job, being readable by a later compiler, which is worth a word and not worth refusing the file over.
`@requires` is an error on the same test because its floor *is* an input: it sets `cairn info`'s
compatible range and the bound `cairn compile --target` is held to, so a floor that evaporates
accepts a target it should not.

`E_UNKNOWN_ARGUMENT` is an **error** for the same reason `E_UNKNOWN_KEYWORD` is, one level down.
A key outside the keyword's vocabulary names nothing, so no pass will read the value however the
compiler grows, and the member is built without whatever was being asked for. A misspelled argument
that has a default is the worst of them: the build succeeds, at the default, and says nothing.

Each keyword's vocabulary is closed, and a `theme` selector widens the one it names: writing
`window[tags=...]` in a theme makes `tags=` a key something reads on a window, and on nothing else.
The reverse direction is `E_THEME_SELECTOR_UNMATCHED`. A selector coins words; one edit away from a
word the keyword already has is a typo written twice rather than a coinage, and is refused with the
suggestion. Widening admits the word and nothing more: the match hands the member the row's
bindings, and a key the keyword defines and no pass reads is still an unreached key when a selector
matches on it. A selector's `level=` widens nothing: it names the `level` a member stands under
rather than a key of the member's line ([Materials and Themes §7.1](/spec/materials-themes/#71-slots-as-dependency-injection)),
so `window level=floor2` is still `E_UNKNOWN_ARGUMENT`.

The right of a selector row's arrow answers to a closed vocabulary of its own, the keys a theme
binds on the row's keyword ([Materials and Themes](/spec/materials-themes/#selector-bindings)):
`trim=` on `walls`, and `frame=` on `door` and `window`. A key outside it is `E_UNKNOWN_ARGUMENT`
for the reason above. It lays no part on any member, so its value is built nowhere however the
theme is applied, and the member it was meant for is built without it. It is reported on every row
whose keyword the compiler knows, matched or not and applied or not, since the key is wrong
wherever the theme ends up. The finding names the keys the keyword binds, and a key another keyword
binds, such as `trim=` on a `window` row, is told which row it belongs on.

A member's own `[key=value]` answers to that same vocabulary. `window[clas=outer]` is the same
defect as `window clas=outer`: a word the author expects something to read that nothing does, with
the `class` lost either way. It earns the same code and the same suggestion. What the selector
*means* is a separate question and is not settled here: a member's selector is carried through
verbatim and later passes decide whether one binds a fresh id or references an existing member. This
check does not need that answer, because the word is one something reads or it is not, whichever the
answer turns out to be. Note that a key in a member's own bracket does not make the member *carry*
the attribute, so a `theme` row selecting on it matches nothing.

A `struct` / `def` header line answers to a closed vocabulary of its own, the one [Components,
Editing, and Multi-building](/spec/components-editing-sites/) states: `size=`, which lowering reads.
No `theme` selector widens it, since a selector names a member keyword. Any other key is the same
defect one line up from a member's, and is refused with the suggestion: `struct s siz=7x7` is
offered `size`. A key every member takes, such as `class=`, is told it goes on a line in the body.
The missing-size warning the same typo causes cannot name it, since it says only that the struct has
no size. The error is printed before the warning.

`W_IGNORED_ARGUMENT` is a **warning**, and covers three things. An **unreadable value**: a `key=` in
the vocabulary whose value the pass cannot read is dropped and a default put in its place, or, where
the key itself decides whether the member is built at all, the member is left out instead under
`W_DEFERRED_MEMBER` (`sym=` on a `window` whose `repeat=` is greater than 1 is that key today,
[§5.4](/spec/syntax/#54-selectors)). An **unread key**: a `key=` the keyword accepts and nothing
reads where it is written, carried into the IR and never consulted. It comes in two kinds. An
*unreached* key is one this specification defines that no pass reads yet, and no key is that
today. An *inapplicable* key is one every member accepts, on a keyword that puts down nothing it
would be read for; `mat_slot=` on a `level`, `circuit`, `place`, `connect`, `raw_block`, `raw_fill`
or `raw_repeat` is that key today. A `mat_slot=` of either kind is not looked up in the theme, so a
slot name the theme does not declare is this warning rather than `E_UNRESOLVED_SLOT`, and a misspelt
one is not caught. And a key **routed past**: one the keyword reads only under some ways of writing
a sibling argument, on a member that writes it another way, or only beside a member its struct
does not hold for it. The boundary is the keyword: a spec-defined key on a keyword the compiler
knows is reported this way, while a spec-defined *keyword* it does not know is `E_UNKNOWN_KEYWORD`
and its arguments are not judged at all. All three make the build differ from the source. The rule
forbids *silent* substitution, and all three are announced. For an unreached key the gap is the
compiler's rather than the source's, which is why it is not a refusal. An inapplicable key is no
gap at all: the key is one every member accepts and its value changes nothing in the build, so the
warning asks for its removal, where a refusal would make a key every member accepts one that some
refuse. Whether autofix is offered is up to the implementation.

An unreadable value is reported whether or not its member is then built. The value is wrong wherever
the member ends up, so it is a repair of its own, and holding the finding back until a refusal on
the same line is repaired only costs the author another compile. The note says which of three things
happened: what the default did to a member that is built; that the member is not built either way,
and the refusal beside it is why; or that the member is left out instead of taking the default, and
the deferral beside it is the one the value caused. A member dropped before its arguments are read
is the exception today: a `roof` over a lower storey has only its `kind=` and `slope_to=` read, for
its refusal, so its other values are not reported beside the drop. Most values are read only
during block-array lowering, and an unreadable one needs no target, so a `cairn check` with no
`--target` and the language server report it as a pinned check does.

The routed-past shape is the vocabulary's second axis: closed per keyword *and* per the way the
argument that selects the lowering rule is written. `roof slope_to=` is read by the `kind=shed`
rule and by none of the others, so

```
roof kind=gable slope_to=front
```

builds a roof that ignores the direction it was pointed in: the same silent drop a key outside the
vocabulary makes, one argument down. It stays a warning rather than becoming the refusal
`E_UNKNOWN_ARGUMENT` is, because the repair is not decided: the key names something real on a
keyword that reads it, and either the `kind=` is the argument that was meant or the `slope_to=` is
left over. The message names both sites and picks neither.

An arm of that axis can also be the selector's *absence*, where that is itself a rule rather than a
mistake. `place gap=` is the case: a row with no `at=` is placed relative to another and reads the
distance, and `at=origin` is anchored absolutely and does not, so `at=origin gap=5` is the same
silent drop ([§9.3.2](/spec/components-editing-sites/#932-origin-selectors)).

A key that names another member is routed past where its struct does not hold that member for it.
`walls to_roof=true` is the case: the walls rise to a roof, so on `walls` that end below the wall
top, where another course and no roof is over them, and in a struct that writes no `roof`, the
walls are built as they are without the key
([Compilation Model §4.3](/spec/compilation/#43-gable-roof-voxel-rules)). A struct whose `roof` is
written and draws nothing raises no finding here: that roof's refusal or deferral is the whole
repair, and the walls rise once it draws.

Where the **selector** names no rule at all (a value the dispatch does not know, or nothing written
on an axis with no absent arm), no finding is raised here: that member lowers to nothing and its
refusal is the whole repair, so a second finding about the argument that rule would not have read
bills one repair twice. That refusal is `E_INVALID_MEMBER`, or `E_INVALID_PLACE_ORIGIN` for a
`place`'s `at=`, and needs no target either, so a `cairn check` with no `--target` reports it as a
pinned check does. A key another key makes inert *without* selecting a rule is a different
shape again and is not reported today: `window step=` at `repeat=1` is a condition on a count rather
than on a rule.

`E_MISPLACED_BINDING` is the fourth field of a member line asked the same question the other three
are: is this word read by anything. A `-> value` tail is read by exactly one thing, the sensor set
of [§14.2](/spec/redstone/#142-signal-binding), so a tail on a member that is not a sensor is
carried into the IR and dropped, and the signal it names is emitted by nothing. It is an **error**
on the same test `E_UNKNOWN_ARGUMENT` meets: the build differs from the source, and no edit to the
value repairs it.

Only the host is asked here, because only the host can be asked without the Logic IR. Whether the
tail's value names a signal, and whether that signal is driven twice or by nobody, are questions the
redstone pipeline answers ([§14.2](/spec/redstone/#142-signal-binding)). The host is asked first, so
a tail on a member that cannot emit earns this code and not also the value's. A member whose keyword
is not in the known-keyword table is left to `E_UNKNOWN_KEYWORD`, which is why `torch -> sig.a` is
told its keyword is unknown and not that its host cannot emit.

## 11.4 Constraint catalog

The constraint catalog says what the registry packs cannot: how the game treats a block once it
stands in the world, and where a block's meaning changes between versions. The packs are extracted
from the game; the catalog is written by hand ([Versioning and
Editions §10.3](/spec/versioning-editions/#103-backend--data-tables)). The built-in one ships beside
the packs, as `registry-data/constraints.json` in `cairn-lang-formats`, and is loaded and checked as
they are. A lock records the sha256 of its text as `constraint_catalog_hash`
([§10.6](/spec/versioning-editions/#106-provenance-and-lock)).

One catalog serves both editions. It names blocks by their canonical ids, which are Java's
([Materials and Themes §7.2](/spec/materials-themes/#72-canonical-vocabulary)), without the
`namespace` it declares once, and a Bedrock build reads each of its blocks as the canonical blocks
the pack's state map names. Its rules hold at every version that declares their blocks; what differs
between versions is the faces the pack gives each block there, and a meaning that changes at a
version is a `semantic_sensitivity` row.

| Table | A row gives | Read by |
|---|---|---|
| `semantic_sensitivity` | `edition`, a `boundary` version of it, the `reason`, and the `ids` whose meaning changes there. | `cairn info`'s `semantic-sensitive` and `recommended test targets` rows, the lock's `member_version_sensitivity` and `W_SEMANTIC_SENSITIVITY` ([Versioning and Editions](/spec/versioning-editions/#the-semantic-sensitive-row)) |
| `attachment` | `ids` and `hangs_by`, `face` for a block that reads `face` and `facing`, `facing` for one that reads `facing` alone. | `W_NO_ATTACHMENT_FACE` |
| `support` | `ids`, `on` (`below` or `above`), `needs` (`sturdy` or `center`), and `also_on`, the blocks that hold them whatever their faces. | `W_UNSUPPORTED_BLOCK` |
| `gravity` | `ids`. | `W_UNSUPPORTED_BLOCK` |
| `center_support` | `ids` and the `faces` of each that hold a centre. | `W_UNSUPPORTED_BLOCK`, for a `center` row |
| `entity_aabb` | `entities`, and the `width` and `height` of each one's box, in blocks, with its `depth` for one that hangs on a face. | `W_ENTITY_CLIPPING`, and `W_NO_ATTACHMENT_FACE` for one that hangs ([Entity AABB](#entity-aabb)) |

A `support` or `center_support` row may hold for some states only: its `when` names them,
`key: value` each. A row reads a state the build leaves unwritten as its `defaults` give it, and
`defaults` names each state the row reads, no more. So a lantern has two rows, `hanging: "false"` on
the block below and `hanging: "true"` from the block above, a door one for `half: "lower"`, and an
`attachment` row gives `face` and `facing` their defaults. No state of a block meets two rules of
`attachment`, `support` and `gravity`, so a block with two rows, as the lantern, gives each a
different value of one state in `when`. Every row of a block gives a state it reads the same
default, so a state the build leaves unwritten meets the same rows whichever row reads it.

```json
{
  "schema_version": 1,
  "name": "cairn-builtin-constraints",
  "description": "What the game requires around a block, and where a block's meaning changes.",
  "namespace": "minecraft",
  "semantic_sensitivity": [
    {"edition": "java", "boundary": "1.17", "reason": "cauldron split",
     "ids": ["cauldron", "lava_cauldron", "powder_snow_cauldron", "water_cauldron"]}
  ],
  "attachment": [
    {"ids": ["lever", "stone_button"], "hangs_by": "face",
     "defaults": {"face": "wall", "facing": "north"}}
  ],
  "support": [
    {"ids": ["lantern"], "when": {"hanging": "true"}, "defaults": {"hanging": "false"},
     "on": "above", "needs": "center"},
    {"ids": ["redstone_wire"], "on": "below", "needs": "sturdy", "also_on": ["hopper"]}
  ],
  "gravity": [{"ids": ["gravel", "sand"]}],
  "center_support": [
    {"ids": ["chain"], "when": {"axis": "y"}, "defaults": {"axis": "y"}, "faces": ["down", "up"]}
  ],
  "entity_aabb": [
    {"entities": ["armor_stand"], "width": 0.5, "height": 1.975},
    {"entities": ["text_display"], "width": 0, "height": 0},
    {"entities": ["item_frame"], "width": 0.75, "height": 0.75, "depth": 0.0625}
  ]
}
```

The loader refuses a catalog whose `schema_version` it does not read, one that lacks a key the
catalog or a row requires (`schema_version`, `name`, `description` and `namespace` at the top), a
key no table or row has, a `namespace` that is empty or holds a character other than a lower-case
letter, a digit, `_`, `-` and `.`, a row that names no block or entity, an id no Java version
declares, in `ids` or `also_on`, a `when` or `defaults` value no Java version gives the block, a
state a row reads with no default or a default it does not read, two rows of a block that give one
state different defaults, a state of a block that meets two rules, a `boundary` its edition's
version table cannot place, a `reason` that is empty, a `width` or `height` below 0, a `depth` that
is not above 0, a painting or an item frame, glowing or not, with no `depth` or another entity with
one, an entity id whose path is empty or that holds a character no resource location does, and an
entity given two boxes. An entity id with an empty namespace, such as `:armor_stand`, is read in the
catalog's `namespace`, as one that names none is. No pack lists the entities, so the loader accepts
a well-formed id that names none of the game's. A build never reads a half-understood catalog.

The built-in catalog's `semantic_sensitivity` has three rows, all Java's, each listing the blocks
a build of either side of its boundary may hold for one meaning: walls, whose connection states
went from `true` / `false` to `none` / `low` / `tall` at 1.16; the cauldron, which split into one
block per contents at 1.17, so its row names the three blocks the split added beside it; and the
blocks that store items in a block entity, whose items moved from a `tag` to data components at
1.20.5. A lever on a glass pane is dropped and one on glass is kept, since glass is a full block.

### Entity AABB

An entity's box is the space it takes in the world, from its `entity_aabb` row, in blocks. An
entity that stands has a box `width` across in x and z, centred on its point, and `height` up from
it. One that hangs on a face, an item frame or a painting, has a `depth` as well: its box is `width`
along the face, `height` up it and `depth` out of it, from the face it hangs on, centred on its cell
along the face. A frame on a floor or under a ceiling lies with its `width` along x and its
`height` along z. A painting's `width` and `height` are per block of its variant, so its box spans
every cell it covers ([Entities §8.1](/spec/entities/#hanging-entities)). A display's box is
empty, `width` and `height` 0, as the game gives a display none: nothing clips it, and it clips
nothing.

The check reads each entity a member places and reports `W_ENTITY_CLIPPING` at the member where its
box overlaps:

- a cell holding leaves, or a block all six of whose faces are sturdy, which the entity would stand
  inside;
- a cell of a door, open or closed, which its swing passes through;
- the box of an entity a line written before it places, which would push the two apart.

A box that only touches one of these, meeting it at a face, does not overlap it, so a frame flat on
its wall and an armor stand beside a block are not reported. An entity the table gives no box is not
checked, as a block the catalog does not list is not. The built-in catalog boxes every entity a
keyword places, so only a `spawn` of another entity goes unchecked.

An entity that hangs MUST hang on blocks the game counts as solid, one behind each cell its box
reaches into, or the game drops it. Which blocks are solid no table records, so the check holds a
hanging entity only to what is surely not: where a cell behind it holds air, water or lava, it is
`W_NO_ATTACHMENT_FACE`. So a painting taller than the wall it hangs on, or a frame at a coordinate
triple with open air behind it, is reported.

Both checks run as the [constraint checks](#constraint-checks) do: at a pinned target, on each body
once every member of it is painted, and never on a body whose lowering raised an error. Each
reports a member once, at its line, with the count of what its entity fails against and the first,
a cell written as the member's `at=` would write it; a cell outside the body's array or holding a
structure void is not judged.
`W_ENTITY_CLIPPING` is a warning for the reason the constraint checks are
([§11.3](#113-error-vs-warning)).

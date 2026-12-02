# Changelog

## [Unreleased]

## 2026.12.0 — 2026-12-02

### Added
- *(core)* [**breaking**] refuse a site named after a Windows device
- *(lsp)* run cairn diff-blocks from the editor through workspace/executeCommand
- *(core,formats)* [**breaking**] write entities and check their boxes
- *(core,cli)* compare a lift with its structure file with cairn diff-blocks
- *(eval)* add the evaluation harness the specification calls for
- *(cli)* pin a version with `cairn lower --target`
- *(core,formats,cli)* [**breaking**] read structure files back as raw-member sources with cairn import
- *(cli)* print cairn info's recommended test targets row
- *(formats)* [**breaking**] ship the first constraint catalog
- *(cli,formats,nbt)* add `cairn install`, which enforces cross-version application
- *(lsp)* run cairn info from the editor through workspace/executeCommand
- *(wasm)* export the compiler to the browser and build the docs site's live playground
- *(core)* [**breaking**] build the corner posts and frames a theme's selector rows bind
- *(core)* [**breaking**] resolve canonical tokens across renames, splits and merges per target
- *(core)* [**breaking**] apply top-level `edit` patches against a selector or an address
- *(lsp)* [**breaking**] answer textDocument/codeAction with quick-fixes from diagnostic payloads
- *(cli)* [**breaking**] infer each edition's version range and raise E_REQUIRES_CONFLICT
- *(formats,cli)* [**breaking**] write Sponge Schematic v3 files with cairn compile --structure-format schem
- *(core)* [**breaking**] build beam, trapdoor and note_block members
- *(formats,cli)* [**breaking**] write Litematica schematics with cairn compile --structure-format litematic
- *(core)* [**breaking**] give every member of a struct or def body a meaning-based address
- *(cli)* [**breaking**] report the verified lock target in cairn info
- *(core)* [**breaking**] keep bare values on header, rule, logic and assert lines
- *(redstone)* [**breaking**] check `assert truth` and `always` by running the built circuit
- *(redstone)* [**breaking**] build each struct's circuit under its floor
- *(redstone,cli)* refuse circuits that depend on block-update order
- *(core,redstone)* parse `assert latency` and check it against the placed circuit
- *(core)* [**breaking**] add the lever, button, daylight, observer, lamp, piston and dispenser components
- *(core)* [**breaking**] refuse a block only the other edition has with `E_PARITY_UNSUPPORTED`
- *(core)* [**breaking**] add `@edition` guards for the escape-hatch layer
- *(core)* [**breaking**] fill a box with a material or with water
- *(core)* [**breaking**] stand a chest against a wall and pair it with the chest beside it
- *(core)* [**breaking**] set a door block into the opening a door cuts, with its facing and hinge derived from where it stands
- *(core)* [**breaking**] name the version an unknown block id first appears in, or was last declared in
- *(core)* [**breaking**] check a state literal against its block's states at the pinned target
- *(formats)* [**breaking**] write every Bedrock block's states through per-version state maps
- *(formats)* [**breaking**] extract the registry packs from the game with block states, and target Java 26.3 and Bedrock 1.26.60
- *(core)* [**breaking**] build defs inside a body and ship a furniture library
- *(core)* [**breaking**] build column, arch and window shape=arch
- *(core)* record the connect row that laid each walkway
- *(core)* [**breaking**] place the structured entities, spawn and hologram
- *(core,formats)* [**breaking**] build sign and bed members and write block entities
- *(core)* [**breaking**] drop class= from the struct and def header
- *(core)* [**breaking**] expose connect ports on members under a level
- *(core)* accept shape=inner_left and inner_right on an eave stair
- *(core)* [**breaking**] report place rows and walkways that overlap another placement
- *(core)* place a door at a numeric column with offset=N
- *(core)* [**breaking**] parse decimal (scale=1.5) and nbt={...} values
- *(core)* [**breaking**] record each member's anchor, bboxes and host face
- *(core,formats)* [**breaking**] place the Tier 0 redstone parts by hand
- *(core,redstone)* [**breaking**] add the sequential macros to the built-in logic library
- *(core)* [**breaking**] add `xor`, `nand`, `nor` and `mux` to the built-in logic library
- *(core)* [**breaking**] place a block id as written with raw_block and raw_fill
- *(core)* [**breaking**] join panes, fences and walls to the blocks beside them
- *(core)* [**breaking**] split a member's blockstate from its arguments, and record what each member resolved to
- *(core)* [**breaking**] split a member's blockstate from its arguments, and record what each member resolved to
- *(core,tree-sitter)* parse coordinate triples (`at=4,3,2`)
- *(xtask)* check that Bedrock's conductor table classifies each Java conductor
- *(docs)* give each term the term whose item it is nested under
- *(website)* answer Accept: text/markdown, describe Cairn to agents and link previews
- *(lsp)* answer textDocument/hover from the keyword reference and the IR
- *(lsp)* [**breaking**] complete every canonical block id the registry packs declare
- *(lsp)* answer pulled diagnostics with textDocument/diagnostic

### Build
- *(formats)* drop the build script, since Cargo already rebuilds on a pack file change

### Changed
- *(formats)* give the lock path its own module and the scratch paths their own type
- *(formats)* build the cairn info report on the shared build passes
- *(core,formats)* [**breaking**] name a walkway's artifact from its typed parts
- *(core)* report phase conflicts from their own function
- *(core)* report phase conflicts from their own function
- *(core)* fold lower_connects' routed-path assertion into one
- *(core)* [**breaking**] parse a logic line without its `=` as `Statement::UnboundLogic`
- *(core)* keep the scope-key stem inside core
- *(formats)* take a raw_block's written compound out of its entry, and pin a written id over the note block's
- *(redstone)* give an unreachable component's reason a type of its own

### Docs
- *(spec)* [**breaking**] check `assert truth` and `always` by running the circuit
- *(spec)* [**breaking**] lay each struct's circuit at full size under its floor

### Fixed
- *(cli)* refuse an --out in a file's way and keep concurrent compiles working
- *(cli)* take a file named with a separator at its end for one that cannot be located
- *(cli)* leave no directory behind when a compile writes nothing
- *(cli)* take a path through a file for one that locates nothing
- *(core)* say a block where a stand-in holds a frame's cell, and pin the refusal's order and reach
- *(core)* point a def floor's edit notes at the edits that placed the def
- *(cli)* let a litematic collision's fix note carry the remedy, and pin every note
- *(cli)* let a stray scratch file say it was left behind, and pin the rollback paths
- *(nbt,formats)* [**breaking**] say what an overlong NBT string counted, and how to fix it
- *(cli)* fail an unpinned check of a source every edition refuses
- *(core)* refuse a Bedrock item frame in a taken cell at its line
- *(core)* take a body placement's def floor from the edited members
- *(cli)* fold litematic site and struct names to lower case on every host
- *(cli)* refuse a compile or import whose scratch paths already hold an entry
- *(nbt,formats)* [**breaking**] write every character an NBT string holds
- *(core)* drop the deferral warning from a line the checks refuse
- *(cli)* refuse an import that would write its source through a scratch path reaching the file
- *(cli,formats)* read a file name as Windows does, with its trailing dots and spaces dropped
- *(cli,formats)* give each refusal a fix that works for how the path reaches the source
- *(formats)* tell two hard links to one file apart from two files on Windows
- *(redstone)* refuse a component over a floor block that passes no power
- *(cli)* [**breaking**] refuse a --lock whose file name ends in .crn
- *(cli)* refuse a compile that would write over its own source
- *(cli)* refuse a --lock that names the source being compiled
- *(core)* bound, inherit and turn a def placed in a body
- *(import)* refuse what the readers and the grids cannot hold, and pin the folding rules
- *(lsp)* guard quick-fixes on both sides and pin what the CLI reports
- *(cli)* refuse a diff-blocks build on a floor no target meets, as compile does
- *(cli,core)* leave a floor no carried version meets to E_VERSION_CAP
- *(formats)* hold a .schem to the layout its Version gives it
- *(cli)* say how to avoid a refusal only .litematic makes
- *(core,cli)* classify a lockfile once for compile and info
- *(redstone)* refuse a circuit laid wrong and report each edition's own finding
- *(redstone,core)* route a `mux` beside another cell, and refuse a malformed call for what is wrong
- *(core,cli)* keep an unguarded line's unpinned verdict, and let no check read a refused line
- *(core)* ask a walkway's `path=` for a block both editions have
- *(core,lsp)* judge the lines deeper under a guard, and refuse each misplaced guard on its own
- *(core,cli)* read one branch in resolution and lowering, and judge every guarded line
- *(core,formats)* name only targetable neighbours for an unknown id, and word them as targets
- *(formats)* refuse every state a Bedrock version's map has no form for
- *(formats)* refuse a registry pack table that would load other than it reads
- *(core)* count a comment's columns in characters
- *(formats)* scope the token reading's docs and pin where the readings part
- *(core)* keep the findings on a line only one edition's build reads
- *(core)* say a pressure plate's family where its states are read, and pin the refusal of a non-plate literal
- *(core)* pin block entities' cell order with entities that keep one
- *(core)* forgive an unread line only where a raw value stands
- *(core)* say a refused line is not deferred, and pin it in every body
- *(core)* order a pre-release tag's runs where letters meet digits too
- *(core)* drop a raw_repeat whose raw members a build drops
- *(formats)* check a canonical token's literal against its own Java block on Bedrock
- *(core)* refuse a pressure plate bound outside its family
- *(core)* list block entities in the order of their cells
- *(core)* report the parse error ahead of a later raw value's character
- *(core)* accept the pre-release labels Mojang's date-based versions use
- *(formats)* say whether a block conducts only where its table settles it
- *(core)* compare a needed state the target does not read by its presence
- *(formats)* [**breaking**] write the default state that picks a Bedrock block on import
- *(core)* hang a sign as the wall sign its target writes
- *(core)* refuse arch series whose copies overlap
- *(core)* route each walkway around its own site's floors, and name the overlaps left unchecked
- *(core)* point a numbered at= at the key that names its column, and pin each door column fault
- *(core)* report every key that refuses a roof, and keep window geometry from the arguments it reads
- *(core)* keep a number's suffix in the fix for a missing digit by its `.`
- *(core)* open an NBT compound only after a key's `=`, and say how to fix each refusal
- *(core)* lay a beam only where its opening and walls are placed
- *(formats)* read .litematic field by field and hold BlockVolume to its parts
- *(core)* name `class=` beside `size=` in a struct or def header's positional note
- *(core)* refuse a block id among a header's bare values at its `:`
- *(core)* say what a line that takes no `key=value` holds when it refuses one
- *(core,redstone)* note only a binding synthesis reads, and refuse a sensor line in the selector form
- *(core)* judge a raw member's mat= when its cells wait, and read a raw joiner's own sides
- *(core)* share the water-fill test, walk phases by name, report each chest refusal
- *(formats)* hold no water in a double slab
- *(core)* take a chest's block from what the pack reads as a chest
- *(formats)* [**breaking**] stand a wall's sides and post from what the block above covers
- *(core)* judge a derived door's same-phase conflicts by the hinge it is built with
- *(core,formats)* tell a state another code answers from a checked one, and fit each note to its case
- *(core)* build no roof, eave stair or pressure plate from a refused state literal
- *(core)* name a bare block E_STATE_UNMAPPED refuses without empty brackets
- *(core)* order the resolved_state record by first cell, and store it as runs
- *(core)* name what a coordinate triple is refused for
- *(formats)* hold a structure file's NBT read whole to a budget, refusing past it by field
- *(redstone)* couple a circuit to the blocks power moves or gives, whatever member lays them
- *(redstone)* let a counter's and a latch's long-running port enter by a repeater
- *(redstone)* name the input, its reading and its need in E_ATTENUATION_LIMIT
- *(redstone)* give no source group to a gate whose rear input reads nothing
- *(formats)* keep a raw_block's compound under the Bedrock chest pairing and note
- *(lsp)* prefer an alias fix only when the id has one alias
- *(xtask)* read the Internal-tier openings as rustdoc and crates.io render them
- *(formats)* refuse a second litematic region of one name
- *(formats)* keep a needed state unread and try every declared id shorter
- *(formats)* keep a version 2 schematic's Offset without calling it a paste
- *(lsp)* keep every fuzzy match in a material-token answer
- *(formats)* write a .litematic's block entities as the .nbt writer places them
- *(formats)* refuse a stray state on a partly refused Bedrock block as unmapped
- *(lsp)* resolve a selector binding's token on hover, as a slot's
- *(lsp)* hover a walkway, a refused document and a guarded line truly
- *(lsp)* cancel queued pulls, end the session when the diagnostics thread dies
- *(nbt)* refuse input that ends early or runs past the root
- *(tree-sitter)* refuse a bare value among an edit's keys, as core does

### Other
- Fold the every-edition gate into the build and pin its edges
- Compare a Bedrock item frame as the block it is saved as
- Share the diff-blocks document and the structure file read between the CLI and the server
- Note the entities a .litematic or .schem build leaves out
- Weigh paintings and missing entities across an edition's versions without a target
- Refuse a .schem block entity that has no string id
- Compare a structure's regions laid at their corners with a lift of one body
- Keep an eval run's record sound when a reply or the compiler fails
- Address the diff-blocks review
- File the recommended test targets row as breaking and pin it per edition
- Run the constraint checks in the language server and fix what they read
- Install into the folder the world's version reads, and refuse what the install would lose
- Settle a build in one verdict and report every playground failure
- Read the diff-blocks JSON report's keys in sorted order
- Answer cairn.info's refusals in the editor's terms and pin what the editor reads
- Address review on edit selection, ripples and repairs
- Read meaning tokens on canonical tokens only, and rename before the state map
- Route walkways round the rooms of the placements on their row
- Weigh conflicts against the newest carried version in the unit tests
- Address members by an order the spec states in full
- Run each assertion until the circuit rests, and warn on what it leaves unchecked
- Record a circuit's own palette entries as derived
- Conduct through lamps and dispensers, read an observer's head-cell watch, and fix the check's fixes
- Match an assert latency's pad by name and pin its edge cases
- Expect the guard note to name `cairn lower --edition E`
- Size a lowered body in its own function
- Save a painting's point at the middle of the face it covers
- Test the entity cases the suite left out
- Quote a villager's profession= or level= of another kind once
- Face every entity but an item frame one of the four compass ways
- Give a painting's sides a type with no zero
- Hold an item's count to a stack's 1 to 64 by its type
- Type a villager's profession and level and a display's billboard
- Assert entity tests' whole results
- Keep a painting's name apart from the spelling its target gives it
- Drop a guarded villager's trades with it
- Hold only an nbt= compound to an edition guard, on lines the build reads
- Say which way an entity faces when its facing= is ignored
- Hold a display's scale to the float it is saved as
- Expect no unread binding in the level-attribute selector tests
- Pass an id's standing to the edit tests' target-free lowering
- Read the frame binding in the level-attribute selector test
- Answer the second selector-bindings review
- Cite the sign tests' spec section by its title
- Contest block entities, split beds and single chest halves
- Pin a header's note lists exactly and key its label skip on the vocabulary
- Expect one finding where a theme row binds a key walls takes
- Hold canary's compound and number-selector tests to read bindings
- Narrow what the address hash covers and fix address docs
- Hold the well-formed rule test to a frame binding
- Warn of written states Bedrock re-derives, tighten dust faces, and pin guarded parts
- Count macro stages as two ticks, bound stage counts, and refuse malformed macro cells
- Name what stands beside the driven block and widen the powered table
- Charge held NBT before building it and count it over the whole file
- Keep the latch as it was and pin the counter's entry repeater
- Count every block of dust and fit the fix to what drives the net
- Pin a dead gate on another gate's rear and say what is exempted
- Stamp a Bedrock import with the target that spells the most blocks
- Say a check without a target raises E_PARITY_UNSUPPORTED on an entity
- Answer a diff-blocks run refused whole with RequestFailed, and read the structure first
- Raise the playground module's size budget to 4 MiB
- Build the playground's module at opt-level s
- Name only raw_repeat among the keywords the compiler does not know yet
- Drop the module size from the wasm budget comment
- Read an always consequent at the actuators that name it
- Rewrap the paragraph on latency findings in the redstone spec
- Run delay and pulse operands through one-tick repeaters
- Wrap the Verification paragraph on dependence at 100 columns
- Pin a Bedrock item frame's comparison in the shared diff
- List BuiltinEditions among the formats crate's re-exports
- List Bedrock 1.21.0 with the Tricky Trials paintings
- Name the entity a Bedrock enchantment or frame refusal is about
- Move the state map check and the pack hash out of the pack loader
- Pin that the language server leaves an edition's circuit out
- Offer the Tier 0 parts after a guard's raw member
- Offer the I/O components after a guard's raw member

### Performance
- *(core)* parse unlexable raw values in linear time

## 2026.11.0 — 2026-11-01

### Breaking changes

- *(cli,lsp)* A source whose block-array lowering raises an error every target that reads its line
  raises, such as a `shed` roof bound to `@cobblestone`, now fails a `cairn check` with no
  `--target` with exit 1, as it fails `cairn compile`, instead of passing it silently; the language
  server marks it too. A check with no target also prints the lowering warnings that need no target.
  `spec/lint` "Error vs warning" states which findings a check with no target reports.

  Listed here rather than as a fix under `spec/compatibility` C.4: the spec said a `cairn check`
  with no `--target` runs no block-array lowering, so the build did what the spec said, and the spec
  changed.

- *(formats)* `bedrock_structure::ParityNote` is retyped from `{ id, message }` to
  `{ id, states, dropped }`, so a consumer learns which entry degraded and what it lost without
  parsing English, as it already does from `cairn info`'s `degraded_entries`. `states` is the
  entry's `key=value` pairs, comma-joined, spelled as core's `resolve::DegradedEntry::states`
  spells them, and `dropped` is the `DroppedIntent`; there is still one note per intent dropped.
  Code that printed `message` names the entry from `id` and `states` and words the loss with
  `bedrock_state::degradation_detail(&note.dropped)`. `ParityNote` is now `#[non_exhaustive]`, so
  outside the crate it can be read but neither built with a struct literal nor destructured
  without `..`.
- *(formats)* `bedrock_state::degradation_message` is removed: name the entry from `ParityNote`'s
  `id` and `states`, then append `degradation_detail`'s sentence.
- *(formats)* `bedrock_state::degradation_detail` no longer names the dropped value. Its sentence
  is worded per `key` (``Bedrock has no `shape` state; …``), and the value is the `DroppedIntent`'s
  to read.

- *(core)* An identifier carrying `*`, `|`, `?`, `<`, `>`, `"` or a control character is now
  refused on every host, as `.`, `:`, `/`, `\` and whitespace (a tab among them) already were. A
  `place id=` carrying one of the newly refused characters other than `"` passed `check` and built
  on Linux, and failed on Windows with a bare OS error when the artifact was written; it is now
  `E_INVALID_PLACE_ID`. `"` never passed `check`, since a source string literal cannot carry one;
  it reaches the rule through a lockfile. The rule is the one
  `PlaceId`, `PortId` and `SiteName` share, so it covers port ids and site names too: a lockfile
  recording one of them is reported as such, and `PortId::new` / `SiteName::new` refuse them. From
  source only a `place id=` can carry these characters, since a port and a site are named by
  identifier tokens. `*`, `|`, `?`, `<`, `>`, `"` and U+0000 to U+001F are what a Windows file name
  cannot carry; U+007F to U+009F are refused because they print as nothing or move the cursor. A
  control character, or whitespace other than a plain space, is quoted as its escape in the
  message.

  Listed here rather than as a fix under `spec/compatibility` C.4: the spec gained these characters,
  rather than the build being brought in line with what it already said.

- *(core)* A source with a member its own line keeps from being built now fails `cairn check`,
  `cairn compile`, `cairn lower` and `cairn info` with exit 1, where it passed with a
  `W_DEFERRED_MEMBER` warning, and the language server marks the line as an error. The finding is
  the new `E_INVALID_MEMBER`, `DiagnosticCode::InvalidMember` in `cairn-lang-core`. It covers a
  `side=` naming no wall, a `level` with no member under it and no `y=` it can read, `walls` with
  no positive `height=`, a `roof` whose `kind=` or shed `slope_to=` names nothing, a `window` with
  no `y=` or `size=`, with an `offset=`, `y=`, `size=`, `repeat=` or `step=` it cannot read, with
  `repeat=0` or with `repeat=` above 1 and no positive `step=`, or running past its wall, a `door`
  whose `at=` names no anchor, a `door` or `window` whose rows no written wall course holds, an
  eave `stair` with no `kind=`, with a `kind=`, `facing=`, `half=` or `shape=` outside its list or
  a `y=` it cannot read, or that sits above the struct as written or on one where no roof has an
  `overhang=` of at least 1, a `circuit` line that reserves no region, and an actuator patch that
  binds no door. An `overhang=` that is not a non-negative integer counts as none, the default its
  `W_IGNORED_ARGUMENT` puts in its place. `cairn synth` reads no block array and is unchanged.

  Listed here rather than as a fix under `spec/compatibility` C.4: `spec/lint` "Lowering" gave
  these lines `W_DEFERRED_MEMBER`, so the build did what the spec said, and the spec changed.

- *(core)* `and`, `or` and `not` are primitives of a built-in logic library,
  `logic_library::LogicPrimitive`, each with a name and a notation: prefix, or infix with a rank.
  `ast::Expr::And`, `Expr::Or` and `Expr::Not` are gone, replaced by
  `Expr::Infix { primitive, lhs, rhs }` and `Expr::Prefix { primitive, operand }`, so both shapes
  `cairn parse --format json` prints for an expression change:
  - `{"kind": "And", "value": [<lhs>, <rhs>]}` becomes
    `{"kind": "Infix", "value": {"primitive": "and", "lhs": <lhs>, "rhs": <rhs>}}`, and `Or` the
    same way.
  - `{"kind": "Not", "value": <operand>}` becomes
    `{"kind": "Prefix", "value": {"primitive": "not", "operand": <operand>}}`.

  Every `logic` line that parsed before groups the same way, and one that was refused is still
  refused at the same position.

- *(lsp)* `DocumentStore::change` is removed. It stored a `didChange` revision's text as the whole
  document, and the server no longer calls it. `DocumentStore::apply` replaces it: it applies each
  event of the notification's `contentChanges` and returns `Result<&str, store::ChangeRefused>`,
  with `ChangeRefused::DocumentNotOpen` where `change` returned `None`.

- *(core)* `intent::Member::mat_slot` is retyped from `Option<String>` to `Option<Label>`. The new
  `intent::Label` carries the slot name (`name`) and where its value was written (`span`), so a pass
  can report on a hoisted `mat_slot=` at its value. It still serialises as the bare name. Code that
  read the field as a string reads `.name`, and code that builds a `Member` with a struct literal
  wraps the name in a `Label`.
- *(core)* `MemberRole::unread_arguments` is retyped from `&'static [&'static str]` to
  `&'static [UnreadArgument]`. Each entry carries its `key` and why nothing on the role reads it, as
  the new `intent::Unread`: `Unreached`, a key the specification defines and no pass reads yet, or
  `Inapplicable`, a universal key on a role that puts down nothing it would be read for. The new
  `MemberRole::unread_argument` answers for one key.

- *(core)* A source with a `pressure_plate at=<side>.outside` at `y=0` on a struct with no roof
  written with an `overhang=` of at least 1 now fails `cairn check`, `cairn compile`, `cairn lower`
  and `cairn info` with `E_INVALID_MEMBER` and exit 1, where it passed and placed the plate under
  the wall column. The language server marks the line as an error. `cairn synth` reads no block
  array and is unchanged.

  Listed here rather than as a fix under `spec/compatibility` C.4: `spec/redstone` "Signal binding"
  refused such a plate only above `y = 0`, so the build did what the spec said, and the spec
  changed.

- *(redstone)* `EditionCell::base_delay_ticks()` is replaced by
  `EditionCell::port_delay_ticks(PortName)`, the ticks from one input port to the cell's output.
  Every cell but the Java comparator AND returns from each port what `base_delay_ticks` returned;
  that one returns 1 from `PortName::A` and 2 from `PortName::B`. Delay insertion charges a cell the
  largest of these over the ports its drivers feed.

- *(formats)* `RegistryPack`'s fields `manifest`, `data_versions`, `materials`, `blocks`,
  `aliases`, `bytes_hash` and `source` are private. Each is read through the method of the same
  name, which borrows it: `RegistryPack::manifest()`, `data_versions()`, `materials()`,
  `blocks()`, `aliases()`, `bytes_hash()` and `source()`. Nothing replaces writing to a field.

- *(core)* `lock::LockEdition` is gone: `LockTarget::edition` is `Edition`, which now derives
  `Deserialize`. The lockfile's YAML is unchanged.
- *(core)* `block_array` no longer exports the walkway router (`BlockedIndex`, `RoutePathError`,
  `WalkwayLayout`, `build_walkway_array`, `l_path`, `route_path`). Lowering is its only caller;
  the walkways it lays are still in `BlockArrayIr::walkways`.
- *(core)* `compute_axes` takes the module and the edition reports only. It never read the Intent IR
  or the resolution it was also given.
- *(formats)* `registry::PackEdition` is gone: `PackManifest::edition`,
  `RegistryError::EditionMismatch` and `UnsupportedTarget::edition` carry core's `Edition`.
- *(formats)* `builtin_java` / `builtin_bedrock` become `builtin_pack(edition)`, and
  `load_builtin_java` / `load_builtin_bedrock` become `load_builtin_pack(edition)`, under
  `registry` and at the crate root.
- *(formats)* `data_version::supported_list` is gone; `RegistryPack::supported_list` is the list
  the CLI prints.
- *(formats)* `bedrock_state::translate_states` takes the `BlockState` rather than its id and
  properties.
- *(lsp)* `LineIndex::line_end` is gone; `cairn_lang_core::lines::LineStarts::line_end` answers the
  same question.

- *(core)* A source with a `pressure_plate` whose own `at=`, `offset=` or `y=` puts it on no voxel
  now fails `cairn check`, `cairn compile`, `cairn lower` and `cairn info` with `E_INVALID_MEMBER`
  and exit 1, where it passed with a `W_DEFERRED_MEMBER` warning, and the language server marks
  the line as an error. `W_DEFERRED_MEMBER` no longer covers those lines. `cairn synth` reads no
  block array and is unchanged.

  Listed here rather than as a fix under `spec/compatibility` C.4: `spec/redstone` "Signal binding"
  said a plate outside the interior earns `W_DEFERRED_MEMBER`, so the build did what the spec said,
  and the spec changed.

- *(core)* A `place id=` or a `struct` named after a device Windows reserves passed `check` and
  was written under that name, which Microsoft's naming rules reserve whatever extension follows
  and which a Windows release applying them opens as the device. The names are `CON`, `PRN`,
  `AUX`, `NUL`, `COM0` to `COM9`, `LPT0` to `LPT9`, and `COM¹`, `COM²`, `COM³`, `LPT¹`, `LPT²` and
  `LPT³`, each in any letter case. They are now refused on every host: a place id as
  `E_INVALID_PLACE_ID`, and a struct name as the new `E_INVALID_STRUCT_NAME`. A site name or a
  port id may still spell one, since it is only ever part of a walkway's file name.
  - `PlaceId::new` refuses these names with the new variant `IdError::ReservedDeviceName`. An
    external exhaustive `match` on `IdError` no longer compiles; `IdError` is now
    `#[non_exhaustive]`, so the next variant costs no second break.
  - New variant `DiagnosticCode::InvalidStructName`.
  - A lockfile recording such a place id is reported as one recording an identifier this build
    refuses, and the target it records is still compared.
  - A `connect` endpoint naming such a `place` row is `W_DEFERRED_CONNECT`, whose note points at
    that row.

  Listed here rather than as a fix under `spec/compatibility` C.4: the spec gained these names,
  rather than the build being brought in line with what it already said.

### Added

- *(redstone)* read a whole Placement IR dump back ([#536](https://github.com/kage1020/Cairn/pull/536))
- *(cli)* print the documentation the binary was built with, and serve the site as Markdown ([#511](https://github.com/kage1020/Cairn/pull/511))
- *(core,tree-sitter)* read a truth table written one row per line ([#506](https://github.com/kage1020/Cairn/pull/506))

- *(cli)* `cairn docs` prints a page of the documentation site as Markdown from a copy compiled into
  the binary, so the specification a person or an agent reads is the one the installed compiler
  implements, offline. `cairn docs` lists the pages, `cairn docs spec/syntax` prints one, `--toc`
  lists its headings, and a part of a page is named the way the spec is cited
  (`cairn docs spec/lint "Error vs warning"`) or by the `#fragment` of a link to it. A link or URL
  of the site works as written, the `index.md` form `llms.txt` links included, and Japanese pages
  sit under `ja/`.
- *(website)* The site serves every Markdown page as Markdown at its URL followed by `index.md`,
  indexes the English ones for language models in `/llms.txt`, and puts them all in
  `/llms-full.txt`. The same pages are the new `cairn-lang-docs` crate, which embeds them for
  `cairn docs`, and CI checks after each build of the site that the two serve the same pages.

- *(redstone)* A whole `cairn synth --stage <s>` dump from `placement` on reads back:
  `serde_json::from_str::<ScopedPlacementIr>(&dump)` returns the Placement IR the dump was written
  from, equal to it except that every span is empty. Only the cells had a reader before, so a tool
  reached into each scope's `cells` array itself and could not read the outputs, the region, the
  inputs or the signal definitions back. `PlacedOutputNode`, `PlacementIr`,
  `CircuitRegionReservation`, `NetlistInput`, `ScopeKind` and `Scoped<T>` / `ScopedEntry<T>` now
  have a `Deserialize`.

  An output is read as a cell is: its `stage` tag picks its phase and a payload key the tag
  disagrees with is refused. Its buffers stand on the `out` segment, so one on a driver port is
  refused too:

  ```text
  an output tagged `stage: "route"` has been through the route stage and must carry `wire_length`
  `buffer_coords[1]` stands on `a`, a cell's driver port, and an output's buffers stand on the `out` segment
  ```

  A key the dump leaves out because it is empty (`region`, `inputs`, `outputs`, `cells`,
  `signal_defs`) reads back empty. These are refused as deserialisation errors: an unknown key at
  any depth, an unknown scope kind, a key a node gives twice, a signal that `signal_defs` names
  twice, and a dotted name with no segment, an empty segment (`"sig."` as a `signal_defs` key,
  `["sig", ""]` as a name) or a segment holding a `.` (`["sig.a"]`). The reader checks each node,
  not the IR as a whole: a `NetRef` out of range, nodes at another stage than the pass expects or
  two cells on one `coord` read back, and `compile_routing`, `compile_delay` and
  `compile_crossing` panic on them, as their `# Panics` sections now say. Reading back is for
  self-describing formats such as JSON.

- *(core)* `circuit_lines` reads each `circuit` line at the top level of a `struct` or `def`, or
  under a `level` in one, into the `CircuitRegion` it reserves or a `RejectedCircuitRegion` whose
  `CircuitRegionDefect` says why it reserves nothing; the defect's `Display` is that reason as a
  clause. `circuit_regions` returns the same reservations as before, out of the same walk.

- *(core)* `suggest::did_you_mean`, the one phrasing every "did you mean" note, message and error
  uses.
- *(core)* `BlockState::properties_text`, the `key=value,...` spelling of a state's properties.
- *(core)* `lines::LineStarts::line_of`, the 0-based line an offset is on.
- *(core)* `ast::ItemKind::ALL`, every top-level item kind.
- *(formats)* `RegistryPack::targetable`, the rows `--target` may name, and
  `RegistryPack::version_order`, the order `@requires` floors are placed in.
- *(redstone)* `Scoped<T>` / `ScopedEntry<T>`, of which the four `Scoped*` IR lists are now
  aliases, with the same fields and JSON.

- *(core,tree-sitter)* An `assert truth(...)` table may give each row a line of its own. Only a
  table on its `assert` line parsed before: core refused a line break inside the braces with
  `expected a truth-table input pattern, got end of line`, and the tree-sitter grammar gave an
  ERROR node. A line break may now come before or after any row, after a row's `;`, and before the
  `}`, and the lines inside the braces carry no indentation, so the rows and the `}` may sit at any
  depth with blank and comment lines among them. The table reads exactly as it would on one line:

  ```
  assert truth(sig.a, sig.b -> sig.out) {
    00 -> 0
    01 -> 1
  }
  ```

  A row is still one line, and the `{` stays on the `assert` line. A table whose `}` is missing is
  refused at whatever follows its last row, or at the end of that row's line when the file ends
  there, with ``expected a truth-table row or the `}` that closes the table``. An output that is not
  an integer, such as the `}` of `{ 0 -> }` or an output moved to the line below its arrow, is now
  ``truth-table output must be `0`, `1`, or `-`, got …`` where it was `expected integer literal`.

### Changed

- *(formats)* [**breaking**] make RegistryPack read-only behind accessors ([#530](https://github.com/kage1020/Cairn/pull/530))
- [**breaking**] restructure crates, tests and comments, and move file checks to cargo xtask lint ([#490](https://github.com/kage1020/Cairn/pull/490))

- *(formats)* A loaded `RegistryPack` can no longer be changed, so a caller cannot reorder
  `data_versions` or replace its `latest` after the loader validated them.

- *(redstone)* `E_LOGIC_UNSUPPORTED_PRIMITIVE` says the combinational lowering has no gate for the
  primitive, and its Fix line asks only for the expression to be rewritten with `and`, `or` and
  `not`, without pointing at a later release.
- *(cli)* `-h` prints one line for each subcommand and flag, and `cairn --help` lists the
  subcommands by that line. `cairn <subcommand> --help` prints the whole text as before, exit codes
  included.

- *(spec)* Where the specification and the compiler disagreed and the compiler was right, the
  specification now says what the compiler does, and each such change gives its reason:
  - `@requires` needs whitespace after an edition, so `javaversion>=1.21` is `E_INVALID_REQUIRES`.
  - The lockfile is `<source>.lock` beside its source (`village.crn.lock`) unless `--lock` names
    another path, and lock schema version 1 includes the `placements` and `walkways` keys.
  - A rectangular hip roof's apex fills the top layer's inset rectangle, two rows deep on an even
    short span, where one row would leave a hole along the ridge.
  - An actuator key on a member that does not read it, misspelt or not, is `E_UNKNOWN_ARGUMENT`,
    which `cairn check` reports, rather than a finding only `cairn synth` reaches.
  - `E_THEME_SELECTOR_UNMATCHED` weighs a selector row against the scopes its theme is bound to,
    and a theme no scope binds is not checked.
  - The redstone layers are four: the Edition Netlist IR sits between the Netlist IR and the
    Placement IR.
  - `E_INVALID_PLACE_ORIGIN` covers a `place` with no single label origin; `E_MISSING_PATH_MATERIAL`
    covers `path=gravel`; `W_DUPLICATE_WALKWAY` holds in either order; `W_WALKWAY_BLOCKED` covers a
    walkway past the router's search area; and the did-you-mean note covers every closed
    vocabulary.
  - Cairn versions are `YYYY.M.PATCH` and compare as numbers; `at=center` on an even wall is
    `floor(len / 2)`; a `level`'s offset counts toward `Dims.y`; `cairn info`'s `buildable targets`
    row pins each version and can raise `E_UNKNOWN_ID`; each edition's version table holds its
    release lines; and a state the translator cannot read may come from a state literal.
  - `cairn synth`, its JSON and every code of the redstone pipeline are Internal tier.
  - A size literal's two extents are non-zero.
  - An empty `buildable` has a fifth cause, `states_unmapped`, a palette entry the edition's writer
    cannot carry.
- *(spec)* Where the compiler does not carry out a rule yet, the rule stays and a note says what
  happens today, such as `E_PARSE` for an `edit` statement or `E_UNKNOWN_KEYWORD` for an entity.

### Fixed

- *(core)* report `waterlogged=` on a `stair` as an unreached key ([#629](https://github.com/kage1020/Cairn/pull/629))
- *(core)* [**breaking**] refuse a member its own line keeps from being built with E_INVALID_MEMBER ([#627](https://github.com/kage1020/Cairn/pull/627))
- *(core)* [**breaking**] refuse an outside pressure plate on the floor row with no roof overhang ([#620](https://github.com/kage1020/Cairn/pull/620))
- *(core,redstone)* [**breaking**] face an even-span hip apex away from its ridge, and read logic primitives from a built-in library ([#552](https://github.com/kage1020/Cairn/pull/552))
- *(core,cli)* hold cairn info's buildable targets to what compile builds, and say how to fix more codes ([#547](https://github.com/kage1020/Cairn/pull/547))
- *(redstone)* hold the Java AND's inverted side to the limit rather than the cell's budget ([#546](https://github.com/kage1020/Cairn/pull/546))
- *(redstone)* [**breaking**] count a cell's delay per input port, 2 ticks on the Java AND's inverted side ([#544](https://github.com/kage1020/Cairn/pull/544))
- *(core)* [**breaking**] refuse a pressure_plate its own line cannot place as E_UNPLACEABLE_PLATE ([#541](https://github.com/kage1020/Cairn/pull/541))
- *(core)* report each value of a key repeated in one theme selector row ([#535](https://github.com/kage1020/Cairn/pull/535))
- *(formats)* write a Bedrock palette past 65,536 distinct blocks instead of panicking ([#533](https://github.com/kage1020/Cairn/pull/533))
- *(core,cli,lsp)* [**breaking**] report target-independent lowering findings in a check with no target ([#509](https://github.com/kage1020/Cairn/pull/509))
- *(cli)* ask --out whether it folds case, not the platform ([#508](https://github.com/kage1020/Cairn/pull/508))
- *(core)* say what each role builds under W_NO_THEME_BOUND instead of "lower to air" ([#507](https://github.com/kage1020/Cairn/pull/507))
- *(core)* keep an unplaceable floor from emptying the offered target list ([#505](https://github.com/kage1020/Cairn/pull/505))
- *(core)* [**breaking**] refuse a Windows device name as a place id or struct name ([#503](https://github.com/kage1020/Cairn/pull/503))
- *(core)* report a circuit line under a level as E_MISPLACED_MEMBER ([#501](https://github.com/kage1020/Cairn/pull/501))
- *(core)* give a skipped sym=true mirror a note that applies, and pin which mirrors are skipped ([#500](https://github.com/kage1020/Cairn/pull/500))
- *(formats,cli)* [**breaking**] name the degraded entry once in W_INTENT_DEGRADED, and carry it as fields on ParityNote ([#499](https://github.com/kage1020/Cairn/pull/499))
- *(core)* report W_NO_THEME_BOUND only on a scope that reads a mat_slot= ([#480](https://github.com/kage1020/Cairn/pull/480))
- *(core,redstone)* point three logic findings at the right line and refuse a repeated truth input ([#479](https://github.com/kage1020/Cairn/pull/479))
- *(core)* [**breaking**] report mat_slot= on a role that reads no material as ignored, and stop resolving it ([#478](https://github.com/kage1020/Cairn/pull/478))
- *(core)* find a partial truth table's sample by prefix, not by a step-capped walk ([#477](https://github.com/kage1020/Cairn/pull/477))
- *(core,redstone)* refuse a second circuit line in a scope as E_DUPLICATE_CIRCUIT ([#476](https://github.com/kage1020/Cairn/pull/476))
- *(core)* refuse a scope whose palette overflows instead of panicking ([#475](https://github.com/kage1020/Cairn/pull/475))
- *(core,redstone)* refuse a one-column pad region by width and anchor a rejected circuit line ([#474](https://github.com/kage1020/Cairn/pull/474))
- *(core)* refuse a connect port nested under a level as level-scoped, not as undeclared ([#473](https://github.com/kage1020/Cairn/pull/473))
- *(cli)* cap a target below the floor before checking its block ids ([#472](https://github.com/kage1020/Cairn/pull/472))
- *(formats)* name each degraded Bedrock entry by its Java state, and merge translated duplicates ([#471](https://github.com/kage1020/Cairn/pull/471))
- *(formats)* accept either spelling of a version as --target ([#470](https://github.com/kage1020/Cairn/pull/470))
- *(core)* say what a member builds in place of an abstract token no pack lowers ([#469](https://github.com/kage1020/Cairn/pull/469))
- *(redstone)* count a buffer repeater's 15 blocks of dust without the sink ([#468](https://github.com/kage1020/Cairn/pull/468))
- *(core)* report a repeated place id once, as E_DUPLICATE_PLACE_ID ([#467](https://github.com/kage1020/Cairn/pull/467))
- *(cli)* report an edition named twice in `cairn info --editions` once ([#466](https://github.com/kage1020/Cairn/pull/466))
- *(core)* report a sym=true window whose mirror coincides with it ([#465](https://github.com/kage1020/Cairn/pull/465))
- *(cli)* refuse a missing `cairn synth --edition` before the source is read ([#464](https://github.com/kage1020/Cairn/pull/464))
- *(core)* count a refused place row's def as referenced ([#463](https://github.com/kage1020/Cairn/pull/463))
- *(lsp)* [**breaking**] report an unreadable frame as itself, and apply a ranged didChange as an edit ([#461](https://github.com/kage1020/Cairn/pull/461))
- *(core)* close four site-lowering gaps left by the unreadable-value review ([#462](https://github.com/kage1020/Cairn/pull/462))
- *(core)* skip a "did you mean" candidate the cap rules out by length ([#460](https://github.com/kage1020/Cairn/pull/460))
- *(tree-sitter)* end a truth output at its digits, and refuse an indent past 16 bits of levels ([#459](https://github.com/kage1020/Cairn/pull/459))
- *(core,tree-sitter)* point six parser refusals at the text that is wrong ([#457](https://github.com/kage1020/Cairn/pull/457))
- *(core)* [**breaking**] name what buries a walkway port and what stretched the router's search box ([#455](https://github.com/kage1020/Cairn/pull/455))
- *(core,cli)* [**breaking**] refuse Windows-reserved and control characters in an identifier ([#456](https://github.com/kage1020/Cairn/pull/456))
- *(redstone)* say a coord was refused a buffer repeater for touching its own net ([#454](https://github.com/kage1020/Cairn/pull/454))

- *(core)* With no registry pack, `W_ABSTRACT_TOKEN_DEFERRED` told every member whose slot binds an
  abstract token that "the cell falls back to air". It now says what the member does instead: a
  `floor` falls back to air; a `walls` is not built and takes up no rows; a `window` is not cut, so
  its wall stays and a port on it is refused; a `roof`, an eave `stair` or a `pressure_plate` is
  built from its default block.
- *(core)* A `roof kind=shed` with no usable `slope_to=` draws nothing, yet still resolved its
  `mat_slot=`. An unresolved binding drew a `W_DEFERRED_MEMBER` saying it falls back to
  `minecraft:spruce_stairs`, and with a pack a bad one raised an error such as
  `E_UNKNOWN_ABSTRACT_TOKEN` or `E_INCOMPATIBLE_MATERIAL`. It now resolves its material only once
  it will draw, as a `window` and an eave `stair` already did, so the `W_DEFERRED_MEMBER` saying
  why it is not drawn is the one finding lowering gives it.

- *(cli)* `cairn compile --target` below a declared `@requires` floor was reported as `E_UNKNOWN_ID`
  instead of `E_VERSION_CAP` when the target also lacked one of the file's blocks, which is the usual
  reason to declare the floor. The author was told to replace the block and never that the target was
  below the floor. The same `E_UNKNOWN_ID` stood in for `E_REQUIRES_UNORDERABLE` when a floor named a
  version the edition's table cannot place, which refuses every target. A target the floors refuse
  now lowers with no version pinned, so no id is checked at all until the target clears every floor,
  a typo no version declares included, and the build is refused with `E_VERSION_CAP` or
  `E_REQUIRES_UNORDERABLE`. Findings that need no version, such as `E_INVALID_REQUIRES` and
  `E_UNKNOWN_ABSTRACT_TOKEN`, are still reported ahead of the refusal.

- *(redstone)* Delay insertion counted the sink at the end of a segment as a block of dust, so a
  segment from a fresh source carried one block less than a source at strength 15 does. A 16-step
  route, whose 15 blocks of dust reach the sink at strength 1, got a repeater it does not need,
  and a straight run took one every 15 steps. A sink, or a repeater, now reads the dust before it
  and may be reached over all 15 blocks; a cell that passes on the strength it reads is still held
  to its budget through a port whose strength it passes on. A 16-step segment takes no repeater, a
  32-step one takes one rather than two, and on a straight run the repeater stands in place of every
  16th block. This changes the repeaters `--experimental-logic-synth` places and the delay it
  reports. The `E_ATTENUATION_LIMIT` refusals now count lengths, and the cap of 256, in steps rather
  than blocks, and the fix line for a stretch with nowhere for a repeater asks for a straight coord
  in every 16 blocks rather than every 15.

- *(cli,lsp)* A `cairn check` with no `--target`, and the language server, run block-array lowering
  with no target and report every finding each target that reads its line raises, weighed as if
  every block id some shipped version declares were declared, with the code, span and text a pinned
  check gives it: a sloped roof bound to a canonical block outside the stair family
  (`E_INCOMPATIBLE_MATERIAL`), a value lowering cannot read (`W_IGNORED_ARGUMENT`), a member it
  cannot lower (`W_DEFERRED_MEMBER`), a blocked walkway (`W_WALKWAY_BLOCKED`), and the rest.
  `--edition` alone reports what that edition's theme variants raise. With neither flag, a finding
  on a line only one edition's variant reads is reported as that edition's, and any other when both
  editions raise it at the same place. What only a target's registry pack can say is left to
  `cairn check --edition E --target V`: `E_UNKNOWN_ID`, `E_UNKNOWN_ABSTRACT_TOKEN`, and any verdict
  on the block an abstract token, an id no shipped version declares, or the pack's default pressure
  plate stands for, which a walkway note calls "a block". So is `E_PARTIAL_BUILD`, which counts what
  a build at a target loses. The shared logic is `block_array::findings_without_target` in
  `cairn-lang-core`.
- *(lsp)* Diagnostics are computed on a second thread, which skips a revision of a document that a
  newer one has replaced, so a completion request is answered without waiting for them.
- *(core)* An unreadable `place gap=` asks for a non-negative integer, as
  `spec/components-editing-sites` "Origin selectors" now says: `gap=` counts the cells between the
  two bodies, and a negative value is `E_PARSE`. An unreadable `gap=` on a row refused for its
  origin is noted as not placed either way, as on any other refused row, since no gap of zero or
  more brings the row back in range.

- *(core)* A `circuit` line under a `level` in a `struct` or `def`, directly or through `level`s
  nested in it, reserves nothing, since place-and-route reads a reservation only from a line among
  the scope's own members, yet `cairn check` and the language server said nothing about it. Beside
  a line at the scope's top level it was dropped without a word, and in a scope with logic and no
  line of its own, `cairn synth` refused the scope at the placement stage. `check` now refuses the
  line as `E_MISPLACED_MEMBER`, saying it reserves nothing and belongs among the scope's own
  members, so a source that built before now exits 1 from `cairn check`, `cairn compile` and
  `cairn synth`. A note points at the line the scope keeps, its own or, when it has none, the first
  line under a `level`, which is the one asked to move out. `E_DUPLICATE_CIRCUIT` still counts only
  the body's own members, so the line is not reported twice.

- *(core)* A `connect` naming a door or window declared under a `level` was refused as a port the
  def does not declare, with a note to add the `id=` the member already had. A port is still looked
  up among the def body's own members only, but this `E_UNRESOLVED_PORT` now says the member is
  declared under a `level` (the one it sits directly under, by its `id=` when it has one) and that
  a member there cannot be a port yet. Its note points at the member and says to use a door or
  window declared in the def's body as the endpoint.

- *(core)* A `place` row refused with `E_INVALID_PLACE_ID` drew a second error on every later row
  whose `east_of=` / `north_of=` named it: `E_UNRESOLVED_PLACE_REF`, with a note telling the author
  to declare the target above that line, which it already was. That row is now `W_DEFERRED_PLACE`,
  a warning whose note points at the refused row, where the repair is, and a `connect` naming it
  still gets `W_DEFERRED_CONNECT`. A reference above the refused row names no prior place and is
  still `E_UNRESOLVED_PLACE_REF`.

- *(cli)* A `W_INTENT_DEGRADED` line named its palette entry's id twice, bare after the
  structure's scope and again inside the sentence. It now names the entry once, as `id[states]`,
  the spelling `cairn info`'s note uses, then says what Bedrock lacks for the dropped `key` without
  repeating the value the entry's states already show. `cairn info`'s degraded notes drop the
  repeated value the same way. The diagnostic code is unchanged:

  ```text
  warning[W_INTENT_DEGRADED]: struct::roof_hip: minecraft:spruce_stairs[facing=north,half=bottom,shape=outer_left]: Bedrock has no `shape` state; its stairs render straight, so corners show visual gaps
  ```

- *(core)* A key a `theme` selector coins was refused as `E_UNKNOWN_ARGUMENT` whenever it was near a
  key the role already has, up to the "did you mean" cap, though `spec/lint` refuses only a word
  one edit away. A coined key two or more edits from every real one is now its own key, as the
  spec says; one edit away is still refused.
- *(cli)* `cairn info` listed an edition's versions as buildable when the edition's writer could
  not carry a palette entry's states, though `cairn compile` refuses every one of them. The
  `buildable targets` row now refuses them too, prints a `note:` naming each entry, and under
  `--format json` names the entries in `reason.states_unmapped`.
- *(core)* `E_UNRESOLVED_SLOT` now lists the slots the theme declares, or says it declares none, as
  `spec/lint` asks of every diagnostic. Where an unpinned build also takes a sibling theme
  variant's slots, it lists and suggests those as well, and it offers to correct the slot name only
  when there is a slot to correct it to.
- *(core)* `E_DUPLICATE_ARG`, `E_DUPLICATE_SIZE`, `E_DUPLICATE_ID`, `E_DUPLICATE_SLOT`,
  `E_TYPE_MISMATCH_SIZE` and `E_TYPE_MISMATCH_LABEL` gain a note saying how to fix them.
  `E_TYPE_MISMATCH_LABEL`'s note fits its key: under `mat_slot=` it says how to bind a block to a
  slot, and under `use=` and `theme=` it asks for a `def` or `theme` the file declares.
- *(core)* An actuator key on a member that does not read it, such as `walls opened_by=sig.power`,
  is `E_UNKNOWN_ARGUMENT` with a note naming the component the key belongs to.
- *(cli)* `cairn --help` said the compiler turns `.crn` into NBT "and back", and `--out` and
  `cairn lower` named only Java's `.nbt`. They now say it writes structure files, `.nbt` for Java
  and `.mcstructure` for Bedrock. `--edition`'s values no longer say what each one emits, since
  `check` and `synth` take the same flag and write no file.

- *(core)* The "did you mean" search computed the full Damerau-Levenshtein distance between an
  unknown id and every candidate, though no candidate more than three characters longer or shorter
  can pass the cap. One unknown `@token` of 20,000 characters cost `compile --target` about 2 s and
  `info` about 20 s in a release build, for an answer that was always "no suggestion". A candidate
  outside the cap's length band is now skipped before its distance is computed, which changes no
  suggestion.

- *(core,redstone)* Of two `circuit` lines in the same `struct` or `def` body, place-and-route read
  one and dropped the other without a word, and its Fix lines suggested writing more than one.
  `check` now refuses each line after the first as `E_DUPLICATE_CIRCUIT`, with a note on the first
  line and a note on the repair. It counts the body's own members, so a `circuit` line under a
  `level` is not counted. Those Fix lines now suggest splitting the logic across several scopes,
  each with its own `circuit` line.

- *(core)* Two `place` rows of one `site` body sharing an `id=` were reported twice, as
  `E_DUPLICATE_PLACE_ID` and as `E_DUPLICATE_ID`, so an editor showed two squiggles on one line
  and a consumer counting errors counted two. `E_DUPLICATE_PLACE_ID`, the code that names the site
  and that the first-row-wins rule is documented for, now reports the pair alone, so the finding
  spans the second row and its note the first, where `E_DUPLICATE_ID` spanned their `id=`. That
  includes two rows sharing an id refused as `E_INVALID_PLACE_ID`, which the resolver did not
  compare: the second row now gets `E_DUPLICATE_PLACE_ID` in place of `E_DUPLICATE_ID`.
  `E_DUPLICATE_ID` still reports a `place` row sharing its `id=` with any other row of the body,
  such as a `connect`, and two `place` rows indented under one row.

- *(core)* A hip roof whose short span is even capped its two-row apex with stairs that all took the
  low slope's facing, which left a 0.5 × 0.5 undercut along one outer face for the band's whole
  length. Each row now faces away from the ridge, as an even-span gable's apex pair does:
  `north` and `south` across an x-ridge, `west` and `east` across a z-ridge. An odd span's apex is
  unchanged.
- *(core)* What follows a complete operand of a `logic` expression, where an infix primitive, `)`
  or the end of the line belongs, is still `E_PARSE` at the same position, and the message now
  names the infix primitives that could stand there and, where it can, why the text cannot:

  ```text
  s.crn:2:23: error[E_PARSE]: expected `and`, `or`, or end of line, got identifier `xor`: the built-in logic library has no primitive `xor`
  ```

- *(cli)* `cairn info --editions java,java` reported Java twice: a second entry in
  `edition portability` and `buildable targets`, in text and in the JSON document, and every
  per-edition note on stderr printed a second time, since the per-edition dry-run ran once per
  name. That run now walks the deduplicated list the `@intended_targets` findings are weighed in,
  so a repeated edition is reported once.

- *(core)* When a floor named a version the edition's table cannot place, the note under
  `E_INTENDED_TARGET_CAP` and `W_INTENDED_TARGET_CAP` that lists the valid targets said no target
  satisfies the floors, though the floors the table can place left some. A floor it cannot place
  is its own `E_REQUIRES_UNORDERABLE`, repaired on its own line, so it now takes no version off
  that list: the note names the targets the other floors allow, such as
  `valid bedrock targets: 1.21.60`.

- *(core)* A member dropped for a fault in its own line was only warned about, so a structure built
  at exit 0 without the window, door, roof or stair its author wrote, which `spec/lint` "Error vs
  warning" forbids for a dropped member. Such a member is now `E_INVALID_MEMBER`, as a pressure
  plate its line puts nowhere is. Its line is judged against the struct as written, every member at
  the size its line asks for whether or not it builds, so a roof that draws nothing still counts for
  the rows it rises and the overhang it adds. `W_DEFERRED_MEMBER` keeps three cases: a member
  another member keeps out, such as a `door` or `window` in a course whose `walls` paint nothing or
  beside walls under a `level` that is not placed, or an eave `stair` beside a `roof` that draws
  nothing, with a note saying which member has the repair; a line the pass does not lower yet, such
  as a `floor` or `roof` under a raised `level`; and part of a built member, such as an overlapping
  `sym=true` mirror. A line wrong in itself is the error even when such a member is missing too or
  its line is one the pass does not lower yet, so a `roof` under a raised `level` is refused for its
  `kind=` before it is deferred, and a `window` series for running past its wall before its
  `sym=true` mirror is. A `walls` refused for its `height=`, a `level` for its `y=`, a `stair` with
  no `kind=` and a `window` refused for its own arguments now say what to write, a `door` or
  `window` outside every course names the courses the walls are written to, and a `level` with
  members under it and no `y=`, or a `level` inside another, is reported once, as
  `E_UNSUPPORTED_NESTING`.

- *(redstone)* Delay insertion held the wire into the Java comparator AND's side, port `b`, to what
  the cell can spare of the limit, since its wire out needs the rest, and counted the dust spent on
  it toward that wire out, though the operand there ends at the inverter, which restores strength.
  `spec/redstone` "Place-and-route" now says only the comparator's rear runs on through the cell:
  the side's wire may carry all 15 blocks of dust, as the wire into any sink that restores strength
  may, and the wire out starts from what the rear has spent. A Java AND fed over a long or winding
  wire on its side takes fewer buffer repeaters and is refused with `E_ATTENUATION_LIMIT` less
  often, so `cairn synth --stage delay` can report a lower `local_delay_ticks` for that cell and the
  ones it feeds, and `--stage crossing` fewer `buffer_coords`, or ones further along the wire. An
  `E_ATTENUATION_LIMIT` refusal of a wire held to a cell's budget now names the port it feeds, such
  as port `a`, and no longer says a cell passes on the strength of an operand it restores.
- *(redstone)* `EditionCell::port_regenerates(PortName)` says whether a cell restores the strength
  of a signal entering by one port: every port of a cell that `regenerates()`, and port `b` of the
  Java comparator AND.

- *(core,cli)* A lockfile recording an identifier this build refuses, such as one an earlier Cairn
  wrote before the identifier rule tightened, was reported as one that "could not be read", and the
  target it recorded was not compared, so a target change went without
  `W_PREVIOUSLY_VERIFIED_TARGET` or `W_SEMANTIC_SENSITIVITY`. When the document is valid in every
  other respect, `compile` now says it records an identifier this build refuses, and still compares
  the target; one broken in any other way is still reported as unreadable, with that cause.
  `Lockfile::refused_identifier` makes the same reading.

- *(redstone)* An unbound signal used by a scope's own `assert` and by one nested under a `level`
  further down was reported at the nested one. It is now reported at the first in the file.

- *(redstone)* `E_LOGIC_NESTING_TOO_DEEP` claimed "about 128 chained bindings" whatever the chain,
  and stood on the binding the lowering was deepest in, the furthest from where the misordering
  starts. It now counts the bindings the lowering was inside, stands on the outermost, notes the
  next three, and counts any past those. Two chains that start from one binding still get a finding
  each.

- *(core)* An `assert truth(...)` listing one signal twice was asked for rows that give the two
  positions different values, which no circuit sees, and
  `assert truth(sig.a, sig.a -> sig.o) { -0 -> 0; -1 -> 1 }`, whose meaning depends on which of the
  two columns is read as `sig.a`, passed `check` with no finding. Such a table is now refused as
  `E_TRUTH_TABLE_DUPLICATE_INPUT`, once per repeated signal, with no other truth-table finding
  beside it.

- *(lsp)* A `didChange` event carrying a `range` was stored as the whole document, so `# note\n`
  inserted at `0:0` replaced the file and the server diagnosed and completed text nobody had. The
  server advertises full sync and a conforming client sends no range, but one that does now has
  each event applied in order, ranged or not (`DocumentStore::apply`). A range on a line the
  document does not have, or a range whose end resolves before its start, drops the revision with
  a line on stderr and keeps the last text. A column past its line's end resolves to the line end
  before the two ends are compared.

- *(lsp)* An unreadable frame was logged as "client closed stdin without `shutdown`" before the
  frame's own error, so the first line said the opposite of what happened. The session now says the
  client closed stdin only once the reader has returned without an error. When the reader or the
  writer failed before `shutdown`, that failure is the one line, and it ends "the session ended
  without `shutdown`".

- *(core)* A `mat_slot=` on a `door`, `level`, `circuit`, `place` or `connect` changes nothing in
  the build, since none of them reads a material from a slot, yet a slot name the bound theme lacked
  refused the build with `E_UNRESOLVED_SLOT` (on a `place` or a `connect` it went unreported). The
  key is now `W_IGNORED_ARGUMENT` on its value, as any other key no pass reads is, and is not looked
  up in the theme, so a misspelt name is not caught there either; removing it leaves the build as
  it was. The note says why nothing reads it: on a `door` the key waits on the door block, which is
  not placed yet; on the other four it has nothing to be read for, so the note asks for its removal.
  Nor does such a `mat_slot=` count as reading a slot: a module whose `struct` and `def` members
  read no other is not refused with `E_THEME_VARIANT_MISSING` when the pinned `--edition` can bind
  none of its theme's variants. A `place` naming such a theme is still refused, whatever its `def`
  reads, since its own `theme=` binds the theme.
- *(lsp)* Completion no longer offers the theme's slot names after `mat_slot=` on those five
  keywords.

- *(formats)* A Bedrock build printed identical `W_INTENT_DEGRADED` lines, and its `.mcstructure`
  palette held one block several times. `roof-hip`'s four degraded stairs are four states of one
  id, and the warning named the id alone, so it printed two pairs of identical lines: the two
  stairs of a pair differ only in `facing`, which the warning left out. Each warning now names the
  Java state it came from, as `cairn info`'s note does:
  `minecraft:spruce_stairs[facing=north,half=bottom,shape=outer_left]`. And once `shape` is
  dropped, several Java states translate to one Bedrock state: those entries now share the first
  one's `block_palette` slot, with `block_indices` written through the merge and air kept at `0`,
  so the written palette is a set like the one it is built from. The Java palette and `info`'s
  per-entry counts are unchanged.

- *(formats)* `prepare_mcstructure` and `build_mcstructure_tag` panicked on a hand-built
  `BlockArray` whose palette translates to more than 65,536 distinct Bedrock blocks. They now write
  it, as the Java writer writes a long palette. Translating the palette also no longer compares
  each entry with every block before it, so preparing a palette that large takes a moment rather
  than minutes. The CLI never builds such a palette.

- *(core)* `W_NO_THEME_BOUND`, "every `mat_slot=` will lower to air", was reported on every scope
  with no theme bound, including an empty struct and one whose only member is a `roof kind=flat`
  built from its default block, neither of which reads a `mat_slot=`. It is now reported only on a
  scope with a member that reads a `mat_slot=`, one under a `level` included. A `mat_slot=` on a
  keyword that reads none (`door`, `level`, `circuit`, `place` or `connect`) does not count, and is
  reported as `W_IGNORED_ARGUMENT` instead. Nor does a member a `level` drops, such as a `floor`
  above `y=0`, which paints nothing whatever the theme.

- *(core)* `W_NO_THEME_BOUND` said "every `mat_slot=` will lower to air", which is true of a `floor`
  only. It now reads "has no theme bound, so no `mat_slot=` in it resolves to a block", and a new
  first note says what each role does instead: a `floor` is left air; no `walls` is built or takes
  up rows, so no `door` or `window` is cut; a `roof` is built from its default block, and so is an
  eave `stair` or `pressure_plate` that still fits the shorter structure. The code and severity are
  unchanged.
- *(spec)* `spec/lint` said the same in `W_NO_THEME_BOUND`'s catalog row and in the two passages
  that explain why `E_UNKNOWN_SLOT_TARGET` is an error, and `spec/compilation` said a themeless
  struct's walls lower to air. The catalog row now stops at what resolves, the passages say what
  each role does without its material, an eave `stair` or `pressure_plate` higher than the shorter
  structure reaches is refused, and `E_UNKNOWN_SLOT_TARGET` is an error because the slot's value is
  wrong in the source.

- *(redstone)* An identity wire in a region one column wide (`size=1xN`) passed `--stage placement`
  at exit 0, with a Placement IR whose output pad stood on `(0,0,0)`, the same voxel as its first
  input pad. Placement now refuses it with an `E_ROUTE_CONGESTION` that asks for a second column.
  Its `Fix:` line asks for that alone, where the refusal `--stage route` gave before went on to the
  depth rule and to splitting into multiple `circuit` blocks.

- *(core,redstone)* A scope whose `circuit` line reserved nothing got an `E_NO_CIRCUIT_REGION` on
  its first `logic` line (or its first actuator binding, with no `logic` line) that listed every
  possible cause. It now stands on that `circuit` line, names the one cause, and gives a fix for
  it; with several such lines, the first. For a library caller of `compile_placement` that skips
  `check`, a `circuit` line under a `level`, which reserves nothing, is named as such on the line.
  A scope with no `circuit` line keeps the old anchor, and its message now asks only for the line.

- *(cli)* `cairn compile` took two file names that differ only in letter case for one file on macOS
  and Windows and for two everywhere else, whatever `--out` itself did. In a case-insensitive
  directory under Linux (casefold ext4, exFAT, CIFS), a `--lock out/HOME1.NBT` beside an artifact
  `out/home1.nbt` passed the lock collision guard, and the build staged both into one file, then
  failed, losing the artifact. In a case-sensitive directory under macOS or Windows the same lock
  was refused, although there it is a file of its own. `cairn compile` now asks `--out` itself: it
  writes a uniquely named scratch file there, reads it back under its upper-case spelling, and
  removes it. Both the lock guard and the guard against two artifacts sharing one file use that
  answer. Where the probe fails, the two spellings are taken for one file. On Linux and macOS the
  lock guard also tells the lock's directory and `--out` apart by device and inode, so a
  `--lock OUT/home1.nbt` beside `--out out` is refused too when `OUT` is the same directory spelled
  another way.

- *(core)* An `at=<side>.outside` pressure plate at `y=0` on a struct whose roofs draw no overhang
  was placed in the floor cell under the wall column, where the wall above buried it and its signal
  could never fire, and nothing was reported. On a struct with no roof written with an `overhang=`
  of at least 1 it is now refused with `E_INVALID_MEMBER`, since the ring a roof's `overhang=` adds
  is the only exterior a struct has. Beside a roof written with an `overhang=` that draws nothing,
  such as one with no `kind=` or one under a raised `level`, it is left unplaced with
  `W_DEFERRED_MEMBER`, whose note says the roof has the repair. The refusal offers a `roof` in the
  struct's body with an `overhang=` of at least 1, or `at=inside.<side>` at an interior `offset=`,
  at `y=1` where a `floor` takes row 0. A refusal of an outside plate's `offset=` or row adds the
  roof it needs too. The `redstone-door` and `crossbar` examples give their structs a flat roof with
  `overhang=1`, and `redstone-door` puts one plate on each side of its door.

- *(core)* Every command that lowers a source panicked on a scope that painted more than 65,535
  distinct block states besides air: `cairn compile`, `cairn lower`, `cairn info`, and `cairn check
  --edition E --target V`. A source gets there through block ids or state-literal properties no
  pinned target checks. An id goes unchecked wherever no version is pinned, and a state literal's
  properties under every target, so `cairn compile` with a target that resolves panicked too. Every
  paint counts, including one a later member covers. The scope is now skipped with a new warning,
  `W_PALETTE_TOO_LARGE`, and the other scopes still lower; `cairn compile` and `cairn check
  --edition E --target V` then refuse the partial build with `E_PARTIAL_BUILD`, as they do for
  `W_STRUCTURE_TOO_LARGE`. `Palette::try_intern` is the fallible form of `Palette::intern`, its
  `PaletteFull` error carries the capacity it refused at, and `PALETTE_CAPACITY` is the cap.

- *(core,tree-sitter)* Six parser refusals pointed past the text that was wrong or named the wrong
  problem. Each now points at the text and names the mistake:
  - A bad truth-table output (`{ 0 -> 7 }`) is reported at the output, not at the `}` or the row
    after it, and a misspelled `assert` form (`assert truht(…)`) at the form rather than at
    `assert`.
  - An unknown directive with no value (`@crain`) is ``unknown directive `@crain` `` rather than
    "requires a value", which is now said only of the three directives that exist.
  - `@intended_targets` quotes the offending value as written and points at it, rather than
    printing Rust `Debug` output at the start of the value:
    ``@intended_targets expects a string such as `"1.21.4"`, got `oak` ``.
  - A `requires version>=X` under a member of a `struct` or `site` gets the `@requires` repair; the
    "goes at the body's own level" repair is for a member of a `def`, where it applies. A floor
    with an indented line under it is refused as a floor rather than read as a member whose `>=` is
    then unexpected.
  - `size=9x` in an item header, a `[…]` list or a `theme` binding, the forms where every argument
    needs its `=`, is ``size literal `9x` has no height; a size is two extents, as in `9x7` ``
    rather than ``expected `=` ``. A member command's own arguments read a key with no `=` as a
    positional value, so `window size=9x` reaches the checks it always did. The lexer's split of
    `9x` is unchanged.
  - `and` and `or` are no longer read as a signal's name where a `logic` expression expects a
    signal, so `logic sig.x = sig.a and or` is refused at the parse with
    ``expected a signal after `and`, got the infix primitive `or` ``. Such an operand could never be read:
    `spec/redstone` "Signal names" puts every readable signal in the `sig.` namespace, and a signal
    named `or` (`-> sig.or`, read as `sig.or`) is untouched. But nothing before synthesis said so:
    `cairn check`, `cairn info` and `cairn compile` exited 0 on such a file, and `compile` wrote its
    artifacts and lockfile. That file now exits 1. The tree-sitter grammar refuses it too. A dotted
    name may still end in one (`c.or`).

- *(redstone)* Delay insertion charged the Java comparator AND 1 tick from either operand, though
  the operand inverted onto the comparator's side passes the inverter as well as the comparator.
  `spec/redstone` "Time model" now says a cell's delay is counted per input port, and "Edition
  differences" that the AND takes its `a` port at the rear and inverts its `b` port onto the side,
  so that cell counts 1 tick from `a` and 2 from `b`. Each cell's `local_delay_ticks` is the delay
  of its slowest driven port plus the buffer repeaters on the nets feeding it, so
  `cairn synth --stage delay` and `--stage crossing` now report a Java AND 1 tick higher. The
  Placement IR keeps one `local_delay_ticks` per cell.

- *(core)* A `def` whose only `place use=` row was refused for its id or its origin was also
  reported as `W_UNUSED_DEF`, with advice to remove the def. Every such refusal did this: a missing
  `id=` (`E_INCOMPLETE_PLACE`), one that is not an identifier or string (`id=3`,
  `E_TYPE_MISMATCH_LABEL`), `E_INVALID_PLACE_ID`, `E_DUPLICATE_PLACE_ID`, `E_INVALID_PLACE_ORIGIN`
  (no origin selector, more than one, an `at=` other than `origin`, or an `east_of=` / `north_of=`
  that is not an identifier or string), an `east_of=` / `north_of=` naming no prior place
  (`E_UNRESOLVED_PLACE_REF`), and one naming a row refused for its id (`W_DEFERRED_PLACE`).
  Following the advice brought the def back as `E_UNRESOLVED_PLACE_REF` once the row was fixed. A
  row whose `use=` names a declared def now references it, whatever refuses the row.

- *(redstone)* A stretch with no coord for a buffer repeater, refused only because a coord touches
  another block of its own net, was reported as though every coord turned. The refusal now says
  which of the two applied, and names the coord nearest the dark end that touches its net and the
  block it touches.

- *(core)* A key written twice on the right of one `theme` selector row, as in
  `window[class=small] -> frame=@no_such_block frame=@spruce_wood`, got `E_DUPLICATE_ARG` and a
  `W_IGNORED_ARGUMENT` on its last value only, so the first value went without the finding it gets
  when written alone. Each value now gets its own `W_IGNORED_ARGUMENT`, beside the
  `E_DUPLICATE_ARG`.
- *(core)* `E_DUPLICATE_SELECTOR`'s note now calls the earlier value dead text whatever a binding
  comes to mean, rather than lost. The note on the fix said to merge the rows, which writes the key
  twice in one row and so raises `E_DUPLICATE_ARG`; it now says to delete the value you do not mean
  from one of the rows, or to narrow one selector so they pick different members.
- *(spec)* `spec/materials-themes` "Slots as dependency injection" said no selector binding makes
  a build refuse, though a key bound twice for the same members is refused: `E_DUPLICATE_ARG`
  within one row, `E_DUPLICATE_SELECTOR` across two. It now says so, and `spec/lint` "Error vs
  warning" says why `E_DUPLICATE_SELECTOR` is an error while bindings are reserved.

- *(core)* `waterlogged=` on a `stair` refused the build with `E_UNKNOWN_ARGUMENT`, which
  `spec/lint` "Error vs warning" keeps for a key outside the keyword's vocabulary, though
  `spec/blockstate` "`waterlogged`" defines the key and what is missing is a pass that reads it.
  The key is now `W_IGNORED_ARGUMENT` on its value, as any other key no pass reads yet is, and the
  stair is built as if the key were not written.
- *(spec)* `spec/blockstate` "`waterlogged`" now gives `W_IGNORED_ARGUMENT` for that key, and
  says that a `roof` or a `window` takes no state override, so `waterlogged=` there is still
  `E_UNKNOWN_ARGUMENT`. `spec/lint` "Error vs warning" lists the key among those no pass reads yet.

- *(core)* A `sym=true` window centred on its wall (`2 * offset + size_w = wall_length`) has a
  mirror that is the same rectangle as the window. Lowering painted the window once and reported
  nothing, though `spec/syntax` "Selectors" rejects every mirror that overlaps its window with
  `W_DEFERRED_MEMBER`: the author asked for two windows and got one without being told. The
  centred window now gets that warning too, saying it "coincides with its mirror" where an
  off-centre one "would overlap" it. The window is still painted and its mirror is not, so the
  blocks written do not change.

- *(core)* The `W_DEFERRED_MEMBER` on a `sym=true` window whose mirror overlaps or coincides with
  it carried the generic deferral note, "block-array lowering currently voxelises floor, walls,
  door, window, …", though a `window` is lowered and this one was cut. The note now says when a
  window and its mirror make a pair, with the bounds for that wall, and how to fix it: move or
  narrow the window, or drop `sym=true` to keep the one opening that was cut. On a wall 1 long,
  which holds no pair, it offers only the last.
- *(spec)* `spec/syntax` "Selectors" now says that a mirror which only touches its window is not
  rejected: both are cut, and read as one opening twice the window's width.
  `spec/components-editing-sites` "Ports and `connect`" now says that a `sym=true` window whose
  mirror is skipped keeps its own cut and its port, as lowering already did.

- *(cli)* `cairn synth` checked for a missing `--edition` only after the source had been parsed,
  checked and synthesised, so a source with an error reported that error with exit 1 and never
  reached the usage error, and one with only warnings printed them ahead of it. The check now runs
  before the file is read, as the refusal of a stray `--edition` on `logic` / `netlist` already
  did: `--stage placement` without `--edition` exits 2 with the flag message alone, whatever the
  source holds. A path that names nothing is reported only once the flag is right, so a caller who
  got both wrong hears about the flag first and about the path on the next run.

- *(formats)* `--target` matched a version label exactly, so `--target 1.21.0` on Java was refused
  with "did you mean `1.21.4`?", a different release, while
  `@intended_targets ["1.21.0"]` was read as Java 1.21. `--target` now counts two spellings of one
  version as one, as `@requires` and `@intended_targets` already did, and `--help` on `compile` and
  `check` says so. The target and the lockfile carry the row's own label (`1.21` on Java, `1.21.0`
  on Bedrock).

- *(tree-sitter)* The grammar accepted two shapes `cairn-lang-core` refuses, and built a tree for a
  file nobody wrote:
  - A truth-row output run into the next row, as in `{ 00->101->0 }`, read as the two rows `00->1`
    and `01->0`. The output was `/[01]/`, one character, and the next pattern started on the
    character after it; the reference lexer reads `101` as one integer and refuses it as an output.
    The output is now scanned by the external scanner, which takes one `0` or `1`, and only when no
    digit follows it.
  - A line indented by 131072 spaces read as level 0, a second top-level declaration, and one of
    131074 spaces as an ordinary body line. The scanner narrowed the level to 16 bits before
    comparing it with the indent stack; it now compares first, so the line is refused as an indent
    that opens more than one level.

- *(core)* A partial truth table whose first unassigned combination sat behind more combinations
  than the search for a sample would step through lost its `W_TRUTH_TABLE_PARTIAL` although the
  count was exact. A row fixing the lowest of fifteen inputs beside a row fixing the lowest and
  the highest is one: its first gap comes after 16 385 assigned combinations, past that search's
  cap of 10 000 steps. The sample is now found by descending through prefixes, so the finding no
  longer depends on how many combinations sit in front of the first gap, and it names the lowest
  missing combinations, up to four. It is still withheld when the rows stand for `2^64`
  combinations or more between them and leave some out, which takes 65 inputs or more, because
  the payload carries the covered count as a 64-bit integer.

- *(core)* A `pressure_plate` its own line puts on no voxel is refused with `E_INVALID_MEMBER`
  rather than built around with `W_DEFERRED_MEMBER`, so a structure no longer builds at exit 0
  without it, as `spec/lint` "Error vs warning" requires of a dropped member. The lines it covers
  are no `at=` or one naming no anchor, an `offset=` or `y=` that is not a non-negative integer, an
  `offset=` past the wall, a row above every row the struct as written reaches, an
  `at=<side>.outside` on a struct where no roof has an `overhang=` of at least 1, and an
  `at=inside.<side>` at a corner or on a struct under 3 on an axis. Each names the values that
  would be valid and the change that fixes it. An `at=` one typo or a swap away from an anchor,
  such as `at=front.inside`, is offered that anchor, and a bare side such as `at=front` is offered
  both anchors on it. A plate that only a `walls` member painting nothing, a `roof` that draws
  nothing or a `level` that is not placed keeps off its voxel stays `W_DEFERRED_MEMBER`, with a
  note saying which of them has the repair. Every plate left unplaced that carries a `->` binding,
  the state-literal `mat_slot=` and pack-default `E_UNKNOWN_ID` refusals included, now notes that
  its signal still reaches the netlist with no plate to drive it.

### Build

- *(deps)* Bump tree-sitter-cli from 0.26.11 to 0.27.1 in /crates/cairn-lang-tree-sitter ([#516](https://github.com/kage1020/Cairn/pull/516))
- *(deps)* Bump lsp-server from 0.8.0 to 0.10.0 ([#523](https://github.com/kage1020/Cairn/pull/523))

- The workspace resolves dependencies with Cargo's MSRV-aware resolver (`resolver = "3"`), so
  `cargo update` no longer picks a dependency whose own `rust-version` is above Cairn's 1.95. The
  committed `Cargo.lock` is unchanged.

- *(tree-sitter)* The grammar is generated by tree-sitter-cli 0.27.1. A comment or string holding
  `ſ` (U+017F) or the Kelvin sign (U+212A) no longer ends at that character: the older generator
  case-folded those two out of the characters a comment or string may hold.

## 2026.10.0 — 2026-10-01

### Added
- *(core,tree-sitter)* read `-` as a don't-care in an `assert truth` row ([#336](https://github.com/kage1020/Cairn/pull/336))
- *(core)* report the argument a sibling's value routed past ([#314](https://github.com/kage1020/Cairn/pull/314))
- *(core)* [**breaking**] render the palette as a sorted set rather than an insertion log ([#299](https://github.com/kage1020/Cairn/pull/299))
- *(cli)* pin a target on `cairn check` so it can report E_UNKNOWN_ID ([#298](https://github.com/kage1020/Cairn/pull/298))
- *(core,formats,cli)* [**breaking**] answer a renamed block id from a pack alias table ([#296](https://github.com/kage1020/Cairn/pull/296))
- *(core,cli)* [**breaking**] weigh @intended_targets against the floors the file declares ([#295](https://github.com/kage1020/Cairn/pull/295))
- *(core)* read the language version the `@cairn` header declares ([#290](https://github.com/kage1020/Cairn/pull/290))
- *(core,cli)* [**breaking**] let a def or a theme declare its own version floor ([#293](https://github.com/kage1020/Cairn/pull/293))
- *(core,cli)* [**breaking**] order @requires by DataVersion, and let a floor name its edition ([#291](https://github.com/kage1020/Cairn/pull/291))

### Build
- *(tree-sitter)* inherit the workspace lints and always compile the scanner ([#348](https://github.com/kage1020/Cairn/pull/348))

### Changed
- cite the spec by section name instead of section number ([#317](https://github.com/kage1020/Cairn/pull/317))
- remove duplicated helpers, excessive comments, and unclear names across the workspace ([#316](https://github.com/kage1020/Cairn/pull/316))

### Fixed
- *(core)* report unreadable values and a refused row's body in the same compile ([#423](https://github.com/kage1020/Cairn/pull/423))
- *(core)* [**breaking**] tighten the walkway edge-underscore rule after review ([#421](https://github.com/kage1020/Cairn/pull/421))
- *(core)* report theme selector bindings no pass lowers ([#417](https://github.com/kage1020/Cairn/pull/417))
- *(core)* report an unreadable `sym=`, stair state or `gap=` instead of building the default ([#416](https://github.com/kage1020/Cairn/pull/416))
- *(core,cli)* refuse a path separator in a `place id=` ([#415](https://github.com/kage1020/Cairn/pull/415))
- *(core)* refuse an inside pressure plate with no interior cell to sit on ([#414](https://github.com/kage1020/Cairn/pull/414))
- *(core)* lay a north–south walkway in time linear in its length ([#413](https://github.com/kage1020/Cairn/pull/413))
- *(core)* [**breaking**] refuse a walkway place or port id that starts or ends with `_` ([#412](https://github.com/kage1020/Cairn/pull/412))
- *(core)* compare a truth-table row with every earlier row it overlaps ([#411](https://github.com/kage1020/Cairn/pull/411))
- *(core)* step north_of back by the new placement's depth ([#409](https://github.com/kage1020/Cairn/pull/409))
- *(core)* name the one rule a `connect` port broke instead of every rule a port has ([#350](https://github.com/kage1020/Cairn/pull/350))
- *(core)* report a lowering diagnostic once, however many placements reach it ([#330](https://github.com/kage1020/Cairn/pull/330))
- *(cli,core,formats)* [**breaking**] name the palette entries the degraded figure counts ([#323](https://github.com/kage1020/Cairn/pull/323))
- *(cli)* say why `cairn info` found no buildable target ([#322](https://github.com/kage1020/Cairn/pull/322))
- close the five open P1 bugs ([#318](https://github.com/kage1020/Cairn/pull/318))
- *(core)* ask the wall column where the masonry is before carving a door ([#310](https://github.com/kage1020/Cairn/pull/310))
- *(formats,core,cli)* [**breaking**] refuse the portability figure over a leaked blockstate ([#300](https://github.com/kage1020/Cairn/pull/300))
- *(core)* [**breaking**] stop the lexer turning every digit run into an i64 ([#287](https://github.com/kage1020/Cairn/pull/287))
- *(core,docs)* ask the column for the door carve, and correct five claims the review measured
- *(core)* [**breaking**] anchor a walkway port to the masonry the openings pass cut

### Added

- *(core,tree-sitter)* A truth table that is partial on purpose had no way to say so. A table may
  leave combinations to the circuit deliberately, and `W_TRUTH_TABLE_PARTIAL` had no sentence the
  author could write to mean it:

  ```
  assert truth(sig.a, sig.b, sig.enable -> sig.out) { 001->0; 011->1; 101->1; 111->1 }
  ```

  ```
  s.crn:2:3: warning[W_TRUTH_TABLE_PARTIAL]: this `assert truth` assigns 4 of the 8 combinations its 3 inputs can take
    note: Fix: add a row for `000`, `010`, `100`, and `110`
  ```

  Every combination the warning names has `enable = 0` and is unconstrained on purpose. The only
  ways out were to write those four rows — asserting what the author does not mean — or to leave
  the warning standing, which spends the signal the coverage finding exists to carry.

  `-` is now read in both halves of a row, meaning a different thing in each. In the **input**
  pattern it is a don't-care: the row stands for every value of that input, so `-11->1` says what
  `011->1` and `111->1` say together. In the **output** it declines to constrain: `--0 -> -` says
  the table has nothing to say about any combination whose third input is low. Together they
  answer the table above, and it lints clean:

  ```
  assert truth(sig.a, sig.b, sig.enable -> sig.out) { 001->0; -11->1; 101->1; --0 -> - }
  ```

  An input `-` is shorthand for the rows it stands for rather than a construct of its own, so the
  rules around it are the table's existing rules read through the don't-cares. Coverage counts
  combinations rather than rows: `0--` assigns four of a three-input table's eight, and a `-`
  output counts the same as any other, which is what lets one row answer four. Two rows may not
  both assign one combination, which is what `E_TRUTH_TABLE_CONFLICT` already said of two rows
  sharing a pattern and now says of `0-` and `-1`, which share `01`:

  ```
  s.crn:2:52: error[E_TRUTH_TABLE_CONFLICT]: this row assigns `01` the output `1`, and an earlier row assigns it `0`
  s.crn:2:43:   note: first row assigning `01` the output `0` here
  ```

  When two rows agree it stays `W_TRUTH_TABLE_DUPLICATE_ROW`, and the repair depends on the shape.
  A row inside an earlier one — `01` under `0-` — is deleted. Two that merely cross are narrowed,
  because deleting either would lose the combinations only it assigns. That case also withholds the
  coverage finding rather than answering it with a count taken without the later row, which would
  name a combination the table does assign.

  A row is compared with every earlier row, so whether a table is refused does not depend on the
  order its rows are written in: `0- -> 1` after `00 -> 1; 01 -> 0` agrees with the first and is
  still a conflict with the second. A conflict takes precedence over a duplicate on the same row,
  and its note is at the first row assigning the combination the other output. Any other finding's
  note is at the first row assigning the combination it names, so every finding about one
  combination points at the same row. When that row is itself reported for overlapping a row before
  it, the fix is to settle that row first rather than to delete this one: in
  `0- -> 1; -0 -> 1; 10 -> 1`, `-0` is told to narrow away from `0-`, and deleting `10` because
  `-0` stands for it would, together with that, leave `10` unassigned.

  A `-` output beside a concrete one is neither: there is nothing for the concrete output to
  contradict, and nothing for it to agree with, so the rows overlap without the usual repair being
  available — whichever is deleted, the table reads differently afterwards:

  ```
  s.crn:2:52: warning[W_TRUTH_TABLE_DUPLICATE_ROW]: this row assigns `01` the output `1`, and the earlier row `0-` leaves it unconstrained
  s.crn:2:43:   note: first row assigning `01` here
    note: Fix: delete whichever of the two you did not mean — a `-` output says the combination is deliberately unconstrained, and the other row constrains it, so the table reads differently depending on which one stays
  ```

  A table whose rows all decline is the empty table written at length, so it earns the empty
  table's error rather than a coverage warning it would pass:

  ```
  s.crn:2:3: error[E_TRUTH_TABLE_EMPTY]: every row of this `assert truth` has a `-` output, so it verifies nothing
    note: Fix: give at least one row a `0` or `1` output, or delete the assertion — a `-` output says a combination is deliberately unconstrained, which is only worth writing beside combinations that are constrained (this table has 4 to choose from)
  ```

  `-` and `->` share a character and the lexer takes the arrow whenever it can, so a row whose last
  input is a don't-care is written `11--> 0` or `11- -> 0`; both are the same row. One character
  short of the input list is the only width a swallowed `-` can produce, so that refusal says so:

  ```
  s.crn:2:50: error[E_PARSE]: truth-table input pattern `11` is 2 bits wide, but the table has 3 inputs. A `-` written immediately before `->` is read as part of the arrow, so a row whose last input is a don't-care is written `11--> 0` or `11- -> 0`
  ```

  The output side has no such wrinkle: the arrow is already read by then, so `-> -` and `->-` are
  the same row.

  `bit_pattern` becomes an external token in the tree-sitter grammar for the same reason. A token
  regex takes the longest run of `[01-]` it can, which reads `11--` out of `11--> 0` and leaves a
  bare `>` the row's arrow cannot use — a grammar that accepts the spaced spelling, refuses the
  run-together one, and builds a different row from the source both parsers accept.

- *(core)* An argument in a keyword's vocabulary could still be read by nothing, depending on how
  a sibling argument on the same line was written. `E_UNKNOWN_ARGUMENT` closed the case where a
  `key=` is outside the vocabulary; one level down, a key that *is* in it routed past its reader in
  silence:

  ```
  struct s size=9x9
    roof kind=gable mat_slot=roof slope_to=front
  ```

  `slope_to=` is a `roof` argument and lints clean. `fill_roof` dispatches on `kind=` and only the
  `shed` arm consults the direction, so on a gable the value was carried into the IR and dropped —
  exactly the way a misspelled key used to be. The author got a roof that ignored the way they
  pointed it. `place gap=` was the same defect on the other side of the language: an `at=origin`
  row is anchored absolutely and `resolve_place_origin` returns before it reads a distance, so
  `at=origin gap=5` built and said nothing.

  The vocabulary now has a second axis, closed per keyword *and* per the way the argument that
  selects the lowering rule is written (`MemberRole::conditional_arguments`), and the `arguments`
  check pass reports a key the selected rule does not read as `W_IGNORED_ARGUMENT`:

  ```
  s.crn:2:42: warning[W_IGNORED_ARGUMENT]: `slope_to=` is an argument `roof` reads only with `kind=shed`, and this one is `kind=gable`; the value was ignored
    note: either argument may be the repair — write `kind=shed` to have the `slope_to=` read, or drop `slope_to=` and keep the `gable` roof the line already asks for
  ```

  An arm of that axis can be the selector's *absence*, where the absence is itself a rule: a
  `place` with no `at=` is the relative placement that reads `gap=`, so the finding on
  `at=origin gap=5` offers dropping the `at=` as one of its two repairs.

  A warning rather than the refusal `E_UNKNOWN_ARGUMENT` is, because a key outside the vocabulary
  has one repair site and this has two: the author meant the rule that reads the key, or meant this
  rule and the key is left over. The message names both and picks neither — `spec/lint.md` §11.3
  records the same reasoning.

  Where the *selector* names no rule — a `kind=` the dispatch does not know, or, on an axis with no
  absent arm, none at all — nothing is reported here: the member does not lower, its
  `W_DEFERRED_MEMBER` carries the whole repair, and a second finding would bill one repair twice.
  That deferral comes from block-array lowering, so a `cairn check` with no `--edition` /
  `--target` reports neither; the case that is always reported is the one where the member builds.
  The `stair` row of the table is the other half of the shape and reports nothing today:
  `kind=stairs` is the only kind `fill_stair` accepts, so every key it reads is read under that
  one value.

  "Nothing reads it" is not a fact a table can check about itself, so the table is held to the
  dispatch from both sides. Each pair is built twice, at two values a reader would tell apart: an
  arm listed as reading the key has to build different blocks, an arm listed as not reading it the
  same ones, and each build has to paint more than the same body without the member — two empty
  builds compare equal. From the other side, `RoofKind::ALL` and the table's arms are required to
  name the same kinds, so a kind added to the dispatch alone fails rather than going quiet. A key
  made inert by a *count* rather than by a rule — `window step=` at `repeat=1`, which the stamp
  loop consults only from the second instance on — is a different shape and is still unreported.

  `roof kind=` written as something other than an identifier now names the shape it got rather than
  repeating the closed set: `kind="shed"` spells a kind that is in the set, and being told the set
  again answers a question the author did not ask. That message is the whole repair for such a
  line, since the check pass defers to it.

- *(cli)* `cairn check` takes `--target <version>`, and with it reports `E_UNKNOWN_ID`. The command
  took `--edition` and no version, so it pinned no target — and a block id either exists in a
  version or it does not, so with nothing pinned the check was skipped rather than run against a
  version nobody chose:

  ```
  $ cairn check s.crn ; echo "exit=$?"        # slot floor -> @totally_not_a_block
  exit=0
  $ cairn check s.crn --edition java --target 1.21.4 ; echo "exit=$?"
  s.crn:2:17: error[E_UNKNOWN_ID]: `minecraft:totally_not_a_block` is not a block in `java 1.21.4`
  exit=1
  ```

  A CI job gating on `cairn check` therefore went green on a source `cairn compile` refuses, which
  is the shape of gap `E_PARTIAL_BUILD` and the `check`-inside-`compile` call were added to close.
  Here it was intrinsic: the information the check needed was not on the command line. The flag puts
  it there. It requires `--edition` for the reason spec §4.2 forbids `--target` alone — "1.21"
  names different releases on Java and Bedrock — and resolves against the same data table `compile`
  does, `latest` included; a version the edition does not ship is the same refusal `compile` gives,
  printed after the file's own findings so a command-line typo does not bury a syntax error, and
  the file is lowered against the unpinned view first so every finding that needs no id table is
  reported rather than waiting for a second run with the flag spelled right.

  Pinning a version is what turns block-array lowering on, so the rest of that stage's findings —
  `E_UNKNOWN_ABSTRACT_TOKEN`, `E_INCOMPATIBLE_MATERIAL` — come with it rather than being filtered
  back out: a report that ran the pass, saw them, and said nothing would be the same silence the
  flag exists to end. A scope the lowering loses earns the same `E_PARTIAL_BUILD` refusal
  `compile` gives it, for the same reason and in different words: the compile must not certify a
  partial build, and the check certifies nothing but must not pass a source the compile at that
  pin refuses. What does not come with it is anything `compile` writes. No artifact, no lockfile,
  and no `@requires` floor enforcement (`E_VERSION_CAP`): a lockfile certifies a build, and holding
  `--target` to the floors belongs to the command that produces one.

  Neither run-level refusal — the unshipped target, the lost scope — is an element of the
  `--format json` array. Neither is a finding at a span, and giving one a line number would put a
  position on a fact that has none; both are stderr and an exit code, which is the shape `compile`
  gives them too.

  Checking against every version the edition ships would have needed no flag and answered a
  different question: `stone_bricks` is a block on Bedrock 1.21.40 and not on Bedrock 1.21.0, so an
  edition-wide pass accepts it everywhere and tells a 1.21.0 build nothing. That case is the
  interesting half, and it is the one a pin gets right — the refusal names `minecraft:stonebrick`,
  from the pack's alias table.

  The flag is opt-in, so the no-target behaviour is unchanged and no source that passes today starts
  failing. It also makes `DiagnosticData::UnknownId` (`spec/lint.md` §11.2) observable from a CLI
  for the first time: the payload was documented and reachable only by library consumers, because
  `compile` prints text and `check --format json` never produced the code.

- *(core)* The `@cairn` header's value is read as a language version, under two new codes.
  `W_INVALID_CAIRN_VERSION` when the value is not `YYYY.M[.PATCH]`, and `W_FUTURE_CAIRN_VERSION`
  when it names a version later than the compiler reading it. Every one of `@cairn banana`,
  `@cairn 2026.06.1.2`, `@cairn 2026.13` and `@cairn 9999.1` was accepted in silence, because
  nothing in the pipeline had ever looked at the string: it was wrapped verbatim at parse time and
  read once afterwards, by the duplicate-header pass, which only wanted a name.

  The header exists so a later compiler can parse and warn correctly, and provenance that no
  compiler can read cannot do that job. The future-version code is the other half of it, and the
  one thing an older build can usefully say about a file written against a newer language: a
  keyword or argument added after this build is reported as `E_UNKNOWN_KEYWORD` or
  `E_UNKNOWN_ARGUMENT`, and only the header knows those findings may be about the gap rather than
  about the lines they name. A whole new syntactic form is `E_PARSE` instead, and no check pass
  runs then, so the gap goes unsaid in the case it explains best.

  Both are **warnings** rather than errors, which is the opposite call from `@requires`. `spec/lint`
  §11.3 makes a finding an error when leaving it alone yields something other than what the source
  asked for; `@cairn banana` builds byte-for-byte what `@cairn 2026.06` builds. `@requires` is an
  error on the same test because its floor is an input — it sets `cairn info`'s compatible range
  and the bound `cairn compile --target` is held to, so a floor that evaporates accepts a target it
  should not. No source that compiles today stops compiling.

  The accepted shape is a four-digit year, a month `1 … 12`, and an optional patch, plus nothing
  after it — the header value is a whole line, so `@cairn 2026.6 draft` names a version and then
  something else. A leading zero on the month is accepted and does not change it, so `2026.06` —
  what every shipped `.crn` and the spec itself write, calver.org's `YYYY.0M` — and `2026.6` are
  one version. That is stricter than the label `@requires` reads, deliberately: that one orders a
  label out of Mojang's namespace, where a component need only begin with a digit and a
  pre-release tag is a label too, while this one names Cairn's own version, where every component
  is digits, `2026.13` is a month that does not exist and `1.2` is a semver rather than a year.

- *(redstone)* A placed cell dumped by `cairn synth --stage <s>` can be read back. `PlacedCellNode`
  had a hand-written `Serialize` that flattens its pipeline phase onto
  `{stage, cell, drivers, coord[, wire_length][, local_delay_ticks][, buffer_coords]}`, and nothing
  read that form in again, so a tool that wanted to inspect or cache the cells of a dump had to
  reparse them by hand and re-derive which pass had written each one. The cells are what this
  covers: the rest of the dump (`PlacedOutputNode`, `PlacementIr`, `ScopedPlacementIr`) still has
  no reader, so a tool reaches the `cells` array of a scope itself and reads that.

  It now has the matching `Deserialize`, and so do the types a cell carries (`EditionCell`,
  `CellPortDriver`, `NetRef`, `PortName`, `CellCoord`, `RouteLayer`, `BufferCoord`,
  `BufferSegment`, `PlacementStage`). The phase is chosen by the `stage` tag rather than by which
  keys are present, which is the only way to tell a delayed cell from a legalized one with no
  buffers: the two dump the same keys, because an empty `buffer_coords` is left out. A dump whose
  keys disagree with its tag is refused rather than read as another stage:

  ```
  a cell tagged `stage: "delay"` has been through the delay stage and must carry `local_delay_ticks`
  `buffer_coords` is written by the crossing stage, which a cell tagged `stage: "route"` has not reached
  ```

  and so are a missing `stage`, an unknown `stage` or `layer` word, a key the wire form does not
  have at any depth, a coord whose `layer` disagrees with its height (`"y": 0` with
  `"layer": "bridge"`, or any `"layer": "via"`, which nothing writes), and a buffer on a segment
  the cell has no driver for. Each is a deserialisation error, not a panic. A repeated key is
  refused when the dump is read from its text; read through a `serde_json::Value`, the `Value` has
  already kept the last one. The source span is not in the dump, so a cell read back carries the
  empty span `0..0` and is equal to the original except for the span. The round trip is tested on
  the cells both redstone examples place at every stage, and on a bus whose legalized dump carries
  buffers. Reading back is for self-describing formats such as JSON: the flat form's key count
  varies with the stage, so a positional encoding cannot be read back.

### Fixed

- *(formats)* Bedrock `1.21.0` and `1.21.40` builds stamped a block-state `version` the game never
  wrote into every `.mcstructure` palette entry and into the lock's `data_version`: `18153472`
  (1.21.0.0) and `18163712` (1.21.40.0), with the revision dropped. They are now `18153475`
  (1.21.0.3) and `18163713` (1.21.40.1), the block-state versions those releases write, as
  PocketMine-MP's `BlockStateData::CURRENT_VERSION` and the matching BedrockBlockUpgradeSchema
  `maxVersion` record. A loader picks which block-state upgrade schemas to run by comparing that
  integer with each schema's (PocketMine-MP's `BlockStateUpgrader` does), so a structure claiming
  1.21.0.0 has the 1.21.0 schema run over states already written in it. `1.21.60` (`18168865`,
  1.21.60.33) was already right.

  A lock written by an earlier build for either target records the old integer, so the first
  rebuild against it reports it once and writes the corrected one:

  ```
  W_PREVIOUSLY_VERIFIED_TARGET: verified for 1.21.0/block version 18153472, now 1.21.0/18153475.
  ```

  The block-state revision need not be the client build's (those are 1.21.0.3, 1.21.40.3 and
  1.21.60.10; 1.21.0's coincides, the other two do not), and `data_versions.json`'s `source` note,
  which said the integer was the build's, now says which number the column holds.

- *(cli)* `cairn` panicked when the reader of its stdout had already gone, so an ordinary
  pipeline turned an accepted run into a crash:

  ```
  $ cairn lower examples/village.crn | head -1
  site::hamlet::home1  dims=11x10x9

  thread 'main' panicked at library/std/src/io/stdio.rs:
  failed printing to stdout: Broken pipe (os error 32)
  $ echo "${PIPESTATUS[0]}"
  101
  ```

  Every subcommand that writes to stdout did it: `parse` and `lower` in every format, `info` in
  both formats, `check --format json`, `synth`, and `compile`'s `wrote …` lines, which come after
  the build has committed. That transcript is from a debug build; the released binaries abort on
  a panic rather than exiting 101, and neither is in the exit-code table. A closed stdout now
  drops the output nobody reads, and the command exits with the code it decides with stdout open:
  `check` keeps its `1` for a refused source, and `compile` its `0` for the build it wrote. Any
  other failure to write stdout still panics, as before. A closed stderr still panics.

- *(cli)* `E_REQUIRES_UNORDERABLE` offered an edition scope for a floor the other edition does not
  name either. On a Java build, `@requires version>=1.14.5` was told:

  ```
    `1.14.5` is a bedrock release; if that is the numbering this floor is written in, say so
    fix: `@requires bedrock version>=1.14.5`, or name a java release
  ```

  `1.14.5` is no Bedrock release. Bedrock's table places it below every row, and the offer was made
  for any placement other than "cannot place". Following the fix erased the floor: scoped to
  Bedrock, `1.14.5` is met by every Bedrock target, and the Java builds it was written to constrain
  no longer see it. `@requires version>=1.99` went wrong the same way from above every row, where
  the scoped floor refuses every Bedrock target instead. The scope is now offered only when the other
  edition's table names the label as a row or the pre-release of one; otherwise the refusal says
  `fix: name a java release` and nothing else. `spec/versioning-editions` "Ordering is by
  DataVersion, per edition" now says which labels get the offer, with the ja mirror.

- *(core)* A `connect` row whose detour was searched along the edge of the coordinate space
  crashed the lowering instead of laying the walkway. The router searches a rectangle one cell
  wider than the obstacles and ports on every side, and that margin may lie on `x` or `z` =
  `i32::MIN` or `i32::MAX`. Expanding a cell there computed its neighbour past the edge before
  asking whether the neighbour was inside the rectangle. With a floorless 3x3 `shell` and a 3x3
  `hut` that has a floor and doors named `east` and `west` on its right and left sides:

  ```
  site s:
    place id=a use=shell theme=t at=origin
    place id=b use=hut   theme=t east_of=a gap=2147483640
    place id=c use=hut   theme=t north_of=b gap=2
    connect b.east to c.west path=@gravel
  ```

  ```
  $ cairn check route.crn --edition java --target 1.21.4; echo "exit=$?"
  thread 'main' panicked at .../walkway.rs:
  attempt to add with overflow
  exit=101
  ```

  `check --target`, `lower` and `compile` all exited 101 there in a build with overflow checks on.
  A release build wraps the sum onto the opposite edge, which the rectangle then excludes, so it
  laid the same detour by accident. A step that leaves `i32` is now skipped like any other step out
  of the rectangle, so the row above lays its detour in either build.

- *(core)* A `@cairn`, `@requires` or part-level `requires` value holding a character the lexer
  has no token for refused the whole file with `E_PARSE`, before the check pass that judges the
  value ever saw it. Whether a malformed `@cairn` was a warning or a refused build depended on
  its punctuation:

  ```
  @cairn 2026.6 draft     # warning[W_INVALID_CAIRN_VERSION], exit 0
  @cairn 2026.6+build     # error[E_PARSE]: unexpected character `+` (U+002B), exit 1
  ```

  The same held for `@cairn 2026/06`, `@requires version~=1.21`, `requires version~=1.21` in a
  `def` or `theme` body, and a value with an unterminated `"`. Those values are raw text to end of
  line, and the parser now takes them as such: a failure inside a line — a character no token
  starts with, an unterminated string, a malformed size or integer — is kept as a
  `TokenKind::Unlexed` token instead of ending the lex, so each value above reaches its check pass
  and is reported as `W_INVALID_CAIRN_VERSION` (the build goes on) or `E_INVALID_REQUIRES`. The
  tree-sitter grammar already accepted all of them. Anywhere else the stretch is refused with the
  same error, at the same position, as before, including ahead of a parse error earlier in the
  file. A refused stretch that holds whitespace other than a space is never taken into a value:
  `@cairn\t9999.12` is still refused at the tab, since trimming it off would read the header as a
  version the file never declared, and a tab inside an unterminated string is still refused as
  an unterminated string. `lex()` is unchanged and never returns an `Unlexed` token.

- *(core,redstone)* An actuator or sensor binding on a `[selector]` line was registered from the
  line alone, without asking what the brackets pick, so the netlist carried ports with no component
  behind them and every command exited 0:

  ```
  door id=front side=front at=center
  pressure_plate id=p at=front.outside offset=0 y=0 -> sig.a
  door[id=nope] opened_by=sig.a
  ```

  Block-array lowering deferred the patch, while `cairn synth` gave `sig.a` an output port and a
  placed pad. A patch now drives the door its selector picks, looked up by the new
  `intent::actuator_patch_target` that lowering reads too, and one that picks no single door is
  refused as `E_LOGIC_UNRESOLVED_PATCH` in the words lowering already used:

  ```
  s.crn:9:11: error[E_LOGIC_UNRESOLVED_PATCH]: struct=s: door actuator patch selects `id=nope` but no physical door with that id exists (known door ids: front), so its `opened_by=` binding drives nothing
  s.crn:9:27:   note: the binding the patch carries
    note: Fix: set `[id=<label>]` to the id of one `door` declared in this scope without brackets, or write `opened_by=` on that `door`'s own line.
  ```

  A selector with no `id=`, and an id two doors carry, are refused the same way, the second told to
  give the doors distinct ids. A door declared without an `id=` is counted in the reason rather than
  reported as no door at all, and the fix points at adding the id to it.

  Two bindings on one door were two output ports into it, a wired OR the logic layer never states.
  A door carries one `opened_by=`, whether on its own line, through a patch, or both, and a second
  is `E_LOGIC_DUPLICATE_BINDING`, with a note at the first and a fix that combines the signals in a
  `logic` line, or deletes the second line when both name the same signal. The door's own line
  counts as the first, wherever the patch is written.

  A `->` tail on a sensor keyword in the selector form, `pressure_plate[id=nope] -> sig.b`, was a
  netlist input, though no sensor patch exists for the selector form. `check` now refuses it as
  `E_MISPLACED_BINDING`, so every command reports it.

- *(core,tree-sitter,cli)* A canonical token with a block-state literal could not be written,
  though `spec/materials-themes` "Canonical vocabulary" lists `@oak_log[axis=x]` as one and
  everything past the parser already read that shape. Both parsers stopped at the `[`:

  ```
  theme t:
    slot floor -> @oak_log[axis=x]
  ```

  ```
  st.crn:2:25: error[E_PARSE]: expected end of line, got `[`
  ```

  A `[` that touches an undotted `@` token now opens its state literal: `property=value` pairs, each
  value a word, a run of digits, or `true` / `false`, separated by one required comma. The literal
  folds into the token's text, so the example builds a log lying along `x`. Its properties are
  sorted by name, so `@oak_stairs[half=top,facing=north]` and `@oak_stairs[facing=north, half=top]`
  are one palette entry and write the same `.nbt` bytes and `resolved_ir_hash`. The parser is now
  the only place a malformed literal is refused. That covers an empty literal, a missing `=` or
  value, a trailing, doubled or missing comma, a string value, a missing `]`, and a property named
  twice. A dotted token such as `@floor.wood` takes no literal, and a `[` touching one is read as
  before, as is a `[` after a space.

  A `[` touching an undotted token used to be whatever came next, so `mat=@a[1]`, `@a[1]` after a
  member, `-> @a[1]` and `mat=[@a[1]]` parsed and are now refused. No program that ever passed
  `check` is affected: a bare value on a line that reads none is `E_UNEXPECTED_POSITIONAL` and a
  list in a member argument is `E_TYPE_MISMATCH_LABEL`, so only the parse tree of a source that
  could not build changes. `spec/syntax` "Literals and separators" says the same.

  Properties and values are not yet checked against the target (`E_STATE_DOMAIN` is not implemented,
  and `spec/versioning-editions` now marks that rule as not yet enforced). Every literal the
  lowering reads, from a theme slot or a `connect … path=`, earns the new warning
  `W_STATE_LITERAL_UNCHECKED` on the token, so a Java build that writes `@oak_log[axis=q]` as given
  no longer does so in silence.

  Because a source can now reach it, `cairn info`'s refusal of a palette the pack was expected to
  refuse no longer says that none of it is the source's to repair. It now names a state literal on a
  stair as one possible origin: a `facing` or `half` value outside the Java domain, such as
  `@oak_stairs[facing=up]` on Bedrock, or a key other than `facing` / `half` / `shape`. The Bedrock
  backend's own refusal of such a value no longer suggests `--edition java`, which would write the
  same value unchanged. `spec/lint` "Machine-readable payload" says the same.

- *(core,cli)* A `connect` row that laid no walkway still let `cairn compile` certify the build.
  The partial-build gate compared the scopes the resolver recorded with the structures lowering
  built, and a walkway's scope is minted during lowering, so it was never on the first list. A site
  whose only `connect` named `place id=a_` wrote `a_.nbt`, `b.nbt` and a lockfile with
  `verified: true`, and exited 0. Each `connect` pair is now counted as a requested scope: when no
  row laid it, `compile` refuses with `E_PARTIAL_BUILD`, `cairn check --edition E --target V`
  refuses with it too, and `info` reports that no target can build the source. The loss is named
  by the row's own ports:

  ```
  s.crn:11:3: warning[W_INVALID_WALKWAY_IDENT]: walkway `a_.p ↔ b.p` was dropped because the place id `a_` starts or ends with `_`
    note: a walkway's place and port ids may not start or end with `_` in either position, so the rule does not depend on which way the row is written; rename the place so it neither starts nor ends with `_`
  error[E_PARTIAL_BUILD]: s.crn: 1 of 3 requested scopes did not lower; refusing to certify a partial build
    note: `site::s::a_.p ↔ b.p` produced no voxels
  ```

  A `W_DUPLICATE_WALKWAY` row loses nothing, because the earlier row laid its pair, and two rows
  naming one pair that neither laid count as one loss. A walkway or scope counts as built only when
  it holds a block. Two huts touching at `north_of=a gap=0`, each door port buried under the other's
  floor, used to write a walkway `.nbt` of two air blocks, and a scope that lowered to air alone
  (every member deferred, no theme bound for its `mat_slot=` members, or no member at all) wrote an
  `.nbt` of air; both were certified at exit 0, and both are now refused as losses. One mistake can
  now cost more than one note: a `place` whose def has no `size=` is lost, and so is every walkway
  with an endpoint on it.

  `spec/components-editing-sites` "Ports and `connect`" said each row writes one `.nbt`; it now says
  which rows do and what the others cost, and its diagnostics table gains the missing
  `W_INVALID_WALKWAY_IDENT` row. `spec/lint` and the `dropped_scopes` row in
  `spec/versioning-editions` name the walkway case, with the ja mirror.

- *(core)* `W_DUPLICATE_WALKWAY` could name a row a duplicate of a walkway that was never laid.
  The pair was recorded as seen before the row's `path=` material, the area cap and its ids were
  checked. Two rows for one pair can differ in their `path=`, so when the first row's material did
  not resolve, the second was reported as a duplicate and dropped too, and the pair got no walkway
  at all. The pair is now recorded only once its strip is laid, so the later row lays it.

- *(redstone)* A `logic` line's left-hand side was checked for its `sig.` head and nothing else, so
  `logic sig = ...` and `logic sig.x.y = ...` each registered a signal, lowered into a cell, and
  could be read by another `logic` line. `cairn synth` exited 0 with `"sig"` or `"sig.x.y"` in
  `signal_defs`, while the same names under an actuator key were `E_LOGIC_INVALID_SIGNAL`.
  `spec/redstone` "Signal binding" says a signal name is `sig.` and exactly one segment after it.
  The left-hand side now passes the same test as the sensor tail and actuator values, so both lines
  are `E_LOGIC_INVALID_SIGNAL`. The message says which way the name misses. For the namespace
  with no name, the fix is to add one, as in `sig.<name>`. For more than one segment, it is to
  keep one, as in `sig.x` or `sig.x_y`. A line that reads the refused name is not also told it is
  unbound. A reference to an undefined name that is not a signal name, such as `sig.x.y` on a
  right-hand side or in an `assert`, was told to rename it to a defined signal or drive it from a
  sensor or a `logic` line, and both of those refuse it. The footer now offers only the rename.

- *(redstone)* A sink with no clear path made the router search the whole `circuit` reservation
  before refusing it. The search gave up only when its frontier was empty, so the cost of the
  refusal was set by `width × depth × void`, not by the distance: a sink two blocks from its
  driver took 14.9 s to refuse in a `size=31x2000 void=20` reservation on a debug build, and
  raising `void`, as the refusal's fix line says to, made the next run slower and the answer the
  same.

  The search is now bounded by the attenuation cap. A path from the net's wire to a sink is part
  of that sink's segment, which the delay pass refuses past 256 blocks, so a coord whose cheapest
  path through it is longer than that is not searched. Every route a pass accepts is still found,
  and the same one, and giving up costs a cap-sized neighbourhood of the wire whatever the
  reservation. Before, a sink reachable only round a detour longer than the cap was routed and
  then refused by stage 3.

  Each sink the search cannot reach is then judged on its own. It keeps `E_ROUTE_CONGESTION` and
  its list of the nets in the way when the router proves it walled in: no face it could be
  arrived through, a search that ran out of coords before the cap cut any off, or a pocket of
  free coords that ends within the cap of it without reaching the wire. Proving the last costs at
  most the cap's neighbourhood of the sink. Any other sink is refused as `E_ATTENUATION_LIMIT` at
  stage 2, saying no route within the cap reaches it, and naming any nets on its faces as the
  walled-in refusal does. A scope with sinks of both kinds is refused for a walled-in one. The
  example above now answers at once.

- *(core)* `north_of=ID` stepped back by the prior placement's depth instead of the new one's, so
  two buildings of different depths overlapped, or stood apart when `gap=0` asked them to touch,
  and nothing said so. With a 3x3 `a` and a 3x9 `b`:

  ```
  place id=a use=small theme=t at=origin
  place id=b use=deep  theme=t north_of=a gap=0
  ```

  `b` landed at `z = −3` and ran through `z = 5`, covering `a` completely; with the two defs
  swapped, `b` landed at `z = −9`, six empty rows behind `a`. An origin is the low-`z` corner, so
  only the new placement's own depth puts its `+z` face against the prior's `−z` face. `b` now
  lands at `z = −9` and `z = −3` respectively, flush in both orders, and `gap=N` leaves exactly `N`
  empty rows between them. The lockfile's `origin` and the written structures move with it.
  `east_of=` already read the right side's width and is unchanged. `spec/components-editing-sites`
  "Origin selectors" now names whose dims each formula reads: `prior.x + prior.dims.x + N` and
  `prior.z − new.dims.z − N`. It also says that `dims` includes a roof's `overhang=`, so `gap` is
  measured between the two bounding boxes, not between the walls.

- *(lsp,vscode)* The VS Code extension could not start its language server. It asked
  vscode-languageclient for the stdio transport, which appends `--stdio` to the server's command
  line, and `cairn-lsp` refused every argument but `--version` and `--help`:

  ```
  $ cairn-lsp --stdio
  error: unknown argument `--stdio`. Valid: --version, --help. Fix: run `cairn-lsp` with no arguments to start the LSP server.
  ```

  The process exited 2 before reading a byte, so no diagnostics and no completion reached the
  editor, while the `--version` probe the extension runs first still logged a healthy
  `server: cairn-lsp …` line in the Output panel. Both sides are fixed, and each alone would be
  enough: `cairn-lsp --stdio` now starts the same session as `cairn-lsp` — stdio is the only
  transport the server speaks, so the flag names what already happens — and `--help` lists it;
  an argument after it is still refused with exit 2, as after `--version`. The extension no
  longer sets a transport, which keeps stdio and adds no argument, so it also starts a
  `cairn-lsp` released before the flag was accepted.

- *(cli)* `cairn compile` refused a `--lock` that landed on one of its own artifacts only when the
  two paths were spelled alike. `out/hut.nbt` was caught; `./out/hut.nbt`, `$PWD/out/hut.nbt`, or
  the artifact reached through a symlinked `--out` was not, and the two files then overwrote each
  other during the commit — destroying the previous build's artifact with no backup left, which is
  the loss the refusal exists to prevent:

  ```
  $ cairn compile hut.crn --edition java --out out --lock ./out/hut.nbt ; echo "exit=$?"
  warning: ./out/hut.nbt: the existing lockfile could not be read (lockfile I/O: stream did not contain valid UTF-8); replacing it
  error: `out/hut.nbt` was written by a build that then failed, and could not be removed: No such file or directory (os error 2)
  error: `./out/hut.nbt` could not be restored from `./out/hut.nbt.bak`: No such file or directory (os error 2)
  error: writing lockfile `./out/hut.nbt`: No such file or directory (os error 2)
  exit=1
  $ ls out
  $
  ```

  The guard now compares the directory entry each path names — its canonical parent directory and
  its file name — so every spelling of an artifact, and of its `.tmp` and `.bak` scratch, is refused
  before anything is staged, and the refusal names the artifact as the build spells it:

  ```
  error: lockfile path `./out/hut.nbt` collides with an artifact this build writes (`out/hut.nbt`)
    note: pass a `--lock` outside `--out`, or rename the struct whose artifact shares the name
  ```

  On macOS and Windows, whose file systems ignore case by default, the file name is compared
  case-folded too, so `--lock OUT/HUT.nbt` is refused there. On a case-sensitive volume of either,
  that folding can refuse a `--lock` which would in fact have been a separate file — a spurious
  refusal, never a lost artifact. A lock location that cannot be resolved for any reason other
  than a missing directory now draws a warning that the check could not be made, rather than
  passing as free.

  The same comparison now backs the check between artifacts. `place id=home1` and
  `place id=HOME1` are distinct ids, but on macOS and Windows `home1.nbt` and `HOME1.nbt` are one
  file, and a build placing both lost both — the previous build's copy included. It is now refused
  before anything is written:

  ```
  error: output filename `out/HOME1.nbt` collides between scopes `site::hamlet::home1` and `site::hamlet::HOME1`
    note: `out/home1.nbt` and `out/HOME1.nbt` name one file on this file system; rename one of the scopes so their names differ by more than case
  ```

- *(core)* A walkway that runs north–south took time quadratic in its length, while one of the same
  length running east–west took linear time. Each doubling of the gap between two huts placed with
  `north_of=` roughly quadrupled the time to lower them, so a strip near the 4,000,000-cell
  routing cap, just inside what the router accepts, would have run for hours with no output.
  `cairn check --target`, `info`, `lower` and `compile` all run that lowering — `info` runs it
  once per edition and once per version it weighs. Before laying each cell, the
  z leg of the straight path searched every cell it had already laid, as a guard against laying
  the corner twice. The order it steps in already prevents that. The search is gone, so a z strip
  costs what an x strip costs, and a strip at the cap lowers in seconds. The cells laid are
  unchanged.

- *(core)* `pressure_plate at=inside.<side>` replaced a block of another wall, or landed outside
  the building, without a word. The plate takes the wall cell at `offset=` and steps one voxel
  inward, and the step was refused only when it saturated back onto that same cell. At either end
  of a wall the cell one step in belongs to the side wall:

  ```
  struct s size=5x5
    walls mat_slot=wall height=3
    pressure_plate id=p at=inside.front offset=0 y=1 -> sig.a
  ```

  painted the plate into the left wall at `(0, 1, 3)`. In a struct 2 deep the step lands on the
  opposite wall, and in one 1 deep with a roof overhang it lands in the overhang ring behind the
  building. The inward cell must now be strictly inside the wall ring on both horizontal axes, and
  a plate that has none defers with the cause:

  ```
  s.crn:3:3: warning[W_DEFERRED_MEMBER]: pressure_plate `at=inside.front offset=0` is at a corner of the front wall, so the voxel inside it belongs to the neighbouring wall; use an `offset=` from 1 to 3 to reach an interior voxel. Its signal binding still reaches the netlist, with no plate placed to drive it
  ```

  A struct with a `size` below 3 on either axis has no interior at all, and the reason names every
  such axis along with a corner offset, so one edit fixes both. The wall ring is decided from the
  footprint whether or not a `walls` member paints it, so the rule also refuses `offset=0` on a
  struct with only a `floor`, and at `y=0`, where the corner cell is floor under the side wall
  rather than the wall itself; neither overwrote a block before, and both now warn and place no
  plate. The reason says the cell belongs to a wall only at a row the walls paint. `spec/redstone`
  now states the rule. `examples/redstone-door.crn` and `examples/crossbar.crn` placed their inside
  plate at `offset=0` and now use `offset=1`, the first interior cell along the front wall.

- *(core,cli)* A `place id=` carrying a path separator chose where the compiler wrote. The id is
  the artifact's file name, and only `.`, `:`, whitespace and the empty id were refused, so `/`
  passed `check` and `compile` joined the id onto `--out` as a path. An absolute id replaced
  `--out` altogether:

  ```
  site s:
    place id="/tmp/elsewhere/hut" use=hut theme=t at=origin
  ```

  ```console
  $ cairn compile escape.crn --edition java --out out
  wrote /tmp/elsewhere/hut.nbt
  ```

  A relative id such as `sub/hut` wrote into `out/sub/` when it existed and failed with a bare I/O
  error when it did not, and an existing file at the destination was replaced like any other
  artifact. `/` and `\` are now `E_INVALID_PLACE_ID`, on every platform, and the row is dropped:

  ```
  escape.crn:3:1: warning[W_UNUSED_DEF]: def `hut` is never referenced by a `place use=hut`
    note: remove the def, or place an instance via `site ... place use=...`
  escape.crn:10:3: error[E_INVALID_PLACE_ID]: `place id=/tmp/elsewhere/hut` in site `s` is not a usable id: it contains `/`
    note: a place id becomes part of the `site::<site>::<place>` scope key and the stem of the artifact file written into `--out`, so it must be non-empty and free of `.`, `:`, `/`, `\`, and whitespace; rename it with letters, digits, and `_` (`home1`, `north_tower`)
  ```

  The `W_UNUSED_DEF` is a side effect of dropping the row, as it already was for an id carrying `.`
  or `:`. `compile` also refuses any artifact whose file name is not a single plain name, or that
  carries `:`, before it writes anything, so a later source of file names that skips the id rules
  cannot reopen this on any host. A lockfile an earlier build wrote from such an id holds it in
  `placements`; the next `compile` now warns that the existing lockfile could not be read, names the
  forbidden character, and replaces the lock without comparing against the target it recorded.

- *(core)* An argument whose value was present but unreadable was built as if it had been left
  off, and nothing said so. A window's `sym=`, an eave stair's `facing=` / `half=` / `shape=`, and a
  `place`'s `gap=` each read a value of the wrong shape as "absent" and used the default:

  ```
  window side=front offset=1 y=1 size=1x1 sym=yes mat_slot=glass       # no mirror
  stair kind=stairs side=front half="bottom" mat_slot=eave             # half=top
  place id=b use=box theme=t east_of=a gap=wide                        # gap=0, walls touching
  ```

  `spec/lint` "Error vs warning" calls this an unreadable value and gives it `W_IGNORED_ARGUMENT`,
  as `roof overhang=` already had. Each of these now raises it on the value itself, naming the key,
  the value as written, and what was built instead:

  ```
  s.crn:3:47: warning[W_IGNORED_ARGUMENT]: `sym=` must be `true` or `false`, not identifier `yes`; the value was ignored
    note: the window is drawn without its mirror, as `sym=false` would draw it
  ```

  The finding is raised whether or not the member is then built, as the `overhang=` one already
  was. A window, stair or `place` row refused further on reports its unreadable values beside the
  refusal, with a note saying it is not built either way, so one compile names every repair. A row
  refused because its origin leaves the range says only that it is not placed at `gap=0`, the
  value that origin was worked out with. An unknown bare identifier (`half=sideways`) still defers
  the stair, as before. Like the rest of block-array lowering, these findings come from
  `cairn lower`, `compile`, and a `check` given `--edition` / `--target`; a plain `cairn check`
  and the language server do not reach them.

  A `place` origin also saturated at the edge of `i32`, so `gap=3000000000` moved nothing and
  `gap=2147483647` followed by another `east_of=` row stacked the two on one coordinate. A row
  whose origin works out past that range is now refused with `W_DEFERRED_MEMBER`, naming the axis
  and the value, and a row placed relative to it is refused with it. The refused row still reports
  every finding its body raises — an `E_INCOMPATIBLE_MATERIAL` or `W_NO_THEME_BOUND` is a defect in
  the `def` or theme, and lowering the body takes nothing from the origin, so each is the finding a
  placed row would have raised. The `roof overhang=` finding's message now also names the value
  that was written.

- *(core)* A theme selector row's bindings were matched, recorded, and never read, and nothing said
  so. The opening example — `examples/cottage.crn`, both READMEs, the tutorial and the landing page
  — carried `window[class=small] -> frame=@spruce_wood`, and the cottage built byte for byte the same
  with that row, without it, with `frame=@diamond_block` and with `frame=@no_such_block`, all at
  exit 0. Selecting on a key also hid that key's own `W_IGNORED_ARGUMENT`, on the grounds that the
  selector made something read it.

  `spec/materials-themes` now says selector bindings are reserved: which keys a row may bind, and
  what each paints, is not specified, and no lowering reads one. Until it is, each binding on a row
  whose keyword the compiler knows is reported as an unreached key, whatever its key or value, and
  whether or not the row matched or its theme was applied. A row with an unknown keyword gets
  `E_UNKNOWN_KEYWORD` alone. For a file `window.crn` whose third line is that row:

  ```
  window.crn:3:32: warning[W_IGNORED_ARGUMENT]: `frame=` is bound by a theme selector on `window`, and no pass lowers a selector's bindings yet; the value was ignored
    note: the build is the same with this binding or without it; delete it, or the whole row if it binds nothing else, or keep it and expect no effect until selector bindings are lowered
  ```

  A binding's value is not resolved as a block, because what the key would paint is not specified:
  `frame=@no_such_block` gets exactly that warning, with or without `--target`, and no binding
  makes `check`, `compile` or `info` exit 1 or takes a version out of `info`'s buildable targets.
  A member's unread key (`window shape=`) and a key its sibling argument routed past
  (`roof kind=gable slope_to=`) are reported whether or not a theme selects on them, since the match
  builds nothing. `E_DUPLICATE_SELECTOR`'s note no longer says a member reads the later row's
  binding; it says the merge keeps it and that neither value is built. The row is gone from the
  opening example until a binding has an effect.

- *(core)* A `connect` row whose port could not be placed printed every contract a port has and
  left the author to pick theirs. The port lookup answered each of its refusals with the same
  `None`, so the row had nothing to branch on:

  ```
  hut.crn:15:3: warning[W_DEFERRED_MEMBER]: walkway `a.trim ↔ b.e` was skipped because port `a.trim` could not be placed
    note: a `door` port requires `side=front|back|left|right` and `at=center|left|right`, with the row it opens at — ...
    note: a `window` port requires `side=front|back|left|right`, plus `offset=` / `y=` / `size=WxH` that fit inside the wall ...
    note: both roles are cut into masonry, so the port's `def` needs a `walls` member that paints ...
    note: stair / roof / other member roles cannot anchor a port yet — declare the port on a door or window instead
  ```

  One of those lines was the finding — `a.trim` is a `stair` — and nothing else in the build said
  so, because the stair itself lowers clean. The lookup now says which rule it refused on, and the
  row prints that one, pointing at the member's line:

  ```
  hut.crn:15:3: warning[W_DEFERRED_MEMBER]: walkway `a.trim ↔ b.e` was skipped because port `a.trim` could not be placed
  hut.crn:9:3:   note: `a.trim` is a `stair`, and only a `door` or a `window` can anchor a port (`stair` ports are reserved) — declare the port on a door or window instead
  ```

  The other reasons carry what the author wrote or what the check measured: `side=frnt`,
  `at=middle`, the window argument that is missing or ill-shaped, `offset + size.w` against the
  wall's length, the rows a window wants against the rows the walls occupy. A row with two bad
  ports gets a note for each, in row order. Where the fault is the member's `side=`, argument or
  masonry, the member's line carries its own deferral too, which the note says, so the two findings
  read as one fault.

  The door's `at=` and the window's `offset=` / `y=` / `size=` are now read once, by the same
  function for the cut and the port, and each refusal is worded from that one reading. Before, a
  `door id=e side=front at=3` was told two different things about the same `at=`:

  ```
  t.crn:6:3: warning[W_DEFERRED_MEMBER]: door without `at=` is not yet supported (use `at=center | left | right`)
  t.crn:6:3:   note: `a.e` is a door whose `at=` is not one of center, left, right (numeric offsets are reserved); the member says so on its own line too
  ```

  Now both are built from one clause:

  ```
  t.crn:6:3: warning[W_DEFERRED_MEMBER]: door has an `at=` that is not one of center, left, right (numeric offsets are reserved) — use `at=center | left | right`
  t.crn:6:3:   note: `a.e` is a door that has an `at=` that is not one of center, left, right (numeric offsets are reserved); the member says so on its own line too
  ```

  A window's `y=abc` or `size=3` is likewise reported as ill-shaped rather than missing, on both
  lines.

  Writing the refusals down also turned up rules the port got wrong:

  - A `window` with no `offset=` is cut at offset 0, but the port refused it and dropped the strip
    beside a window that was there; it reads `offset=` the way the cut does now.
  - A `window` the cut deferred for a reason the port does not read — `repeat=0`, `repeat=abc`,
    stamps that run past the wall, `repeat=` with `sym=true`, or a `mat_slot=` that resolves to no
    block — still anchored a walkway, which ended against a wall that was never opened. A port now
    anchors only on an opening the build actually cut, and the note says the opening was not cut
    and where the reason is.
  - The last step of the lookup, one block out from the wall, was the one sum left unchecked; it is
    refused as out of range like the others.
  - A window whose last row does not fit a `u32` was described as `rows
    y=4294967295..=4294967294`, a range that ends before it starts, on its own line and on the
    note. Both now say its rows run past the highest row a build can address.

- *(tree-sitter)* A size separator with no digit after it was accepted by `cairn-lang-core` and
  refused by this grammar ([#270](https://github.com/kage1020/Cairn/issues/270)):

  | source | core | grammar |
  | --- | --- | --- |
  | `"struct s size=3x3\n  floor size=2x 2\n"` (and its CRLF spelling) | Accept | **Reject** |
  | `"struct s size=3x3\n  floor size=2x\n"` | Accept | **Reject** |
  | `"struct s size=3x3\n  floor size=2x"` (end of file) | Accept | **Reject** |
  | `"struct s size=3x3\n  floor size=2xx\n"` | Accept | **Reject** |
  | `"struct s size=3x3\n  floor size=2x f\n"` | Accept | **Reject** |
  | `"struct s size=3x3\n  floor a=[2x 2]\n"` | Accept | **Reject** |

  All of them now parse. `floor size=2x-1` and a header's `struct s size=2x 2` stay refused by
  both.

  The reference lexer reads `2x 2` as three values — `2`, `x`, `2`, the reading `size=2 x 2`
  gets — because `scan_number` only takes an `x` as a separator when a digit follows it. The
  grammar's separator is an external token, and its scanner branch took the `x` on sight, so the
  row entered `size_literal` and then failed it for want of a height. The branch now looks at the
  character behind the `x` and declines where it is not a digit, so tree-sitter's own lexer reads
  the `x` as an identifier and the row parses the way the reference parser parses it. The source
  is still refused, one layer later and the same way on both sides: `cairn check` reports
  `E_TYPE_MISMATCH_SIZE` on the bare `2` handed to `size=` and `E_UNEXPECTED_POSITIONAL` on the
  two values behind it. `9 x 7` and `9 x7` stay refused, and `2x2y` and `2x2x9` stay listed as
  divergences in the direction they were. The entry leaves `KNOWN_DIVERGENCES` for the fixture
  table, with every row above beside it.

- *(tree-sitter)* An over-indented line took the line in front of it down with it in an editor's
  error recovery ([#272](https://github.com/kage1020/Cairn/issues/272)):

  ```
  "theme t:\n    walls b=2\n"

  before: (source_file (ERROR (identifier) (ERROR) (identifier) (identifier) (integer) (ERROR)))
  after:  (source_file (theme_decl name: (identifier)) (ERROR (identifier) (identifier) (integer) (ERROR)))
  ```

  The scanner read one line ahead of every line break and withheld the break when the line behind
  it had an odd indent or jumped more than one level. `_line_start` already refuses both where
  they stand, so the lookahead decided no verdict — across 4000 random layouts none moved — only
  where the error went, and on the break it swallowed the header meant to be protected. It is
  removed, and the break branch consumes the break and nothing else. On the same 4000 layouts
  219 recovery trees change: 24 keep more declarations, directives and rows outside an `ERROR`,
  2 keep fewer — both runs of illegal lines where what was kept was a header the file had
  indented under another — and the rest keep the same amount in a different shape. Which files
  are refused does not change.

- *(redstone)* The dust budget restarted at every cell, including the two that pass signal strength
  through rather than restoring it. A Bedrock OR is a dust merge, and a Java comparator AND never
  outputs more than its rear input carries, so the dust into either of them and the dust out of it
  count as one run against the attenuation limit, though the cell stands between them. The delay
  pass measured each segment on its own, and four plates combined into one door through three
  such cells were legalized with no repeater anywhere. From `cairn synth --stage crossing`:

  ```
  logic sig.open = sig.a or sig.b or sig.c or sig.d
  ```

  ```
  {"driver":{"kind":"cell","index":2},"pad":{"x":19,"y":0,"z":0},"wire_length":15,"local_delay_ticks":0}
  ```

  Every segment was at most 15 blocks, and the run from `sig.a`'s pad to the door is over 20, so
  the door never opened. `EditionCell::regenerates` now says which cells restore strength, and the
  limit is counted from the last block that did: each net starts with the dust its source has
  already spent, which is the most any one input spent on its way in — the pass does not track
  which input of a comparator is its rear, so it takes the one that spent the most. Each cell that
  passes strength on gets a budget, the most dust it can be reached over while the wire past it
  still reaches every sink, so a repeater the run needs goes on the wire out of the cell when there
  is room there and on the wire into it when there is not. The door above now gets its repeater at
  `(11,0,1)`, on either edition:

  ```
  {"driver":{"kind":"cell","index":2},"pad":{"x":19,"y":0,"z":0},"wire_length":15,"local_delay_ticks":1,"buffer_coords":[{"port":"out","coord":{"x":11,"y":0,"z":1}}]}
  ```

  A chain of comparators sharing one sensor now takes repeaters on the wires between the cells as
  well, and the ones on the shared trunk stand closer together than 15, because every cell it
  feeds passes what it receives on down the chain. Where no coord near enough to such a cell can
  hold a repeater, `E_ATTENUATION_LIMIT` says that, naming the cell by its index and how much
  dust it can spare, rather than that every coord turns; a cell whose own wire out has no room is
  refused on its own net.

- *(redstone)* A buffer repeater could stand beside dust of its own net that its tree does not link
  to it. A repeater joins only the blocks behind and in front of it, so the strand beside it was cut
  off from the trunk. Two sinks in a column at `(58,0,2)` and `(58,0,4)`, fed along `z = 0`, put the
  last repeater before the turn on `(57,0,0)`, beside the branch that steps back through `(57,0,1)`
  to get round the nearer sink. A coord with another coord of its net on one of its six faces — one
  its tree does not link to it — no longer holds a repeater, so that one now stands on `(56,0,0)`.

- *(redstone)* A buffer repeater was put on whatever coord stood 15 steps along its route, whether
  or not a repeater could work there. A repeater reads the block behind it and drives only the
  block in front of it, at its own height, so it carries a signal only where the wire runs straight
  through a coord at one height and nothing branches off. Two doors on one plate, one straight down
  the row and one a row over past the first door's pad, share the wire as far as `(15,0,0)`, where
  it forks; both outputs of `cairn synth --stage crossing` named the fork, and the pass exited 0:

  ```
  "pad":{"x":16,"y":0,"z":0},"wire_length":16,"local_delay_ticks":1,"buffer_coords":[{"port":"out","coord":{"x":15,"y":0,"z":0}}]
  "pad":{"x":16,"y":0,"z":1},"wire_length":17,"local_delay_ticks":1,"buffer_coords":[{"port":"out","coord":{"x":15,"y":0,"z":0}}]
  ```

  A turn exactly 15 steps along, or the step where a route climbs to or drops from the bridge
  layer, took a repeater the same way. The repeaters are now placed on each net's routed tree
  rather than per sink: where the signal would run out, the repeater stands on the last coord
  before that point with the wire straight through it and no branch. When the point is a fork,
  that coord is on the trunk, so one block still feeds every sink past it — both doors above are
  fed by `(14,0,0)`. A repeater moved earlier leaves a longer run ahead of it, so a route can now
  take one repeater more than its length alone implies; the delay pass and the crossing pass each
  work the placement out by the same rule from the same routed tree, so the ticks one charges and
  the blocks the other lays remain one number. A stretch of dust past the limit with no coord a
  repeater can stand on is refused rather than laid, naming the node the signal never reaches.
  Unlike the first block, this one does not come from a `.crn`: it is a scope built by hand at
  the routing pass's input, a gate at `(9,0,9)` fenced by two diagonal lines of gates so that the
  router's only way to it is an 18-block staircase:

  ```
  error[E_ATTENUATION_LIMIT]: routed netlist for struct `stairs` routes sig.a so that the signal leaving (0,0,0) runs out before (8,0,8), past the attenuation limit of 15 blocks of dust, and never reaches cell #0: every coord between the two turns, climbs or branches — a buffer repeater carries a signal only where the wire runs straight through it at one height, so none can stand there
    note: Fix: leave the wire room to run straight at least once in every 15 blocks — a larger `region=` is one way, moving what walls it in is another — or split the logic across several `circuit` blocks
  ```

  The refusal for a segment over the 256-block cap says the chain it would need is "at least" the
  count its length implies, since that count is now a floor.

- *(redstone)* A `circuit region=` inside a very wide struct was routed before anything measured
  it. The reservation takes the floor's extent, so `region=` is as wide as `size=` and the actuator
  pad lands at `x = width - 1`; stage 2 laid a wire out to it one coord at a time, stage 3 rebuilt
  the same trees to measure them, and stage 3 was what refused the result against the attenuation
  cap. The answer was right and a four-million-wide floor took over a minute of a debug build to
  give:

  ```
  struct big size=4000000x4000000
    ...
    circuit region=floor void=3
  ```

  The cap is on the routed segment, and the straight line between two coords is a floor on every
  route between them — it is the router's own search heuristic, admissible for exactly that reason.
  A sink further from its driver than the cap therefore has no route any stage would accept, and
  the routine all three passes call to lay their nets now says so before laying one. Same code,
  same sink named the same way, 4 ms instead of 72 s:

  ```
  s.crn:15:3: error[E_ATTENUATION_LIMIT]: placed netlist for struct `big` puts output pad #0 3999999 blocks from its driver in a straight line — exceeds the v1 attenuation limit of 256 blocks, and no route between two coords is shorter than the straight line between them
    note: Fix: split the logic across several `circuit` blocks, or reserve a `region=` whose pad column sits within the cap of the cells it serves — a larger reservation cannot help, because the straight line between these two is already over the cap
  ```

  A floor and not the measure, so it refuses strictly less than the delay pass does and replaces
  nothing. A route is as long as the straight line only where nothing stands in the way: a region
  256 wide puts its pad 255 blocks from the driver and routes 257 to get there, which is over the
  cap and not over this, and the delay pass is still what catches it. What moved is the shape whose
  distance alone is already hopeless — those are refused at `--stage route` now rather than at
  `--stage delay`.

  The fix line differs from the delay pass's for the same reason. "Enlarge `region=`" is the repair
  when a route is long because it had to go round something, and room to go straight shortens it.
  Nothing shortens a straight line, and for the shape that raises this most often — a reservation
  as wide as the `size=` it came from — enlarging is the direction that makes it worse.

  **`CircuitRegionReservation::reserved_area` saturates** rather than overflowing. It is
  `width * depth * void` in a `u64`, which holds the product of two `u32`s and not of three:
  `u32::MAX` squared is within a rounding error of `u64::MAX`, `2^33 - 2` short of it, so any
  `void` above 1 can carry it over. The workspace sets no `overflow-checks`, so what that cost
  depended on the build, and the shipped profile had the worse of the two outcomes. A release
  build wrapped silently: `size=4294967295x4294967295 void=3` wrapped to ~1.8e19, which no
  caller distinguishes from a real reservation, and the run exited 0 printing a netlist. Where
  the product is an exact multiple of `2^64` it wrapped to **zero** instead —
  `size=2147483648x2147483648 void=4` is the smallest such shape — and dividing by that zero in
  the congestion test took the process down. One stage before any of the above, and a `cairn
  synth` away; the reason it went unnoticed is that every reservation in the corpus has a width
  whose square fits comfortably under.

  `cli_hostile_dimensions` covers the place-and-route passes now. Its existing rows run `parse`,
  `check`, `lower`, `info` and `compile`, none of which routes, so a reservation as wide as a
  hostile `size=` was measured by nothing; the new row puts the same widths to
  `synth --stage route` under the suite's 30-second deadline, and it was the largest of them
  that found the overflow above.

- *(redstone)* The three place-and-route passes each asked one routine what coord a `NetRef`
  names, and the routing pass answered two shapes differently from the other two. A `NetRef::Cell(j)`
  past the end of the cell list was a `debug_assert!` there and a `panic!` in delay and crossing,
  so a release build rooted that net at the **last** cell's coord instead — and what that costs
  grew when routing began laying a path rather than a length, so a net rooted at the wrong coord
  lays its dust down the wrong corridor, and the occupancy set, the crossing detection and every
  buffer coord inherit it. It then panicked one stage later anyway, which is what the leniency
  bought: a wrong layout and the same crash.

  A scope carrying cells but no `circuit region=` reservation was the same asymmetry one screen
  up. Routing asserted in debug and in release handed the scope on unrouted, with no diagnostic;
  the delay pass met it next and refused it there, naming its own stage. What each pass writes is
  promised by the producer↔variant table on `PlacementPhase` after its own stage, so the pass that
  cannot write it is the pass that says why. All three now do, with the wording they already
  shared:

  ```
  error[E_NO_CIRCUIT_REGION]: placed netlist for struct `s` reached routing carrying cells or output drivers but no `circuit region=<label> void=<N>` reservation — the placement pass should have elided this scope
    note: Fix: add a `circuit region=<label> void=<N>` line to the enclosing scope, or run `--stage placement` first to see the underlying error
  ```

  **`NetRef::Input(i)` is now bounded too**, in all three. It never was: `input_pad(i, region)`
  answers for any index, saturating `z` at `depth - 1`, so an index past the netlist's input list
  got a coord that stands in no block the pass emitted and the router routed to it. That
  saturation is deliberate where the index is real — more sensors than rows is a collapsed pad
  row, which every stage refuses as `E_ROUTE_CONGESTION` — and it is the absence of a bound above
  it that let an index the netlist never had borrow the same answer.

  ```
  NetRef::Input(1) out of range (inputs.len()=1) — netlist invariant broken by caller-side hand-built IR
  ```

  Both are asserts rather than diagnostics because no edit to a `.crn` produces them and none
  repairs them: a `cairn` run reaches these passes only through the netlist pass, which builds
  both lists. What reaches them otherwise is a caller assembling the Placement IR itself — an
  in-crate test, or a library consumer calling `compile_routing`, `compile_delay` or
  `compile_crossing`, all of which the crate root re-exports.

- *(redstone)* A reservation too shallow to hold its pad row was refused by the routing pass and
  by neither of the two stages after it. The pad column's `z` saturates at `depth - 1`, so a
  region one row deep lands the actuator pad on a cell body or on another pad. Routing caught
  that in its own occupancy seed; the delay and crossing passes rebuilt the same block list, built
  a router over it and laid nets against it without ever asking.

  A `cairn` run cannot see the asymmetry: routing runs first and elides the scope, so the later
  stages never meet one. What reaches them is a caller that assembles the Placement IR itself —
  an in-crate test, or a library consumer calling `compile_delay` or `compile_crossing`, both of
  which the crate root re-exports. What came out then was not a wrong diagnostic but a plausible
  circuit: two blocks on one voxel is a net whose source and sink are the same coord, so the wire
  length is small, the tick count is under every cap, and the dump reads as a layout that works.

  The refusal now sits beside the stranded-sink refusal it is the sibling of, in the routine all
  three stages already call to lay their nets. Both findings are `E_ROUTE_CONGESTION` and only one
  comes out, so which one is now stated rather than incidental: the pad row first, because the
  stranded sink is a symptom of the same shortage and the shared code leaves an author nothing
  else to tell them apart by. Its fix line also stops disagreeing with the placement pass's, which
  refuses the same shape one stage earlier: `depth >= max(inputs, outputs)`, one row per sensor or
  actuator, not that plus one.

  **Two cells on one coord now panic** where they used to pass all three stages in silence. That
  is the same failure — one voxel, a zero-length net, a plausible dump — but no `size=` repairs
  it, because a cell's coord comes from its topological index rather than from the reservation.
  It is an IR the caller built wrong, so it asserts, as this crate already does for a broken
  topological invariant. Nothing the pipeline produces can reach it; a caller hand-building a
  scope with two cells on one coord gets a panic naming the coord instead of a circuit that
  looks fine.

- *(formats,docs)* `cairn-lang-formats`' README named 13 of the 36 items the crate root
  re-exports. The `## Public API` table is what crates.io shows as the answer to "what can I
  call", and it had been answering with about a third of it — every `registry` type, both
  `load_builtin_*` entry points, `supported_list`, `UnsupportedTarget`, `write_compound_gzip`,
  `OutputExt`, `Compound`, `ParityNote`, `StateTranslation`, `BedrockStateError`,
  `InvalidPalette`, `PortabilityCounts` and `PortabilityReport` were absent. The table now names
  all 36.

  Thirteen rather than the seventeen a name-only count gives, because four of the spans were not
  paths at all. Four rows named a second item with the module dropped
  (`data_version::JavaTarget` / `resolve_java_target`), and one of those four —
  `portability::portability_for_java` / `_for_bedrock` — named it with a suffix that is not a
  symbol. Every span is now a full `module::item` path, which also split the portability pair
  into two rows: they do not return the same type, and one sentence for both had been saying they
  did.

  **What the heading means is now written down.** The crate root's `pub use` re-exports, and
  nothing else. An item that is only `pub` inside a module — `registry::AliasCatalog`, anything
  under `registry::blocks` — is deliberately off the table. Both READMEs say so, and
  `CONTRIBUTING.md` and `CONTRIBUTING.ja.md` say it beside the rule that now counts all four
  crate-README inventories as guarded rather than two.

  A test holds both tables to it in either direction, so a `pub use` added without a row fails
  `cargo test --workspace` and names the item, as `cairn-lang-core`'s module table and
  `cairn-lang-cli`'s subcommand table already did. `cairn-lang-nbt`'s table was exact before this
  change and still is; it is guarded now because staying correct by memory is what the other one
  was also doing until it stopped.

- *(core)* A `def` member's lowering diagnostics were reported once per placement. Lowering
  voxelises a def body once for every `place` that instantiates it, and a finding about the def —
  or about the theme `slot` line the def reads — came back on each walk, byte for byte the same:

  ```
  dup.crn:3:16: error[E_INCOMPATIBLE_MATERIAL]: `gable` roof derives `facing` / `half` / `shape` from the geometry and `minecraft:spruce_planks` is not a stair, so those states have nowhere to go
    note: bind the slot to a `*_stairs` material — the registry pack's `roof.dark_wood`, ... all resolve to one
    note: reached through `mat_slot=roof`, so every member reading that slot has it too
  dup.crn:3:16: error[E_INCOMPATIBLE_MATERIAL]: ...the same three lines again...
  ```

  Three placements made three copies on one line, and the second note is the sentence that makes
  the repetition pointless — the finding is anchored on the theme's slot value precisely because
  every member reading that slot has the same problem for the same reason. `E_UNKNOWN_ID` under a
  pinned `--target` multiplied identically, being about a resolved id and the target it was weighed
  against, neither of which the placement changes.

  A lowering diagnostic's identity is now the diagnostic: code, span, message, notes and data. Two
  findings that agree on all of them are one finding reported twice, and the repeat is an artifact
  of how the pass walks rather than anything the author can act on. The rule is stated once, where
  the pass already decides what it reports, rather than per code — the `(member, slot, theme)`
  triple `resolve::resolver` keys its own ledger on is a claim about one finding, and lowering has
  two codes that would each need their own.

  **This is not only about placements.** `E_INCOMPATIBLE_MATERIAL` is anchored on the theme's slot
  value rather than on the member, so two `struct`s — or two `def`s — reading one bad slot were
  two findings on one line and are now one. That is the anchor being taken at its word: the fix is
  the slot line, and the finding's own note already says every member reading that slot has it too.
  A source with no `place` in it at all can see this change.

  What the rule keeps apart is what says it is the right one. Two themes binding the roof slot to a
  non-stair are two findings, even when they bind the *same* non-stair, because they are two lines
  to edit. A `gable` roof and an eave `stair` reading one slot are two findings on that one line,
  because they carry their states from different places and the messages say so. Two `place` rows
  that lost their origin earn the same warning twice — identical text, two rows to fix — kept apart
  by their spans alone. And one `walls` row overwriting two earlier ones earns two
  `W_PHASE_CONFLICT` warnings that agree on everything except which member each note points at.

  One message had to change for the rule to hold. A `mat_slot=` that resolves to nothing now names
  the theme it was read against:

  ```
  variants.crn:17:3: warning[W_DEFERRED_MEMBER]: `gable` roof's `mat_slot=` did not resolve to a block id under theme `alpha_java`; it falls back to `minecraft:spruce_stairs`
  ```

  Without the theme, two placements under two sibling-variant themes wrote the same sentence on the
  `def`'s shared member line, and repairing one of them changed nothing the author could see. This
  is the arm where the resolver stays deliberately silent — a slot only the `_bedrock` sibling
  declares is softened until a pin picks a variant — so on an unpinned `cairn lower` this pass is
  the only reporter.

  The resolver keeps its ledgers. There the answer is not byte equality: sibling-variant softening
  lets two resolutions of one body judge a slot differently, so a resolution that stayed silent has
  to leave the next one free to speak.

- *(website)* 217 links on the documentation site were 404. Every cross-chapter link in the spec was
  written bare-relative (`[Lint](lint)`, 255 of them), Astro emits an extensionless href verbatim,
  and the site canonicalises to a trailing slash — so a link written in `spec/syntax.md` was served
  from `/spec/syntax/` and resolved to `/spec/syntax/lint`. The 38 that worked were the ones on an
  `index` page, where the file's own directory and the page's URL happen to coincide.

  Every internal link is now root-absolute with a trailing slash (`/spec/lint/`, `/ja/spec/lint/`),
  which is the only form that survives: Astro rewrites a link's href in neither direction, with or
  without an `.md` suffix, so what is written is what ships.

  Two checks now hold it, and neither existed. `starlight-links-validator` runs as a build hook,
  after the pages exist, and resolves every link and every `#anchor` fragment — across pages as well
  as within one — and refuses a relative link outright, because on this site a relative link is a
  broken link. `astro check` type-checks `astro.config.mjs` and everything under `src`: the project
  had no `check` script and no `@astrojs/check`, although the config opens with `// @ts-check` and
  carries a `@type` annotation for the sidebar. On its first run it reported that the annotation
  names a type the installed Starlight does not export (`@astrojs/starlight/schema` has no
  `StarlightUserConfig`; it is `@astrojs/starlight/types`), so the sidebar had been unchecked either
  way. Fixed in the same change.

  CI runs `pnpm check` before `pnpm build`. Neither subsumes the other: the build type-checks
  nothing, and the checker renders no page, so it cannot see a link.

- *(docs)* `spec/versioning-editions` described `cairn info`'s `registry compatibility` row as a
  derivation — "the intersection of `since`/`until` over the used tokens and states" — which
  nothing computes. The row reads back the unscoped floors the file and its instantiated parts
  declare, and reports `latest` as the upper edge; the shipped packs carry no `since` / `until` for
  an intersection to be taken over.

  The gap is visible in one run. This source declares a floor every supported version clears, and
  uses a block Java gained in 1.21.4:

  ```text
  $ cairn info hut.crn --editions java           # `@requires version>=1.20.4`, `@pale_moss_block`
  registry compatibility:  1.20.4 .. latest
  edition portability:     Java: portable: 2  degraded: 0  unsupported: 0
  buildable targets:       Java: 1.21.4 (1.20.4, 1.21 refuse)
  intended targets:        (none declared)
  semantic-sensitive:      (none)
  ```

  `1.20.4 .. latest` reads as an answer about which versions build, and the row two below disproves
  it — with `1.20.4` itself among the refusals. The declared floor is not wrong; it is answering a
  different question, and the spec said it was answering this one.

  The spec now says what it does. Axis 1's entry in the section on the three answers to "which
  version is it for?" names the declared range, and a new "The `registry compatibility` row"
  section sits beside the two the other rows already have: what feeds `Vmin` (the `@requires`
  headers *and* the `requires` line of every `def` and `theme` the build instantiates), where
  "strictest" is only a comparison of labels, the two causes of `0.0`, why `Vmax` is a literal, the
  run above, and why the declared floor stays a row of its own rather than being folded away — it
  is an *input* the author wrote, bounding what `cairn compile --target` accepts, where `buildable
  targets` is an *output* about the packs that ship. `E_REQUIRES_CONFLICT` stays reserved for the
  day the two can be compared. The ja mirror follows it.

  That per-version answer is also the shape an intersection could not take: it is per edition, and
  it need not be contiguous, so `[Vmin, Vmax]` would claim a gap it cannot see. So the derivation
  the spec promised is already in the report, two rows down.

  No behaviour changes. `info_8b_the_declared_range_is_not_an_answer_about_which_versions_build`
  holds the claim against the shipped packs — including that the row's own lower edge is among the
  versions the build refuses — and the stale description is cleared from the places it survived
  outside the spec: `version_axes.rs`'s module doc, which still called axis 1 the intersection, the
  `cairn info` renderer, `--help`, and the CLI crate's README.

- *(docs)* `spec/lint` "Machine-readable payload" said a run-level refusal is reported on stderr and
  by the exit code, and stopped there. It did not say what a `cairn check --format json` consumer
  does with that, and the run it describes looks like a pass with a bad exit code:

  ```console
  $ cairn check partial.crn --edition java --target 1.21.4 --format json
  [ { "code": "W_STRUCT_NO_SIZE", "severity": "warning", ... } ]
  error[E_PARTIAL_BUILD]: partial.crn: 1 of 2 requested scopes did not lower; ...
  $ echo $?
  1
  ```

  The question of whether a lost scope (`E_PARTIAL_BUILD`) or an unshipped `--target` should get a
  machine-readable form is now settled in the spec, not left open: it stays prose. Neither refusal
  is a finding at a span, and `check`'s array is a document downstream tooling already reads with
  `line` / `col` required, which is how `info`'s palette refusal was settled too. Stderr is prose
  for a person and not part of the contract. What the spec adds is the rule a consumer can apply
  without it: an exit of `1` over an array with no `"severity": "error"` element is a run-level
  refusal, down to a `[]` over a clean source. No other failure reads that way — a source that does
  not parse is an array carrying `E_PARSE`, and a source that cannot be read writes no document at
  all. The rule runs one way only: a refusal on a run that also has error-severity findings reads
  like any other error failure, and the refusal is said only on stderr. The ja mirror, the CLI
  crate's README and `cairn check --help` say the same.

  No behaviour changes. One test drives both refusals over sources whose own findings are warnings
  at most, pinning each row's array — `W_STRUCT_NO_SIZE` for the lost scope, `[]` for the unshipped
  target — and another pins that a non-UTF-8 source exits 1 with nothing on stdout.

- *(core)* A `-> value` tail on a member that cannot emit a signal was silent through `check` and
  `compile`:

  ```
  struct s size=5x5
    walls height=3 mat_slot=wall -> sig.a
  ```

  The wall was built, the tail went nowhere, and `sig.a` was left emitted by nothing. The rule that
  refuses this lived in `cairn-lang-redstone`, which only
  `cairn synth --experimental-logic-synth` reaches, so the one pass that knew better was the one
  pass an author was least likely to run.

  `SENSOR_HOSTS` moves into `cairn-lang-core` beside the per-role argument tables, and a new
  `binding` check pass reports the tail as `E_MISPLACED_BINDING`:

  ```
  s.crn:2:35: error[E_MISPLACED_BINDING]: `walls` cannot emit a signal; only a sensor carries a `-> sig.<name>` tail
    note: move the tail onto a sensor — `pressure_plate` is the sensor keyword the surface accepts today; `spec/redstone` "Signal binding" also lists `lever`, `button`, `daylight`, and `observer`
  ```

  Only the host is asked here, because only the host can be asked without a Logic IR. Whether the
  tail's value names a signal, and whether that signal is driven twice or by nobody, stay in the
  redstone pipeline — so a tail on a `pressure_plate` passes this pass whatever it names. A keyword
  the role table does not know is still left to `E_UNKNOWN_KEYWORD`, which is why `lever -> sig.a`
  is not told its host is wrong: `lever` is a sensor the specification lists and the surface has
  not reached.

  `synth`'s `diag_misplaced_sensor` is gone rather than kept beside it. `cairn synth` gates on
  `check`, so keeping both would print the same sentence twice on one line; what that pass still
  does with such a tail is take the driver out of the scope, so a `logic` line reading the signal
  is not separately told it is undefined. `cairn synth`'s emitted code for a misplaced tail
  therefore changes from `E_LOGIC_MISPLACED_BINDING` to `E_MISPLACED_BINDING`, which is allowed:
  the redstone pipeline is Internal tier per `spec/compatibility`. A misplaced *actuator key*
  remains `E_LOGIC_MISPLACED_BINDING`.

- *(core)* A typo in a member's own `[key=value]` was silent through `check` and `compile`, and the
  value was lost:

  ```
  struct s size=9x7
    walls id=shell mat_slot=wall height=5
    window[clas=outer] side=front offset=2 y=2 size=2x2 mat_slot=glass
  ```

  Both commands exited 0 with nothing to say, and the `class` never reached the member. Selector
  attribute keys are read in exactly two places — the `door` actuator-patch recogniser in
  `block_array::lower` and redstone's binding-key walk in `synth` — and on any other role nothing
  consumed them and nothing judged them.

  The `arguments` pass now judges a member's own selector against the same vocabulary its arguments
  answer to: the role's keys, the universal ones, and whatever the module's `theme` selectors coin
  for that keyword. `window[clas=outer]` is `E_UNKNOWN_ARGUMENT` with ``did you mean `class`?``,
  the same finding `window clas=outer` has always earned, because it is the same defect written in
  brackets. `door[id=front]` is unaffected — `id` is a universal key — and so is a word the module
  genuinely coins.

  What a member's selector *means* is a separate question and stays open: it is carried through
  verbatim, and later passes decide whether one binds a fresh id or references an existing member.
  This check does not need that answer. It asks whether the word is one something in this module
  reads, and that has the same answer whichever way the meaning is settled.

  One thing the fix made visible and left alone: a key in a member's own bracket does not make the
  member *carry* the attribute, so a `theme` row selecting on it matches nothing and is
  `E_THEME_SELECTOR_UNMATCHED`. That is the existing rule, now written down in `spec/lint`
  "Diagnostic codes" beside the rest.

  The `-> value` tail, the other half of #263, is not closed here — see that issue for the decision
  it still holds.

- *(tree-sitter)* A declaration with nothing but layout behind it to the end of the file was
  accepted by `cairn-lang-core` and refused by this grammar. It was the last position in a class
  where every other one already parsed:

  | source | core | grammar |
  | --- | --- | --- |
  | `"theme a:\n\n"` | Accept | **Reject** |
  | `"theme a:\n# c\n"` | Accept | **Reject** |
  | `"struct s size=3x3\n  # note\n"` | Accept | **Reject** |

  "Bodyless" was not the whole of it: a header whose body holds nothing but comment lines has no
  row to absorb the layout either.

  Blank and comment lines after a declaration are crossed by the scanner on the way to the
  construct behind them. At the end of a file there is no such construct, nothing asks, and the
  layout was left with no token that could consume it. A declaration whose body holds a row absorbs
  its own through that body's `repeat1($._newline)`, and a directive through its own, which is why
  this was the one position where it survived.

  A new external token, `_file_end`, closes it: `source_file` ends with an optional one, and the
  scanner emits it where it has crossed layout and found the end of the file. A grammar-level
  `repeat($._newline)` cannot do this. At the end of `source_file` it is ambiguous against the one
  at the start — for a file holding nothing but line breaks the two own the same tokens, and
  `tree-sitter generate` refuses it outright. Making the run reachable only after a declaration
  generates, and then moves the failure: `_newline` becomes valid between a declaration's header
  and the body it opens, which is exactly where the scanner has to cross layout rather than
  tokenise it, and five fixtures with a blank or comment line in front of a body start failing. The
  question is one only the scanner can answer — whether what is left is layout all the way to the
  end of the file — so that is where it is answered.

  The three entries leave `KNOWN_DIVERGENCES` and join the fixture table, with eight more shapes
  beside them: blank and comment lines together, a comment line after a body, the lone-`\r` and
  CRLF spellings, a member row and a nested body in front of the trailing layout, a file that ends
  without a final break, and a trailing line of spaces. The committed differential sweep
  (`SWEPT_LAYOUTS` in `parser_parity.rs`) finds no disagreement in the direction it can assert; it
  found 12 before the fix. That direction is the grammar accepting what the reference parser
  refuses, so a regression back to *refusing* trailing layout is held by the fixtures rather than
  by the sweep — which is why they now cover the depths and the line endings rather than one shape
  of each.

  What the fix spends is the comment. The scanner crosses a trailing comment line as whitespace, so
  it reaches no `comment` extra and becomes no node, and `queries/highlights.scm` does not colour
  it. Declining instead would refuse all four shapes the change exists to accept — after a bodyless
  header there is no `_newline` for the file to end on — so the trees are pinned in
  `test/corpus/comments.txt` and the trade is written down at the arm that makes it.

- *(spec)* `spec/lint` "Diagnostic codes" is titled as the catalog a consumer looks a code up in,
  and listed 32 of the 57 codes `DiagnosticCode::as_str` can render. Twenty-five had no row, and
  seven of those appeared on no spec page in either language — the compiler printed them and
  nothing said what they meant.

  A code is public contract: it is the `code` field of the `--format json` payload, it is what a
  consumer branches on instead of matching the prose, and "Error vs warning" sorts codes into error
  and warning by rules that assume the reader can find the code the rule is about. A code with no
  row is a string nothing can read back.

  The section is now exhaustive, in both languages, and says so. Four tables are new — sites and
  placements, connections and walkways, lowering, and the theme / abstract-token rows folded into
  materials and targets — and six codes that had been named only in the prose of a neighbouring
  row or in the payload table further down (`E_UNKNOWN_SLOT_TARGET`,
  `E_THEME_SELECTOR_UNMATCHED`, `W_IGNORED_ARGUMENT`, `W_DEFERRED_MEMBER`, `W_UNUSED_DEF`,
  `W_WALKWAY_BLOCKED`) have rows of their own, since a mention in someone else's paragraph is not
  what a reader with a code in hand finds. `E_PARTIAL_BUILD` is a seventh of the same kind, raised
  outside `DiagnosticCode` by `cairn compile` and by a pinned `cairn check`, and it gets a row
  too. Where a code's rule belongs to another
  chapter the row says what the code means and links there, rather than restating the rule in two
  places.

  `E_THEME_SELECTOR_UNMATCHED` gets a sentence of its own: it is a warning despite the `E_` prefix,
  the prefix is part of a Stable string and stays as written, and severity is read from the
  `severity` field rather than from the first letter.

  What the claim covers is what a stable command prints. The redstone pipeline's `E_LOGIC_*` /
  `W_LOGIC_*` codes are reachable only through `cairn synth --experimental-logic-synth`, whose
  whole surface is Internal tier, so nothing about those strings is promised and a catalog row
  would state a contract that does not exist. The section says that rather than leaving it to be
  discovered.

  A unit test beside `every_code_renders_its_documented_string` now reads the catalog back and
  fails on a code with no row, in either language. It looks for a table row rather than a mention,
  which is the gap the six above were in, and it finds the section by its *title* — carried per
  language, since the title is translated — so renumbering the spec still touches no Rust, which is
  what `CONTRIBUTING.md` promises.

- *(core)* `W_FUTURE_CAIRN_VERSION` could not fire on the file it explains best. It says a source
  declares a language newer than the build reading it, and it is raised by a check pass — so it is
  absent in exactly the case where the version gap is the whole explanation, because parsing
  precedes every check pass and a source that does not parse reaches none of them.

  A later language that adds a keyword or an argument lands inside the shapes this build already
  parses, and the header's warning sits beside the resulting `E_UNKNOWN_KEYWORD` telling the author
  to weigh it differently. A later language that adds a whole *syntactic form* does not: an
  unrecognised `@directive` and an unrecognised top-level item are both `E_PARSE`, and the author
  got

  ```
  bad.crn:3:1: error[E_PARSE]: unknown directive `@materials`
  ```

  with nothing about the header that would explain it.

  `diagnose_parse_failure` now reads the `@cairn` line out of the source text and attaches a note
  when it names a later version:

  ```
  bad.crn:3:1: error[E_PARSE]: unknown directive `@materials`
  bad.crn:1:1:   note: this file declares Cairn `9999.12`, which is newer than this build (`2026.9.2`); the line this error names may be a form a later Cairn adds
  ```

  Out of the text rather than the AST because there is no AST, and rather than the token stream
  because a source that fails to *lex* has no tokens either — `floor a=%` is the shape the note most
  needs to reach. Only the header block is read, the run of lines at the top of the file before the
  first that is neither blank, a comment, nor a directive at column zero, so a `@cairn` written
  anywhere else is not mistaken for one. A note rather than a second finding, because `spec/lint`
  "Error vs warning" makes `E_PARSE` the one finding a build that does not parse reports, and a note
  keeps that true. In `core` rather than in either front end, so the CLI and the language server
  both carry it.

- *(cli)* `cairn parse --format json` and `cairn lower --format json` wrote nothing to stdout when
  the source failed. The reason reached stderr as prose, so a human was told; a consumer reading
  stdout saw an empty stream and had to guess from the exit code:

  ```
  $ cairn parse bad.crn --format json ; echo "exit=$?"
  exit=1
  ```

  `spec/lint` "Machine-readable payload" says every command taking the flag writes exactly one JSON
  document per input. The two fixed here are the two whose product is a dump rather than a report —
  the AST and the block-array IR — and a failure is not either of those with a hole in it. Both now
  write the document `info` writes where it has no report,
  `{"diagnostics": [ ... ]}`, told apart from the dump by its keys and by the exit code. `lower`
  writes it for a source that does not parse *and* for one that fails a later pass, since the second
  is the other way its stdout came out empty: it refuses to dump an IR built from a source `check`
  rejects, and that refusal now says so on the stream the flag promised.

  Under every other `--format` the findings still read as prose on stderr. `parse` defaults to
  `--format json`, so a bare `cairn parse bad.crn` now reports on stdout as JSON; `--format debug`
  is the prose form.

  Two holes of the same kind are next door and are *not* closed here. `cairn check --format json`
  writes a bare array rather than this document, and its `E_PARTIAL_BUILD` goes to stderr as prose,
  so a pinned run can exit 1 with nothing of error severity in the payload. `cairn info --format
  json` writes nothing at all to stdout on an edition-specific refusal, which "Machine-readable
  payload" has covered since before this change. Both predate it; naming them is what stops this
  entry reading as though every command now holds to the rule.

- *(core)* A `door` asked the wall column *whether* it held any row, where a `window` asked it
  *where*. The two questions differ on one shape, and on that shape the door carved nothing and
  said nothing:

  ```
  struct hut size=5x5
    floor mat_slot=floor
    level id=upper y=6
      walls id=w mat_slot=wall height=4
    door  id=e side=front at=center
  ```

  The walls paint rows 7…10; the door opens at row 1 and painted `AIR` over two rows that were
  already air. The `window` written beside it on the same body was deferred with "the walls occupy
  y=7..=10" quoted back — so the compiler both knew where the masonry was and agreed with a door
  written into a building whose walls start a storey up.

  `carve_door` now asks the column for the course holding the row it opens at, `y_offset + 1`. A
  row inside no course is `W_DEFERRED_MEMBER` naming the row and the rows the walls do occupy, in
  the shape the window's finding already had; a struct with no walls at all keeps its own sentence,
  because "nowhere" and "not here" are different findings. That course is also the cap, replacing
  the check against the struct's highest wall row: a doorway takes two rows where its own course
  has them and one where it does not, so the row above a short course is no longer carved on the
  strength of a taller course elsewhere in the struct. The walkway port asks the same question, as
  `spec/components-editing-sites.md` §9.3.5 requires, so a strip is refused to exactly the doorways
  the openings pass refuses to cut.

  That last part is the one place output changes on disk rather than only in the report. Where a
  `connect` row anchored on such a door, the strip was laid to a doorway that was never carved: its
  `<site>_walkway_<from>__<to>.nbt` is no longer written, the lockfile loses the `walkways:` entry
  for it, and `resolved_ir_hash` moves with the IR. Every `.nbt` for a struct or placement is
  byte-identical — the carve painted air over air — so a rebuild changes nothing an author placed
  in a world except the strip that led nowhere.

- *(docs)* `spec/versioning-editions.md` §10.7 illustrated the `@edition` escape hatch with
  `minecraft:light_block["block_light_level"=15]`, an id that exists on Bedrock 1.21.0 and on
  neither of the other two targets the registry pack ships: 1.21.40 promoted the level into the id,
  so 1.21.40 and 1.21.60 spell that block `light_block_0` … `light_block_15` and carry no
  `light_block` at all. The section is the one place the spec names an id to show that Bedrock
  spells things differently, so the wrong spelling there is the spelling a reader carries away —
  and a source copied from it is refused with `E_UNKNOWN_ID` on two of the three targets.

  The branch is now written for the flattened ids, beside the edition-scoped floor that says which
  of the two shapes it is for, and a new subsection says why the floor belongs there: `@edition`
  picks an edition and not a version, while the id inside it is checked against the one
  `(edition, version)` the compile pinned. Where an edition respells a block inside its own
  supported range, the guard alone does not pin a spelling — and the `aliases` row holding those
  spellings together answers the diagnostic rather than the source, since an answer is the closed
  set and never a pick from it.

- *(cli)* `cairn info --format json` wrote zero bytes to stdout when the finding that refused the
  run came from the strict per-edition dry-run:

  ```console
  $ cairn info split.crn --editions java,bedrock --format json > out.json
  $ echo $?
  1
  $ wc -c < out.json
  0
  ```

  `run_info` refuses a source it has read in four ways. Two route through
  `report_failure_document`, which consults `--format`; the other two returned a bare exit code
  from `edition_rows`, so the format was never asked. Those two — a finding only the per-edition
  pass sees, and a palette the pack refuses — were therefore the refusals a JSON consumer could
  not read, on the one command whose job is showing where the editions diverge. The
  edition-neutral gate unions slot names across a theme's per-edition variants, so the divergence
  is exactly what only the strict pass finds.

  `edition_rows` now gives back the findings rather than an exit code, and the caller writes the
  same `{"diagnostics": [ ... ]}` document the other two paths write. Under `--format json` the
  error-severity findings are held for that document, which is written after every requested
  edition has been walked — so a second edition's finding is still not hidden behind the first.
  `--format text` prints byte-for-byte what it printed before, each finding under the note naming
  the edition that raised it.

  Which pass refused still decides what the document carries, and `spec/lint` "Machine-readable
  payload" now says so rather than leaving it to be read off the code. A neutral refusal puts its
  warnings in the document beside the errors; a per-edition refusal carries the errors alone,
  because the neutral warnings have already been reported as text and a per-edition warning
  belongs to a row the run is about to discard.

  A refused palette names no span in the source and no repair its author could make, so it stays
  prose on stderr in both formats, the way that section already reports a run-level refusal. What
  changes is that the document is written at all: a run refused by the palette alone writes
  `{"diagnostics": []}` rather than an empty stdout. The promise now holds on every path where
  `info` refuses a source it has read. It does not reach the mistakes that exit before there is an
  input to write about — an `--editions` value that is empty or names no edition, and a file that
  cannot be read, all still exit 2 with the reason on stderr.

- *(cli,core)* `cairn info --format json` said an edition could build nothing and never said why:

  ```console
  $ cairn info s.crn --editions java --format json | jq '.buildable_targets[0]'
  {
    "edition": "java",
    "buildable": [],
    "considered": ["1.20.4", "1.21", "1.21.4"]
  }
  ```

  Four different things collapse into that empty list: a floor the edition's version table cannot
  place, a floor every release sits below, a scope that produced no voxels, and a lowering the
  pinned version refused. Which ones held was on stderr as prose — and `--format json` exists for
  the consumer reading stdout, so the row it reads carried the figure and none of the answer. That
  is the problem `unsupported: N` had before `unsupported_entries`, and it is answered the same
  way: the row now carries a `reason` beside the list.

  ```console
  $ cairn info s.crn --editions java --format json | jq -c '.buildable_targets[0].reason'
  {"versions":[
    {"version":"1.20.4","refusal":"below_floor",
     "floors":[{"declared":"java version>=1.21.5","line":2,"col":1}]},
    {"version":"1.21","refusal":"below_floor","floors":[ ... ]},
    {"version":"1.21.4","refusal":"below_floor","floors":[ ... ]}]}
  ```

  `reason` reports every cause that holds, not the first one found. Two of the four are facts about
  the *edition* — identical under every release and settled before any release is weighed — so
  `unplaceable_floors` and `dropped_scopes` are fields of their own; the other two differ between
  releases and sit in `versions` beside them, each entry carrying a `refusal` tag of `below_floor`
  or `lowering_refused`. A shape that had to pick one would send the author back for the next cause
  after each repair, which is the loop this row exists to close: a file can declare a floor this
  edition cannot place *and* use an id one of its releases has never had, and one run has to say
  both.

  Saying both meant weighing the versions even where a floor is unplaceable. That walk used to be
  skipped outright, so such a file reported the floor and nothing else — on stdout *or* stderr —
  and the ids surfaced only after the `@requires` line was fixed and the command run again. It now
  runs and `buildable` is emptied afterwards: what an unplaceable floor costs is the certification,
  not the reader's view of the ids.

  `versions` is a subsequence of `considered` rather than a parallel array — a release with nothing
  against it but an edition-wide answer contributes no entry — so a consumer joins on `version`.
  Each tag carries the pieces of its answer rather than a rendered sentence, the way
  `unsupported_entries` does: a floor arrives as `{declared, line, col, declared_by?}` and a
  refused lowering as the findings themselves, in the shape `spec/lint` "Machine-readable payload"
  already gives them. A `below_floor` entry lists only the floors that refuse *that* version, since
  a module declaring several is a file where the repair is one line and not all of them.

  The same per-floor precision fixes a `note:` that was saying something false. The stderr line
  listed every version some floor refused under *each* refusing floor, so a file with a header
  floor `>=1.21.40` and a `def` floor `>=1.21.60` printed "bedrock 1.21.0, 1.21.40 are below the
  `bedrock version>=1.21.40` this file declares" — and `1.21.40` is not below `>=1.21.40`. Each
  note now names the versions its own floor refuses.

  The `reason` key is absent when a version builds, so an ordinary report is byte-for-byte what it
  was. The exit code stays 0, because an edition that builds nothing is something `info` reports
  rather than refuses, and the text rows are unchanged —
  `buildable targets:       Bedrock: none (1.21.0, 1.21.40, 1.21.60 all refuse)` reads the same for
  all four causes. `spec/versioning-editions` "The `buildable targets` row" documents the payload.
  `spec/lint` "Machine-readable payload" is borrowed for the shape of a finding and otherwise
  untouched: this is a row of a report `info` writes on a run it does not refuse, not a diagnostic.

- *(redstone)* Placement stood I/O pads face to face with cell bodies. The pads step along `z` from
  `0`, so pad #1 stood on the cell row: in the input-pad column against the first cell at every
  width, and in the actuator-pad column against the last cell whenever the row filled the region. A
  pad is a terminal of one net, and the router's one-step rule keeps one net's dust away from
  another's rather than a pad away from a cell, so nothing looked at it. Here the inverter reads
  only `sig.a`, and both of `sig.b`'s pads stood against it — `--stage placement` and
  `--stage crossing` both exited 0:

  ```
  struct s size=3x5
    ...
    logic sig.x = not sig.a
    door[id=d0] opened_by=sig.x
    door[id=d1] opened_by=sig.b
  ```

  ```
  "outputs":[...,{"name":["sig","b"],"driver":{"kind":"input","index":1},"pad":{"x":2,"y":0,"z":1}}]
  "cells":[{"cell":"java_inverter_torch",...,"coord":{"x":1,"y":0,"z":1}}]
  ```

  In a scope with cells the pads now skip the cell row — pad `i` stands at `z = i` below it and at
  `z = i + 1` from it on — so no pad shares a face with a cell at any width the row check accepts. A
  scope with no cells has no cell row, and its pads keep `z = i`. One decision, read by both the pad
  coordinates and the pad-row refusal, says which applies. Skipping the row costs a row of depth
  once an edge carries two pads: the refusal asks for `max(inputs, outputs) + 1` rows in a scope
  with cells, so a region sized to exactly one row per pad is refused with `E_ROUTE_CONGESTION` and
  needs one more. Routed lengths move with the pads: `examples/redstone-door.crn`'s cell is reached
  over 4 blocks rather than 3, and `examples/crossbar.crn` leaves 12 pairs of dust within one step
  across layers rather than 9.

  Listed as a fix under `spec/compatibility` C.4, reading the spec's clearance promise as the
  contract: `spec/redstone` "Place-and-route" promised a clear column between the row and the input
  pads, and pad #1 stood against the first cell. The same sentence sized the row at `2n + 1`
  columns, which leaves no room for that column. This change keeps the sizing, keeps the pads off
  the cells by moving the pads instead, and rewrites the section to the layout as built.

### Breaking changes

- *(core)* `cairn check` passed, and `cairn info` listed every supported version as buildable, for
  a source whose artifacts share a file name, which `cairn compile` then refused at every target. A
  `struct` and a `place` of one name both write `hut.nbt`:

  ```
  struct hut size=3x3
    floor mat_slot=floor

  site s:
    place id=hut use=house theme=t at=origin
  ```

  ```
  $ cairn check collide.crn --edition java --target 1.21.4; echo "exit=$?"
  exit=0
  $ cairn compile collide.crn --edition java --target 1.21.4 --out out; echo "exit=$?"
  error: output filename `out/hut.nbt` collides between scopes `struct::hut` and `site::s::hut`
  exit=1
  ```

  Only `compile` compared the names, after lowering, and its refusal carried no code for a
  `--format json` consumer or a CI filter to match on. The names are now compared once the scopes
  resolve, as `E_OUTPUT_NAME_COLLISION`, so `cairn check` reports it without a `--target`, `cairn
  info` refuses the source instead of certifying it, and `cairn compile` refuses it with the code:

  ```
  $ cairn check collide.crn; echo "exit=$?"
  collide.crn:13:3: error[E_OUTPUT_NAME_COLLISION]: `place id=hut` in site `s` would be written to the same file as `struct hut`
  collide.crn:6:1:   note: `struct hut` is declared here
    note: both would be written to `hut` in the output directory, with the edition's extension, and if both are built, a build can keep only one; rename one of them
  exit=1
  ```

  The same code covers one `id=` placed in two sites, since a placement's file name leaves its site
  out, and two walkways in one site whose names flatten alike (`x_y.entry to z.entry` and
  `x.y_entry to z.entry`).

  Two kinds of source that passed before are now refused. Names are compared ignoring case, so
  `struct Hut` beside `struct hut`, which built as two files on Linux and was refused by `compile`
  alone on macOS and Windows, whose default file systems make them one file, is now refused on every
  host. And the names are compared before lowering, when not every scope lowering will drop is
  known: a walkway whose search area is past the router's cap (`W_WALKWAY_BLOCKED`, not laid) and a
  struct or placement past the volume budget (`W_STRUCTURE_TOO_LARGE`) still count. A source where
  the name of such a scope matches another artifact's (`struct s_walkway_a_entry__c_entry` beside
  `connect a.entry to c.entry` in site `s`) is now refused by `cairn check` with no `--target`,
  which exited 0 on it. Its build is refused in this release either way, with `E_PARTIAL_BUILD` for
  the lost scope, as the `Fixed` entry on a `connect` row that laid no walkway describes. The
  finding says the two *would* be written to one file for this reason. A sizeless `struct`, a
  `place` of a sizeless `def` and a walkway with an end on one are left out, since lowering drops
  each before it writes a file, and two `connect` rows for one pair of ports, in either order, count
  as the one walkway lowering lays.

- *(core)* A `struct` / `def` header argument other than `size=` was read by nothing and checked by
  nothing, so a typo on the header was dropped in silence:

  ```
  struct s size=5x5 hieght=3
    floor mat_slot=wall
  ```

  `cairn check` exited 0 on it, and `compile` built the struct. A misspelled `size=` fared little
  better. On `struct s siz=7x7`, a `cairn check` without `--edition` and `--target` reported
  nothing, and a pinned `check` or `compile` reported only `W_STRUCT_NO_SIZE` / `W_DEF_NO_SIZE` on
  the line, telling the author to add a `size=WxH` header to a line that already had one. The header
  now has a closed vocabulary, `size=` and `class=`, and any other key is `E_UNKNOWN_ARGUMENT` with
  the same `did you mean` note and closed-set list a member argument gets:

  ```
  b.crn:1:14: error[E_UNKNOWN_ARGUMENT]: `siz=` is not an argument a `struct` header reads
    note: did you mean `size`?
    note: expected one of: size, class
  ```

  Where block-array lowering runs, the missing-size warning still fires beside it, since the struct
  really has no size, and is printed after the error.

  `class=` is the key `spec/components-editing-sites` writes on a `def` header
  (`def cottage class=house size=9x7:`), and no pass reads it yet, so it is reported as the
  unreached-key case of `W_IGNORED_ARGUMENT`, as `window shape=` is. `examples/village.crn` and the
  tutorial's copy of it drop their header `class=house` so the example stays warning-free. The
  spec's own samples keep it, in `spec/components-editing-sites` and `spec/materials-themes`, and
  now carry the warning that `spec/components-editing-sites` "`def`, the component construct"
  documents: it states the header vocabulary as closed at `size=` / `class=` until a parameter
  mechanism is specified. A source with any other key on a header, which compiled before, is now
  refused. `spec/lint` states the header vocabulary and lists the header's `class=` among the
  unreached keys, with the ja mirror.

- *(core)* Two `connect` rows could lay one walkway between them. A `_` at the end of the `from`
  port or at the start of the `to` place merges into the `__` that joins a walkway scope key's two
  ends, so these rows both encoded to `walkway::s::a.p___b.p`:

  ```
  connect a.p_ to b.p path=@gravel
  connect a.p to _b.p path=@gravel
  ```

  The second row replaced the first: one `.nbt` was written, the lockfile's `walkways:` had one
  entry, and `W_DUPLICATE_WALKWAY` did not fire because the `(from, to)` pairs differ. A port named
  `_` gave `walkway::s::a.___b._`, which splits back into an empty port, and `compile` panicked on
  it in a debug build while `check` passed. `W_INVALID_WALKWAY_IDENT` already refused a segment
  that contains `__`; it now also refuses a place or port that starts or ends with `_`, and names
  the segment:

  ```
  alias.crn:13:3: warning[W_INVALID_WALKWAY_IDENT]: walkway `a.p_ ↔ b.p` was dropped because the port id `p_` starts or ends with `_`
    note: a walkway's place and port ids may not start or end with `_` in either position, so the rule does not depend on which way the row is written; rename the port so it neither starts nor ends with `_`
  alias.crn:14:3: warning[W_INVALID_WALKWAY_IDENT]: walkway `a.p ↔ _b.p` was dropped because the place id `_b` starts or ends with `_`
    note: a walkway's place and port ids may not start or end with `_` in either position, so the rule does not depend on which way the row is written; rename the place so it neither starts nor ends with `_`
  ```

  Both ends of every place and port are refused. A row written either way round can put the start
  of a place or the end of a port at the separator; the other four edges sit next to a `.` and
  cannot merge, and are refused so the rule stays one sentence (`KeyConstructError::UnderscoreAtEdge`
  gives the full argument). That reaches ids which never aliased: a
  source whose only edge-`_` id is `place id=a_` in `connect a_.p to b.p` used to lay that walkway,
  and now drops it with the warning above; `compile` refuses a build that lost a walkway with
  `E_PARTIAL_BUILD`. The site is exempt: `::` separates it from both neighbours. A unit test builds
  every key over endpoint segments of `a` and `_` up to three long and sites up to two, and parses
  each accepted one back to the parts it came from. If two rows ever do encode to one key, a debug
  build asserts, and a release build reports `W_INVALID_WALKWAY_IDENT` on the later row instead of
  losing the earlier walkway silently. `spec/lint` "Connections and walkways" states the rule and
  why it covers every edge, with the ja mirror.

  The `__` finding's text changes too. It used to read ``contains `__`, which collides with the
  walkway scope key's `from`/`to` separator``, with the note ``rename the offending id (e.g.
  replace `__` with `_`) so the lowered walkway scope key is unambiguous``. It now reads ``contains
  `__`, the separator between the walkway scope key's `from` and `to` halves``, and the note names
  the role: ``a walkway's site, place and port ids may not contain `__`, so no id can be mistaken
  for the separator; rename the port so it has no `__`, e.g. by replacing `__` with `_` ``.
  `spec/compatibility` puts diagnostic prose in Evolving, so this is listed rather than deprecated.

  **Breaking**: `KeyConstructError` and `KeyParseError` each gain an `UnderscoreAtEdge` variant,
  and `KeyConstructError::ConsecutiveUnderscore`'s `role` changes from `&'static str` to the new
  `KeySegmentRole` enum (`UnderscoreAtEdge` carries `EndpointSegmentRole`, which has no site arm,
  since the site is exempt from that rule). An external exhaustive `match` on either error enum,
  or a comparison of `role` against a string, no longer compiles; match the enum instead, or use
  its `as_str()`. Both error enums are now `#[non_exhaustive]`, so the next variant costs no second
  break. The Rust API is Internal tier per `spec/compatibility`, so no deprecation window is owed.

- *(cli,core,formats)* `cairn info`'s `degraded` figure counted palette entries it could name and
  did not:

  ```console
  $ cairn info examples/roof-hip.crn --editions bedrock
  edition portability:     Bedrock: portable: 7  degraded: 4  unsupported: 0
  ```

  Which four, and what did each of them lose? The answer was in hand where the counter was raised
  — `translate_states` returns the dropped intent and the fold read only whether the list was
  empty — and it was dropped there. This is the shape `unsupported: N` had before
  `unsupported_entries`, on the one figure of that row still carrying it. A build does name them,
  as `W_INTENT_DEGRADED`, but `info` exists to be read *before* the build.

  ```console
  $ cairn info examples/roof-hip.crn --editions bedrock 2>&1 >/dev/null | head -2
  note: what `degraded: 4` counts on bedrock:
    note: `minecraft:spruce_stairs[facing=north,half=bottom,shape=outer_left]` — shape=outer_left has no Bedrock state; Bedrock stairs render straight, so corners show visual gaps
  ```

  Two lists rather than one under a category tag: `degraded` and `unsupported` answer different
  questions — what was lost, against why there is no form at all — and keeping them apart is what
  lets each be read against its own figure. `--format json` mirrors the note as
  `edition_portability[].degraded_entries`, one element per unit of the count, in palette order,
  the way `unsupported_entries` already is. `PortabilityReport` gained a second push site so the
  new figure rises only beside its own entry, which is what makes the length *be* the count rather
  than a second tally that has to agree.

  An entry is `{id, states, dropped}`, and the `states` are not decoration. Degradation is a fact
  about the state combination rather than the block: one id reaches the list once per combination
  that loses something, and all four of `roof-hip`'s entries are `minecraft:spruce_stairs`. Keyed
  by id alone the report would have printed the same line four times.

  `dropped` carries `{key, value}` rather than the sentence about them, so a consumer reads which
  property was lost without parsing English out of the field beside it — the rule `UnsupportedReason`
  already states for its own variants. `StateTranslation.degraded` changes from `Vec<String>` to
  carry those pieces, and the wording moves into `bedrock_state::degradation_detail`, which is now
  the only place it is written: `W_INTENT_DEGRADED` composes its form from the same function, so
  the build and the report cannot describe one loss two ways. A value the edition can express
  never reaches the list at all — Bedrock's stairs are `straight`, so `shape=straight` drops
  without an entry.

  The figures are unchanged, the rows on stdout are unchanged, and the exit code is unchanged: the
  names go to stderr beside every other `note:` the command prints. `spec/versioning-editions`
  "The `edition portability` row" documents the payload, with the ja mirror.

  Three Rust API changes come with it, all of them `spec/compatibility` "Internal", where "no
  promise. Any release may change anything." — but breaking for anyone building on the crates.
  `PortabilityReport::into_unsupported` is replaced by `into_entries() -> PortabilityEntries`,
  since a caller now needs both lists and each `into_` would consume the report.
  `StateTranslation.degraded` changes from `Vec<String>` to `Vec<DroppedIntent>`, which is a
  closed set (`DroppedIntent::Shape { value }`) rather than a `{key, value}` pair so that the
  renderer must match on it: the sentence written for a dropped `shape` talks about stairs, and
  the day a second block family drops an intent it must bring its own wording rather than
  inherit one about corners. On the wire that variant is the same `{"key": "shape", "value": …}`
  object. And `EditionPortability` / `EditionReport` gain a `degraded_entries` field; neither is
  `#[non_exhaustive]`, so struct-literal construction of either needs the new field.

- *(redstone,cli)* The per-cell figure delay insertion writes is renamed `delay_ticks` →
  `local_delay_ticks`: on the `PlacementPhase::Delayed` / `Legalized` variants, on
  `PlacementPhase::delay_ticks()` and the `PlacedCellNode` / `PlacedOutputNode` accessors of the
  same name, and as the JSON key in the `cairn synth --stage delay` and `--stage crossing` dumps.

  The old name claimed something the number is not. It is the cell's base delay plus the implicit
  buffer repeaters standing on every net that drives it, **summed over those nets** — what the wires
  feeding one cell cost. A combinational cell's output is ready when the *last* of its inputs
  settles, not after the sum of their arrivals, so a cell whose `a` port comes in over a segment
  carrying one buffer and whose `b` port over one carrying two is recorded at `base + 3` and settles
  at `base + 2`. Read as a latency the figure is off in both directions: it counts the buffers on
  every incoming net where only the slowest matters, and it leaves out everything upstream of the
  cell.

  The sum is kept and the name corrected rather than the other way round, because the sum is what
  stage 4 is held to: `local_delay_ticks - base_delay_ticks` is `BUFFER_REPEATER_TICKS` per block in
  that cell's deduplicated `buffer_coords`, and that identity is the only check the two passes have
  on each other. A `max` would leave the buffers on every shorter segment in no tick figure at all,
  and those blocks are real. Path latency — `assert latency(sig.in -> sig.out)`, spec §14.7 — maxes
  over the incoming nets and walks back through the upstream cells; it belongs to the pass that
  evaluates the assertion against the headless per-tick simulator, and neither is built. The
  assertion form is not parsed today either. The redstone stages reach no compiled artifact; what
  moves is the name, the accessors, and
  one key in the stage dumps.

- *(core)* The palette is a **set with a canonical rendering**, not an insertion log. Slot `0` is
  still air; every other entry is now placed by `(id, properties)` — the id, then the state
  properties compared by name — and the voxel grid is renumbered onto the result.

  `spec/compilation.md` §4.1 opens by promising that source may be written "flat and order-free".
  The phase buckets close that across phases and the palette prune closes it for a member whose last
  cell another one took, but neither reaches two members in one phase that share no voxel at all:
  `Palette::intern` appends on first use, first use is a paint, and inside a phase the paints run in
  the order the lines are written. So two windows on opposite walls interned in line order —

  ```
  struct t size=7x5
    walls  mat_slot=wall height=3
    window side=front y=1 offset=1 size=1x1 mat_slot=glass
    window side=back  y=1 offset=1 size=1x1 mat_slot=deck
  ```

  — and swapping those two lines moved `oak_planks` past `glass_pane` in a palette the `.nbt` emits
  verbatim, in the portability rows `cairn info` prints one per entry, and inside the
  `resolved_ir_hash` that covers the whole array. Every voxel was identical and the artifact was
  not, so a build cache keyed on that hash missed on an edit that changed nothing.

  §4.1's grant of last-wins to "local overrides within the same phase" does not cover it, because
  that grant is about *which block wins a cell* and these two members do not share a cell. Nothing
  about the result depended on their order; only the numbering did. The two ways out were to sort,
  or to say the palette order is part of what the source describes and that "order-free" is a claim
  about voxels rather than about bytes. §4.8 now takes the first: the palette is derived from the
  finished grid alone, so any permutation of the source that leaves the grid alone leaves the whole
  `BlockArray` alone — which is the stronger reading §4.1 already reads as.

  The sort consults the resolved state and nothing else — no spans, member ids, phases, or paint
  order — so it is not a claim that two targets agree on the palette, only that one target's palette
  does not depend on how the source was arranged. Property bags are compared by name rather than in
  iteration order, because `IndexMap` compares as a map: two states carrying the same pairs in
  different orders are already equal and fold onto one slot, and reading them in place would have
  put the source-order dependence back in through the tie-break.

  **Breaking**: the palette order of every structure Cairn emits changes, and with it the `.nbt`
  bytes, the order of `cairn info`'s portability rows, `resolved_ir_hash`, and the letters
  `cairn lower`'s ASCII preview draws — its glyphs come off the palette index, so `cottage.crn` now
  reads `#` cobblestone, `a` glass_pane, `b` oak_planks where it read `#` oak_planks,
  `a` cobblestone. `cottage.crn`'s palette went from
  `[air, oak_planks, cobblestone, spruce_stairs…, glass_pane]` to `[air, cobblestone, glass_pane,
  oak_planks, spruce_stairs…]`. Every `*.crn.lock` therefore reports a mismatch against
  a build made with an older compiler and has to be regenerated; no example lockfile is committed to
  this repository, so there was nothing here to refresh. The blocks in the file and where they sit
  are unchanged — this moves numbering, not geometry, and a structure loaded into the game is the
  same structure. `Palette::canonicalize` and `BlockArray::canonicalize_palette` are new and public
  for anyone assembling an array outside the lowering pass; `BlockState::canonical_key` exposes the
  order itself.

- *(formats,core,cli)* A blockstate the registry pack was expected to refuse no longer counts as
  ordinary portability. `cairn info`'s Bedrock fold sent every `translate_states` failure into
  `unsupported` through a wildcard, and the three failures do not mean the same thing.
  `UnmappableBlock` is a portability fact: the edition has the block and this compiler has no
  Bedrock mapping for the states on it, which is what a build would hit as well. The other two are
  not, and their own docs say so — a value outside the Java domain ("the registry pack should
  reject these one layer up") and a key the translator does not read. Both mean a blockstate no
  validated pack can produce reached the translator anyway.

  Counted, such a leak printed as `unsupported: 1`: indistinguishable from a stair whose corner
  shape Bedrock simply has no state for, and pointing the reader at a material to change rather
  than at the pack bug it is. `portability_for_bedrock` now answers
  `Result<PortabilityReport, InvalidPalette>`. The palette is walked to the end, so one run names
  every leak rather than the first, and then the whole report is refused rather than published over
  a palette that should not exist:

  ```
  error: the bedrock palette carries blockstates a registry pack is expected to refuse, so this edition gets no portability figure:
    error: stair `minecraft:oak_stairs` has `facing=up`, which is not a valid Java `facing`. Valid `facing`: east, west, south, north. Fix: correct the source blockstate, or compile with `--edition java`
    note: none of that is the source's to repair — a validated pack cannot produce these, so the leak is the pack's or this compiler's. The figure is withheld rather than counting a validation gap as ordinary portability
  exit=1
  ```

  Each leak keeps the translator's own words, so it reads the same from the report as from the
  build that would refuse the same entry, and the closing note is there because every one of those
  sentences ends on a `Fix:` addressed to the author of a blockstate no source can carry.
  `cairn info` exits 1 with no rows at all, which is the shape it already had for a finding that
  refuses the command before a row is computed; the remaining editions are still walked first, so
  one refusal does not hide another's findings.

  The wildcard also removed the exhaustiveness check. The three variants are matched one by one, so
  a fourth has to be classified at the fold rather than joining whichever bucket a `_` arm pointed
  at.

  Two surfaces move. `portability_for_bedrock` returns a `Result` and `UnsupportedReason` loses
  `StateValueUnexpected` and `StateKeyUnread` — the Rust API, tier Internal. Nothing produces
  those two now, and an enum of reasons an entry is unsupported should not carry two that are not
  reasons an entry is unsupported. Dropping them also takes `"reason": "state_value_unexpected"`
  and `"state_key_unread"` out of `edition_portability[].unsupported_entries`, and that is the
  command output, tier Evolving. Neither tag has ever appeared in a real run, so the wire shape a
  consumer has actually seen is unchanged.

  No `.crn` reaches any of this today, so nothing that reports figures now stops reporting them:
  stair properties are built from `Cardinal` and `StairShape` and are in domain by construction,
  the lexer refuses an authored `@id[k=v]`, and a pack's `PackView::lookup` answers with
  `BlockState::bare`. The shipped corpus is held to that — `example_portability.rs` fails the run
  if any example on either edition ever leaks one.

- *(core,cli)* `@intended_targets` is weighed against the version floors the same file declares.
  The two headers used to be two inert statements, so `@requires version>=1.21` beside
  `@intended_targets ["1.20.4"]` passed `cairn check` at exit 0 — while `cairn compile --target
  1.20.4` refused it with `E_VERSION_CAP`. One of the two declarations decides a build and the
  other decided nothing, and the ignored one was the header that reads like an instruction.

  Each version the header names is now placed in the target edition's `DataVersion` table. One no
  `--target` of the edition builds is `W_INTENDED_TARGET_UNSUPPORTED` — a release the pack ships no
  block data for, or a label the table cannot place at all, which is what the other edition's
  numbering looks like — and is not also weighed against a floor, because "this target does not
  exist here" is what the author acts on. The rest, the versions the edition *can* build, are
  counted among themselves: every one of them below a floor is `E_INTENDED_TARGET_CAP`, since the
  file can then be built for nothing it says it is for, and some of them is
  `W_INTENDED_TARGET_CAP`, because the header is a hint (`spec/syntax.md` §5.3) and the versions
  above the floor still build. The floors are the composite fold, so a `def` in a library can
  refuse the intent of the file that places it, and the finding names the part.

  Each command weighs the header in the tables of the editions it is about — the one `--edition`
  names, the ones `cairn info --editions` lists, or both where the command names none — so a report
  scoped to one edition is not refused by the other's answer. One span carries one cap finding, and
  two editions disagreeing about how far it reaches report the error.
  `W_INTENDED_TARGET_UNSUPPORTED` waits until exactly one edition is in scope.

  `cairn info` grew an `intended targets` row, beside the `buildable targets` it can contradict.
  The report used to leave the header out entirely, so the one declaration that names versions was
  the one the output never mentioned.

  **Breaking**: a source declaring both headers in a way that cannot hold now exits 1 from
  `cairn check`, `cairn info` and `cairn compile` where it exited 0. `VersionAxes` carries a new
  `intended_targets` field, and `cairn info --format json` a matching key, which is additive on the
  wire and a new field for anyone constructing the struct — it is `#[non_exhaustive]`, so the
  addition compiles. `cairn info --format text` prints five rows where it printed four.

- *(core,formats,cli)* `E_UNKNOWN_ID` answers a **rename**, not only a typo. The registry pack grew
  an `aliases` component — groups of the spellings one block has worn — and a refused id is now
  reported with the name the pinned target actually uses:

  ```
  $ cairn compile s.crn --edition bedrock --target 1.21.60   # slot floor -> @light
  s.crn:2:17: error[E_UNKNOWN_ID]: `minecraft:light` is not a block in `bedrock 1.21.60`
    note: `bedrock 1.21.60` spells this block `minecraft:light_block_0`,
          `minecraft:light_block_1`, `minecraft:light_block_2`, `minecraft:light_block_3`
          and 12 more, per the registry pack's alias table
  ```

  The suggestion was a Damerau-Levenshtein search over the target's own block table, capped at three
  edits for a path of seven characters or more. That catches `oak_plank` → `oak_planks` and nothing
  else, and every rename is well past the cap: `oak_sign` → `standing_sign` is seven edits,
  `light` → `light_block_0` is eight. So the message an author was most likely to hit was the one
  that said it had no candidate — honest, and no help at all against a table of a thousand ids.
  `spec/versioning-editions.md` §10.4 asks an error to return "the closed set of candidates valid in
  the target", and a distance search structurally cannot produce that set for two spellings that are
  not textually related.

  The real work was deciding what a row is keyed on. Java ids as the base, with Bedrock as
  overriding diffs, is the obvious first cut and answers only half of it — it says nothing about
  Bedrock 1.21.0 → 1.21.40, which is the same class of problem inside one edition. So a row is keyed
  on nothing: it is a **group of spellings**, and which of them belongs to which
  `(edition, version)` is a question the `blocks` tables already answer per version. A lookup keeps
  the members the pinned target declares, and the same rows therefore answer Java → Bedrock and
  Bedrock 1.21.0 → 1.21.40 alike. What the key cannot express is a spelling both editions declare
  meaning different blocks — Bedrock's `snow` is Java's `snow_block` while Java's `snow` is
  Bedrock's `snow_layer` — and such a pair gets no row rather than a wrong one.

  An answer is the closed set and never a pick from it: `@light` on Bedrock 1.21.60 is reported with
  all sixteen light levels, because choosing one would be the silent substitution §10.4 forbids. The
  note prints the first four and counts the rest; the whole set is in the diagnostic's `data`
  payload, under a new `aliases` key beside `suggestion`. The two stay apart because they are
  different claims about the same span — an alias is the pack stating that two names are one block,
  a suggestion is a guess from a string distance — so a quick-fix may apply the first unasked and
  should not apply the second. `cairn info`'s `edition portability` row reads the same table, and an
  entry the edition has under another name now names it instead of reporting a dead end.

  The typo search is unchanged and still runs wherever the alias table says nothing, which includes
  every pack that ships no `aliases` component: the message such a pack produces today is the one it
  produced before. The built-in packs cover the Java/Bedrock spelling splits an author most often
  walks into and the ids Bedrock's own 1.21.40 flattening wave retired. Breaking, and the first of
  these reaches someone who never touches the API: both built-in packs gained a component, so
  `inputs.registry_pack_hash` moves and a lockfile written by an older build records a different
  pack than the one this build reads. For API consumers, `portability_for_java` /
  `portability_for_bedrock` take the pack's `AliasIndex` as a third argument, and
  `UnsupportedReason::AbsentFromEdition` and `DiagnosticData::UnknownId` each carry one more
  field.

- *(core,cli)* A `def` and a `theme` may declare `requires version>=X` on a line of their own, and
  the minimum version of a composite is the max of its parts. `spec/versioning-editions.md` §10.4
  has always said so; neither spelling parsed, so the sentence described a feature that existed at
  no layer. A `def` is a template instantiated by `place`, so a floor on the `def` is a floor on
  every site that uses it — which is how a library of templates carries its own requirements
  instead of every consumer restating them. Module-level `@requires` cannot say that: it applies to
  the whole file, not to the template.

  The expression is the one `@requires` takes, edition scope and all, read by the same
  `parse_requirement` and taken verbatim to end of line — so `24w14a` and `1.21.4-rc1` parse here as
  they do there. `declared_version_floors` now walks the composite: the module's headers plus every
  part the build instantiates, which is a `def` a `place use=` names and a `theme` a scope binds.
  `cairn info`'s `registry compatibility` row runs the same fold, and `E_VERSION_CAP` names the part
  that imposed the floor rather than only the number, because a target refused by a floor written
  inside a template is not actionable as a bare version.

  A `struct` and a `site` take no such line: each *is* the build rather than a part of one, so a
  floor written inside one says what `@requires` already says. Nor does a member's own indented
  child, whose repair is a dedent. Neither refusal fires on the word alone — `requires` stays an
  ordinary keyword wherever it declares nothing.

  **Breaking**: `ast::Item`'s `Def` and `Theme` variants each carry a new `requires` field, and
  `resolve::VersionFloor` a new `origin`, so an external pattern naming every field of one of them
  no longer compiles; adding `..` is the migration. Those two variants are now
  `#[non_exhaustive]` themselves, so the next field costs no second break — the attribute on the
  enum only ever covered adding a variant. The Rust API is Internal tier (compatibility C.2), so no
  deprecation window is owed; the entry is here because C.3 requires one regardless of tier. The
  serialized shape is unchanged: `requires` is skipped when empty and `VersionFloor` is not
  `Serialize`, so `cairn parse`'s AST JSON and `cairn info`'s wire shape are byte-identical for any
  source that does not use the new line.

  One `.crn` source that parsed before does not: `requires` alone on a line in a `def` body was a
  member with no arguments and is now `E_PARSE`, since a body that reads floors owns the failure of
  a floor that states nothing. It was `E_UNKNOWN_KEYWORD` from `cairn check` either way; what
  changes is that `cairn parse` now refuses it too.

- *(core)* `TokenKind::Int` carries its `lexeme` only; the `value: i64` field is gone. The lexer
  cannot tell an integer literal from a truth-table row's bit pattern — both are digits, and only
  the grammar around them says which — so it no longer parses either into a number. Whoever needs
  a value parses it into the type that position actually takes: `i64` in `parse_value`, `u32` for
  a `within` bound. This is what lifts the ceiling that refused a truth table of twenty inputs
  whose row read `11111111111111111111`, with a message about integer range for a table holding
  no integers.

  **Breaking**: `TokenKind` is re-exported from the crate root, and `#[non_exhaustive]` sits on the
  enum rather than on the variant, so an external `TokenKind::Int { value, .. }` pattern no longer
  compiles. The Rust API is Internal tier (compatibility C.2), so no deprecation window is owed —
  the entry is here because C.3 requires one regardless of tier.

  A digit run past `i64` in value position is still `E_PARSE` with the same `IntContext`, lexeme,
  overflow kind and position; it is raised a layer later. Outside value position it now gets the
  message for the position it is in — a `within` bound says "invalid `within` bound", a truth row
  says the pattern holds only `0` and `1`, and `struct 99999999999999999999` says an identifier was
  expected — instead of one message about integer range for all of them.

- *(core)* A `connect` row anchors its ports to the masonry the placement actually painted, so the
  strip and the opening it runs to are decided by one answer instead of two. `walkway` used to
  rebuild its own wall column from the `def`'s top-level `walls` members and their `height=`, and
  the two readings disagreed in both directions: over `walls` whose `mat_slot=` did not resolve the
  openings pass deferred the cut and the strip was laid anyway — a path to a window that was never
  cut, and to a doorway that was never carved, because the door branch consulted no column at all
  — while `walls` declared inside a `level` were painted, cut into, and then refused as an anchor,
  which told an author to move a window that was already in masonry.

  **Breaking**: a source whose walls paint nothing loses walkways it used to get, alongside the
  `W_DEFERRED_MEMBER` the member already earned; one whose walls sit in a `level` gains walkways it
  used to be refused. `port_world_position` is also no longer exported from `cairn_lang_core`: it
  can only be asked correctly with the column the body was lowered against, which nothing outside
  the pass holds, and exporting it is what invited the second derivation.

  The column now travels beside the placement, from the phase that painted it to the pass that
  reads it. Nothing derives it twice, so the rule has nowhere left to drift: a level-scoped wall
  and an unresolvable material change the port's verdict because they changed the wall, not because
  a second copy of the rule was taught about them. The row's `W_DEFERRED_MEMBER` gains a fourth
  note for the masonry contract, and it is the only one of the four whose repair is on another
  line — so it says that the member that could not be built says so on its own line.

- *(core, cli)* `@requires` floors are ordered by `DataVersion` in the target edition's version
  table, the key `spec/versioning-editions.md` §10.1 makes canonical, instead of by comparing
  version labels component-wise as dotted decimals. That comparison had no way to tell two
  editions' numbering apart: Java ships `1.20.4 / 1.21 / 1.21.4` and Bedrock
  `1.21.0 / 1.21.40 / 1.21.60`, so `@requires version>=1.21.4` read as satisfied by Bedrock
  `1.21.40` on `40 > 4` and wrote a lock saying `verified: true` for a target the source rules out
  — the same defect enforcing the floor exists to remove, one edition to the left.

  A floor may now name the edition it is written in — `@requires java version>=1.21.4` — which
  constrains that edition's build and is inert in the other's. An unscoped floor is a floor on
  whichever edition is built and is resolved in that edition's table, so `@requires version>=1.21`
  still means Java's `1.21` and Bedrock's `1.21.0`.

  A floor the table cannot place — inside its span, naming no row, which is what a floor in the
  other edition's numbering is — is the new `E_REQUIRES_UNORDERABLE` rather than a guess. A floor
  below every row is met by every target and one above every row by none, since those two answers
  hold whatever key each row carries.

  **Breaking**: `resolve::declared_version_floor` is replaced by `declared_version_floors(module,
  edition)`, which returns every floor that edition's build is held to instead of the strictest of
  them — picking the strictest needs an ordering, and the ordering is now per edition.
  `parse_requirement` / `parse_min_version` return a `Requirement` carrying the edition scope
  rather than a bare `&str`. A Bedrock build of a source declaring a Java-shaped floor now fails
  where it used to succeed, which is the point.

- *(core)* `@requires` accepts every version-label shape `spec/versioning-editions.md` §10.1 says
  will exist: the pre-release `1.21.4-rc1`, a snapshot `24w14a`, and whatever a date-based scheme
  spells. A `-` is now a token rather than a lexer error, so the suffix reaches the directive at
  all — a header's value is the raw source between its tokens, so a character the lexer refuses
  never reaches the pass that would accept it. A pre-release sorts below the release it names.
  Accepting a label is not a claim that it can be ordered: that is the target edition's table's
  answer, given at `cairn compile --target`. `RequirementError` gains `UnknownEditionScope` and
  `PreRelease`, and `E_INVALID_REQUIRES`'s `reason` payload gains `unknown_edition_scope` and
  `prerelease_not_a_tag`.

- *(formats)!* The registry pack's version table names every **release** of its edition, not only
  the versions the pack can build for. A row says which it is with a new `targetable` column, and
  `data_versions.schema_version` moves to `2` for it — a `schema_version: 1` table still loads and
  still means what it meant, since every row of one was a buildable target and the column defaults
  to `true`.

  Ordering an `@requires` floor and building for a version are different questions, and answering
  the first with the three-row sample the second needs is what made a floor naming a real release
  the pack does not ship — `version>=1.21.1` on Java — indistinguishable from one naming another
  edition's release. It refused a build that used to work, with a message that said `1.21.1` is not
  a Java release. It is; the pack simply had no `DataVersion` for it. Both are fixed: the floor is
  ordered, and the same shape of label that genuinely names no release of the edition being built
  is still `E_REQUIRES_UNORDERABLE`.

  The Java rows are the game's own version metadata (releases only, 1.14 onward, via
  `misode/mcmeta`'s machine-generated summary); the Bedrock rows are Mojang's own
  `bedrock-samples` release list, with the palette integer packed as
  `(major << 24) | (minor << 16) | (patch << 8) | revision` and revision 0 on every row added
  for ordering. `data_versions.json` records where its rows came from in a
  new `source` field. The loader now also refuses a table whose keys are not unique and ascending,
  or whose labels do not sort the same way by text as by key — the property placing a floor
  *outside* the table's span actually rests on, which was previously stated in a doc comment as
  "whatever key each row carries" and is not that.

  `--target`, `cairn info`'s `buildable targets`, and the supported-target lists are unchanged:
  they read the targetable rows.

- *(formats,nbt,cli)* `cairn compile` built each structure's whole NBT tree before writing a
  byte, one compound per voxel, so its memory grew with the volume far faster than the
  block-array IR the volume bound was sized against: about 700 bytes a voxel for Java and 145 for
  Bedrock, against the IR's 2. A cube at the bound (`size=256x256`, `walls height=255`) that
  `check` accepts extrapolates to roughly 12 GB to compile for Java, and the allocator or the OOM
  killer ended the build with no diagnostic. The per-voxel lists — Java's `blocks`, Bedrock's two
  `block_indices` layers — are now encoded from the grid while the file is written, so writing
  costs a fixed amount on top of lowering. Peak memory of `cairn compile` on that shape, debug
  build, `N` for 256:

  | `N` | Java before | Java after | Bedrock before | Bedrock after |
  |---|---|---|---|---|
  | 64 | 195 MB | 10 MB | 45 MB | 10 MB |
  | 128 | 1,504 MB | 23 MB | 304 MB | 24 MB |
  | 256 | not run | 136 MB | not run | 136 MB |

  The files are byte-for-byte what they were. Every structure is still checked before any file is
  written, so a refusal leaves nothing behind; the check no longer builds the tree to do it. A
  backend refusal now reads ``error: checking `SCOPE`: …`` rather than `error: building …`.
  Staged files are written through a buffer, so an uncompressed `.mcstructure` is no longer two
  system calls per voxel.

  `cairn-lang-nbt` gains a streaming form of each uncompressed writer (`stream_java_uncompressed`,
  `stream_bedrock_uncompressed`, through `CompoundStream` and `ListStream`) and `check_string`,
  the writers' string rule on its own. A streamed empty list declares `TAG_End` whatever type it
  names, as `List::of_tags` does. `cairn-lang-formats` gains `prepare_structure` /
  `JavaStructure` and `prepare_mcstructure` / `McStructure`, which check a structure without
  building it and then write it streaming. `write_structure_gzip` now streams too.
  `build_structure_tag` and `build_mcstructure_tag` still build the whole tree.

  **Breaking**: the check now refuses every grid the write could not stream, and those refusals
  are new variants. `JavaStructureError` and `BedrockStructureError` each gain `VolumeOverflow`
  (`x * y * z` overflows `usize`), `ListTooLong` (a voxel count or palette past an NBT list's
  `i32` length), `VoxelCountMismatch` (`voxels.len()` is not the dims' volume) and
  `UnencodablePaletteString` (an id, property or state string the encoder refuses, named with its
  palette entry). These were reachable only by building a `BlockArray` by hand, never from
  `cairn compile`: a long volume failed inside the write with `LengthOverflow`, a short grid
  panicked indexing past its end, and a bad Bedrock palette string was found only after the whole
  volume was encoded. `build_structure_tag`, `build_mcstructure_tag` and `write_structure_gzip`
  refuse them the same way, and `write_structure_gzip` refuses before writing to its writer.
  The Bedrock check runs the palette before the grid, as Java's does, so an array with an
  abstract palette entry and an out-of-range index now reports the palette entry on both
  editions. An external exhaustive `match` on either enum no longer compiles. Both, and
  `NbtIoError`, are now `#[non_exhaustive]`, so the next variant costs no second break. The Rust
  API is Internal tier per `spec/compatibility`, so no deprecation window is owed.

## 2026.9.0 — 2026-09-01

### Added
- *(core,cli,lsp)* give a file that does not parse a diagnostic like every other ([#275](https://github.com/kage1020/Cairn/pull/275))

### Fixed
- *(core)* report a def member's slot finding once per theme, not once per placement ([#277](https://github.com/kage1020/Cairn/pull/277))
- *(core)* [**breaking**] refuse a `key=` no member of that role reads ([#262](https://github.com/kage1020/Cairn/pull/262))
- *(formats,core,cli)* [**breaking**] name the palette entries the unsupported figure counts ([#254](https://github.com/kage1020/Cairn/pull/254))
- *(cli)* [**breaking**] say which supported targets can build the source ([#252](https://github.com/kage1020/Cairn/pull/252))
- *(core)* [**breaking**] report a truth table that verifies nothing ([#249](https://github.com/kage1020/Cairn/pull/249))
- *(redstone)* [**breaking**] refuse a binding that names no signal ([#248](https://github.com/kage1020/Cairn/pull/248))
- *(core)* size the volume for the members that will paint ([#242](https://github.com/kage1020/Cairn/pull/242))
- *(core)* compare a value by what it says, not by where it was written ([#236](https://github.com/kage1020/Cairn/pull/236))
- *(core,cli,formats,nbt)* [**breaking**] read the lockfile back, and make the rest of the reproducibility story true ([#234](https://github.com/kage1020/Cairn/pull/234))
- *(core,tree-sitter,ci)* one version number for every manifest, and a gate on the file editors resolve `.crn` through ([#231](https://github.com/kage1020/Cairn/pull/231))
- *(core)* cut a window into the wall it names, and seat a one-layer roof on the wall ([#227](https://github.com/kage1020/Cairn/pull/227))
- *(redstone)* give every signal one driver, and every binding a component to sit on ([#224](https://github.com/kage1020/Cairn/pull/224))
- *(core,redstone)* evaluate a member in the phase the spec puts it in, and collect in source order ([#220](https://github.com/kage1020/Cairn/pull/220))
- *(core)* size the volume from the members the pass will actually paint ([#216](https://github.com/kage1020/Cairn/pull/216))
- *(core)* stop stapling stair states onto a block that has none ([#214](https://github.com/kage1020/Cairn/pull/214))
- *(core)* make a --edition pin mean the same thing wherever a theme is picked ([#212](https://github.com/kage1020/Cairn/pull/212))
- *(formats)* count a block the edition does not have as unsupported ([#207](https://github.com/kage1020/Cairn/pull/207))
- *(formats)* check every block id against the target that will load it ([#206](https://github.com/kage1020/Cairn/pull/206))
- *(core)* enforce the version floor the source declares ([#200](https://github.com/kage1020/Cairn/pull/200))
- *(core)* report the line the error is on, whichever way the file ends its lines ([#197](https://github.com/kage1020/Cairn/pull/197))
- *(core)* refuse the text the lexer cannot represent ([#193](https://github.com/kage1020/Cairn/pull/193))
- *(core)* report two theme selector rows that select the same members ([#183](https://github.com/kage1020/Cairn/pull/183))
- *(core)* report a `place` row that cannot become a placement ([#182](https://github.com/kage1020/Cairn/pull/182))
- *(core)* [**breaking**] report members and values the enclosing body never reads ([#181](https://github.com/kage1020/Cairn/pull/181))
- *(core)* report an indented body that nothing reads ([#179](https://github.com/kage1020/Cairn/pull/179))
- *(core)* report duplicate top-level names and header directives ([#177](https://github.com/kage1020/Cairn/pull/177))
- *(core)* reject connect endpoints that are not `<place>.<port>` ([#175](https://github.com/kage1020/Cairn/pull/175))
- *(cli)* refuse a --lock that lands on an artifact, and name what blocked
- *(cli)* commit a build as one set instead of deleting on failure
- *(core)* bound the walkway by area, which is what gets allocated
- *(core)* bound derived extents and stop trusting source text as an id
- *(core)* guard block nesting and bound the expression tree
- *(core)* bound value and expression nesting in the parser

[Read More](https://github.com/kage1020/Cairn/releases#release-v2026.9.0)

## 2026.8.2 — 2026-08-01

### Fixed
- *(tree-sitter)* regenerate the parser when the version moves

## 2026.8.0 — 2026-08-01

### Added
- *(redstone,cli,core)* place edition-tagged cells inside circuit region reservations (M6-PR4) ([#93](https://github.com/kage1020/Cairn/pull/93))
- *(core,formats,cli)* populate parity table and per-edition theme fallback (M4-PR3) ([#86](https://github.com/kage1020/Cairn/pull/86))
- *(core)* route walkways around structures so village compiles clean ([#83](https://github.com/kage1020/Cairn/pull/83))
- *(core)* recognize door actuator patches so redstone-door compiles clean ([#82](https://github.com/kage1020/Cairn/pull/82))
- *(core)* recognize circuit region markers so redstone-door drops the circuit deferred ([#81](https://github.com/kage1020/Cairn/pull/81))
- *(core)* lower pressure_plate fixtures so redstone-door drops the plate deferreds ([#80](https://github.com/kage1020/Cairn/pull/80))
- *(core)* lower level blocks and eave stairs so themed-tower compiles clean ([#77](https://github.com/kage1020/Cairn/pull/77))

[Read More](https://github.com/kage1020/Cairn/releases#release-v2026.8.0)

## 2026.7.0 — 2026-07-01

### Added
- *(core,examples,docs)* extend door `at=` to accept `left|right` for site walkways ([#51](https://github.com/kage1020/Cairn/pull/51))
- *(core,examples,docs)* expose walkway ports on window members ([#50](https://github.com/kage1020/Cairn/pull/50))
- *(core,docs)* add E_CONNECT_ARITY check pass for connect row arity ([#49](https://github.com/kage1020/Cairn/pull/49))
- *(core,formats,cli,docs)* lock walkway lowering follow-ups (M3-PR5) ([#37](https://github.com/kage1020/Cairn/pull/37))
- *(core,cli,formats,docs)* land port model and walkway voxelisation (M3-PR4) ([#32](https://github.com/kage1020/Cairn/pull/32))
- *(core,cli,formats,docs)* lower site placements end-to-end (M3-PR3) ([#31](https://github.com/kage1020/Cairn/pull/31))
- *(core,cli,formats)* lift abstract material tokens via registry pack (M3-PR2) ([#30](https://github.com/kage1020/Cairn/pull/30))
- *(core,docs)* add shed/hip/flat roof voxelisers (M3-PR1) ([#28](https://github.com/kage1020/Cairn/pull/28))
- *(core,formats)* add fail-loud nearest-valid suggestions (2026.12-PR2) ([#27](https://github.com/kage1020/Cairn/pull/27))
- *(core,cli,formats)* voxelize cottage.crn end-to-end (M2-PR6) ([#25](https://github.com/kage1020/Cairn/pull/25))
- *(core,cli,formats,nbt)* add java backend + lockfile + cairn compile (M2-PR5) ([#24](https://github.com/kage1020/Cairn/pull/24))
- *(core,cli)* add block-array IR + cairn lower (M2-PR4) ([#23](https://github.com/kage1020/Cairn/pull/23))
- *(core,cli)* add semantic resolver + cairn info (M2-PR3) ([#22](https://github.com/kage1020/Cairn/pull/22))
- *(core,cli)* add cairn check + span-bearing AST/IR (M2-PR2) ([#21](https://github.com/kage1020/Cairn/pull/21))
- *(core)* introduce Intent IR and AST->IR lowering ([#20](https://github.com/kage1020/Cairn/pull/20))
- *(core)* [**breaking**] structured ParseError::InvalidInt with IntContext ([#19](https://github.com/kage1020/Cairn/pull/19))
- *(core)* land M1 lexer, parser, and `cairn parse` on canary ([#12](https://github.com/kage1020/Cairn/pull/12))

### Changed
- *(core,cli,formats)* [**breaking**] replace site/walkway String primitives with newtypes (closes #34) ([#48](https://github.com/kage1020/Cairn/pull/48))
- *(core,cli,docs)* expose structured Diagnostic data payload ([#47](https://github.com/kage1020/Cairn/pull/47))
- *(core)* mark resolver silent arms as INVARIANT and add W_DEFERRED_CONNECT cascade ([#46](https://github.com/kage1020/Cairn/pull/46))
- *(core)* [**breaking**] lift 1-based / non-zero / boolean invariants into the AST types ([#17](https://github.com/kage1020/Cairn/pull/17))
- *(core)* [**breaking**] introduce DottedRef and Statement; remove Command/Extra ([#16](https://github.com/kage1020/Cairn/pull/16))
- *(core)* make indent-stack invariant explicit + surface ParseIntError kind ([#15](https://github.com/kage1020/Cairn/pull/15))

### Fixed
- *(ci,docs)* switch CalVer from YYYY.0M to YYYY.M so cargo accepts the version ([#52](https://github.com/kage1020/Cairn/pull/52))
- rename crates to cairn-lang-* and gate publish until first release ([#4](https://github.com/kage1020/Cairn/pull/4))

[Read More](https://github.com/kage1020/Cairn/releases#release-v2026.7.1)

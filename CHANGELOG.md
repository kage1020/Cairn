# Changelog

## [Unreleased]

## 2027.1.0 — 2027-01-02

### Breaking changes

- *(formats)* On Bedrock, `@stone_stairs` and `@snow` build other blocks than they did: Java's stone
  stairs and snow layer, where they built Bedrock's blocks of those IDs, cobblestone stairs and a
  full snow block. Bind `@cobblestone_stairs` or `@snow_block` to keep the block, or name it in a
  raw member, which still writes the ID it is given.

  Listed here rather than as a fix under `spec/compatibility` "What is not covered by tier":
  `spec/materials-themes` "Canonical vocabulary" wrote a token under its own ID wherever the target
  declares that ID, so the build did what the spec said, and the spec changed.

- *(core)* `TargetRegistry::respelled` is asked of every block a token names, an ID the target
  declares and an unpinned lowering included, where it was asked only of an ID the pinned target
  does not declare. A registry of your own answers `None` for a block it writes under its own ID.

- *(core)* `block_array::UnknownId` has a new field, `shared`, the blocks the Bedrock state map
  writes the id as alongside others, with the material tokens that build it, so a struct literal
  naming every field no longer compiles: add `shared: None`. `block_array::TargetRegistry` has the
  new provided method `shared_spelling` that fills it, and `block_array::SharedSpelling`, built
  with `SharedSpelling::new`, is the type it returns.
- *(core)* `resolve::UnsupportedReason::AbsentFromEdition` has a new field, `shared`, the blocks
  the Bedrock state map writes the entry as together with others, so a pattern or literal naming
  every field no longer compiles. `cairn info --format json` carries it on each
  `absent_from_edition` entry.

- *(formats)* `registry::VersionStates::canonical_spelling` returns
  `Result<CanonicalSpelling, NoCanonicalSpelling>` instead of an `Option`, so a caller matching on
  `None` no longer compiles. The new `registry::NoCanonicalSpelling` says why there is no canonical
  state: none is written as the entry, a block's states are not searched, the target declares none
  of the ids that spell it, the state written as the entry is of a Java block the target does not
  declare and the entry's own id spelling it is not written as the entry, or the map refuses the id
  alone, with its `StateRefusal`.
- *(formats)* `registry::VersionStates::canonical_states` pairs each Java block with a state
  instead of an `Option` of one, so a caller matching on `Some` or `None` no longer compiles. A
  state the given pairs leave out is filled at the Java default where the block's family holds
  one, and at each value the family holds otherwise, where the pair was `None`.

- *(core)* `block_array::UnknownId` has a new field, `token_writes`, which says whether the
  target's state map writes the id's canonical token apart, so a struct literal naming every field
  no longer compiles: add `token_writes: false`. Where it is set, `aliases` is empty and
  `suggestion` is `None`. `block_array::TargetRegistry` has the new provided method
  `native_state`, which returns the new `block_array::NativeState`, whose pairs are each a new
  `block_array::NativePair`.

- *(redstone)* `TilePort::Feedback` and `MIN_COUNTER_VOID` are gone, and `cairn synth`'s JSON lists
  no `feedback` input on a `counter`'s tile: the tile holds its own feedback, so no net of the
  circuit runs back to it and its reservation needs the layers any other does, `MIN_VOID`.
- *(core)* `intent::CircuitRegionDefect::{VoidMissing, VoidNotInteger, VoidBelowOne, VoidTooLarge}`
  are replaced by `Void { defect }`, whose new `intent::VoidDefect` says why `void=` reserves no
  layer, so a pattern or literal of any of the four no longer compiles.

- *(formats)* `diff_blocks::Compared` gains `by_id_alone`, the blocks the source builds that the
  comparison reads by its Bedrock id alone, as the new `bedrock_structure::ReadByIdAlone`, so a
  struct literal of `Compared` no longer compiles without it.

- *(core)* A `place id=` holding a format character (Unicode's category `Cf`, such as U+200B ZERO
  WIDTH SPACE or U+202E RIGHT-TO-LEFT OVERRIDE) is `E_INVALID_PLACE_ID`, as one holding a control
  character already was (`spec/lint` "Sites and placements"), and a lock recording such a place,
  site or port id reads as recording an identifier this Cairn refuses. The category includes
  U+200C ZERO WIDTH NON-JOINER and U+200D ZERO WIDTH JOINER, which Persian and Indic spellings and
  emoji sequences use, U+00AD SOFT HYPHEN and the tag characters of subdivision flags, so a place
  id spelled with one of them needs a new spelling.

- *(formats)* `BedrockStructureError::FrameOutsideGrid` gains `dims`, the grid's extents, so a literal
  of it, or a pattern with no `..`, no longer compiles without it.

- *(core)* `transliterate::TransliterateError` has a new variant, `Unplaced { unit, air, origin,
  unplaced }`, so a `match` over every variant no longer compiles. It refuses a unit cut into
  chunks whose chunks of air alone, left out, leave a chunk that no `place` row can stand where it
  stands, and names the chunks left out, the chunk at `at=origin` and each chunk no row places.
- *(formats)* `StoredStructure::void_cells`, a count, is replaced by `voids`, which marks each cell
  a `.nbt`'s `blocks` lists nothing at, in `Dims::index` order, and is empty when it lists every
  cell, so an import can tell the structure voids of a chunk it leaves out from those it writes as
  air.

- *(core)* `transliterate::Stamp` and `transliterate::TransliterateError::Refused` gain
  `saved_there`, whether the file counts as saved at the stamped version, so a literal of either, or
  a pattern of `Refused` with no `..`, no longer compiles without it.

- *(formats)* `PackFiles` gains `defaults` and is now `#[non_exhaustive]`, so the next field
  costs no second break; a struct literal of it no longer compiles outside the crate. The built-in
  Java pack's hash moves with `defaults.json`, so a lock written for a Java target before records
  another `registry_pack_hash`.
- *(formats)* `DecodedStructure::bodies` is replaced by `DecodedStructure::compared_bodies`,
  whose `ComparedBodies::as_bodies` gives the bodies `voxel_diff::compare` and `voxel_diff::diff`
  take, on Java with the default states attached.
- *(formats)* `cairn diff-blocks` and the language server's `cairn.diffBlocks` can score a Java
  lift lower than before: a property the lift leaves out is read at its block's default state
  rather than left uncompared, so a lift whose blocks turn another way than the file's can fall
  below the `state_accuracy` threshold it met.

- *(redstone)* On Java, a driven piston or dispenser takes no power from a block outside the circuit
  through the cell above it, so a source that lets one no longer checks, whatever member lays that
  block: a redstone block, a target, a redstone torch or a daylight detector over the cell above the
  actuator or diagonally over the actuator, or dust that points into that cell. It is refused with
  `E_NO_PORTABLE_IMPL`, as a sensor there already was, with a note at each member that lays such a
  block. Move the block, or guard a hand-built circuit with `@edition java`.

  Listed here rather than as a fix under `spec/compatibility` "What is not covered by tier":
  `spec/redstone` "Edition differences" named sensors as the only blocks that power that cell, so
  the build did what the spec said, and the spec changed. The redstone DSL has been Stable since
  2026.12.0, and no release warned of this first: it breaks without the `W_DEPRECATED` window
  `spec/compatibility` "Stable" promises, since such a block powers the actuator in the game
  whatever the circuit's logic says.

- *(redstone)* `verify_portable` takes the `ScopedEditionNetlistIr` of the circuit first and no
  `Edition`, which it reads from that netlist. Pass what `compile_edition_netlist` returns.

- *(lsp)* `commands::execute_command` is removed. `commands::Command::from_params` reads and checks
  the request, and `commands::Command::run` runs it.

- *(core)* Names one under Unicode case folding and normalization, such as `σx` and `ςx`,
  `straße` and `strasse`, or `café` spelled with `é` and with `e` and a combining accent, are now
  one name to `E_OUTPUT_NAME_COLLISION`, so a source that writes two of them as structs, place ids
  or walkways no longer checks. Rename one of them.
- *(core)* A struct, site, place id or walkway whose artifact name takes more than 239 bytes in
  UTF-8 is refused as the new `E_OUTPUT_NAME_TOO_LONG`, so a name of 240 to 247 bytes that
  compiled to `.nbt`, or a site name past 239 bytes a build never wrote as a file, no longer
  checks.
  - New variant `DiagnosticCode::OutputNameTooLong`.

- *(core)* A `painting` its own line puts partly outside the struct as written, with a `variant=`
  too large for where it hangs, is `E_INVALID_MEMBER`, where it was a `W_DEFERRED_MEMBER` the build
  passed. Every cell of it is judged before the row its line's cell stands on, or the overhang it
  hangs in, waits on another member, so such a painting is refused even then, and so is a
  `variant=` the target has no painting of. An entity at a coordinate triple whose `facing=` is
  missing or not one it takes is refused there too, where it was deferred.

  Listed here rather than as a fix under `spec/compatibility` C.4: `spec/entities` gave such a
  painting `W_DEFERRED_MEMBER`, so the build did what the spec said, and the spec changed.

- *(redstone)* Nothing outside the circuit may power an actuator a riser drives, so a source with
  a block that gives power beside or under such an actuator, or with one that powers a block
  beside it through, no longer checks, whatever member lays that block: a redstone block, a lever,
  a daylight detector or a target beside a lamp, a redstone block or a target as the floor block
  under a lamp at `y=1`, dust that points into a lamp at `y=1`, a lever or button hung on the
  block a lamp stands against, or a pressure plate at `y=1` on the floor block beside a lamp. A
  sensor whose signal drives the actuator unchanged, by its binding or through `logic` that only
  renames it, may still stand there. Move the actuator, or the block that gives it power.

  Listed here rather than as a fix under `spec/compatibility` "What is not covered by tier":
  `spec/redstone` "Place-and-route" let a sensor, and with it any block that gives power, stand
  beside the cell a riser powers, and said nothing of power that reaches an actuator through a
  block beside it, so the build did what the spec said, and the spec changed. The redstone DSL has
  been Stable since 2026.12.0, and no release warned of this first: it breaks without the
  `W_DEPRECATED` window `spec/compatibility` "Stable" promises, since such a block powers the
  actuator in the game whatever the circuit's logic says.

- *(core)* `block_array::UnknownId`, `diagnostic::DiagnosticData::UnknownId` and
  `resolve::UnsupportedReason::AbsentFromEdition` have a new field, `mapped`, the blocks the Bedrock
  state map pairs with the id, so a struct literal or a pattern naming every field no longer
  compiles: add `mapped: Vec::new()`.
- *(core)* `lock::HashParseError::NonHexChar { index }` is replaced by
  `NotLowerHexDigit { index, found }`, which carries the character too, so a pattern or literal of
  the old variant no longer compiles.
- *(core)* `resolve::ResolvedMemberBinding` has a private field, so a struct literal of it no
  longer compiles outside the crate.

- *(core)* `block_array::UnknownId` and `check::DiagnosticData::UnknownId` have a new field,
  `refused`, each alias and the suggestion with the written pairs it does not take, so a struct
  literal naming every field no longer compiles: add `refused: Vec::new()`.

- *(core)* `block_array::UnknownId` has a new field, `retired`, set for an id only releases older
  than any target used, so a struct literal naming every field no longer compiles: add
  `retired: false`. `diagnostic::DiagnosticData::UnknownId` has it too. `block_array::TargetRegistry`
  has the new provided method `retired_spellings` that fills it.

- *(core)* `intent::SelectorRule` and `resolve::SelectorMatch` gain the public field
  `written_attrs`, so a struct literal of either no longer compiles.

- *(core)* `diagnose_parse_failure` takes a fourth argument, the `&dyn TokenVocabulary` a slot
  row's block id is answered from, and `check::check_with_intended_targets` a sixth, the one a word
  bound where a token belongs is answered from. `suggest::NoTokens` is the vocabulary that names
  nothing.
- *(core)* `block_array::EditionTables` has the new `suggest::TokenVocabulary` as a supertrait, so
  an implementor also says which tokens its packs name (`names`, `abstract_tokens`) and what each
  edition reads a block id as (`readings`, as `suggest::IdReading`).
- *(core)* `ParseError` gains `BlockIdInSlotRow`, which a slot row binding a block id is now refused
  with instead of `ParseError::Syntax`. Its `user_message()` and `Display` offer a canonical token
  in general, no longer `@stone` for `minecraft:stone`.

- *(formats)* `build::every_edition::refused_by_every_edition` takes a
  `build::circuits::EveryEdition`, the circuit findings of a build that weighed every edition, in
  place of `circuits: bool`, and reads each edition's circuit errors from it. A call passing a
  `bool` no longer compiles: pass what `every_edition()` returns on
  `EditionCircuits::build(&ir, None, None, stage)`, which is `None` for a build pinned to one
  edition.
- *(formats)* `build::circuits::check_circuits` takes a fourth argument, `stage`, the new
  `build::circuits::CircuitStage` that says how far each circuit is built. Pass
  `CircuitStage::Laid` for the findings it reported before.
- *(formats)* `portability::portability_for_java` takes a fifth argument, `bedrock_states`, the
  Bedrock state maps an entry Java's tables refute is answered with; `None` answers none.
- *(formats)* `build::finding::Finding` has a new required method, `span`, the primary span, and
  `span_start` is provided from it, so an implementor adds `span`.
- *(formats)* `lock_path::suggested_lock_path` is private. The new `lock_path::lock_name_fix`
  returns the fix that names the path it suggests.
- *(lsp)* `pin::PinnedTarget::version` is removed. `PinnedTarget::resolved` returns the
  `ResolvedTarget`, whose `mc_version()` is that version.

- *(core)* `resolve::UnsupportedEntry` has a new field, `states`, the palette entry's `key=value`
  pairs, which `resolve::UnsupportedReason::StatesUnmapped` no longer has. `cairn info --format
  json` carries `states` on every `unsupported_entries` element, and the note about an entry names
  it as `id[states]`, since an entry's answer depends on its states.

- *(core)* `check::weigh_target` takes `other_floors`, the floors a build of the other edition is
  held to, after `floors`, so a call written with five arguments no longer compiles. Pass
  `declared_version_floors(module, edition.other())`: `E_VERSION_CAP` offers the other edition
  only when one of its targets meets them.

- *(formats)* `world::worlds_in` returns `Vec<OsString>` instead of `Vec<String>`, so a name that is
  not UTF-8 text still names its folder. A caller that shows one uses `to_string_lossy`.

- *(core, formats)* `BlockArray` gains `at_origin`, the array cell `at=0,0,0` names, which a
  hand-built array sets, and `BlockArray::at_cell` names a cell as the new `AtCell`. The errors
  that name a cell carry it as `at: AtCell` in place of `at` or `pos: (u32, u32, u32)`:
  `AttachError::{OutOfBounds, Overlap, PositionedField}`,
  `JavaStructureError::{UnencodableSignText, UnencodableEntity, MalformedNbt}`,
  `BedrockStructureError::{UnmappedBlockEntity, UnencodableSignText, UnmappedEntity,
  UnspelledPainting, FrameCellTaken, UnmappedEnchantment, UnencodableEntity, MalformedNbt}` and
  `SchemError::BlockEntityWithoutId`.

- *(core)* An entity, item or enchantment id the game cannot have is refused at its value, where
  `cairn compile` wrote it and the game dropped what it named: one of the `minecraft` namespace
  with an upper-case letter, such as `spawn type=Cat`, at any target, and one of another namespace
  with one, such as `spawn type=mymod:Golem`, in a Java build. Write the id in lower case, or guard
  a line of another namespace with `@edition bedrock`.
- *(core)* A `spawn` whose `type=` names an entity its edition's pack lists as lacking, as
  `spawn type=text_display` in a Bedrock build, is `E_PARITY_UNSUPPORTED`, where `cairn compile`
  wrote an entity the game drops. Guard the line with `@edition java`.

  Listed here rather than as fixes under `spec/compatibility` "What is not covered by tier":
  `spec/entities` "Two tiers" wrote an item's id, an enchantment's and a `spawn`'s `type=` as
  given, so the build did what the spec said, and the spec changed.

- *(core)* A `connect` that names one port at both ends, as `connect a.door to a.door`, is refused
  with the new `E_SELF_CONNECT`, where it compiled to a walkway file of one path block. Name the
  port it means to join.

  Listed here rather than as a fix under `spec/compatibility` "What is not covered by tier":
  `spec/components-editing-sites` "Ports and `connect`" had no rule against joining a port to
  itself, so the build did what the spec said, and the spec changed.

### Added

- *(lsp)* report synthesis findings, from the build cairn check runs
- *(core)* carry walls up to the roof with `to_roof=true`
- *(formats)* [**breaking**] read a Java property a lift leaves out at its block's default state
- *(core)* try the member nearest a region that builds its block in the suggested patch
- *(lsp)* hover the keywords and keys of an edit line and a slot row's member form

- *(core)* `resolve::resolve_suggesting` resolves as `resolve::resolve` does and answers a word
  bound where a material token belongs from a `suggest::TokenVocabulary` as well;
  `resolve::resolve` and `check::check` answer it from the member forms and abstract tokens alone.

- *(formats)* The built-in Java pack carries `defaults.json`, each block's default state at each
  targetable version, extracted from the same `--reports` as its block tables. `cairn diff-blocks`
  and the language server's `cairn.diffBlocks` read a property a Java lift leaves out at that
  default, as the game places it, so a lift whose stairs, doors or logs face the default way where
  the structure turns them now counts against `state_accuracy`, with a region and an `edit` line
  that writes the state, where it scored 1.000 and "no cell differs" before. A default can move
  between versions: a bare standing sign or banner faces `rotation=0` up to 1.21.4 and
  `rotation=8` at 26.3, and each structure is compared at its own stamp's.

- *(lsp)* Hover answers on an `edit` line, for `edit`, `set`, each member keyword its target names and
  each key it sets, and on the member form a theme's `slot` row binds, such as `sign glowing=true`,
  with their entries in the keyword reference
- *(spec)* The keyword reference has entries for `edit` and `set`, which
  ``cairn docs spec/syntax "`edit`"`` prints

- *(lsp)* The diagnostics synthesize each scope's `logic` lines and bindings under every pin, and
  report what synthesis finds where the passes before it report no error. A misspelt signal
  (`E_LOGIC_UNBOUND_SIGNAL`), a cycle of `logic` lines (`E_LOGIC_CYCLE`) and the other `E_LOGIC_`
  codes, which `cairn check` and `cairn compile` refuse a source for, the `W_LOGIC_` warnings and
  the `E_SIM_ASSERTION_FAILED` of an `assert latency` whose end does not depend on its start,
  showed as a clean file in the editor. The server still lays no circuit, so the codes of the
  passes after synthesis stay with the command line.
- *(spec)* `spec/lint` "Materials and targets" and `spec/redstone` "Connection to the IR and
  phases" say the language server reports the findings of synthesis, which takes no edition and
  lays nothing, where they said it raised none of the Redstone codes.

- *(formats)* `PackView::written_id` answers the id the pinned version writes a canonical token
  under, or `None` where it refuses the block or its state.

- *(core)* The suggested patch of `cairn diff-blocks` also tries a missing or replaced region with
  the member nearest it, at any distance, that builds its block, read as a missing region. A row of
  windows one short leaves cells the walls build, so its region names the walls; the patch now
  tries the windows' `repeat=` there too, even once an earlier line has fixed the walls.

- *(core)* `walls to_roof=true` carries each column of the wall ring up to the roof over it, with
  the walls' material and a theme's `trim=` on the corners. A `gable` and a `shed` leave their end
  walls open under the slope, and an `overhang=` past 1 leaves every wall open under its eave;
  with the key the struct is closed. The wall top stays the last of the `height=` rows, so the
  roof, a `beam` at `<side>.top`, the openings and the volume are where they are without it.
  Written where no roof is over the walls, the key is reported as `W_IGNORED_ARGUMENT`.

### Changed

- *(core)* drop a bound the roof generators already hold
- *(core)* list the refused pairs as state literals
- *(core)* decide which ids are air in one place
- name the keywords that open other body lines as the spec does
- *(core)* gather a site's declared place rows in their own function
- *(redstone)* walk an actuator's surroundings with vectors

- *(core)* `BlockState::is_air` and `BlockState::is_air_id` say whether a block is air, cave air or
  void air, the one definition the constraint checks, the block diff, the `.litematic` block count
  and the evaluation harness now share. `W_NO_ATTACHMENT_FACE` on a painting or an item frame with
  cave or void air behind it now says that the cell holds air, where it gave the block's id. The
  `edition portability` row still counts cave and void air, which a palette holds only where the
  source names them and an edition without them cannot write; the spec now says so.
- *(core)* A redstone dust now joins diagonally through a cell of cave or void air, as through air,
  where either cut the diagonal as a block does; `spec/blockstate` "Connections" now says so.

- *(spec)* The specification leaves draft as `2027.1`, and with it M3 is reached: every example
  compiles clean for Java and loads in Minecraft. `.crn` syntax (chapters 5 to 9 and §10.7), the
  flags, JSON schemas and exit codes of `cairn compile`, `check` and `info`, the language server's
  commands, the diagnostic codes and the tier-1 material vocabulary now break only after a release
  that warns with `W_DEPRECATED`. A command, flag or flag value stays Evolving for its first three
  monthly minors, so what 2026.12.0 shipped, such as `cairn.info`, `cairn.diffBlocks` and
  `cairn compile --structure-format`, turns Stable with 2027.3.0, and what
  `cairn.diffBlocks` returns is the `cairn diff-blocks` JSON, which stays Evolving. Syntax a section
  flags subject to change stays Evolving until the compiler builds it. From now on the specification carries the
  version of the monthly minor that ships it, and a file written against it may declare
  `@cairn 2027.1`; an existing `@cairn 2026.06` stays valid provenance.

### Fixed

- *(formats,cli)* note a litematic too large to read back, and escape names in refusals
- *(redstone)* [**breaking**] refuse a Java actuator any outside block powers through the cell above it
- *(cli)* [**breaking**] offer a world whose name is not UTF-8 as its folder
- *(core)* say which edition refuses an id, and let the unpinned gates take Bedrock's
- *(formats)* [**breaking**] read each state of a Bedrock literal on its own
- *(cli)* name the world's target in the fix of a refused schematic
- *(cli)* escape every path an install prints, and offer a rename for one no argument spells
- *(cli)* quote the paths of a refused --lock and --out as the shell reads them
- *(cli)* offer a lock no other source shares where a name is too long
- *(cli)* offer --out only a .crn path that is not the imported file
- *(cli)* place a pre-release a lock records at its release
- *(formats)* give one import warning for the states one reason leaves unspelled
- *(core)* refuse a string too long for NBT where a pinned build lowers it
- *(cli)* give cairn install refusals a fix that fits the file
- *(cli)* escape the text cairn install reads from a world
- *(cli)* quote the path in every command a note offers
- *(cli)* name a path too long for the file system as that, and import a source that compiles
- *(cli)* refuse a lock path no file can be written at, and say so in cairn info
- *(cli)* compare a lock's mc_version with the target's as versions
- *(core)* read every lock value as its YAML tag types it
- *(core)* escape every source string a finding quotes
- *(cli)* name W_ENTITY_CLIPPING among the checks cairn check --target adds
- *(core,formats)* [**breaking**] answer a shared Bedrock spelling only when every form is shared
- count a structure void as no block in import and build
- *(formats)* read the Java answer back and keep the line's pairs out of a preferred fix
- *(cli)* offer no `--world` on Windows that PowerShell or cmd would expand, and quote every install path as code
- *(core)* escape the place references, member ids and selector strings a finding quotes
- *(cli)* refuse a lock whose directory cannot be resolved, as an artifact's is
- *(core)* leave the cells of a walkway's box its strip does not lay as structure voids
- *(core)* [**breaking**] suggest a slot row's token only when the registry packs name it
- *(formats)* answer E_UNKNOWN_ID with the spelling the Bedrock state map pairs
- *(cli)* offer a `--world` the shell reads back as the folder it names
- *(core)* name a refused lock value by its field and position, in the spec's words
- *(core)* [**breaking**] escape what a message quotes, and refuse a format character in an id
- *(formats)* [**breaking**] name a body's cells as an at= writes them in writer and circuit errors
- *(cli)* take a lock directory that runs through a file as absent on every host
- *(cli)* refuse an install entry the checks cannot remove, and share the folder lookup
- *(cli)* suggest and find a docs title without its backticks, numbered or not
- *(core)* refuse a cairn_version with trailing whitespace and name the hash digit found
- *(cli)* say the version the lock records wherever an unverified lock is read
- *(formats)* refuse the entities the Bedrock pack lacks, and pin the guard a spawn is sent to
- *(core)* skip a strip whose site has an erroring row, and pin the strip checks
- *(formats)* offer a resave only where the file reads back at a target the floors admit
- *(core)* give no move-it-up note to a reference closing a cycle
- *(core)* list E_VERSION_CAP's supported targets right after the noun
- *(cli)* report an unmakeable first entry through errln!
- *(cli)* exempt only a stdout that fails after the files are in place
- *(core)* [**breaking**] compare output names as hosts do, and cut long import names
- *(lsp)* report what cairn check reports for a source every edition refuses
- *(cli)* refuse a world folder the install may not write in the checks, dry run included
- *(cli)* word lock refusals, help and docs suggestions for the reader, not the code
- *(core)* note a later place row only when one declares the id
- *(core)* refuse an upper-case lock hash and an mc_version outside printable ASCII
- *(cli)* offer diff-blocks fixes it takes and note blocks the stamp cannot spell
- *(cli)* word W_PREVIOUSLY_VERIFIED_TARGET for an unverified lock as its info row
- *(core)* word E_VERSION_CAP's target list by the floors the build is held to
- *(core)* judge a walkway strip by the constraint checks against its site
- *(formats)* leave an import's air-only bodies out and cut its body names to fit a file name
- *(core)* refuse a connect that names one port at both ends
- *(cli)* give every palette entry its own glyph in cairn lower's ASCII view
- *(cli)* report an unshipped --target ahead of a lost scope
- *(cli)* keep the exit code when a stream's reader goes or a write fails
- *(formats)* name only Bedrock targets whose state map has a form for an unknown block
- *(core)* offer the other edition in E_VERSION_CAP only where it has a target
- *(core)* compare artifact names as hosts do, and refuse names too long to write
- *(core)* give each W_DEFERRED_MEMBER a note of its own case
- *(core)* raise no wall under a roof whose material the target refuses
- *(core)* offer a raw member the ID the target writes a token's block under
- *(core,formats)* read what a block covers and holds from the game's shapes
- *(redstone)* [**breaking**] hold a counter's feedback in its tile, so it steps after one stage off
- *(core,formats)* [**breaking**] write @stone_stairs and @snow on Bedrock as Java's blocks of those names
- *(core)* import a raw block whose connection states its file leaves out
- *(lsp)* read a fix's literal as the replacement would be read
- *(lsp)* offer a retired id's one block without preferring it
- *(formats)* offer a resave only at a target the source's floors admit
- *(core)* refuse an overlong trade string on its line, and with no target
- *(formats)* offer a Bedrock resave unless its whole palette was first saved at the stamp
- *(core)* judge no strip of a site with a place row that resolved to nothing
- *(core)* refuse a lock's def or theme named true or false
- *(core)* refuse a lock's tag written whole or under a %TAG prefix
- *(formats)* list a refused value's alternatives in Java's order in the portability report
- *(core)* offer an edition scope only where it would hold a build
- *(core)* report a target without the default sign at a hologram built as one
- *(core)* say what a refused door would be to the connect end naming it
- *(core)* end a refused compound at its closing brace, and quote as the rest of the line does behind it
- *(core)* tell a line indented under no body to dedent with the lines under it
- *(core)* write a default that differs between an edition's targets
- *(lsp)* [**breaking**] drop the state pairs a quick-fix's block does not take
- *(core)* [**breaking**] answer block ids only older releases used with the blocks they named
- *(core)* route a walkway round the eaves of a placement it does not join
- *(core)* refuse an entity or item id no edition can have
- *(formats)* [**breaking**] offer an import's resave only for a file not saved at its stamp
- *(formats)* refuse a pack version label no `--target` can name
- *(core)* word a finding's fix for the stamp cairn diff-blocks builds at
- *(formats)* refuse constraint catalog entities no game id or box shape fits
- *(core)* refuse a lock's def, theme, path_material or mc_version no compile writes
- *(core)* report an unknown theme= beside an unknown use= on one place row
- *(core)* name the character an @requires version component may not hold
- *(core)* offer an unorderable part floor its fix on its own requires line
- *(core)* let a redstone dust join diagonally past a block that conducts no power
- *(core)* pour water into cave air and void air
- *(core)* name a hologram in the findings on where it stands
- *(core)* note a connect end on the refused door it names
- *(core)* end a value the lexer refused at an unclosed brace before the line's comment
- *(core)* say why a line indented under one that opens no body is refused
- *(core)* suggest an attribute for a value in a selector's brackets
- *(core)* say a truth row's one-bit pattern is 1 bit wide
- *(core)* say a display without mat_slot= shows nothing
- *(redstone)* [**breaking**] read dust, torches and pistons as the game powers them
- *(core)* attribute each placed def cell to one line and pin every W_EDIT_RIPPLE branch
- *(core,formats,lsp)* keep the round trip strict and spell out what overrides are for
- *(core,formats)* answer a target's own state by whether it says which block
- *(core)* count the cells a placed def's line builds in a body as that line's in W_EDIT_RIPPLE
- *(core,formats,lsp)* write a catalog token's block the target predates through the state map
- *(core,formats)* [**breaking**] answer a Bedrock variant state on a raw block with the token that writes it
- *(core,formats)* [**breaking**] answer a block Bedrock writes alongside others with its catalog token, not a nearest block
- *(core)* read a block by where it came from when checking its derived states
- *(formats)* say an unspelled joining block builds its derived connections
- *(core)* dry Bedrock blocks and connect walkways built waterlogged by default
- *(core)* judge a slot target by every line that reads it
- *(core)* read cave and void air as nothing over a dust's diagonal
- *(core)* refuse the circuit line of a struct lowering skips
- *(core)* prefer a shared slot only between equally near ones
- *(core)* ask a display's cell before its sibling-only slot
- *(core)* [**breaking**] judge a whole painting before its first cell's deferral
- *(core)* name only a floor the target is below when no target meets every floor
- *(core)* leave a nested level holding logic or asserts alone and drop the empty-body claim
- *(core)* name a non-opening port member at any level depth and word ports as doors or windows
- *(core)* correct the connect place-id docs and pin later-row endpoints
- *(formats)* share the lock's version label rule with the pack loader and quote the code point
- *(core)* read a lock number as its YAML tag types it, and pin the strict schema
- *(core)* [**breaking**] name a circuit the structure refuses by its at= cell, and leave outside-grid refusals in array coordinates
- *(core)* [**breaking**] mark the selector field a breaking change and test quoting where it is raised
- *(core)* word a palette refusal and intern's panic for a state held past the last slot
- *(core)* read a beam's pillar and a derived state as the canonical token's own block
- *(formats)* compare a Bedrock block written under another id as an import spells it
- *(core)* leave a chunk of air alone out of an import's site
- *(core)* keep dry a block the game builds waterlogged by default
- *(core)* offer a member form only for a slot a hologram reads
- *(core)* refuse a circuit line's own region= or void= as E_INVALID_MEMBER in every scope
- *(core)* suggest a slot every edition's variant declares when unpinned
- *(core)* refuse a painting its own line puts outside the struct
- *(core)* report a member a sibling-variant slot leaves unbuilt
- *(core)* report an empty level nested in a level at its own line
- *(core)* name the floor no target meets when E_VERSION_CAP finds no valid target
- *(core)* point a connect naming a later place row at that row
- *(core)* take only doors and windows as a connect's port candidates
- *(core)* quote a theme selector with every attribute its row writes
- *(core)* look a state up only among the slots a palette index names
- *(formats)* give every voxel-diff caller Java default states and check row defaults
- *(core)* offer dropping a library slot's row only when no line of the file reads it
- *(core)* find a region's nearest builder only when the patch reaches it
- *(core)* name the library def on every finding about its slot's binding
- *(core)* raise E_SELF_CONNECT only on an opening, and name unambiguous ports
- *(core)* leave a door its own phase split to that phase's finding
- *(redstone)* report a cycle once on its first line, cap its path, and build the reader graph once
- *(core)* [**breaking**] weigh the other edition against the floors its own build is held to
- *(core)* say what to write only for the exact shape each refusal names
- *(core)* decide the lines a guard refuses in one walk that check and lower share
- *(core)* name the thin size and its growth for a def by a wall of no interior
- *(core)* keep the softened slot finding whatever the place order
- *(core)* name the roof whose rise W_STRUCTURE_TOO_LARGE counts
- *(core)* keep each deferral note true and report a slot every variant refuses
- *(tree-sitter,core)* pair raw-value quotes as the parser does
- *(formats)* check a grid against its dims before placing its item frames
- *(lsp,vscode)* complete and highlight logic, assert and requires lines
- *(redstone)* name a cycle's loop and a missing operand, and offer no rename that closes a loop
- *(core)* refuse a Bedrock spawn of a display entity
- *(core)* say what the furniture library answers in a site row and a library slot refusal
- *(core)* refuse an unusable circuit `void=` in one wording, with the layers to write
- *(core)* name W_EDIT_RIPPLE's cell as an at= writes it
- *(core)* read only the first repeated header, and weigh a listed version once
- *(core)* report a later phase's member that leaves half a door
- *(core)* read chained brackets on a member line as one selector and refuse an indented edit line
- *(core)* correct where edit findings point and what E_EDIT_UNMATCHED says
- *(core)* name a def's wall columns in order and in the singular when it does not fit
- *(core)* say what to write for a negative value, a keyless triple and a stray block id
- *(core)* name every theme variant in an unpinned slot finding's fix, and say what a bare slot value meant
- *(core)* add no note to E_PARSE for an @cairn value that is no version
- *(core)* drop E_UNKNOWN_ID's unreachable target advice and suggest past a namespace slip
- *(core,tree-sitter)* agree on size extents, boolean block id halves and quoted tabs
- *(core)* name what sets each axis of an extent W_STRUCTURE_TOO_LARGE refuses
- *(core)* end the plural W_ENTITY_CLIPPING primary as a sentence
- *(website)* label the 404 page at a missing .md or .txt path as HTML
- *(website)* serve the Markdown and text files as UTF-8
- *(formats)* keep a lantern under a cactus or a honey block unwarned
- *(redstone)* hold every latch and counter while a circuit comes to rest
- *(redstone)* refuse power through a block the target cannot answer for
- *(formats)* bound the voxels a litematic's regions hold together
- *(core)* write a shared family's moved default, and only where every target takes it
- *(redstone)* raise a comparator's rear need past the strengths its net does not lay at
- *(formats)* check a catalog's namespace after its schema version
- *(redstone)* point a dust only where it points whichever way an unsettled block conducts
- *(vscode)* highlight a snapshot or pre-release floor as one label
- *(website)* find the line a `}` closes instead of outdenting from the one above
- *(redstone)* buffer a comparator's rear input for the net it drives
- *(formats)* answer a Bedrock literal with the Java blocks its states pick
- *(formats)* list a Bedrock property's values in Java's order
- *(website)* indent the playground's next line inside the body a line opens
- *(vscode)* highlight the floor after @requires as on a requires line
- *(tree-sitter)* highlight both sides of a truth row alike
- *(redstone)* name the floor-row blocks that leave a riser no turn, and pin each block that powers the one under it
- *(formats)* count a model box closed across both horizontal axes as covering a wall
- *(formats)* say what a block entity's id holds when the file stores none
- *(formats)* narrow a shared block version's targets by what they declare first
- *(redstone)* [**breaking**] refuse an actuator a block outside the circuit powers
- *(redstone)* keep dust from under the circuit block a floor-row block powers whole
- *(formats)* count only a model's top and bottom faces as covering a wall's post or side
- *(formats)* read a block entity with no id as the block at its cell
- *(formats)* stamp a shared Bedrock block version with a target that declares every block
- *(formats)* say a display's translation is along its own axes, and pin its facing
- *(redstone)* count only dust in a refusal and lay no buffer on a repeater's rear
- *(formats)* keep a built block's connection states when diff-blocks reads it by id alone
- *(redstone)* refuse a riser's floor block and what stands beside it in one finding
- *(eval)* read a block as closed only where a closing fence ends it
- *(formats)* count the names Regions holds and refuse a block entity field stored twice
- *(redstone)* name only the floor block for an observer at y=1 over air
- *(formats)* take two listed entries whose names fold alike as a link
- *(formats)* stand a Java block or item display's drawing on the middle of its cell's floor
- *(redstone)* refuse an actuator over a floor block its riser would drive too
- *(redstone)* run a source group's way back through a repeater it does not power
- *(eval)* read an attempt's program as CommonMark reads a fenced code block
- *(formats)* refuse a Bedrock state mixing two blocks' properties at its line
- *(formats)* import a Bedrock wall with no canonical state by its id alone
- *(formats)* refuse an entry stored twice in .litematic and .mcstructure files
- *(formats)* refuse a version label outside printable ASCII when loading a pack
- *(redstone)* name only what an observer's line gets wrong in its fix
- *(formats)* tell a path that names the source by its canonical caseless match
- *(formats)* read a state a Bedrock family leaves open at each value it holds
- *(formats)* name the undeclared Java block a Bedrock entry is a state of
- *(formats)* [**breaking**] say why an import writes a Bedrock block by its id alone
- *(formats)* read a Bedrock id as the state its family pins in the face and support checks
- *(redstone)* give place-and-route refusals only fixes that can work
- *(formats)* name the Bedrock id that writes a state another id has no form for, and no version that refuses it too
- *(formats)* read an unnamespaced block id in minecraft and refuse a second block entity at one voxel
- *(formats)* refuse a constraint catalog that adds a key for its newer schema
- *(formats)* refuse an unknown painting in the name of the edition info was asked about
- *(formats)* answer no written id for a token whose state the version refuses
- *(formats)* refuse a pack file a link leads out of the pack directory
- *(lsp)* say where a token builds and under which id
- *(formats)* [**breaking**] name the grid and a fix where an item frame hangs outside it
- *(formats)* refuse a key or path a registry pack's schema does not allow
- *(formats)* fold the litematic index refusal into the reader-refusal fragment
- *(formats)* give an outside-the-grid refusal its fix after ". Fix: "
- *(formats)* name the valid indices when a litematic region's index leaves its palette
- *(formats)* name the cells a grid holds when refusing a block entity outside it
- *(formats)* import the shared namespaced helper in the defaults component
- *(formats)* give only a `.schem` of Version 1 the DataVersion reason
- *(formats)* spell a float state in decimal and name one SNBT cannot spell
- *(formats)* say why a reader refuses a newer version or an index off the palette
- *(formats)* leave a frame on a grid its dims disagree with where it is
- *(lsp)* offer under a body line only the members that stand there
- *(lsp)* weigh logic synthesis errors before a hover shows a resolved_state
- *(lsp)* say an entity's line has no cell instead of listing empty structures
- *(lsp)* stop queued work at exit, key the hover cache on the text
- *(lsp)* hover shows what a body place builds, answered off the dispatch thread
- *(redstone)* fill the circuit's top layer under an empty floor-row cell
- *(redstone)* drive a framed door from under the door
- *(redstone)* let a wire leave a counter from its feedback row
- *(redstone)* note a pressure_plate member in a riser's way by its keyword, at its own line
- *(tree-sitter)* keep every word a truth table refuses inside the table
- *(tree-sitter)* keep a broken line's error to its line under the 0.27.3 runtime
- *(tree-sitter)* keep every broken line of a truth table to itself
- *(tree-sitter)* tell a comment line's start from its end after a lone \r
- *(tree-sitter)* keep a comment ending a file after a directive or an edit line
- *(tree-sitter)* keep an unfinished truth table's error to its line
- *(tree-sitter)* cross a blank or comment line to the next declaration in a reparse
- *(tree-sitter)* end a broken line's error at its break only inside a body
- *(tree-sitter)* keep a refused body line's error on that line

- *(redstone)* A `mux`, or another cell whose output two of its parts drive, is no longer refused
  with `E_ATTENUATION_LIMIT` saying the signal leaves a buffer repeater at 0. Delay insertion took
  a buffer repeater laid for one part's signal, which the other part's signal never reaches, as
  where that other signal was last restored: a `mux` driving a lamp was refused this way in a
  struct of 28x24 or more, and laid in a smaller one.

- *(formats)* On Bedrock, a block spelled by its Bedrock id is read as the canonical states its
  palette entry reads as, each state it leaves out filled in, by every constraint check (`spec/lint`
  "Constraint checks"), by the connection rules and by a water `fill`. A floor bound to
  `@oak_double_slab` holds a door and a lever as one bound to `@oak_slab[type=double]` does, with no
  `W_UNSUPPORTED_BLOCK` or `W_NO_ATTACHMENT_FACE`, keeps water in and entities out as a full block
  does, joins a fence beside it, and is not waterlogged by a water `fill`. Bedrock's
  `flowing_water` and `flowing_lava` are read at each `level` they may hold, so they pass no
  redstone power, as `water` and `lava` do.

- *(formats)* `@stone_stairs` and `@snow` build Java's blocks of those names on Bedrock, which
  gives their IDs to cobblestone stairs and a full snow block. Bedrock's stone stairs are
  `normal_stone_stairs` and its snow layer `snow_layer`, so `@stone_stairs` built the same block as
  `@cobblestone_stairs`, `@snow` the same as `@snow_block`, and `@snow[layers=3]` was
  `E_STATE_DOMAIN`. `cairn info` names the ID each is written under, and a registry pack whose
  state map gives such a block no one Bedrock ID of its own is refused
- *(core)* The finding on a canonical token in a raw member's `mat=` offers the ID the target writes
  the token's block under, `minecraft:normal_stone_stairs` for `@stone_stairs` on Bedrock, and none
  where no one ID places it. It offered `minecraft:<token>` whatever the target.

- *(core,formats)* An `E_UNKNOWN_ID` for a Java block that a Bedrock target writes, in every form,
  only as a block it writes others as too, such as `@red_bed`, which every dyed bed shares as
  `bed`, no longer names the nearest block by spelling (`red_sand`, `blue_ice`, `straw_bed`),
  which the language server offered as a quick fix that built that block. It says which block the
  target writes it as and names the material tokens a `bed` member builds it from, `@bed.default`
  and `@bed.red` for `@red_bed`, or says that none does, as for a potted plant or a banner. A floor
  head on Bedrock 1.21.0 is answered so too, rather than with its alias `skull`, which the language
  server offered as the preferred quick fix and which built a head of no kind.
- *(formats)* `cairn info` reports such a block as written as that block, rather than as declared
  by no version with `did you mean` the nearest one.

- *(core)* A `spawn` whose `type=` names an entity its edition's pack lists as lacking, as
  `spawn type=text_display` in a Bedrock build, is `E_PARITY_UNSUPPORTED` at its line, as the
  `text_display` keyword is, with a further note that asks for an `@edition java` guard, where
  `cairn compile` wrote an entity the game drops. `cairn check` with no edition weighs such a spawn
  by each edition apart.
- *(formats)* The Bedrock writer refuses an entity whose id the Bedrock pack lists as lacking, such
  as a display entity, whichever line placed it.

- *(formats)* At a Bedrock target `E_STATE_DOMAIN` lists the values a property takes in the order
  Java's block table does, in the message and in `valid`, and so does the `cairn info` report on a
  state no Java block has. Where Bedrock writes one Java block as several, they were listed block by
  block: `light`'s `level` as `0, 10, 11, …, 1, 2`, and a slab's `type` as `double, top, bottom`

- *(formats)* The `W_SEMANTIC_LOSS` `cairn import` raises for a Bedrock block it writes by its id
  alone says why the block has no canonical state. A block that stores states as tags no state map
  reads, such as a short, names every such state. A block written as a state of a Java block the
  target does not declare, such as a water or lava cauldron or a big dripleaf stem, names that
  block and says what the state map does with the state spelled with the Bedrock block's own id:
  writes another block, or refuses it, and why. Both were reported as a block the map has no state
  for.

- *(core,formats)* A Bedrock state literal naming the pinned version's own state for a block, such
  as `stonebrick[stone_brick_type=mossy]` or `sand[sand_type=red]` at bedrock 1.21.0, was told the
  block "takes no state", and the only fix it offered, removing the key, built plain stone bricks
  or sand with no further finding. The `E_STATE_DOMAIN` now says the key is the target's own name
  for a state of the block, while a state literal names the block's canonical states. Where the
  pair says which block it is, the fix names the canonical token the target writes as that pair,
  `@mossy_stone_bricks` or `@red_sand`, to bind through a theme slot on a raw block or to write in
  place of a token; several such pairs name only the blocks that carry them all, and a byte state
  reads `1` and `0` as `true` and `false`. A pair the block is written with anyway, or one that says
  how it stands, such as a button's `facing_direction`, is still removed, and a value the target
  does not give the key is answered with the nearest one it does. The `E_UNKNOWN_ID` of a raw
  `minecraft:mossy_stone_bricks` there names the same token, and no longer offers the alias
  `stonebrick` or the nearest ID, either of which builds another block.

- *(formats)* A block entity outside its grid, refused by the volume constructors and every
  structure writer, named the grid's size as Rust's `Dims { x: 1, y: 1, z: 1 }` or `(2, 2, 3)` and
  said nothing of how to fix it. Each now writes the size as `XxYxZ`, as every other size message
  does, names the cells the grid holds and says to move the block entity onto one of them or widen
  the grid:

  ```text
  block entity `minecraft:comparator` at (2, 0, 0) lies outside the 2x2x3 grid, so no block holds it; the grid's cells run from (0, 0, 0) to (1, 1, 2). Fix: move it onto one of those cells, or widen the grid to hold it
  ```

- *(formats)* `cairn import`, `cairn diff-blocks` and the editor's diff-blocks command read a block
  entity of a `.nbt`, `.litematic` or `.mcstructure` that stores no string `id`, such as the one
  `raw_block … nbt={Items:[]}` writes, as named by the block at its cell, and the import counts it
  under that block's id where it reports block entity data lost. They refused such a file before,
  so none could read a file `cairn compile` had just written from a source the spec accepts.
  `StoredBlockEntity::id` holds that block's id for such an entry, and a non-string `id` stays in
  its `data`.

- *(redstone)* On Java, a wire out of an `and` that is too weak for the input it feeds, with no spot
  for a buffer repeater, is lifted by a buffer in the wire into the comparator's rear, instead of
  being refused with `E_ATTENUATION_LIMIT`: `sig.a and sig.b` lighting a lamp in a 12x10 struct was
  refused at `void=5` and laid at `void=4`.

- *(formats)* Whether a path `cairn compile` or `cairn import` writes through, or `cairn info` notes
  `cairn compile` refusing, reaches the source by its own name or through a link compared the two
  file names in lower case only. Where a directory takes the two Unicode normalizations of a name,
  or `σ` and `ς`, as one name, as APFS does, a path spelled the other way was refused with a note
  saying a link makes them one file. A hard link beside the source whose name differs from it only
  in case, which a case-sensitive directory keeps as an entry of its own, was refused with a note
  to rename the source, which does not help. The names are now compared by Unicode's canonical
  caseless match, as artifact names are, and two spellings that match are one name unless the
  directory lists both as entries of their own.

- *(formats)* At bedrock 1.21.0, `@floor.stone.smooth`, `@wall.stone.smooth` and `@column.default`
  wrote a `minecraft:stonebrick` palette entry with no `stone_brick_type`, which that version's
  block table gives the block. The built-in Bedrock pack now names `minecraft:stone_bricks` for
  them at every version, and the state map writes it as `stonebrick[stone_brick_type=default]`, the
  entry `@stone_bricks` writes there.
- *(core)* An abstract token's block, or a member's default block, that the pinned version does
  not declare resolves as a canonical token's block does, through the version's meaning, alias and
  state-map tables, so a registry pack need not carry an `overrides` entry for a version that
  writes the block under another ID.

- *(cli)* `cairn check --help` names `W_ENTITY_CLIPPING` among the checks a `--target` adds, with the
  three it already named.

- *(core,redstone)* A `circuit` line whose `region=` or `void=` reserves nothing is
  `E_INVALID_MEMBER` in every scope, a `def` no `place` reaches and a `struct` lowering skips for
  having no `size=` or too large a footprint included. Such a line was accepted there without a
  finding unless its scope had logic and the run laid its circuit, which `cairn lower` without
  `--edition` never does, and placement then reported it as `E_NO_CIRCUIT_REGION`. A source with
  one now fails `cairn check`, `cairn compile` and `cairn lower`. Its `region=` faults are worded
  as its `void=` ones are, with the reason and a `Fix:` note.

- *(redstone)* The circuit block now fills the reservation's top layer wherever the circuit leaves
  it empty, and no longer only under a block of the floor row. A struct with a `circuit` under a
  roof's `overhang=` was built with the ring open from the floor row down to the reservation's
  bottom layer, a trench around the building, and so was any other column the floor row left
  empty. Such a column is now closed one row under the floor row, except at a voxel the circuit
  keeps empty: one where a block would take a torch's power from under it, cut a climb of dust past
  it, or stand behind dust that joined nothing when a wire left it, which points back into that
  voxel. The dust, torches and blocks the circuit lays are the ones it laid before.

- *(core)* A `circuit` line whose `void=` is not a whole number from 1 to 4294967295 is refused
  with a message that names that range and what `void=` reserves, as is a line with no `void=`,
  and both carry a fix offering `void=3`. A decimal, a word or an integer past u32 was told that
  `void=` must be a non-negative integer that fits in u32, a range that admits the `0` another
  message refused, and no message offered a value that builds. A `def` no `place` reaches gets the
  same reason and fix, where its fix asked for an integer `>= 3`.
- *(redstone)* A scope with logic and no `circuit` line is offered `void=3`, where it was asked for
  an integer `void=` >= 3.

- *(tree-sitter)* The comment lines that end a file below a body line are nodes of the tree, so an
  editor highlights them. A run of comment lines below a body line parses in time linear in its
  length: 20,000 of them took about 4 seconds.

- *(xtask)* `cargo xtask lint comment-length` counts a doc comment that a blank line, an attribute or
  a `//` comment splits as the one doc rustdoc builds from it. Each part had its own budget.

- *(lsp)* completion on an indented body line offers only what `cairn check` takes there: under a
  `level` no `level` or `circuit`, under any other member no member keyword, and under a `logic`,
  `assert`, `requires` or `theme` line nothing.

- *(core)* A `connect` endpoint naming a `place` row further down its site is still
  `E_UNRESOLVED_PLACE_REF`, but its note now points at that row and says to move the `connect` row
  below it, as an `east_of=` / `north_of=` naming a later row already did. The nearest-match guess
  it carried named a different, earlier row; it stays for an id no row declares.

- *(formats)* `parse_constraints` refuses a constraint catalog of a newer schema that adds a table
  or a key with `ConstraintsError::UnsupportedSchemaVersion`, as it does one that adds none, where
  it answered that the catalog does not parse.

- *(redstone)* A `counter` steps on every rise of an operand that holds each change for one stage,
  on both editions. It missed the rise after an off of two ticks in some turns of its tile, and in a
  built circuit after a longer one too, where the wire its output ran back by took a buffer
  repeater. Its output now changes three ticks after the operand, one sooner than before, its tile
  is smaller, and it holds up to five stages.
- *(redstone)* A circuit that holds a `counter` fits `void=3`, as any other does.
- *(redstone)* A `latch` or a `counter` whose operand pulses while the circuit comes to rest is
  built off. `latch(set=edge_falling(sig.a and sig.b), reset=sig.c)` was built on, with every sensor
  off, and `counter(edge_falling(sig.a and sig.b), 1)` could be one step ahead.

- *(core)* A `W_DEFERRED_MEMBER` whose note was the list of the roles lowering builds carries a
  note about its own case and how to repair it. A `place` row placed off a row that did not lower
  names that row (`` `east_of=b` names a place that did not lower ``), and its note says that row's
  own finding says why and that this row is placed once it lowers. A row whose origin or far edge
  leaves the 32-bit range gives the repair in a note of its own. A `floor` or `roof` under a raised
  `level`, and a `window` with `repeat=` above 1 and a `sym=` that is `true` or unreadable, say what
  to write instead. A `mat_slot=` binding whose bracketed states are not applied asks for the
  binding without them.
- *(core)* A `beam`, `door`, `window` or fixture whose cells leave the struct's block array gives
  the array's size in cells and asks for a move that keeps every cell inside.
- *(core)* A `painting` its own line puts outside the struct gives its variant's size, how many of
  its columns and rows leave, and the repair: a smaller `variant=`, or, where the variant fits the
  struct, a move with `offset=` and `y=` by a wall or with `at=` at a coordinate triple.
- *(core)* A member built from its default block after its slot's own finding, or under the scope's
  `W_NO_THEME_BOUND`, draws no second finding. The `W_DEFERRED_MEMBER` that says it falls back is
  kept, for a `pressure_plate` too, where nothing else reports it: in `cairn info`, and in
  `cairn lower` with no `--edition`, on a slot only a sibling variant of the theme binds. Its note
  says to bind the slot in that theme or to pin the edition (`spec/lint` "Lowering").
- *(core)* With no `--edition`, `cairn check` and the language server report a `mat_slot=` that
  every edition's theme variant refuses even when another error is reported (`spec/lint` "Error vs
  warning").

- *(formats)* `cairn diff-blocks` compares a block a Bedrock target writes under another id, such
  as `@bricks` or a wall torch, as an import spells it, so a `.mcstructure` that `cairn compile`
  wrote no longer fails against its own source. A built block whose Bedrock form no canonical state
  at the stamp writes, such as `@lava_cauldron` at 1.21.60, compares by that form's id alone, as the
  file's own cell does, keeping only the connection states it is built with, such as an
  `@andesite_wall`'s at 1.21.0, and a note names it with the warning an import gives it.

- *(core)* under `cairn diff-blocks` and `cairn.diffBlocks`, a finding another target would clear,
  such as `E_UNKNOWN_ID` on a block a later version adds, offers another block or saving the
  structure file again at a target that clears it and the source's floors admit, where it advised a
  `--target` the command does not take and a `@requires` floor the file's stamp then failed. A
  `TargetRegistry` names the file through the new `stamped_file`, which is `None` by default

- *(cli)* When a source's floor rules out the stamp of the structure file `cairn diff-blocks` reads,
  the `E_VERSION_CAP` refusal no longer offers `--target`, which the command does not take. Its fix
  lowers the floor to the stamp or below or, when a shipped target clears every floor, saves the
  structure file at the oldest one whose files read back with a stamp every floor admits. Its
  closing note says the source's floors must admit the stamp, since a `def` or `theme` floor
  refuses it as an `@requires` does. The language server's `cairn.diffBlocks` carries the same
  lines.

- *(cli)* `cairn diff-blocks` notes on stderr the Bedrock blocks of the structure file that the
  stamp's state map has no canonical state for, with the warnings `cairn import` gives for them.
  Such a block is compared by its id alone, as the import writes it, so a state region over it, and
  a patch that "fixes" a correct source, now come with their cause.

- *(formats)* A Java `block_display` or `item_display` stands what it draws on the middle of its
  cell's floor. The block stood half its size off toward +x and +z, and the item sank halfway
  into the floor, since the game draws a block out from the display's position and an item
  centred on it.

- *(core)* A coral, coral fan, coral wall fan, `conduit` or `sea_pickle` that no water `fill`
  reaches is written `waterlogged=false`, a `connect` walkway's included, on Java and Bedrock alike.
  Its palette entry left the state out, and the game places these blocks waterlogged by default, so
  the structure loaded with water in each, though nothing in the source poured any there. A raw
  member's block still keeps its state as written, waterlogged where it leaves `waterlogged` out.
- *(core)* `W_WATER_SPILL` warns of a raw member's block that leaves `waterlogged` out where the
  target places it waterlogged, as it does of one written `waterlogged=true`.

- *(core)* A redstone dust joins dust a row up or down past a block that conducts no power, such as
  glass, as the game joins it. Any block in the way cut that diagonal before, and still does where
  it conducts or the target's `conductors` table does not settle whether it does.
- *(redstone)* Where the target's `conductors` table does not settle whether a block in the way of
  a dust's diagonal conducts, or no version is pinned and versions disagree, an actuator beside the
  dust is refused only when the dust points at it either way.

- *(redstone)* Place-and-route keeps dust out of the layer under the top one beneath a floor-row
  block that powers the block under it whole: a pressure plate, a trapped chest, a lectern, a
  detector rail, a sculk sensor or calibrated sculk sensor, an observer with `facing=up`, a lever
  or button with `face=floor` or a lightning rod with `facing=up`. A plate that nothing reads,
  stood over another signal's wire, a riser's dust or a cell's, powered the circuit block under it
  and drove that signal, while `cairn check` passed and `assert truth` held. A pad's own dust still
  runs under its sensor.

- *(core)* A finding on a member's line notes only the `edit` lines that set one of the member's
  keys, saying the edit sets a key of the member, and so does `W_EDIT_RIPPLE` among the edits of
  its body. An edit whose every key is refused with `E_EDIT_UNKNOWN_KEY` sets nothing, and was
  named as changing each member it selected.
- *(core)* A body's `place use=` that names no def is `E_UNRESOLVED_PLACE_REF` at its value. One an
  edit writes is reported once at the edit's value, as a `mat_slot=` or a block id an edit writes
  is, rather than at the line of every `place` the edit selects.
- *(core)* `E_EDIT_UNMATCHED` quotes every attribute the edit's selector writes, a repeated key
  each time, where it showed only the last value of a key written twice.
- *(core)* An edit that would select only lines refused under an `@edition` guard, were every
  guard's lines written outside it, is not `E_EDIT_UNMATCHED`. The refused line's
  `E_SEMANTIC_IN_EDITION_GUARD` carries a note at the edit instead.
- *(core)* A guard indented under a line another guard does not refuse, such as a `raw_block` in
  a guarded `raw_repeat`, refuses its own semantic lines with `E_SEMANTIC_IN_EDITION_GUARD`, as a
  guard anywhere else does, where they drew no finding.

- *(core)* `W_EDIT_RIPPLE` names the first cell it changed as a member's `at=` would write it,
  counted from the low corner of the body's `size=` footprint, as the constraint checks do
  (`spec/lint` "Naming a cell"). It counted from the corner of the block array, which a roof's
  `overhang=` widens past the footprint, so under `overhang=2` the cell `at=6,1,1` was named
  `(8, 1, 3)`.

- *(core)* An edit of a `fill` in a `def` a body places drew `W_EDIT_RIPPLE` on the `place` line
  at the very cells the edit changed. `W_EDIT_RIPPLE` now leaves out the cells a selected `fill` of
  such a def built, as it did for a def a `site` places, and a finding in that body carries a note
  at each edit that sets a key of a member of the def.

- *(lsp)* Completion at the start of a body line offers, after the member keywords, the other
  keywords whose lines stand there: `logic` and `assert` in a `struct` or `def` body, and
  `requires` at a `def` or `theme` body's own level. They open lines of their own in those
  bodies, yet only the member keywords were offered.
- *(vscode)* The grammar highlights the `logic`, `assert` and `requires` lines: the logic
  primitives on them (`and`, `not` and the other infix and prefix ones as operators, `mux`,
  `delay` and the other called and applied ones as built-in functions), the words of an `assert`
  (`truth`, `always`, `eventually`, `within`, `latency`), and a floor's edition, `version>=` and
  version. It also highlights the braces and keys of the `nbt={...}` compound an `edit` line
  sets. All of these were plain text, in VS Code and in the site's playground, which highlights
  with the same grammar.

- *(core)* A `level` inside another `level` with no member, `logic` or `assert` line under it is
  `E_UNSUPPORTED_NESTING` at its own line, whatever its `y=`, when the outer `level` groups its
  members, where it passed without a finding.

- *(formats)* `parse_constraints` refuses an `entity_aabb` row with an entity id whose path is empty
  or that holds a character no resource location does, a `depth` on an entity that hangs on no face,
  and a painting or item frame with none. It also refuses a catalog whose `namespace` no id is in.
  Each loaded, and gave an entity a box no build looks up or one of the wrong shape.

- *(core)* A `W_ENTITY_CLIPPING` whose entity's box reaches into more than one place ends its
  sentence, as in "its box reaches into 2 places it must stay clear of: the first is the full block
  `minecraft:stone` at 4,1,4", where it stopped on a dangling comma.

- *(core)* An entity, item or enchantment id the game cannot have is refused at its value: one of
  the `minecraft` namespace with an upper-case letter, such as `type=Cat` or
  `minecraft:Text_Display`, at any target, with the lower-cased id offered, and one of another
  namespace, such as `mymod:Golem`, in a Java build, with the `@edition bedrock` guard that keeps
  it. `check` passed them and the game dropped what they named when it placed the structure.
  `TargetRegistry::inadmissible_id` and `EditionTables::inadmissible_id` answer the second, and
  `PackView::standing_for` has a view refuse only what none of several editions can have.

- *(core, cli)* Every finding that quotes a value the source wrote escapes each control, format and
  whitespace character other than a space in it, as the ones that quote an `id=` do (`spec/lint`
  "Quoting source text"): a `use=`, `theme=` or `mat_slot=` nothing declares, an argument of the
  wrong kind, a version of `@intended_targets` and the members `W_SEMANTIC_SENSITIVITY` names. The
  `intended targets` and `semantic-sensitive` rows of `cairn info` escape theirs too, and
  `--format json` keeps them as written. An ANSI sequence or a bidirectional control in a string
  literal reached the terminal before

- *(core, redstone)* A message that quotes an `@cairn` or `@requires` value, a member's `id=` or a
  value that names one (an `east_of=` or `north_of=`, a patch's `[id=]`, a suggested port, beam
  anchor or villager), a selector's string value, or a lock's refused key, variant or identifier
  writes each control, format and whitespace character other than a space as its escape, such as
  `\u{7f}`, `\u{202e}` or `\n`, so a character that prints as nothing still shows, and a line break
  or bidirectional control in a source or a received lock cannot add or reorder a line of `cairn
  check`'s, `cairn info`'s or `cairn compile`'s output (`spec/lint` "Quoting source text"). `E_PARSE`
  names a format character such as U+200B or U+202E by its code point alone, as it does a control
  character.

- *(eval)* An attempt's program is read as CommonMark reads a fenced code block: one fenced inside a
  list item or a blockquote is found, a fence indented four spaces or by a tab is content rather
  than one that opens or closes a block, so a reply's program is no longer missed or cut short.

- *(cli)* A run whose stderr reader had gone, as in `cairn check x.crn 2>&1 | head -1`, panicked
  on its next diagnostic and exited 101, or aborted in a release build. So did a stdout write that
  failed for a reason other than a closed pipe, such as a full disk, even after `cairn compile` had
  written its files. A diagnostic whose reader has gone is now dropped, as stdout's lines already
  were. Any other failed write ends the writes to that stream, is reported on stderr while stderr
  takes it, and turns an exit of 0 into 1, since the run could not say what it found. The one
  exception is a stdout that fails once `compile`, `import` or `install` has put its files in
  place: the command keeps its exit code and warns on stderr that the lines naming the files were
  lost. `cairn --help` and `--version` whose stdout fails exit 1 too, where they exited 0.

- *(formats)* The `.mcstructure` writer's refusal of an item frame outside the grid, which only a
  hand-built `BlockArray` reaches, names the grid's size and cells and how to fix it, as its refusal
  of a block entity there does

- *(formats)* `bedrock_structure::frames_as_blocks` panicked on a hand-built block array holding an
  item frame whose grid held fewer voxels than its dims. It now leaves an array whose grid is not
  one voxel per cell as it is, since every writer refuses that array. The `.mcstructure` builders
  check such a grid before the item frames in it, so one whose voxel count overflows is refused for
  that where it panicked, and one holding voxels on an empty axis for its voxel count where its
  frame was said to hang outside the grid. A compiled block array always matches its dims, so only
  the library API could reach this.
- *(core)* `Dims::index` returns `None` for a cell whose offset a `usize` cannot hold, where it
  overflowed.

- *(redstone)* A door a signal opens is driven from under the block it stands on when its theme
  frames it with a `door[...] -> frame=` row. The circuit took the frame's cells for the door's own,
  so the riser's upper torch hung under the frame's lowest cell, one cell beside the door: the
  struct compiled clean, its `assert truth` passed, and in the game the door never opened. The same
  reading made two false refusals, both gone:
  - a sensor beside the frame and not beside the door was `E_ROUTE_UNREACHABLE_COMPONENT`, as a
    block outside the circuit powering the door;
  - an observer watching a cell of the frame was `E_NO_PORTABLE_IMPL`, as one watching the door.

- *(formats)* What a block covers of a wall under it is read off the bottom of its collision shape,
  as the game reads it, where it was read off the block's model. An upright chain, a cactus, an
  ender chest, two to four sea pickles or a piston's head facing up covers the post alone, a
  campfire the post and every side, and a torch, a floor button, a pressure plate or one layer of
  snow nothing. So a wall under one of them stands its sides `tall` and raises its post where the
  game does.
- *(core)* A wall under a chest raises its post, and stands tall toward the other half of a pair, as
  the game builds it. A chest covered nothing.
- *(formats)* Which faces of a block are sturdy is the game's own answer too. Leaves, honey, cactus
  and powder snow have none: a torch or redstone dust on one is `W_UNSUPPORTED_BLOCK` and a lever or
  a ladder `W_NO_ATTACHMENT_FACE`, where neither drew a warning, and a pane, fence or wall no longer
  joins honey, cactus or powder snow. The back of a ladder, the bottom of a campfire, and every face
  of a barrier or a shulker box are sturdy.

- *(core)* A member of a later phase that takes one of the two cells of a `door`, such as a `sign`
  on its upper cell or a `bed` whose head lies in the doorway, is now `W_PHASE_CONFLICT` at its
  line, with a note at the `door`. The game removes the half it leaves, so the structure held no
  door and nothing said so. A member of the `raw` phase is still not reported, since its line asks
  for the block it writes.

- *(eval)* The evaluation harness reads `minecraft:cave_air` and `minecraft:void_air` as air, as
  the compiler does. A reply that built nothing but either passed its attempt and counted toward the
  zero-shot and convergence rates; it is now an empty build and draws the "builds no block" answer.

- *(eval)* The AST diff sorts every list of `key=value` arguments by key, a theme slot's member
  form included, and compares an `nbt={...}` compound without the spaces outside its quoted
  strings. Reordering those arguments or respacing a compound no longer scores a node removed and
  one added; another spelling of an NBT value, such as `true` for `1b`, is still a change.

- *(eval)* A program a reply fences inside a Markdown list item reaches `cairn check` without the
  item's indentation: each line loses up to the spaces before its opening fence, as in CommonMark.
  It failed with `E_PARSE`, which cost the attempt and a correction.

- *(core)* A finding on where a `hologram` stands names the `hologram`, not the `text_display` or
  `sign` its slot binds, so a check with neither `--edition` nor `--target` reports one fault once.
  Where the rule is the form's own, a note says which one the hologram is built as.

- *(core)* `cairn import` no longer writes a chunk of a wide body that holds no block other than
  `minecraft:air` as a `def` of air alone, which `cairn compile` then refused with
  `E_PARTIAL_BUILD`. The chunk is left out and reported lost with `W_SEMANTIC_LOSS`, in place of
  its structure voids and the water over them, and the `site` places each other chunk where it
  stood, with the `gap=` of the cells between. The chunks of the westmost column and northmost row
  written reach back over the air before them to the body's west and north faces, so the `site`
  keeps the file's corner and `cairn diff-blocks` compares an untouched import with its file cell
  for cell. When the chunks left out leave one that no `east_of=` or `north_of=` stands where it
  stood, the import is refused, naming them, the chunk at `at=origin` and each such chunk, rather
  than writing a source that does not build. The import's own check refuses a scope that lowers to
  air alone, as `cairn compile` does.

- *(formats)* `cairn import` no longer refuses a whole `.litematic` when one region holds no block
  other than `minecraft:air`. Such a region is left out with a `W_SEMANTIC_LOSS` naming it, in place
  of its structure voids, still takes its name so the other bodies keep theirs, and is no body
  `cairn diff-blocks` compares or lays out, so its corner no longer shifts the regions laid as one.
  A file whose every body is such a body is still refused, now naming each body, saying that a
  scope of air alone does not build and how to fix it. In the library, `decode_structure` leaves
  such a body out of `units` and records it as `LossKind::AirOnly`, `import_raw` refuses a file of
  no other body with `ImportError::AirOnly` in place of `ImportError::Transliterate`, and
  `BlockGrid::holds_block` is new. A `.mcstructure`'s `block_position_data` loss now follows its
  other Bedrock losses, in the order the spec lists them.

- *(formats)* `cairn import` raises one `W_SEMANTIC_LOSS` for the Bedrock states of one id that have
  no canonical state for the same reason, naming one and counting the others with their cells, so a
  few andesite walls saved at 1.21.0 give one warning rather than one for each connection state.
  `cairn diff-blocks` groups the notes it gives for such blocks the same way

- *(formats)* `cairn import` reads a Java file whose block leaves out a connection state, as one a
  `raw_block` writes with no states does. A lone chest, a glass pane beside stone, a wall or a
  redstone wire written that way was refused as a cell the compile builds otherwise. The state is
  read at the block's default, which the game loads, and is written out where the connection rules
  would derive another

- *(formats)* `cairn import` of a file saved at the target it is stamped with, holding a block or a
  state that target does not have, no longer offers opening and saving the file there, which rewrites
  nothing in it. Nor does an import whose refused blocks are all outside the `minecraft` namespace,
  such as modded ones, which the game never renames. The fix is to replace each such block or state.
  A file an older release may have saved, or a `.mcstructure` with an older entry in its palette, is
  still offered the resave

- *(formats)* A `.mcstructure` saved at a block version several shipped targets share is stamped
  with one that declares every block the file places, or, when none does, one that declares the
  most. Before, a file whose only block the later release declares was in a state no state map
  spells, such as `minecraft:lime_wool_double_slab` with `minecraft:vertical_half=top` at block
  version 1.21.60.33, tied on the blocks each state map spells and was stamped bedrock 1.21.60, a
  release that does not declare that block. `cairn import` and `cairn diff-blocks` then refused it
  with an `E_UNKNOWN_ID` and told the user to save the file in that release. It is now stamped
  bedrock 1.26.60, which builds it, and the block is written by its id alone with a
  `W_SEMANTIC_LOSS`.

- *(core)* The `E_PARSE` for a line indented under one that opens no body names the line above it,
  such as a `slot` row, a directive or an `edit` line. Where no line stands above it, it says that
  none opens a body. Both say to dedent the line and any lines under it by one level, where they
  said only "expected identifier, got indent".

- *(formats)* `cairn info --editions bedrock` refuses a `painting` whose `variant=` no version has
  in Bedrock's name, with Bedrock's paintings, where it named Java. A report on both editions
  refuses a painting only when neither edition has it.

- *(cli)* `cairn install --dry-run` said "would install" and exited 0 for a world whose folders the
  install may not write, which the install itself then refused as `E_WORLD_UNWRITABLE`. The checks,
  dry or not, now make the first entry the install would on each path, the outermost missing
  folder or the file it is written through, and remove it again, so such a folder is refused with
  exit 1 before any structure is installed, naming the folder to make writable. A symbolic link to
  nothing where a folder goes is refused by the checks as an entry in the way, so `--dry-run`
  refuses it too, and the fix says to move it aside.

- *(cli, formats)* `cairn install` names the format of a `.litematic` or `.schem` it refuses, and
  its fix is to compile the source with `--structure-format nbt` at the world's target; it said to
  name a file `cairn compile` wrote, which such a file is. A folder at a world's `level.dat` is
  refused as one, in place of the advice to make it readable, and a `--world` that names the
  `level.dat` is offered its folder.

- *(cli)* `cairn install` writes the control and format characters in the release a world's
  `level.dat` names, in a world folder's name and in a file's name as their escapes, and quotes that
  release. A line break in one started a line that read as another finding. A `\` in a path is
  doubled where it could read as the start of an escape. A folder whose name would break or reorder
  the line is no longer offered as a `--world` argument, and the fix is to rename it.

- *(redstone)* A sensor whose signal drives a Java piston or dispenser unchanged, by its binding or
  through `logic` that only renames it, may power the cell above that actuator: the circuit gives
  the actuator that power too, so it no longer gets `E_NO_PORTABLE_IMPL`.

- *(core)* `E_UNRESOLVED_PLACE_REF` on a `site` row whose `use=` names a furniture library def, and
  no def of the file, says that only a body's `place` builds the library's defs and asks for a
  `def` of that name in the file, where it called the def unknown. The nearest-spelled def of the
  file is still offered when one is near enough.
- *(core)* A finding on a theme row that binds a slot a furniture library def reads, and that no
  line of the file in the body reads, closes with a note that names the library def and offers
  dropping the row, so that the library's own theme binds the slot. A finding on the library
  theme's own binding, which stands on the `place` line, names the slot for the body's theme to
  bind. A member form blamed a `fill` the source never wrote and asked to give that `fill` another
  slot, a deferred abstract token said the `fill` paints none of its box, and
  `E_PARITY_UNSUPPORTED` offered a `raw_block` under an `@edition` guard, which no line of the
  library def can be put under.

- *(xtask)* The `tier-1-tokens` and `readme-*` rules of `cargo xtask lint` report a table row that
  names its entry outside a code span, or names none. They passed over it, so a token or a module
  that does not exist could stand there.

- *(formats)* `read_litematic` refuses a file whose regions together hold more than 67,108,864
  voxels, four times what one region may, with `LitematicReadError::RegionsTooLarge`, by the path of
  the region that passes the limit and before its voxels are decoded. A 68 KB file of sixteen empty
  256-cubed regions made `cairn import` hold over 1 GiB.
- *(cli)* `cairn compile --structure-format litematic` notes a file whose regions together hold more
  voxels than that, which `cairn import` and `cairn diff-blocks` refuse.
- *(formats)* The readers of `.nbt`, `.mcstructure`, `.litematic` and `.schem` escape the names they
  quote from the file when they refuse it, so a name with a line break or an escape sequence in it
  no longer reaches the terminal as one.

- *(cli)* A `--lock` two or more levels below a file, such as `cottage.crn/sub/x.lock`, made
  `cairn compile` warn on Linux and macOS that it could not check the lock against the build's
  artifacts, and only then refuse it. Its directory is now taken as absent on every host, as a
  missing one is, so every host refuses it at once for the file in its way, with no warning:

  ```text
  error: lockfile `cottage.crn/sub/x.lock` would be written in `cottage.crn/sub`, and `cottage.crn` is not a directory
    note: give `--lock` a path in a directory, or leave it out to write `cottage.crn.lock`
  ```

- *(cli)* A path the file system does not take, as one whose name is too long, is refused as that by
  `cairn compile`, `cairn info` and `cairn import`, with a note on how to give one it takes; they
  said to check that the path could be read. When it is the lock of a source `cairn import` writes
  that has such a path, the closing note now names the compile with a `--lock` no other source is
  offered; the command it gave was refused. `cairn import` reports a fault of the path of the file
  it imports before it looks at where the source goes, and `cairn compile` and `cairn info` offer
  leaving out a `--lock` the file system does not take or cannot answer for.

- *(core)* The lock reader checks a placement's `def` and `theme` by the rule a source spells them
  by, so `true`, `false` and a name holding a format character, a line break or any character but an
  ASCII letter, a digit or `_` draw the note a refused place id does. It read them without a note.
  An empty `mc_version` and a `path_material` that is not a block id, which no compile writes
  either, make the lock unreadable.

- *(cli)* `cairn compile` refuses a lock path that is a directory, ends in a separator or names no
  file before it writes anything, and offers a `.lock` path. It staged its artifacts, put them back
  and printed a bare `Is a directory`. `cairn import` refuses such an `--out` the same way.
- *(formats)* The lock notes of `cairn info` name `cairn compile` only for a path it writes. For a
  taken `.tmp` or `.bak` path, a directory at the path or one ending in a separator they promised a
  compile that refuses, and for a lock in a missing directory they said that the directory "is not
  a directory". Each such path now has a note with the compile's reason and fix.

- *(core)* A lock value the reader refuses is named by its field path and the line and column where
  it starts, a `lock_schema_version` of `0`, a hash, a `cairn_version` and an `mc_version`
  included. A value of the wrong kind is refused saying what the field holds rather than the
  integer type it is read into: a whole `lock_schema_version` or `data_version` with the range it
  is read in, an `origin` or `dims` of three whole numbers, and `java` or `bedrock` for an edition,
  whether it is null, a number, a list, a map or a tag on a value. A number is read as its YAML
  tag types it, as `spec/versioning-editions` "Provenance and lock" now says: `!!int "4189"` and
  `[-0, 1, 1]` are read, while `!!str 1`, `!!float 1` or a tag of the document's own on a number
  is refused, so `lock_schema_version: !!str 5` reads as malformed rather than as a newer schema.
  No lock `cairn compile` writes is spelled either way. JSON no longer reads an edition written as
  the map `{"java": null}`, which no registry pack or evaluation record holds.

- *(core)* The lock reader refuses a text field, `verified`, an edition, a mapping or a list under a
  tag of the document's own, as it already did a number: `verified: !foo true` read as verified, and
  `edition: !bedrock` as a Bedrock lock. `!<foo>` and a tag under a `%TAG` prefix count too. A value
  of another kind under one of YAML's own tags is refused as well, such as `verified: !!str false`
  or `mc_version: !!int 5`, and so is an unquoted number where text belongs, such as
  `mc_version: 26.3`, which every compile writes in quotes.

- *(cli)* `W_PREVIOUSLY_VERIFIED_TARGET` compares the lock's `mc_version` with the target's as
  versions, not as text, so a lock naming `1.21.0` no longer warns of a change under
  `--target 1.21`.
- *(cli)* `W_SEMANTIC_SENSITIVITY` places a pre-release a lock records, such as `1.21-rc1`, at its
  release. It took the version for an unknown one and named every sensitive member.

- *(core)* The lock reader refuses an upper-case hash and an `mc_version` outside printable
  ASCII, values no compile writes. A `source_hash` in upper-case hex named the same digest as the
  compiler's spelling yet read as `source changed`; every hash in a lock now has to be lower-case
  hex. An `mc_version` holding a bidirectional control such as U+202E was printed raw in
  `W_PREVIOUSLY_VERIFIED_TARGET` and the `verified target` row, reordering what a terminal shows;
  an `mc_version` now has to be printable ASCII, as every version table spells its labels. A
  `cairn_version` with whitespace after the release is refused too: the `verified target` row
  prints it, where a line break added blank lines to the report.
- *(cli)* `cairn compile` says the target of a lockfile it refuses as invalid is not compared with
  this build's, as it already did for one it cannot read.

- *(redstone)* `E_LOGIC_CYCLE` names the cycle it found, each signal reading the next, as
  ``depends on itself through the signal graph: `sig.q` reads `sig.p`, which reads `sig.q` ``,
  and notes each other `logic` line of it, naming four lines at most and counting the rest. It is
  reported at the cycle's first line in source order, and once on a line several cycles run
  through. It named only the signal the cycle closes on, at whichever of its lines lowering
  entered it by.
- *(redstone)* `E_LOGIC_UNBOUND_SIGNAL` on a `logic` line no longer offers as a rename the signal
  the line defines or any signal that reads it, directly or through other lines.
- *(core)* An operand missing after `=`, `not` or an infix primitive, or inside grouping
  parentheses, is refused as ``expected a signal after `and`, got end of line``, naming what the
  operand follows and what is there instead. Before anything but a name, it was
  `expected identifier, got …`.

- *(cli)* `cairn lower`'s ASCII view gives each palette entry a glyph of its own. The first 37
  blocks keep `#`, the lower-case letters and the digits; the next 55, which were all drawn as `?`,
  get the upper-case letters and the rest of the printable punctuation, and a larger palette widens
  every cell to two characters or more, so no two blocks share one.

- *(lsp)* Hover on a `place` in a `struct` or `def` body lists, on each edition, the cells of the
  def it builds there, and hover on a line of that def names, under each structure it is built in
  that way, the line of each `place` that builds it. The `place` showed no `resolved_state`, and
  the def's lines left out every structure a `place` builds them in, showing "no cell" when no
  `site` places the def, although `cairn lower` builds both.

- *(lsp)* A hover over an entity's line, such as a `painting` or a `villager`, says it has no cell. It
  listed each structure the entity stands in with nothing after the colon

- *(lsp)* A hover on a member's line says `cairn lower` refuses the document when synthesizing its
  `logic` lines finds an error, such as `E_LOGIC_UNBOUND_SIGNAL`, as it does for the errors of the
  checks and the lowering. It showed a `resolved_state` that `cairn lower` does not print

- *(core)* An `E_PARSE` under an `@cairn` header whose value is no language version, such as
  `@cairn 2026.13` or `@cairn banana`, no longer carries a note that the build cannot judge the
  version gap. Only a header naming a version later than the build adds a note to `E_PARSE`; a
  malformed one is `W_INVALID_CAIRN_VERSION` once the source parses.

- *(formats)* On Java, the blocks an `E_UNKNOWN_ID` for a Bedrock id names, and the quick-fixes and
  `cairn info` entries built from them, follow a literal of Bedrock states: `stonebrick` with
  `stone_brick_type=mossy` is answered with `mossy_stone_bricks` alone, and `unlit_redstone_torch`
  with `torch_facing_direction=north` with `redstone_wall_torch[facing=south,lit=false]`. Every
  block the state map pairs with the id was offered, without the states the literal says

- *(core)* A member line's brackets read as one selector, as a `theme` selector row's and an
  `edit` line's do, so `door[id=a][class=b] opened_by=sig.p` draws the `E_INVALID_MEMBER` naming
  `class` that `door[id=a,class=b]` draws, where it was `E_PARSE` "unexpected `=` in value
  position". A value list straight after the selector, `door[id=a] [1,2]`, which no member reads,
  is `E_PARSE` at the `1`, where it was `E_UNEXPECTED_POSITIONAL`.
- *(core)* A value that opens any bracket of a selector, as in `door[1]`, is an `E_PARSE` that says
  the brackets hold `key=value` attributes only and to write one, as in `[id=a]`, or delete the
  value, where it said only "expected identifier".
- *(core)* An `edit` that opens a line of a `struct`, `def` or `site` body, at any depth, or a row
  of a `theme`, is one `E_PARSE` at its `edit` that says the line is top-level and to remove its
  indent. It was `E_UNKNOWN_KEYWORD`, or an `E_PARSE` that did not say why.
- *(tree-sitter)* The grammar takes the same chained brackets on a member line and refuses an
  `edit` that opens a body line or a theme row, so an editor marks the same lines the compiler
  refuses.

- *(core)* `E_MISSING_MATERIAL` on a `block_display` or a `hologram` says it "shows nothing" rather
  than "paints nothing", and `spec/lint` "Materials and targets" names the two among the members it
  is raised for.

- *(formats)* A Bedrock raw block whose states mix the properties of two Java blocks written under
  one Bedrock id, such as `raw_block mat=minecraft:oak_hanging_sign[rotation=0,facing=north]`, is
  `E_STATE_UNMAPPED` at its line in `cairn check --target` and `cairn compile`. It used to pass the
  check and fail only when the structure was written, with a run-level error and no position. The
  reason names the blocks the property or value belongs to. Without a target, `cairn info` counts
  such a raw block as unsupported with that reason, where it withheld the Bedrock figure and exited
  1; a property or value no block written under the id holds still withholds it, whichever key
  sorts first.

- *(xtask)* `cargo xtask lint module-cycles` follows a path that reaches a sibling through a glob, as
  `a::A` does in a module that writes `use super::*`. It read only the paths that open with
  `crate`, `super` or `self`, so two modules could import each other that way.

- *(core)* A standing sign, a ceiling hanging sign or a banner a slot or a `connect` binds is
  written `rotation=0`, the way a `sign` member's faces, at every target. Its state left `rotation`
  out, and the default turned from south to north at Java 26.3 and Bedrock 1.26.60, so one source
  built the block turned around there. Lowering does the same for any property whose default differs
  between an edition's targets, where every target that declares the block takes the value. On
  Bedrock that covers `standing_banner`, which every banner is written as. A raw member's block
  still keeps its state as written.

- *(redstone)* `E_ROUTE_UNREACHABLE_COMPONENT` on an `observer` fixes only what its line gets
  wrong. One already looking up is no longer told to write `facing=up`, and one at `y = 0`, or at
  `y = 1` over a floor block that passes power, is no longer told to move. One at `y = 1` over a
  floor block that passes no power is offered that floor block as the other way to reach the
  circuit, beside `y=0`, and one at `y = 1` over air is told to stand on a floor block that passes
  power rather than to set the `y=1` it already has.

- *(core)* `E_UNKNOWN_ID` names another edition's spelling of a block from the Bedrock state map,
  with the block's states: a raw `redstone_wall_torch[facing=north,lit=false]` on Bedrock is
  answered with `unlit_redstone_torch[facing=north,lit=false]`, and Bedrock's `oak_double_slab` on
  Java with `oak_slab[type=double]`, where the note used to find no candidate. The payload carries
  it as `mapped`, and the language server offers it as a quick-fix, preferred only when it is the
  one answer and keeps every state the line wrote.
- *(formats)* The Java pack lists Bedrock's placeholder blocks and unused variants, such as
  `info_update`, `unknown`, `invisible_bedrock` and `deprecated_anvil`, as blocks only Bedrock
  has, so `E_UNKNOWN_ID` gives the reason. `cairn info`'s portability row answers an unsupported
  entry from the state map too.

- *(core)* `E_OUTPUT_NAME_COLLISION` compared artifact names by lower-casing them alone, so two
  place ids spelled `café`, one with `é` and one with `e` and a combining accent, passed
  `cairn check` and then wrote one file over the other on macOS, whose default file systems take
  them for one name. Names are now compared by Unicode's canonical caseless match on every host,
  and the note shows the code points of two spellings that print alike.
- *(core)* A struct, site, place id or walkway whose name took more than 239 bytes in UTF-8 passed
  `cairn check` and then failed to compile to `.mcstructure`, since its file name, with the
  extension and the `.tmp` or `.bak` it is written through, passed the 255 bytes a file name holds.
  It is now `E_OUTPUT_NAME_TOO_LONG` from `cairn check` and every build, with a note on what to
  shorten.
- *(core)* `cairn import` named a body after a file or region however long its name, so a source
  it wrote could fail to compile. A body's name is now cut so that it and its chunks' names take at
  most 239 bytes.
- *(cli)* In an output directory that ignores case, `cairn compile` compares its artifacts with one
  another, and its `--lock` with them, by the same caseless match.

- *(core)* a sign's or display's text, an `nbt=` string, a `spawn type=`, or an item or enchantment
  id longer than the 65,535 bytes an NBT string holds is `E_INVALID_MEMBER` on its line, a `trade`'s
  on the `trade` line, where `cairn check`, the language server and `cairn info`'s `buildable
  targets` passed it and `cairn compile` refused it with no code or line. With no target pinned, one
  every target refuses is reported. A `TargetRegistry` measures the strings through the new
  `overlong_strings` and an `EditionTables` through `overlong_string`, which find none by default

- *(formats)* `registry::load_from_dir` refuses a key that `pack.json`, `data_versions`,
  `materials`, `aliases` or `absent` does not declare, as the other tables already did, so a
  misspelled `"blocks"` no longer loads a pack that checks no id. It also refuses a component file
  outside the pack directory, by its path or through a link, and a table of a newer schema is
  refused for its `schema_version` even when it adds keys

- *(formats)* `registry::load_from_dir` refuses a `data_versions` label that is no version, such as
  `latest`, `27,1` or `"1.22 "`, which no `--target` or `@requires` could name or tell apart, and a
  `data_version` or `block_version` below 1. `resolve::validate_version_label` is the check
  `@requires` runs on a label

- *(core)* A `painting` that only a `walls` painting nothing, a `roof` drawing nothing or a `level`
  that is not placed keeps out of the struct is deferred with a note naming that member, and with a
  note for each when its rows wait on one and its columns on a `roof` whose `overhang=` draws
  nothing. Its `E_INVALID_MEMBER`, when its own line is at fault, gives the struct's size as written
  and the rows that wait on a member that is not built.

- *(core)* `Palette::try_intern` answered a state found only past the last slot a `PaletteIndex`
  names by panicking, and `bedrock_structure::frames_as_blocks` reached it for a hand-built palette
  longer than `PALETTE_CAPACITY`. It now looks a state up only among the slots an index names, so
  such a state is refused with `PaletteFull` as a new one on a full palette is, and
  `frames_as_blocks` leaves that frame's cell as it is.

- *(core)* A `beam` bound to `@quartz_block` or `@purpur_block` on Bedrock 1.21.0 is
  `E_INCOMPATIBLE_MATERIAL` and built from `@beam.default`, as on every other target, rather than
  written as a quartz or purpur pillar the source never named: the pillar test and the check on the
  states lowering derives read a block a canonical token's binding names as the token's own block,
  not as every block Bedrock writes under its id.

- *(core)* An `east_of=` / `north_of=` naming a row further down its site carries a note at that
  row saying to move it above the row that names it, and no nearest-match suggestion, since the
  id is spelled as that row writes it. One naming no row of the site, or closing a cycle
  (following each row's `east_of=` / `north_of=` on from the row it names comes back to it, as
  naming its own row does at once), carries only the nearest-match suggestion, when one fits.
  Every such reference was told to declare its target above the line, whether or not any row
  declared it.
- *(core)* The findings on a site `place` row's `use=` and `theme=` (`E_UNRESOLVED_PLACE_REF`,
  `E_UNRESOLVED_THEME_REF`, `E_THEME_VARIANT_MISSING`, `W_THEME_VARIANT_REBOUND`) point at the
  value, as the `east_of=` and `north_of=` finding does, rather than at the whole row.

- *(core)* A `site`'s `place` row whose `use=` names no def, is not a name or is left out also
  reports what is wrong with its `theme=`, such as `E_UNRESOLVED_THEME_REF`, which waited until the
  `use=` was fixed
- *(core)* A `connect` row is no longer warned of with `W_UNSUPPORTED_BLOCK` or `W_WATER_SPILL` for
  the cells a refused `place` row of its site leaves empty, where the row's error is on another
  site's: `E_THEME_VARIANT_MISSING` is reported once per theme

- *(website)* Enter in the playground's editor indents after a line that opens a body, such as
  `struct s size=5x5` or `level y=1`, and a truth table's `}` goes back to its opener's indent. The
  VS Code extension's indentation rules decide both.

- *(core)* A `connect` end naming a door or window that an `@edition` guard refuses is no longer
  `E_UNRESOLVED_PORT`, whose note asked for the `id=` the line already carries. The guard's
  `E_SEMANTIC_IN_EDITION_GUARD` notes the end, as it notes an edit that would select the line, and
  says when the id would be on several ports, or on a door or window that is no port.

- *(core)* A `connect` port names only a `door` or `window` of the `def`'s body or of a `level`
  directly in it, as `spec/components-editing-sites` "Ports and `connect`" says. A `walls` carrying
  the same `id=` as a door no longer makes the reference `E_AMBIGUOUS_PORT`, and a port whose `id=`
  only another member carries is `E_UNRESOLVED_PORT` when the source is checked, naming what that
  member is, rather than a `W_DEFERRED_MEMBER` once the site lowers. `E_AMBIGUOUS_PORT` counts
  only the doors and windows that carry the `id=`, and the fix `E_UNRESOLVED_PORT` offers puts the
  `id=` on a `door` or `window`.

- *(lsp)* The quick-fixes for an `E_UNKNOWN_ID` leave out the pairs of the state literal written
  after the id that the alias or the nearest block does not take, and name them in their title:
  `@stonebrick[stone_brick_type=mossy]` on Bedrock 1.21.60 becomes `@stone_bricks`. They kept the
  whole literal, so every fix traded the error for an `E_STATE_DOMAIN`, or for an
  `E_STATE_UNMAPPED` on a block that takes no state. A fix that drops a pair is never preferred,
  and none is offered once a pair it would drop is no longer written. The `unknown_id` payload
  lists each such block and its pairs under `refused`.

- *(core)* A comment after an NBT compound the lexer refuses, such as `a={` or `a={b:1,}`, in an
  `@cairn`, `@requires` or `requires` value is a comment. The lexer took it into the value, so the
  finding quoted it, and a tab in it made the line `E_PARSE`.

- *(formats)* The `.nbt` and `.litematic` readers kept a palette id without a namespace as stored,
  so `cairn import` refused a file whose palette spells `stone` as an id no `mat=` can spell, with
  a fix that could not help. The game loads that block as `minecraft:stone`, and the `.schem`
  reader already read it so. Every Java reader now reads such an id, and one with an empty
  namespace such as `:stone`, in `minecraft`, and the spec states the rule once for all three.
- *(formats)* The `.litematic` reader accepted two `TileEntities` entries at one voxel, so an import
  counted a block entity the game would not load, and the `.mcstructure` reader silently kept only
  the last of two `block_position_data` entries stored under one key, where the `.nbt` and `.schem`
  readers refuse a second entry at a voxel. Both now refuse it by its path, with the new
  `LitematicReadError::DuplicatePosition` and `McStructureReadError::StoredTwice`. NBT a
  `block_position_data` entry holds past what a reader holds of one file is now refused by that
  entry's path.

- *(formats)* Several reader refusals said something false about the file they refused:
  - A `.schem`, `.litematic` or `.mcstructure` whose version is newer than the reader reads was
    refused with the reason for an older one, such as "version 1 has no `DataVersion`". It now
    says the file is newer than the reader reads and that a newer `cairn` may read it, and a
    `.schem` `Version` below 1 is no longer given version 1's reason.
  - A `.nbt` block `state` below 0, or a `.mcstructure` palette index below the `-1` of a
    structure void, was called "past the palette's" entries. The refusal now says which side of
    the palette the index falls off and names the indices that are valid. A `.litematic` index
    past its region's palette now names them too.
  - A `.mcstructure` block state of a type no state map reads, such as a float, was spelled in the
    import's `W_SEMANTIC_LOSS` as Rust debug output (`Float(1.5)`). It is now spelled in SNBT
    (`1.5f`), a number in decimal with no exponent, and a float or double SNBT has no literal for
    as `NaNf`, `Infinityf` or `-Infinityf`.

- *(formats)* The `.litematic` and `.mcstructure` readers refuse, by its path, an entry stored
  twice, as the `.nbt` and `.schem` readers do: a field read of a `.litematic`'s root, `Metadata`
  or region, any name in its `Regions`, and a field read of a `.mcstructure`'s root, `structure`,
  `structure.palette` or `structure.palette.default`. A region whose name `Regions` stores twice
  imported as two structs, `home1` and `home1_2`, where Litematica loads one, and such a field was
  read as one of its copies without a word.
- *(formats)* The `.schem` reader refuses a block entity that stores its `Id` or `Pos`, or in
  version 3 its `Data`, twice, where it read the last copy.

- *(tree-sitter)* An incremental reparse no longer puts an `ERROR` on the blank or comment line after
  a declaration without a body, such as `theme imported` at the head of an imported file, after an
  edit below it.

- *(core)* A repeated `@cairn` or `@intended_targets` header is now reported as
  `E_DUPLICATE_HEADER` alone, and the first declaration is the one read: a repeated `@cairn` no
  longer also draws `W_INVALID_CAIRN_VERSION` or `W_FUTURE_CAIRN_VERSION`, a repeated
  `@intended_targets` no longer draws the cap or unsupported findings, and `cairn info`'s
  `intended targets` row lists the first header's versions where it joined every header's.
- *(core)* A version `@intended_targets` names twice, in any spelling of it such as `1.21` and
  `1.21.0`, is weighed once and named once in the finding, where it was listed and noted twice.

- *(core)* `E_INVALID_REQUIRES` names the character a version component may not hold, as the `+` of
  `1.21.4+b1`. It said such a component does not begin with a digit, though it does

- *(vscode)* The grammar highlights the expression after `@requires` as it does on a part's
  `requires` line: the edition, `version`, `>=` and the whole label. It split a label such as
  `1.21.4` into two numbers. A `#` inside quotes on a `requires` line is text, not a comment.

- *(core)* `E_UNKNOWN_ID` on an id only releases older than any target used, such as `@grass`,
  `@wood` or a raw `minecraft:stained_glass`, names what the target calls the blocks it named and
  carries them as `aliases`: `grass_block` and `short_grass` for `grass`. It was answered with the
  nearest id, another block's: `glass` for `grass` and `loom` for `wood`. The portability entries of
  `cairn info` answer such an id the same way.

- *(redstone)* An actuator at `y=1` over a floor block that power moves, such as a `@note_block`
  or `@redstone_lamp` a `fill` lays, or over one a Tier 0 part or raw member lays, is refused with
  `E_ROUTE_UNREACHABLE_COMPONENT`, as one beside such a block already was, instead of being placed
  with a riser that also drove that block. When what stands beside that block is refused too, one
  finding names both, and its fix covers both.

- *(redstone)* `E_ROUTE_UNREACHABLE_COMPONENT` for a component under a `level` whose `y=` is above 0
  names that `level` beside the row it stands at. Where the `level` lifts the component above every
  row it reaches the circuit from, the fix moves it out of the `level` to the scope's top level: a
  lever written with `y=0` under `level y=2` was told to set `y=0` on it, which its line already
  said. Under `level y=1`, a plate, an observer or an actuator but a door standing at `y = 1` is
  offered first what that row needs, a floor block that passes power or `facing=up`.
- *(redstone)* `E_ROUTE_CONGESTION` for a cell whose tile has no room in the reservation names the
  columns the tile needs. A tile the region holds in no turn is offered only a wider struct, without
  a deeper `void` or a split of the logic. Any other is offered a deeper `void` only while `void` is
  under 5, the most layers a circuit lies in, and a split of the logic only where the scope's logic
  has more than one cell. A net that finds no way through the reservation, and an input that
  `E_ATTENUATION_LIMIT` refuses, are likewise offered a deeper `void` only while `void` is under 5.

- *(core)* `E_THEME_SELECTOR_UNMATCHED`, `E_DUPLICATE_SELECTOR` and `E_UNKNOWN_SLOT_TARGET` quote
  every attribute a theme selector row writes, a repeated key each time: `walls[class=a,class=b]`
  is no longer quoted as `walls[class=b]`.

- *(core)* A `connect` that names one port at both ends, as `connect a.door to a.door`, is refused
  with the new `E_SELF_CONNECT` and lays no walkway, where it passed every command and wrote a
  walkway file of one path block. The note names up to three other ports of that placement, or asks
  for a port of another placement when its def exposes no other.

- *(xtask)* `cargo xtask lint session-refs` also refuses an issue or pull request written as
  `PR#n`, `GH-n`, `owner/repo#n`, after `PRs`, `issues` or `pull request`, or as a bare number of
  three to five digits. Each of these passed it.

- *(core)* A size's height past 4294967295, as in `size=3x4294967296`, is refused at the height
  rather than at the width. An extent past 4294967295, and a plain integer value or a coordinate's
  component past 9223372036854775807, now name that ceiling, as a bound, a stage count and an
  address step already did.
- *(core)* `true` and `false` may be either half of a block id, as any other word may, so
  `mat=minecraft:true` and `mat=true:stone` are block ids, and `cairn import` writes a block id
  spelled with one as a block id rather than refusing it as one no `mat=` could spell.
- *(tree-sitter)* Quotes in an `@cairn` or `@requires` value, or in a part's `requires` line, pair
  left to right as they do to the parser: a tab or a `#` between a pair is part of the value, a `#`
  after a last unpaired quote is too, and a quote inside a comment opens nothing. Whitespace other
  than a space is refused in such a value, as the parser refuses it.

- *(core)* Without an `--edition` pin, an `E_UNRESOLVED_SLOT` for a slot that no variant of the
  theme declares is now reported against the logical theme (``not declared in any variant of theme
  `shop` ``), and its fix names the variant each edition's build binds (``add `slot nowhere -> @...`
  to themes `shop_java` and `shop_bedrock` ``), since adding the slot to the one variant it used to
  name left the other edition's build failing. A pinned build and a theme with no sibling variant
  still name the one theme bound. So does a `place` that names one variant, unless the same line is
  also resolved under the softening, as a def's own scope is in a module with one logical theme;
  the softened finding is then the one kept, whatever order the `place` rows come in.
- *(core)* `E_UNKNOWN_SLOT_TARGET` on a bare word or dotted name now says what it most likely meant:
  on a slot a `hologram` reads, `text_dispaly` or `sing` is answered with the member form
  `text_display` or `sign`, and any other slot or selector binding value with the token it names, as
  `oak_planks` with `@oak_planks`.

- *(core)* `E_UNKNOWN_SLOT_TARGET` now answers a slot by the lines that read it in a scope bound to
  its theme. The note names the member forms `text_display` and `sign` as valid only on a slot a
  `hologram` reads. It named them on every slot, and on one only other members read, such as a
  `fill` or a line of a furniture library def, taking one traded the finding for `E_INVALID_MEMBER`.
  On a slot only a `hologram` reads, the note names the member forms alone, and a value no form is
  near is offered no token, which a `hologram` refuses as well.

- *(core)* With no `--edition` pin, `E_UNRESOLVED_SLOT` suggests only a slot the variant of some
  edition declares, and of two equally near, one the variant of every edition declares. When the
  slot it suggests is one only one of those variants declares, the note names that variant and the
  one it still needs adding to, since taking it as written leaves the other edition's build refusing
  the line. A slot only the logical theme declares beside its variants is no longer suggested.

- *(core)* `E_UNKNOWN_SLOT_TARGET` offers a token for the word it refuses, where it offered none. A
  word the built-in packs name, as written or in lower case, is answered with its token, so
  `Oak_Planks` gets `@oak_planks`. A Bedrock id is answered with the token of the block it names,
  `acacia_standing_sign` with `@acacia_sign` and `lit_furnace` with `@furnace[lit=true]`, and a
  Bedrock-only block with itself, `border_block` with `@border_block`. Past the member forms, only
  an abstract token is offered by distance, so a word such as `grass` is not answered with a
  different block, such as `@glass`, that would build without a finding.
- *(core)* A slot row binding a block id offers the token each edition reads it as: its path where
  the Java pack has that block with the literal's states, else the block Bedrock writes as it, with
  the states that block pins, so `minecraft:darkoak_standing_sign` is answered with `@dark_oak_sign`
  and `minecraft:daylight_detector_inverted` with `@daylight_detector[inverted=true]`. An id the two
  editions read as different blocks names both, as `minecraft:snow` names `@snow` and
  `@snow_block`, and `minecraft:stone[stone_type=granite]` gets the general repair, not
  `@stone[stone_type=granite]`.

- *(core)* With no `--edition` pin, a `walls`, `floor`, `fill`, `window`, `block_display` or
  `hologram` whose slot only a sibling variant of its theme binds builds nothing, and now says so
  with `W_DEFERRED_MEMBER` at its line, as a `roof` built from its default block there already did.
  A `hologram` there whose own line puts it nowhere is `E_INVALID_MEMBER`, as it is once its slot is
  bound. The `W_ABSTRACT_TOKEN_DEFERRED` on a `floor`, raised when there is no registry pack, now
  says the floor is not laid and its cells stay air.

- *(formats)* On Bedrock, `raw_block mat=minecraft:redstone_torch[facing=north,lit=false]` is
  refused with an `E_STATE_UNMAPPED` that names the id writing those states, ``its state map there
  writes `minecraft:redstone_wall_torch` with these states as `minecraft:unlit_redstone_torch` ``,
  instead of claiming that every other target's map holds `lit=false`: each of them refused the
  line alike. A refusal names another version only where that version's map has a form for the
  whole state.

- *(core)* `W_STRUCTURE_TOO_LARGE` names what sets each axis of the extent it refuses: `size=` and
  the roof with the largest `overhang=` for X and Z, and for Y the walls with the highest top, with
  their `level y=` and the roof that rises most over them, the roof alone when no walls stand, or
  the imported raw member that names the highest row. Its note blamed `size=`, `height=` and
  `overhang=` even when a `level y=` or a raw member set the extent.
- *(core)* The extent `W_STRUCTURE_TOO_LARGE` prints is exact: `size=3x3` with
  `walls height=4294967295` reads `3x4294967296x3`, where a saturated axis printed as `4294967295`.
  A footprint whose base row alone is past the maximum is given without a Y, as
  `a footprint of 8589934593x8589934593 voxels` for `size=3x3` under `overhang=4294967295`.

- *(lsp)* Hover on a `@` token names the versions that build it when not all do and the id each one
  writes it under when that is another, instead of the versions that declare its own id, so
  `@oak_sign` no longer reads as a block no Bedrock version has. The versions in a canonical id's
  completion detail are those that build it too.

- *(formats)* A wall under a torch, soul torch or redstone torch now leaves its joined sides `low`
  and raises its post at Java 1.20.4 and 1.21 and at Bedrock 1.21.0 and 1.21.40, as the game builds
  it and as the later targets already did. The connection tables had read the torch model's crossed
  planes, which draw no top or bottom face, as covering every side. A box of a model now covers a
  part of the wall under it only when it draws its top or bottom face, or faces across both
  horizontal axes. For the same reason, a nether portal, which covered the post and the two sides
  along its axis, now covers nothing.

- *(tree-sitter)* A broken body line keeps its `ERROR` to itself: the lines after one holding an
  address such as `window@front[0]` or an unterminated list, even one indented by an odd count or a
  tab, parse as their own statements, so an editor keeps their highlighting and structural
  selection.

- *(tree-sitter)* A broken line keeps its `ERROR` to itself under the tree-sitter 0.27.3 runtime
  as it does under 0.27.2: there a broken top-level line folded the body above it into the error,
  and a word ending an unclosed truth table folded the whole body. Under either runtime, what
  none of a truth table's rows holds stays an error inside the table, and a row on another line
  stays a row. That covers each word the `assert truth(...)` header would take, such as
  `x c.d )`, which turned the file into one `ERROR`; a quoted word, whatever it holds; a `{` and
  the `}` that closes it; and a second arrow in a row. A row behind a broken one on the same line
  can still be read as part of it.

- *(tree-sitter, vscode)* Both sides of a truth row are highlighted as numbers, a don't-care `-` with
  the bits. The tree-sitter query captured an output bit alone, and the VS Code grammar left every
  `-` plain.

- *(core)* The `E_PARSE` for a truth row whose input pattern is one bit wide says `1 bit wide`, where
  it said `1 bits wide`.

- *(tree-sitter)* A broken line in a truth table, such as a last line cut short at `{ 0 ->`, keeps
  its error to itself, whether the table is closed or not. The member lines around the table folded
  into one error, or the next one was read into the `assert`.

- *(core)* `E_UNKNOWN_ID` for an id that no version of the edition declares and nothing in the
  target resembles no longer tells the author to compile against a target that declares it, since
  no other version of the edition does. It says no block is near enough to suggest and to pick one
  the target has.
- *(core)* The nearest block id is now found across namespaces, an edit to the namespace counting
  against the cap the path's length sets and a tie going to the namespace the source wrote, and is
  named as the target spells it: `Minecraft:oak_planks` and `minecraf:oak_plank` are answered with
  `minecraft:oak_planks`, and a foreign namespace such as `foo:oak_planks` still gets no suggestion.
  `cairn info`'s portability row names the same nearest id.

- *(formats)* On Bedrock, `E_UNKNOWN_ID` names only targets that write the block: their palette
  declares it and their state map has a form for it. `@skeleton_skull` at 1.21.0 is sent to 1.21.60
  rather than to 1.21.40, which refuses it as `E_STATE_UNMAPPED`, and the `@requires` floor the note
  offers is the first release that writes it. The payload's `since` and `until` count the same
  targets, and so do the `inferred range` row of `cairn info` and `E_REQUIRES_CONFLICT`, which read
  them; their messages say "writes" where they said "declares". An ID no target writes gets the
  nearest-spelling answer of an ID no version declares.

- *(core)* `E_REQUIRES_UNORDERABLE` on a `def`'s or `theme`'s `requires` line offers to scope that
  line to the other edition, as in `requires java version>=1.21.4`. It offered an `@requires`
  header, which left the part's own floor refusing the build. It offers no scope for a floor that
  no build of the other edition inherits, such as one on a `NAME_bedrock` theme.

- *(cli,formats)* A `--target` the edition does not ship is reported after the file's findings even
  where the build also loses a scope: `cairn check --edition E --target V` and `cairn compile`
  printed `E_PARTIAL_BUILD` instead, counting scopes at a target that pins no version.
  `Lowered::verdict` weighs the target first, so `cairn compile` also reports it after an error
  finding or an `E_REQUIRES_CONFLICT`, where it printed those alone.
- *(wasm)* The playground's `compile` reports an unshipped target beside an error finding or an
  `E_REQUIRES_CONFLICT` too.

- *(formats)* `cairn import` of a Bedrock wall with no canonical state at the stamp, such as an
  andesite wall saved at 1.21.0, which writes it as a cobblestone wall, writes the wall by its id
  alone under a `W_SEMANTIC_LOSS`, as for any other such block. It used to refuse the whole file
  because the wall's line builds connection states that the file's entry does not spell. The
  import's check no longer compares those derived connection states for such a block, nor does
  `cairn diff-blocks`, so the import agrees with its own file. The loss now says the line builds
  its connection states as the rules derive them.

- *(cli)* `W_PREVIOUSLY_VERIFIED_TARGET` said a lock was "verified for" its target when the lock
  records `verified: false`, which names a target nothing verified. Such a lock is now worded as
  the `cairn info` `verified target` row words it:
  `recorded for 1.21.4/DataVersion 4189 (not verified), now 26.3/5023.`

- *(core)* A lock holding a value where a mapping goes is refused naming the keys the mapping
  takes, where the message named an internal type. `target: x` reads
  ``expected a mapping with `edition`, `mc_version` and `data_version` ``, where it read
  `expected struct LockTarget`, and a document that is not a mapping reads
  `expected a lockfile document`, where it read `expected struct LockfileProbe`.
- *(cli)* `--help` names no internal type, and shows the `cairn info --editions` default as it is
  typed, `java,bedrock`; the exit-code sentence names an unknown edition among the usage errors.
  `cairn docs PAGE TITLE` takes a title written without the backticks of its code spans, numbered
  or not, as a reader types a citation: `"The verified target row"` prints
  ``The `verified target` row``. A title that names nothing is answered with the nearest one
  written that way, so the suggestion is safe to paste into a double-quoted argument. A
  `cairn install` suggestion whose folder name holds a backtick is quoted with `"…"`, since a code
  span would end at the backtick.

- *(core)* Three shapes `spec/syntax` refuses where a value should start now say what to write
  instead of only "unexpected X in value position", at the same position and still as `E_PARSE`:
  - a `-` no name or number runs into is told no value starts with `-`, and to write the number
    after it, as `1` for `offset=-1`, or else to delete it;
  - a coordinate triple with no key, as `fill 1,1,1` or `lever -> 1,1,1`, is told a bare value or
    a `->` binding reads one integer, and is shown as `at=1,1,1` or `from=1,1,1`;
  - a block id in a value list, after `->` or as a bare value, on a raw member's line or in the
    `minecraft` namespace, is told only a raw member's `mat=` reads one, and is shown as
    `mat=minecraft:stone`, with its state literal if it writes one.

  A hyphen inside a name, a run of integers other than three and a `:` that need not join a block
  id keep the plain refusal.

- *(core)* When no target of the edition meets every `@requires` floor, `E_VERSION_CAP` names the
  first floor none of them meets, and its fix lowers that one. It named the first floor in source
  order the target was below, though no target could build until the floor it now names was
  lowered.

- *(core)* `E_VERSION_CAP` for a floor no target of the edition meets ended its fix note with "or
  build against another edition" even where a build of that edition was refused too. It now names
  the other edition only when one of its targets meets every floor a build of it is held to, and
  otherwise says only to lower the floor. The note before it read "no supported java target
  satisfies it: …" over a list of the targets the floor refuses, and now reads "supported java
  targets: …, latest; none meets every floor this build is held to".

- *(formats)* The registry pack loader refuses a `data_versions` row whose label holds a character
  outside printable ASCII, naming the row and the character's code point. The lock a compile writes
  records the target's label, and the lock reader refuses one outside printable ASCII, so such a
  pack built locks that `cairn info` then read as unreadable. A `latest` that names no row is now
  quoted with its control and bidirectional characters escaped.

- *(vscode)* Enter indents the line after one that opens a body by two spaces: a `theme`, `def`,
  `site` or `struct` header with or without a trailing `:` or comment, a `level`, `raw_repeat` or
  `@edition` line inside one, and an `assert truth(...) {` line with a comment after its `{`.
  Enter outdented every line it opened, so the line after a body line started one level left of
  it and the line after a header at column 0, and a new `.crn` file indented four spaces, VS
  Code's default, where Cairn reads two per level.

- *(core)* A walkway goes round the whole box of a placement it does not join, the ring under its
  eaves with it. The router left that ring open and laid the detour through it, which
  `E_PLACEMENT_OVERLAP` then refused although a clear route existed. Where none does, the strip
  skips those cells under `W_WALKWAY_BLOCKED`, so `E_PLACEMENT_OVERLAP` is now on `place` rows
  alone.

- *(core)* At a pinned target, the constraint checks now judge the strip each `connect` row lays,
  against the layout of its site, and report a failing block at the `connect` row with its world
  cell. A bridge of a block that falls, such as `path=@gravel`, laid over air between upper floors
  is `W_UNSUPPORTED_BLOCK`, where no check reported it and the block fell in the game. A strip on
  the ground row stands on the world below it, which is not judged.

- *(core)* A walkway's file leaves each cell of its box that its strip does not lay as a structure
  void, so placing it no longer writes air over the buildings and strips its box covers, as round a
  detour or where a `W_WALKWAY_BLOCKED` fallback skips a cell.
- *(core)* A scope that lowers to air and structure voids alone does not build, as one of air alone
  does not: a struct of `raw_block mat=minecraft:structure_void` alone is reported lost under
  `E_PARTIAL_BUILD`, and `cairn import` leaves a region or chunk of those alone out of the source it
  writes and reports it lost, so that source compiles.
- *(formats)* A `.nbt` leaves a `minecraft:structure_void` cell out of `blocks` and out of its
  palette, and a `.mcstructure` writes `-1` there, as the game's structure blocks save one. A `.nbt`
  lists the cell, with the void in its palette, only where a `raw_block`'s `nbt=` gives it a block
  entity, so the compound is written as given.

- *(core)* The `E_INVALID_MEMBER` for a def placed by a wall where it does not fit names the
  columns it takes in order at any `offset=`: at `offset=4294967295` it said "columns 4294967295 to
  4294967294". One column and one row read "column 6" and "1 row in". On a struct with no interior,
  where the note said "columns 1 to 0", it names the size under 3 and says to grow it, as the
  refusal of a fixture there does.

- *(core)* A `fill fluid=water` pours into a cell of `cave_air` or `void_air` as it does into one of
  `air`. It left them dry, and `W_WATER_SPILL` then said its water flows into them.

- *(cli)* `cairn install` offers a world whose folder name is not UTF-8 text as the folder alone,
  where it offered a `--world` argument that spelled the name with U+FFFD and so named no folder.

- *(cli)* `cairn install` writes the `--world` it offers for a folder with no `level.dat` as an
  argument the shell reads back as that folder: in single quotes when the path holds anything but
  letters, digits and `/._-`, or on Windows in double quotes. A name holding `$`, a backtick or `\`
  was wrapped in double quotes, where a POSIX shell still expands or escapes them. On Windows, a
  path holding `$`, a backtick, `%` or a curly double quote, which PowerShell or `cmd` still reads
  inside double quotes, is offered as the folder alone rather than as an argument. One that starts
  with `-`, which `cairn` took for a flag, is offered from the current folder, as `./-castle`.
- *(cli, formats)* The command `cairn import` names in its closing note quotes the source's path the
  same way, so one with a space, a quote or a leading `-` runs as pasted, and so do the `--lock` a
  note of `cairn info` names and the `.lock` path offered for a `--lock` ending in `.crn`.
  `cairn install` offers a name that starts with `-` as `--name=-x`.
- *(cli, core)* A path or name an install refusal quotes no longer nests its quotes with the
  message's: one holding a backtick is quoted in double quotes, as a suggestion holding one already
  was, and a suggestion or path holding a double quote too is fenced by a longer run of backticks
  in place of being printed bare.

- *(formats, redstone)* The `.nbt`, `.mcstructure`, `.litematic` and `.schem` writers name the cell
  of a sign, block entity, entity or `nbt=` compound they cannot write as an `at=` in its body
  writes it, counted from the footprint's corner whatever a roof's `overhang=` or a circuit's
  layers add to the array, as the constraint checks already do (`spec/lint` "Naming a cell"). A
  sign written `at=2,1,3` in a body whose roof has `overhang=1` was named `(3, 1, 4)`, and is now
  named `2,1,3`. Place-and-route's findings, a circuit the structure cannot take included, name a
  cell of the circuit the same way, under the base plane, so the layer right under it is `y = -1`.

### Performance

- *(core)* drop repeated @intended_targets versions in linear time
- *(core)* parse an edit address in time linear in its steps
- *(core)* lay a detour's search states in tiles as the search reaches them
- *(core)* derive connection states through one entry and pin its untested paths
- *(core)* route a walkway's detour over arrays laid on its search rectangle
- *(core)* settle connection states a layer at a time and derive each state once
- *(formats)* [**breaking**] read every edition's circuits through a type only an unpinned build gives
- *(formats)* [**breaking**] lay each edition's circuit once in an unpinned check
- *(lsp)* run the commands on a thread of their own
- *(redstone)* look up the member behind a base-plane block only where it powers
- *(redstone)* make the circuit simulator event-driven
- *(tree-sitter)* parse a long row in time linear in its length

- *(core)* Setting the connection states of panes, fences, walls, fence gates, chests and redstone
  dust holds the settled connection states of two layers at a time and works out each distinct
  state once, instead of copying every connecting block's state and keeping its derived keys per
  cell. The states set are unchanged. In a debug build, `cairn check` of a 64×65×64 body of glass
  panes went from 389 MB peak memory and 6.2 seconds to 27 MB and 1.2 seconds, against 26 MB and
  0.5 seconds for the same body of stone. `cairn check`, `cairn compile`, `cairn info`,
  `cairn lower`, `cairn diff-blocks`, the language server and the playground all run this pass.

- *(core)* Parsing an `edit` line takes time linear in the steps of its address. Each step used to
  copy the ones before it.

- *(redstone)* Running a circuit to check `assert truth` and `assert always` repowers only the dust
  a change can reach and offers a tick only to the parts within two steps, face to face, of what
  changed, dust included, instead of repowering every dust and rescanning every part after each
  change. The tick order is unchanged, so every verdict is the same, and the ten-sensor
  `assert always` in a 40×40 struct that added about a second and a half per edition to a check now
  adds under a tenth of a second, in `cairn check`, `cairn compile` and the playground.

- *(core)* `@intended_targets` drops a repeated version by looking its label up rather than comparing
  it with every label before it, so a list of 8,000 distinct versions no longer takes seconds on
  each check

- *(lsp)* `cairn.info` and `cairn.diffBlocks` run on a thread of their own, so completion,
  quick-fixes and new diagnostics no longer wait for the build a command makes. A command the client
  cancels before it runs is answered `RequestCancelled`.

- *(lsp)* Hover is answered on a thread of its own, which lowers a document on the first hover
  that shows a member's state and keeps that lowering for the hovers after it while the document's
  text stays the same. A request other than a hover sent behind it is no longer kept waiting while
  it lowers a large build for both editions, and once the client sends `exit`, neither that thread
  nor the diagnostics thread starts on what is still queued.

- *(tree-sitter)* The grammar no longer measures each token's column from the start of its row, which
  took time quadratic in the length of a line, or of a file whose lines end in a lone `\r`: a 76 KB
  file of `\r` lines took over 2 seconds.

- *(formats)* `cairn check` with no `--edition` builds each edition's circuits once, and the
  language server with no `cairn.edition` synthesizes them once. The errors added when every
  edition refuses the source are read from the circuits already built. A source with no error,
  warnings or not, no longer builds Java's circuits twice, assertions included, and a source only
  Java refuses no longer builds Bedrock's twice.

- *(core)* A walkway that detours round a placement is searched over tiles of the search rectangle,
  each laid when the search first reaches it, with a queue taken one step count at a time and
  bucketed by turns, instead of hash maps and a heap holding every state it ever queued. It lays the
  same strip. A release `cairn check` of a site whose detour reaches the router's 4,000,000-cell cap
  went from 104 seconds and 2.1 GB to 2.0 seconds and 168 MB, and a short detour holds what it
  explores however wide its walk plane is. `cairn compile`, `cairn info`, `cairn lower`, the language
  server and the playground run the same search.

### Build

- point the workspace homepage at the documentation site
- *(deps)* bump @astrojs/astro2tsx to 0.1.6 in the website lockfile
- *(deps)* bump @astrojs/astro2tsx to 0.1.6 in the website lockfile

- Every published crate's `homepage` is now the documentation site, <https://cairn.kage1020.com/>,
  where it named the repository on two crates and nothing on the rest. Cargo had warned that it was
  redundant with `repository` on every command.

### Other

- Answer a slot value and a slot row's block id with what the packs read them as
- Compare a built block an import writes by its id alone by that id, and name it
- Pair an air-only structure, report air-only bodies in the spec's order, and spell minecraft:air
- Read the new conflict wording in the unshipped-target test
- Say "writes" for a target that can build an id, and pin the until side
- Pin the ASCII glyphs at each width, and the 93-block boundary
- Say a conflict precedes an unshipped target, and pin both orders
- Hold Unplaced's chunk names in boxed slices
- Keep an import's site at its file's corner and leave out the voids of chunks it drops
- Pass the body's context to its target findings
- Name ripple cells by the footprint and keep each body's lowering in one map
- Decide a usable void= in one place
- Format the duplicate-header test
- Pin an empty first header, place the dedup rule after the table, and name what a repeat skips
- Name the member line the edit-as-a-name test reads
- Refuse an edit opening a theme row and explain a value in a selector
- Expect the ripple note's wording from canary in the ring test
- Prefer the written namespace on a tie and refuse a namespace with no path
- Hold the retired spellings in a compiled table
- Refuse a pair outside every block written under the id before a shared one
- Leave the documentation fixes to their own branch
- Offer a deeper void and in-level fixes where they can work
- Refuse a pair outside a block's states as one wherever it stands
- Share one namespaced helper, read an empty namespace as Java does, and pin the refusal paths
- Pin the void refusal through check_source
- Keep resolve's error section to one line

## 2026.12.0 — 2026-12-02

### Breaking changes

- *(core)* `transliterate::GridEntry` gains `needed`, the properties a line writes even at their
  default because a line that leaves one out is not built as the block, so a struct literal of it
  no longer compiles. A needed property `unread` also names is compared only by whether a line
  writes it.
- *(formats)* `registry::CanonicalSpelling` gains `needed`, which `VersionStates::canonical_spelling`
  fills with the fewest such properties, so a struct literal of it no longer compiles. Its `unread`
  keeps a needed property Bedrock does not read.

- *(core)* `DroppedIntent` is a struct of `key`, `value`, `mc_versions` and `reason` rather than an
  enum with one `Shape` variant, and `UnsupportedReason::StatesUnmapped` carries `detail`, the
  reason the newest version's state map gives, in place of `mapped`. In `cairn info --format json`
  a `states_unmapped` entry carries `detail` instead of `mapped`.
- *(formats)* `translate_states`, `prepare_mcstructure` and `build_mcstructure_tag` take the target
  version's state map, a `VersionStates`, and `portability_for_bedrock` the pack's
  `StateMapIndex`, when it has one. `degradation_detail` is removed, since the pack's `sensitivity`
  words a dropped state. `StateTranslation` gains `id` and `waterlogged`, `BedrockStateError`'s
  variants are `Unmapped`, `UnknownProperty` and `UnknownValue`, and `PackFiles` gains `states`
  and `sensitivity`.
- *(formats)* A Bedrock registry pack with block tables must name `states` and `sensitivity`, and
  a Java pack may name neither, so a Bedrock pack `load_from_dir` read before is refused until it
  carries a state map.
- *(formats)* A Bedrock palette entry is written with every Bedrock state its block takes, the
  Java default's for a property the entry leaves out, and a waterlogged one, or one that always
  stands in water, with water in the second layer, so a `.mcstructure` built now differs from one
  built before. The built-in Bedrock pack's hash moves with its two new components.

- *(core)* `beam`, `trapdoor` and `note_block` are no longer `E_UNKNOWN_KEYWORD`.
- *(core)* `MemberRole` gains `Beam`, `Trapdoor` and `NoteBlock`, so an exhaustive match on it no
  longer compiles.
- *(formats)* Both built-in packs' hashes move with the new `beam.default`, `trapdoor.default` and
  `note_block.default` rows.

- *(cli)* `cairn info` prints eight rows where it printed seven, the new `respelled` fourth, so a
  pipeline that reads the rows by position reads one more.
- *(cli)* A canonical token a pinned version writes under another spelling is counted as that
  spelling, so it no longer bounds `inferred range` nor raises `E_REQUIRES_CONFLICT`, and a Java
  block Bedrock writes as a block of its own counts as `portable` in `edition portability` where it
  counted as `unsupported`.
- *(core)* `resolve::EditionReport` gains `respelled`, so code that builds one sets it, and
  `findings_without_target` and `findings_under_guards` take a closure that answers an
  `IdStanding` where it answered a `bool`.
- *(formats)* `RegistryPack::may_declare` becomes `RegistryPack::id_standing`, which also says
  whether some version writes the id under another one.
- *(formats)* `PackFiles` gains `meanings`, and both built-in packs' hashes move with the new
  component.

- *(core)* `chest` is no longer `E_UNKNOWN_KEYWORD`, and a `size=` on a `chest` line is the chest's
  `type`: `E_TYPE_MISMATCH_SIZE` no longer reports `size=single` there, and a size such as
  `size=2x3` is `W_IGNORED_ARGUMENT`.
- *(core)* `MemberRole` gains `Chest` and `JoinKind` gains `Chest`, so an exhaustive match on
  either no longer compiles.
- *(formats)* `ConnectionKind` gains `Chest`, and both built-in packs' hashes move with the new
  `chest.default` row and the chest rows of `connections`.

- *(cli)* `cairn compile`, `check`, `info` and `lower --edition` build every struct's circuit, so a
  source they passed before can now fail with a redstone code, each now in `spec/lint` "Diagnostic
  codes":
  - a struct or def with a cell to build or an actuator to drive and no `circuit` line is
    `E_NO_CIRCUIT_REGION`, where it built its components with no circuit between them;
  - a `void=` of 1 or 2, or of 3 with a `counter`, is `E_ROUTE_CONGESTION`;
  - a `pulse` of more than 6 stages or a `counter` of more than 4 is `E_ATTENUATION_LIMIT`, and a
    `delay` whose row of two repeaters a stage is longer than the struct is `E_ROUTE_CONGESTION`;
  - a sensor or actuator the circuit under the floor cannot reach, such as a lever above the floor
    row or a pressure plate at `y = 1` on a floor of glass, a slab that is not double or another
    block the target's `conductors` table says passes no power, is
    `E_ROUTE_UNREACHABLE_COMPONENT`;
  - an `assert latency` the laid circuit misses is `E_SIM_ASSERTION_FAILED`;
  - a target whose pack declares no block for a circuit token, such as the new `@circuit.block`, is
    `E_UNKNOWN_ABSTRACT_TOKEN` on the `circuit` line.

  Without a pinned edition, `check` and `info` report a circuit finding when every edition raises it
  at the same place, or as an edition's own when it or one of its notes lies on a line under that
  edition's guards, and `info` reports each edition's own under that edition.
- *(core)* A struct with a circuit is `void` layers taller, every member standing over the circuit,
  and a `def` placed in a `site` has its origin lowered by as many, so its structure file, its
  `cairn lower` output and its lockfile hash differ from one built before.
  `RenderedDiagnostic::code` is a `&'static str`, so a finding of the redstone crate renders through
  it too.
- *(redstone)* Place-and-route lays the circuit at full size in the layers under the floor. The
  `plane` / `via` / `bridge` model is gone, and with it `W_ROUTE_CROSS_LAYER_CLEARANCE` and the
  straight-line refusal of a sink past 256 steps. `cairn synth --stage crossing` is
  `--stage legalize`, and the four layout stages print a `CircuitLayout` of tiles, nets and blocks
  instead of placed cells with `wire_length`, `local_delay_ticks` and `buffer_coords`. In the Rust
  API, `compile_crossing`, `CrossingOutput`, `MAX_ATTENUATION_SEGMENT`, `CELL_FOOTPRINT`,
  `PlacementIr`, `ScopedPlacementIr`, `ScopedPlacementIrEntry`, `PlacedCellNode`,
  `PlacedOutputNode`, `CellCoord`, `BufferCoord`, `BufferSegment`, `CircuitRegionReservation`,
  `RouteLayer`, `PlacementPhase`, `PlacementPhaseTransitionError` and `PlacementStage` are removed,
  `compile_placement` takes the `BlockArrayIr` the struct lowered to and the `TargetRegistry`
  that says which floor blocks pass power, and `compile_routing` and `compile_delay` take a
  `ScopedCircuitLayout`.
- *(redstone)* A Bedrock `or` is a `RepeaterOR`, as on Java: one tick from each port, restoring
  strength, where a dust merge took none and passed its strongest input on. A path into an actuator
  also counts the two ticks of the torches that carry the signal up to it, so `assert latency`
  bounds measure higher than before on both editions.
- *(formats)* `PackFiles` gains `conductors`, and both built-in packs' hashes move with the new
  component.
- `examples/control-room.crn`, `crossbar.crn` and `redstone-door.crn` stand their sensors and
  actuators where the circuit under the floor reaches them, reserve `void=3` or more, and bound
  their latency by what the laid circuit takes.

- *(core)* `column` and `arch` are no longer `E_UNKNOWN_KEYWORD`.
- *(core)* A window's `shape=` is no longer `W_IGNORED_ARGUMENT` and ignored: `shape=arch` on a
  window narrower than 3 or lower than 2, or on a `repeat=` series whose `step=` is less than the
  window's width, and any identifier other than `rect` or `arch`, are `E_INVALID_MEMBER`, and the
  window is not cut.
- *(core)* `MemberRole` gains `Column` and `Arch`, so an exhaustive match on it no longer compiles.
- *(formats)* Both built-in packs' hashes move with the new `column.default` and `arch.default`
  rows.

- *(core)* A body with glass panes, bars, fences, walls or fence gates writes them with their
  connection states rather than bare, so its palette, its `resolved_state` and the structure file
  differ from one built before.
- *(formats)* `PackFiles` gains `connections`, and both built-in packs' hashes move with the new
  component.

- *(cli)* `W_SEMANTIC_SENSITIVITY` names only the members of this build whose boundary version
  lies between the lock's verified version and the new target, where it named every member the
  previous lock listed. It names each once with every reason and boundary it crosses
  (`box (item format at 1.20.5)`), and a member with no `id=` by its address.
- *(cli)* `cairn info`'s `semantic-sensitive` row is written per edition
  (`Java: (none)   Bedrock: (none)`), and each `--format json` `semantic_sensitive` entry gains
  `edition`.
- *(cli)* A lockfile's `constraint_catalog_hash` is the built-in catalog's sha256, where it was
  zeros, so a lock differs from the one an earlier release wrote for the same build.
- *(core)* `SemanticSensitiveFinding` gains `edition`, and `EditionReport` gains
  `semantic_sensitive`, which `compute_axes` collects into `VersionAxes::semantic_sensitive`.

- *(core)* `lex` reads `1.5` as one `TokenKind::Decimal`, where it read `Int`, `Dot` and `Int`,
  and a `{` after a key's `=` as one `TokenKind::Nbt` holding the compound, where it read the
  braces and what they hold token by token. It returns an error for a `.` with no digit after it
  (`1.`), a `.` with no digit before it that follows no name, `]` or `)` (`.5`), a decimal that
  runs into a word (`1.5e3`), a size followed by `.` and a digit (`9x7.5`, `TrailingSizeSegment`,
  where it read `Size`, `Dot` and `Int`) and a compound it refuses.

- *(core)* A `door` whose wall course holds the row it opens at but not the one above is
  `E_INVALID_MEMBER`, where it cut a one-row opening before, and a walkway anchored on it is
  skipped for that port. A door's `mat_slot=` is read, so `W_IGNORED_ARGUMENT` no longer reports
  it, and a slot bound to a block that is not a door, such as a wall material, is now
  `E_INCOMPATIBLE_MATERIAL`.
- *(core)* A structure with a door holds door blocks where it held air, so its palette and its
  `resolved_state` differ from one built before, and both built-in packs' hashes move with the
  new `door.default` row.

- *(core)* `ast::Module` gains `edits`, and `IntentModule` gains `edits` and a private field, so a
  struct literal of either no longer compiles.
- *(core)* A theme selector row's `level=NAME` selects the members under the `level` of that id,
  and no longer makes `level=` a key a member's line may write, so `window level=floor2` is
  `E_UNKNOWN_ARGUMENT` even beside a `window[level=floor2]` row. Put the member under
  `level id=floor2` instead.
- *(tree-sitter)* A `selector` node holds one `filter` field per bracket, so `node-types.json`
  marks `filter` as multiple.

- *(core)* `@edition` inside a body is no longer `E_PARSE`, so a source that writes a guard
  around a raw member now builds that member for its edition. A guard around any other member, or
  around a `logic` or `assert` line, is `E_SEMANTIC_IN_EDITION_GUARD` at that line, where the whole
  guard was `E_PARSE`.
- *(core)* `Member` gains the public field `edition_guard`, an `Option<Edition>`, and
  `Resolution` the method `edition`. Both are `#[non_exhaustive]`, so outside the crate a struct
  literal of either no longer compiles, nor does a pattern on either written without `..`.

- *(cli,lsp)* A source every edition refuses, each with errors of its own, now fails an unpinned
  `cairn check` with exit 1 where it passed with exit 0, and the language server marks those errors
  when nothing is pinned. So does a source whose theme variants each lack a slot it reads that only
  the other declares, which the edition-variant softening of `E_UNRESOLVED_SLOT` let through.
  `spec/lint` "Error vs warning" states when each edition's errors are reported.

  Listed here rather than as a fix under `spec/compatibility` C.4: the spec reported only the
  findings every edition raises at the same place, so the check did what the spec said, and the
  spec changed.

- *(formats)* `blocks.json` is schema 2: `BlocksBase::blocks` and `BlocksDiff::added` are
  `BlockEntries`, a list of IDs or a map from each ID to its `BlockStates`, rather than
  `Vec<String>`, and `BlocksDiff` gains `changed`. `BlocksIndex::from_catalog` takes the pack's
  `Edition`. An external pack's `blocks.json` is refused when:
  - its tables are not listed oldest first (`BlocksOutOfOrder`), or a diff does not inherit the
    table listed just before it;
  - it holds a field the schema does not name, or names an ID or a state property twice;
  - a schema 1 table gives states or a `changed`, or a schema 2 table lists bare IDs. A schema 1
    file still loads, with no states;
  - a diff removes an ID twice, or removes it and also changes it;
  - a property takes no value, values of two kinds or one value twice, or, on Java, a value that
    is not a string.
- *(formats)* `data_versions.json` is schema 3: a Bedrock row's `data_version` is the release's own
  number packed as `major << 24 | minor << 16 | patch << 8`, an ordering key, and the block-state
  version its structures carry moves to the new `DataVersionEntry::block_version`, since 1.21.60
  and 1.26.60 carry the same one. `BedrockTarget` gains `order_key`, the key an `@requires` floor
  is weighed against.
- *(cli)* `--target latest` builds for Java 26.3 and Bedrock 1.26.60, so a lock written for
  `latest` before reports `W_PREVIOUSLY_VERIFIED_TARGET` on its next build.

- *(core)* `fill` is no longer `E_UNKNOWN_KEYWORD`. `waterlogged=` on a `stair` is read rather than
  `W_IGNORED_ARGUMENT`, and on a `chest` it is no longer `E_UNKNOWN_ARGUMENT`.
- *(core)* `MemberRole` gains `Fill`, so an exhaustive match on it no longer compiles.

- *(core)* A `place` in a `struct` or `def` body is no longer `E_MISPLACED_MEMBER`.
- *(core)* `offset=`, `y=` and `facing=` on a `site`'s `place` are `W_IGNORED_ARGUMENT` instead of
  `E_UNKNOWN_ARGUMENT`.
- *(core)* `ScopeResolution` gains the public field `placed`, so a struct literal of it no longer
  compiles.

- *(core)* A `struct` or `def` header takes `size=` and nothing else. A header `class=` was accepted
  and reported as `W_IGNORED_ARGUMENT`, since no pass read it and no theme selector could reach it;
  it is now `E_UNKNOWN_ARGUMENT`, and the build stops. Remove it from the header, or move it to the
  member lines it was meant to group. A label key on a header, such as `class=1`, is that one
  `E_UNKNOWN_ARGUMENT` rather than an `E_TYPE_MISMATCH_LABEL` beside it.

- *(core)* The AST keeps the bare values of the lines that are not members. `Item::Theme`,
  `Item::Def`, `Item::Site`, `Item::Struct`, `ThemeRule::Slot`, `ThemeRule::Selector`,
  `Statement::AssertTruth`, `Statement::AssertAlways` and `Statement::AssertLatency` gain the field
  `positional`, a `Vec<Value>`. `Item::Site`, `Item::Struct`, both `ThemeRule` variants and the
  three assert variants are now `#[non_exhaustive]`, so outside the crate a literal of one no
  longer compiles, nor does a pattern on one written without `..`.

- *(core)* `raw_repeat` is no longer `E_UNKNOWN_KEYWORD`, and `origin=` on a `raw_block` or
  `raw_fill` is no longer `E_UNKNOWN_ARGUMENT`.
- *(core)* `MemberRole` gains `RawRepeat`, so an exhaustive match on it no longer compiles.

- *(cli)* `cairn info` prints seven rows where it printed six, the new `inferred range` second, so a
  pipeline that reads the rows by position finds each row after `registry compatibility` one line
  later.
- *(cli)* `cairn compile --target` below a floor that `E_REQUIRES_CONFLICT` refuses reports the
  conflict in place of `E_VERSION_CAP`; the build was refused before and still is.
- *(core)* `resolve::EditionReport` gains `inferred_range`, so code that builds one sets it.

- *(cli)* `cairn info` prints six rows where it printed five, the new `verified target` last, so a
  pipeline that counts the rows reads one more, and one that takes the last as `semantic-sensitive`
  now gets `verified target`. A successful run also writes a `note:` to stderr when the lock is
  missing, unreadable, of a newer schema, records a refused identifier, or was written for another
  revision of the source.
- *(core)* `Lockfile::refused_identifier` is removed: `lock::LockfileRead::from_body` reads a
  lock's text as valid, refused only for an identifier, of a newer schema, or invalid, and names
  what else is wrong with a lock before its refused identifier. `RefusedIdentifierLock` gains
  `source_hash`, `cairn_version` and `verified`.

- *(core)* `lever`, `button`, `daylight`, `observer`, `lamp`, `piston` and `dispenser` are member
  keywords, so a line headed by one is no longer `E_UNKNOWN_KEYWORD`, and `lit_by=`, `powered_by=`
  and `fired_by=` bind the component that reads them instead of being refused everywhere.
- *(core)* `MemberRole` gains `Lever`, `Button`, `Daylight`, `Observer`, `Lamp`, `Piston` and
  `Dispenser`, so an exhaustive match on it no longer compiles.
- *(core)* `E_INCOMPATIBLE_MATERIAL`'s `required` takes the new value `button`.
- *(formats)* Both built-in packs' hashes move with the eight new tier-1 tokens.
- *(core)* A sensor line in the selector form, such as `pressure_plate[id=q] at=…`, is
  `E_INVALID_MEMBER` and places nothing, where it built a second component with its brackets
  ignored.
- *(core, redstone)* `ACTUATOR_BINDINGS` gives way to the `Actuator` enum, whose `ALL`, `keyword()`
  and `key()` name each actuator, its keyword and the key it reads, and `MemberRole::actuator()`
  answers which actuator a role is.

- *(core)* A `connect` port id carried both by a member of the `def` body and by a member directly
  under one of its `level`s resolved to the body member, and is now `E_AMBIGUOUS_PORT`, since both
  are ports. A port under a `level` inside a `level` is still `E_UNRESOLVED_PORT`, with a message
  that names the nesting.
- *(core)* A walkway no longer runs through a building it joins. On a row from a placement's
  ground row to its top, every cell of its `size=` footprint is in the router's way, the room
  inside its walls as well as the walls, so a strip that crossed the room of a building with no
  floor, or ran in at a window, now goes round it, and its lockfile entry changes.

- *(core)* A `site` named after a device Windows reserves (`CON`, `NUL`, `COM1`, …) is
  `E_INVALID_SITE_NAME`, since `--structure-format litematic` writes the site under its own name.
  `check` refuses it whatever format a build writes, so a source with such a site no longer checks.
- *(formats)* `OutputExt` gains `Litematic`, so an exhaustive match on it no longer compiles.
- *(formats)* `prepare_structure` and `prepare_mcstructure`, and the writers built on them, refuse a
  block array with a block entity on no voxel of its grid, which they wrote without the entity
  before. Lowering never builds one.

- *(cli)* `cairn compile --lock` refuses, with exit 2, a path whose file name ends in `.crn`, in
  any letter case and with any trailing dots or spaces, whether or not a file is there: a lockfile
  is never a Cairn source, and `other.crn` is most often `other.crn.lock` cut short by a shell's
  completion. Pass the lock under another name, such as `other.crn.lock`. `cairn info` still reads
  such a path, and its notes give that fix in place of a compile.

- *(core)* `xor`, `nand`, `nor` and `mux` are library words, so a `logic` operand that is one of
  them bare, or a dotted name that starts with one, such as `nor.x`, no longer parses. A dotted name
  may still end in one, as in `sig.nor`.
- *(core)* `LogicPrimitive` gains `Xor`, `Nand`, `Nor` and `Mux`, `Notation` gains `Call`, holding
  the new `CallSignature`, and `LogicPrimitive::ALL` is a `&'static [LogicPrimitive]`, so an
  exhaustive match on either enum, or code typed against the 3-element array, no longer compiles.
  `and` moves from rank 1 to rank 2, and `Expr` gains `Call`, holding `NamedOperand`s, which
  `cairn parse --format json` prints as `{"kind":"Call",…}`.
- *(redstone)* The placeholder Edition Cells `JavaXorUnpinned`, `BedrockXorUnpinned`,
  `JavaNandUnpinned`, `BedrockNandUnpinned`, `JavaNorUnpinned`, `BedrockNorUnpinned`,
  `JavaMuxUnpinned` and `BedrockMuxUnpinned` are `JavaTorchXor`, `BedrockTorchXor`,
  `JavaTorchNand`, `BedrockTorchNand`, `JavaTorchNor`, `BedrockTorchNor`, `JavaTorchMux` and
  `BedrockTorchMux`, serialised under those names in snake case, with pinned port delays in place
  of the placeholder 3 ticks and `regenerates` true.

- *(lsp)* The `textDocument/completion` result is a `CompletionList` rather than a
  `CompletionItem[]`. Both are valid LSP answers, but a client that reads the result as an array
  breaks. A material-token answer holds only the tokens matching what is typed, at most 100,
  marked `isIncomplete` when it is cut, where it used to hold every token. The canonical ids it
  offers no longer carry the detail `canonical block id`, and an abstract token's detail names what
  it resolves to in each edition rather than Java's default id alone.
- *(lsp)* `cairn_lang_lsp::completion::completions` returns `Option<lsp_types::CompletionList>`
  rather than `Option<Vec<lsp_types::CompletionItem>>`, and a material-token answer is the same
  filtered one, cut at `completion::MATERIAL_ITEM_LIMIT`, where it used to be the whole set.

- *(lsp)* `cairn_lang_lsp::diagnostics::compute_diagnostics` takes the `&pin::Pin` to check
  against as a third argument; `Pin::Nothing` returns what it returned before.

- *(core)* The `members` record of each member that built a cell, a struct's `circuit` included,
  carries the member's `address`, which `cairn lower --format json` prints and `resolved_ir_hash`
  covers. A rebuild of a source that builds a cell therefore writes a `resolved_ir_hash` other than
  the one an earlier release wrote for it. `ResolvedMember` gains `address`, so a struct literal of
  it no longer compiles, and `BlockArrayIr::attach_circuit` takes the `circuit` line's address
  after its span.

- *(core)* `ResolvedMember` has a new public field, `geometry`, so a struct literal of it must
  name one.
- *(core)* A window whose `anchor=` names a cell other than `bottom_left` is cut where that cell
  lands at `offset=` and `y=`; it was cut as if the key were absent, by its bottom-left cell.
- *(core)* A window's `anchor=` that names none of its nine cells, or that puts the window's first
  column before its wall's left end or its lowest row below the base row, and a roof's `footprint=`
  other than `struct` or `bounds=` other than `expand`, are `E_INVALID_MEMBER`, and the member is
  not built. Each was `W_IGNORED_ARGUMENT` with the member built as if the key were absent.
  `MemberRole::unread_arguments` no longer lists the three keys.
- *(cli)* The IR a lock's `resolved_ir_hash` covers now carries each member's geometry, so the next
  build of any source that builds a member writes a different `resolved_ir_hash` than its lock
  holds.

- *(nbt)* `tag::check_string` and `NbtIoError::InvalidString` are removed. A string's limit
  depends on the dialect it is written in, so `check_java_string` and `check_bedrock_string` take
  its place. Each refuses only with the new `NbtIoError::StringTooLong`, which gives the bytes the
  string takes and the encoding they are counted in. `LengthOverflow` now covers lists and arrays
  only.

- *(core)* `UnknownId` gains the public field `absent`, `DiagnosticData::UnknownId` the field
  `declared_by`, and `UnsupportedReason` the variant `NoCounterpart`, so a struct literal of the
  first two, or an exhaustive match on the third, no longer compiles. `TargetRegistry` gains
  `absent_concept`, with a default that lists nothing.
- *(formats)* `portability_for_java` and `portability_for_bedrock` take the pack's `AbsentIndex`
  after its `AliasIndex`, and `PackFiles` gains `absent`. Both built-in packs' hashes move with the
  new component.

- *(core)* A site whose `place` rows overlap, such as a second `at=origin` or a chain of relative
  rows that comes back onto another, and a walkway laid inside a placement it does not join, built
  clean and are now `E_PLACEMENT_OVERLAP`, which refuses the build.

- *(core)* `raw_block` and `raw_fill` are no longer `E_UNKNOWN_KEYWORD`, and `key=namespace:path`
  parses as a block id where it was `E_PARSE`.
- *(core)* `MemberRole` gains `RawBlock` and `RawFill`, so an exhaustive match on it no longer
  compiles.

- *(cli)* `cairn info` prints eight rows where it printed seven, the new `recommended test targets`
  seventh, so a pipeline that reads the rows by position finds `verified target` one line later.
  Every row's value starts two columns further right, to stay aligned under the longer label.

- *(core)* `Member::intent_state` holds only the blockstate keys the member's keyword names, a
  `stair`'s `half`, `facing`, `shape` and `waterlogged`. Every other key the line writes moves to
  the new `Member::arguments`, an `Arguments` map, and `Member::written` and
  `Member::written_fields` read both. `MemberRole::state_arguments` names the keys that are
  blockstate. `IntentState` and `Arguments` keep their entries private and dereference to a map
  only for reading, so no caller can put a key in the wrong one. `Member::resolved_state` and the
  `ResolvedState` type are removed: lowering records what a member resolved to in
  `BlockArrayIr::members`, as `ResolvedMember` and `ResolvedBlock`.
- *(core)* `MemberRole::arguments` is renamed `MemberRole::own_keys`, so the role's vocabulary,
  blockstate keys included, no longer shares a name with `Member::arguments`, which holds none.
- *(cli)* The IR a lock's `resolved_ir_hash` covers now carries that record, so the next build of
  any source writes a different `resolved_ir_hash` than its lock holds.

- *(formats)* `OutputExt` gains `Schem` and is `#[non_exhaustive]`, so a match on it outside the
  crate needs a wildcard arm.

- *(core)* A `theme` selector row's binding is no longer `W_IGNORED_ARGUMENT`. A key its keyword
  binds (`trim=` on `walls`, `frame=` on `door` and `window`) is built, so a source with such rows
  builds more blocks, its palette and `resolved_ir_hash` move, and a value the target cannot build
  refuses the build where it used to warn. Any other key is `E_UNKNOWN_ARGUMENT`, an error naming
  the keys the keyword binds, where it used to be a warning.

- *(core)* `latch`, `delay`, `pulse`, `edge_rising`, `edge_falling` and `counter` are library
  words, so a source whose `logic` operand is a signal named by one of them, such as `latch.x`, or
  the bare word, no longer parses. A dotted name may still end in one, as in `sig.delay`.
- *(core)* `LogicPrimitive` gains `Latch`, `Delay`, `Pulse`, `EdgeRising`, `EdgeFalling` and
  `Counter`, and `Notation` gains `Apply`, so an exhaustive match on either enum no longer
  compiles. `Expr` gains `Apply`, which `cairn parse --format json` prints as
  `{"kind":"Apply",…}`.

- *(core)* `sign` and `bed` are no longer `E_UNKNOWN_KEYWORD`.
- *(core)* `MemberRole` gains `Sign` and `Bed`, so an exhaustive match on it no longer compiles.
- *(core)* `BlockEntity` replaces its `id` with `data`, a `BlockEntityData` that is
  `Fields { id, fields }`, as a circuit comparator's, `Sign { front, back }` of two `SignText`, or
  `Bed { color }` of an `Option<DyeColor>`. `cairn lower --format json` writes each block entity
  with a `kind`, `fields`, `sign` or `bed`, beside its `pos`.
- *(formats)* `StateTranslation` gains `entity`, an `Option<StateEntity>`; `BedrockForm` gains
  `in_entity`, an `Option<EntityStates>`; `SensitivityKind` gains `BlockEntity`; and
  `MaterialEntry` gains `canonical`. Each breaks a struct literal or an exhaustive match.
- *(formats)* `BedrockStructureError::UnmappedBlockEntity` gains `pos`, the block entity's voxel.
- *(formats)* Both built-in packs' hashes move with the Bedrock pack's `block_entity` rows and the
  new `bed` rows.

- *(cli)* `cairn compile`, `check`, `info` and `lower --edition` refuse a circuit an `assert truth`
  or `assert always` fails on, with `E_SIM_ASSERTION_FAILED`, so a source whose truth table its
  logic contradicts, or whose `within` bound its circuit misses, no longer builds.

- *(core)* A state literal outside its block's states at the pinned target, which a Java build
  wrote as given with `W_STATE_LITERAL_UNCHECKED`, is now `E_STATE_DOMAIN` and refuses the build.
  `W_STATE_LITERAL_UNCHECKED` is raised only at a pinned target whose pack records no states for
  the block, so the built-in packs never raise it, and a lowering with no version pinned, as in
  `cairn lower`, `cairn check` without `--target` and the language server, raises neither.

- *(core)* `painting`, `item_frame`, `armor_stand`, `villager`, `trade`, `text_display`,
  `block_display`, `item_display`, `hologram` and `spawn` are no longer `E_UNKNOWN_KEYWORD`, and a
  `slot` row bound to `text_display` or `sign` is no longer `E_UNKNOWN_SLOT_TARGET`.
- *(core)* `MemberRole` gains a variant for each of the ten keywords, so an exhaustive match on it
  no longer compiles.
- *(core)* `block_array::Entity` replaces its `pos` and `id` with `id`, `pos`, `block_pos`,
  `facing`, `data`, an `EntityData`, and `nbt`, and `BlockEntityData` gains `Nbt`.
  `cairn lower --format json` writes the entities a struct places. `block_array` also gains
  `EntityData`, `Item`, `Enchantment`, `Trade`, `EntityBox`, `PaintingLookup`, `PaintingVariant`
  and `AbsentEntity`.
- *(core)* `ThemeRule::Slot` gains `arguments`, and `ThemeBinding` and `ScopeResolution` gain
  `slot_arguments`. Each breaks a struct literal or a pattern without `..`.
- *(formats)* `JavaStructureError` gains `UnencodableEntity` and `MalformedNbt`.
  `BedrockStructureError` gains `UnmappedEntity`, `FrameCellTaken`, `FrameOutsideGrid`,
  `UnmappedEnchantment`, `UnencodableEntity` and `MalformedNbt`.
- *(formats)* `PackFiles` gains `paintings`, `AbsentCatalog` gains `entities`, `RegistryError`
  gains `Paintings`, and `SUPPORTED_ABSENT_SCHEMA` is 2.
- *(formats)* Both built-in packs' hashes move with `paintings.json` and Bedrock's absent
  entities, so a lock written before records another `registry_pack_hash`.

- *(core)* `repeater`, `comparator`, `redstone_torch` and `redstone_dust` are no longer
  `E_UNKNOWN_KEYWORD`, and an `@edition` guard holds them without `E_SEMANTIC_IN_EDITION_GUARD`.
- *(core)* `MemberRole` gains `Repeater`, `Comparator`, `RedstoneTorch` and `RedstoneDust`, so an
  exhaustive match on it no longer compiles. `MemberRole::is_raw` is now `is_escape_hatch`, true
  for a Tier 0 part too, beside the new `is_tier0_part`.
- *(core)* `JoinKind` gains `Dust` and `Joins` gains `dust`, so an exhaustive match or a struct
  literal of either no longer compiles.
- *(core)* `BlockArray` gains `derived`, per palette slot the state keys the lowering derived, so
  a struct literal of it no longer compiles.
- *(core)* A body whose members paint redstone dust writes it with its connection states rather
  than bare, so its palette, its `resolved_state` and the structure file differ from one built
  before.
- *(formats)* `ConnectionRow` gains `dust` and `ConnectionKind` gains `RedstoneDust`, so a struct
  literal or an exhaustive match of either no longer compiles. `VersionStates::java_ids` and
  `resolve` read an id both editions spell, such as `redstone_torch`, as the Java block that takes
  the entry's states. Both built-in packs' hashes move with the new tokens and connection rows.
- *(formats)* `translate_states` takes the keys the lowering derived for the entry and
  `BedrockForm` gains `rederived`, so a call or a struct literal no longer compiles. Over an array
  whose `derived` is empty, a Bedrock build and the portability report read every `derived` state
  an entry carries as written, and warn of it.
- *(formats)* With no version pinned, a block is read as each thing every version declaring it
  agrees on, its kind, its whole faces, what its bottom covers and the faces dust joins, where it
  was read as nothing once the versions disagreed on any one. So a standing redstone torch, whose
  bottom covers differ between versions, still joins dust, and an unpinned `cairn lower` or
  editor may derive connection states it left out before.

- *(core)* An `E_UNKNOWN_ID` on an id another version of the edition declares no longer carries the
  nearest spelling as `suggestion`, nor prints it, since the id is no typo; the note names the
  versions that declare it instead. `UnknownId` gains `elsewhere`, `MaterialDeferred::UnknownId`
  holds it boxed, and `DiagnosticData::UnknownId` gains `since` and `until`.

- *(core,formats)* A structure's file name comes from the lowered IR, not from its scope key:
  - `cairn_lang_formats::output_filename(&str, OutputExt)` keeps its signature, but its first
    argument is now the file stem rather than the scope key. A call that still passes a scope key
    compiles without a warning and returns `struct::cottage.nbt`; pass it
    `cairn_lang_core::block_array::BlockArrayIr::artifact_stem(scope)` instead.
  - `cairn_lang_core::artifact_stem` is removed. A lowered scope's stem is
    `cairn_lang_core::block_array::BlockArrayIr::artifact_stem`, one walkway's is
    `cairn_lang_core::block_array::Walkway::artifact_stem`, and
    `cairn_lang_core::walkway_artifact_stem(site, from, to)` builds a walkway's from its parts.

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

- *(website)* A request for a page whose `Accept` header prefers `text/markdown` over `text/html`
  now gets the page's Markdown at the page's own URL, with `Vary: Accept`, so an agent no longer
  needs to know the `index.md` convention. The home page answers with `/llms.txt`, and a missing
  path with a Markdown 404 that links it. `/llms.txt` also says when Cairn is the right tool and
  how to drive the compiler, and the home page describes Cairn as JSON-LD and gives link previews
  an image.

- *(core)* `assert latency(sig.in -> sig.out) <= N` parses, in the core parser and the tree-sitter
  grammar. It takes `<=` and a whole number of ticks; any other comparison is `E_PARSE` naming the
  `<=` it needs.
- *(redstone)* Each `assert latency` is checked per edition against the legalized circuit: the
  slowest path from the signal's driver to each actuator reading the other signal counts the ticks
  of every cell port it enters and every buffer repeater on its routed wire. A bound it
  exceeds is `E_SIM_ASSERTION_FAILED`, with a note per cell and wire on the path and the bound
  that would hold; a bound whose end does not depend on its start is refused by synth with the
  same code on every edition. `cairn synth --experimental-logic-synth --stage legalize` runs the
  check and prints no IR when a bound fails.
- `examples/redstone-door.crn` bounds the plate-to-door path at three ticks: the `RepeaterOR`'s one
  and the two of the torches that carry the signal up to the door.

- *(formats)* The Bedrock writer maps every block's states, not only a stair's. The built-in Bedrock
  pack carries a state map per version, `states.json`, derived from GeyserMC's Java-to-Bedrock
  mappings and checked against that version's palette, and a hand-written `sensitivity.json` that
  says what dropping a state no Bedrock state reads costs. `@oak_log[axis=x]` is written as
  `pillar_axis=x`, a double `oak_slab` as `oak_double_slab`, and a Bedrock spelling such as
  `wooden_door` reads the states of the Java block mapped onto it, writing a door's `facing` as
  `direction` before 1.21.60 and as `minecraft:cardinal_direction` from it. Stairs keep their corner
  `shape` at 1.26.60, as `minecraft:corner`, and drop it with `W_INTENT_DEGRADED` only before it. A
  property an entry leaves out takes its Java block's default. `waterlogged=true` fills the
  `.mcstructure`'s second layer with water, and so does a block that always stands in water, such as
  kelp or seagrass.
- *(core)* `E_STATE_UNMAPPED` refuses, at a pinned target, a block state a member or a walkway's
  `path=` built that the target's state map has no form for, such as `@cherry_wood[axis=x]` at
  Bedrock 1.21.40, where the writer would otherwise fail on it. A block whose pair the version's
  palette refuses is refused even written bare. The note names the targetable versions whose map
  has a form for the state. `cairn check --target`, `cairn compile`
  and the `buildable targets` row of `cairn info` raise it, and a `TargetRegistry` answers it
  through `unmapped_state`.
- *(cli)* Each `dropped` intent in `cairn info --format json` names the versions that lose it,
  `mc_versions`, and the note on stderr lists them.

- *(core)* `beam` is a member keyword, laying a run of pillar blocks on their side with
  `kind=pillar`. `at=<side>.top` lays it on the top row of the walls of its own `level`, between
  the wall's corners, and `at=<id>.top` on the row above the `door` or `window` with that `id=`,
  one column past each side, over every opening a window's `repeat=` and `sym=true` cut. Its
  `axis` runs along its wall, and `axis=x|y|z` replaces it. It is laid in `envelope`, so a later
  opening cuts through it. Its `mat_slot=` names its block, which at a pinned target that records
  the block's states must take an `axis` of `x`, `y` and `z` (`E_INCOMPATIBLE_MATERIAL` with
  `required: "pillar"`), and a beam without one is built from `@beam.default`. A missing or
  unknown `kind=`, an `at=` of neither form, an id no opening of the body has, a wall shorter than
  3 and a row no `walls` member reaches are each `E_INVALID_MEMBER`; a row whose walls paint
  nothing, and an opening its own line refuses or defers, are `W_DEFERRED_MEMBER`.
- *(core)* `trapdoor` is a member keyword. By a wall it takes the cell a chest with the same
  `at=`, `offset=` and `y=` would, faces away from the wall so it is hinged there and opens flat
  against it, and `facing=in|out|left|right` turns it; at a coordinate triple its `facing=` is a
  compass word, or the block's own when the line writes none. It is built closed in the bottom
  half of its cell, and `open=`, `half=` and `waterlogged=` replace those. A block that is no
  trapdoor is `E_INCOMPATIBLE_MATERIAL` with `required: "trapdoor"`, and a trapdoor without a
  `mat_slot=` is built from `@trapdoor.default`.
- *(core)* `note_block` is a member keyword, set at a coordinate triple. Its `note=`, 0 to 24, and
  its `instrument=` are written into its block's state, and a state its line does not write is
  left to the block's default. At a pinned target an `instrument=` the note block does not take
  is `E_STATE_DOMAIN` on the value, with the new `origin` `argument`, and no note block is built.
- *(core)* A glazed terracotta's `facing`, a snow layer's `layers` and a candle's `candles` take
  no member: they are written as state literals on the material, which `E_STATE_DOMAIN` checks at
  a pinned target.
- *(formats)* Both built-in packs declare the tier-1 tokens `beam.default`, `trapdoor.default` and
  `note_block.default`. A Bedrock build drops a note block's written `instrument` with
  `W_INTENT_DEGRADED`, since Bedrock works the instrument out from the block below.
- *(lsp)* Completion offers `beam`, `trapdoor` and `note_block` with the other member keywords.
- *(vscode)* The grammar highlights the three keywords.

- *(core,formats)* A canonical token is read through the target's registry pack: a meaning token
  picks the block a split made (`@cauldron[fluid=water]` as `water_cauldron`), and a token the
  pinned target does not declare is written as the target spells it before it is refused, a block
  renamed across the edition under the target's spelling (`@chain` as Java 26.3's `iron_chain`)
  and, on Bedrock, a Java block the state map writes as a block of its own as that block
  (`@oak_sign` as `standing_sign`, `@stone_bricks` at 1.21.0 as `stonebrick`). A check without a
  target and the language server weigh such a token as the block it is written as. Raw blocks and
  catalog tokens are written as before.
- *(formats)* Both built-in packs carry a hand-written `meanings` component, each canonical token
  whose block split into several with the meaning token that picks one; `PackView::respelling`
  says which id a pinned version writes a token under when it is not the token's own.
- *(cli,core)* `cairn info` names, per requested edition, each canonical token a version the floors
  admit writes under another id, as a `respelled` row and a `respelled` field of `--format json`,
  with a `note:` per id written that names the versions and the table that maps it.

- *(core)* `chest` is a member keyword. A chest stands one chest block against a wall, in the cell
  a `pressure_plate` with the same `at=`, `offset=` and `y=` would take, refused or deferred
  wherever the plate would be. It faces away from the wall, and `facing=in|out|left|right` turns
  it, `left` being toward `offset=0`. Once every member is painted, a row of chests of one block
  and facing pairs two by two from the chests' own left, an odd last chest staying `single`, and
  `size=single` keeps a chest out of every pair. `facing` and `size` are recorded in the chest's
  `intent_state`. An unknown identifier for either is `E_INVALID_MEMBER`, and a value that is no
  identifier is `W_IGNORED_ARGUMENT`.
- *(core)* A chest's `mat_slot=` names its block, and a chest without one is built from the pack's
  `@chest.default`. A block the pack does not read as a chest, such as an ender chest, is
  `E_INCOMPATIBLE_MATERIAL` with `required: "chest"`, and the chest is built from the default
  beside the error. Where the pack cannot say, a block whose id is `chest` or ends in `_chest` is
  taken as a chest.
- *(formats)* Both built-in packs declare the tier-1 token `chest.default`, and their `connections`
  tables give chests the kind `chest`.

- *(redstone)* `build_circuits` takes each scope's `logic` through synthesis, the update-order
  check, placement, routing, delay insertion, legalization and the latency check for one edition,
  and lays every circuit in the layers its `circuit` line reserves under the struct:
  - each sensor enters the circuit by a pad under it and each actuator is driven by a riser, two
    torches carrying the signal up under it, so a component stands in the floor row `y = 0` or at
    `y = 1` over a floor block that passes power;
  - each cell's tile is laid at the free spot nearest the tiles its nets join, each net's dust runs
    up and down staircases apart from every other net's, and a buffer repeater goes in wherever an
    input would read its signal too weak;
  - a `delay` or `pulse` runs its operand through repeaters of one tick each, so it passes every
    change held for a stage as it came;
  - every part is written in the state the circuit rests in with its sensors off, its block the
    target's for `@redstone_dust.default`, `@redstone_torch.wall`, `@repeater.default`,
    `@comparator.default` or the new `@circuit.block`.
- *(cli)* `cairn lower --edition E` lowers the members E's guards hold and lays each struct's
  circuit, as `cairn compile --edition E` builds it.
- *(formats)* Both writers write a block's block entity, into its `blocks` entry's `nbt` in a `.nbt`
  and into `block_position_data` in a `.mcstructure`, such as a Java circuit comparator's output
  strength, as `OutputSignal`. Bedrock writes a lit or powered redstone state
  with the block that holds it, such as `unlit_redstone_torch` and `powered_repeater`, through
  `TargetRegistry::spelling`.
- *(formats)* Both built-in packs carry a `conductors` component, per version: which states of
  which blocks conduct redstone power, so that a plate's power or a riser torch's reaches the
  other side of the floor block between them. Java's is extracted by asking the game of each block
  state; Bedrock's is written from what its game is known to do, and a row with
  `"unsettled": true` names the blocks, such as mud, a spawner and a command block, whose Bedrock
  conduction no source settles. `PackView::conducts`, behind the new `TargetRegistry::conducts`,
  answers from it at a pinned version or, unpinned, with what every version that declares the
  block agrees on, and reads a Bedrock id as the canonical state of each block it is written from,
  so `oak_double_slab` conducts as `oak_slab[type=double]`. It answers `None` where the table
  cannot say: without the table, for an unsettled block, for a Bedrock block no canonical block is
  written as, and for a state the version does not give the block. The loader refuses a component
  that misses a targetable version, an empty row, a lookup that reads or maps nothing, maps no
  state to `true`, gives a key the wrong number of values or leaves out a state its block takes,
  an unsettled row with a lookup or defaults, and a block or state value the version's block table
  or state map does not give.

- *(core)* `column` is a member keyword, standing `height=` blocks of its material upright from the
  cell its `at=x,y,z` names. `repeat=N step=dx,dy,dz` stands a series of `N` columns, each `step=`
  past the one before. It is laid in `massing`, its blocks take the state its material writes, and
  a column without a `mat_slot=` is built from `@column.default`. A missing `height=` or one that
  is no positive whole number, a `repeat=` that is no positive whole number, a `repeat=` above 1
  with no `step=` or with `step=0,0,0`, and a `step=` that is no triple are `E_INVALID_MEMBER`, and
  a column, any copy included, is refused or deferred where a `fill`'s box over the same cells would
  be.
- *(core)* `arch` is a member keyword, cutting the box between its `from=` and `to=` corners to air
  in `openings` and springing it from an upside-down stair at each end of its top row, facing out
  of the opening. It spans the longer of its box's `x` and `z` sides, or the `axis=x|z` its line
  writes, which a box as long on `x` as on `z` must write. `repeat=` and `step=` cut a series as
  they stand a series of columns. A block that is no stair is `E_INCOMPATIBLE_MATERIAL`, and an
  arch without a `mat_slot=` is built from `@arch.default`. A series whose copies share a cell, a
  span shorter than 2 and an unknown `axis=` are `E_INVALID_MEMBER`, and an `axis=` that is no
  identifier is `W_IGNORED_ARGUMENT`.
- *(core)* A window's `shape=` is read, and leaves Subject to change for the `.crn` syntax row's
  tier, Evolving. `shape=arch` leaves the two cells at the ends of the top row to the wall in every
  rectangle a `repeat=` series or a `sym=true` mirror cuts, and a theme's `frame=` is laid round the
  rectangle, so the two cells stay the wall's. `shape=rect`, the default, cuts the whole rectangle.
- *(formats)* Both built-in packs declare the tier-1 tokens `column.default` and `arch.default`.
- *(lsp)* Completion offers `column` and `arch` with the other member keywords.
- *(vscode)* The grammar highlights the two keywords.

- *(core)* Once every member of a body is painted, each glass pane, run of bars, fence, wall and
  fence gate takes its connection states from the blocks beside it, as the game sets them when the
  block is placed: a pane's and a fence's four sides, a wall's `none` / `low` / `tall` sides and
  its `up` post, and a fence gate's `in_wall`. A state the block's material or line writes is
  kept, and the derived states are recorded in the member's `resolved_state`.
  `TargetRegistry::joins` says what a block is to these rules; a target that cannot say leaves the
  block as painted.
- *(formats)* Both built-in packs carry a `connections` component, per version: which blocks are
  panes, walls, fences, wooden or not, and fence gates, which a face never joins, which raise a
  wall's post, which faces of each state are whole, and which parts of a wall below each state's
  bottom covers. It is extracted from the block tags of the Java release each version follows and
  the block models of that release's client jar. `PackView::joins` answers from it, at a pinned
  version or, unpinned, with what every version agrees on, and reads a Bedrock id as the canonical
  blocks its state map names that take its states. The loader refuses an empty component or row, a
  lookup that reads or maps nothing, a default no rule reads or a fence gate's unreadable one, and
  on Java a block or state value the version's block table does not give.

- *(formats)* The first constraint catalog ships beside the registry packs as
  `registry-data/constraints.json`: one hand-written file for both editions, in canonical ids. It
  lists the blocks that hang on a face (`attachment`), stand on or hang from one (`support`) and
  fall (`gravity`), the faces besides whole ones and posts that hold a centre (`center_support`),
  the boxes of entities (`entity_aabb`), and the Java versions at which a block's meaning changes
  (`semantic_sensitivity`: wall connections at 1.16, the cauldron split at 1.17, the item format
  at 1.20.5). It is checked against both packs as it loads, and a key it does not know, a key it
  requires and lacks, or two rows that give one state different defaults are refused.
  `builtin_constraints`, `load_builtin_constraints` and `parse_constraints` load it,
  `PackView::with_constraints` hands it to a view, and `builtin_view` is the built-in pack's view
  of an edition at a version, or at none, with it attached.
- *(core)* A build pinned to a target warns on a block the game would drop or let fall, and on
  water that would run out of it. `W_NO_ATTACHMENT_FACE` is a lever, button, wall torch, ladder or
  tripwire hook whose host face is not sturdy; `W_UNSUPPORTED_BLOCK` a torch, lantern, hanging
  sign, pressure plate, redstone dust, repeater, comparator or door without the face it needs, or
  sand, gravel, concrete powder or an anvil over air or a fluid; `W_WATER_SPILL` water, or a block
  with `waterlogged=true`, that flows into air inside the structure. Cave and void air read as air,
  and Bedrock's flowing water and lava as water and lava. A body is not judged when an error
  refuses one of its members. `TargetRegistry` gains `constraint`, `holds` and `keeps_water`,
  which a registry with no catalog or no pinned version leaves at `None`, so it runs no check, and
  `contents`, the `Contents` a block reads as: air, water, lava or another block.
- *(lsp)* A document whose edition and version are both pinned raises the constraint catalog's
  checks, as the compile does.
- *(cli)* `cairn info`'s `semantic-sensitive` row names, per edition, each member that builds a
  block the catalog lists, with the reason and the boundary version, by its `id=` or, where it
  carries none, by its address (`raw_block[0]`). A lockfile records the catalog's hash as
  `constraint_catalog_hash` and the target's sensitive members as `member_version_sensitivity`.

- *(core)* A coordinate triple, `x,y,z` as in `at=4,3,2`, parses as a `key=` value and names one
  cell of its scope, counted from the low corner of the `size=` footprint. A key that reads another
  kind of value treats a triple as it treats any value of the wrong kind:
  - a label or size key, such as `mat_slot=` or `size=`, is a type mismatch;
  - a member key, such as `side=` or `height=`, refuses its member as `E_INVALID_MEMBER`;
  - a key that falls back to its default, such as `sym=` or `overhang=`, warns with
    `W_IGNORED_ARGUMENT` and the build goes on.

  A `-` before a component, or a size where the last component should end (`1,2,3x4`), is
  `E_PARSE` with a message that says why.
- *(tree-sitter)* A coordinate triple reads as a `coordinate` node, highlighted as
  `@number.special`.
- *(vscode)* Coordinate triples are highlighted as numbers.

- *(core)* A decimal, `scale=1.5`, parses where an integer is a value: after a key's `=`, in a
  value list and as a bare value. It is kept as written, as the new `ValueKind::Decimal`, and has
  no sign, exponent or suffix: `1.5e3`, `1.5.2`, `1.` and `.5` are `E_PARSE` at the literal, the
  last two told to write `1.0` and `0.5`, and so is a decimal past a double's range. A number
  compares by its value wherever two values are compared, so a theme selector's `[height=4.0]`
  matches `height=4`, and an address spells `02.50` as `2.5`. No key reads a decimal yet, so one is
  a value of the wrong kind wherever it lands:
  - a label or size key, such as `mat_slot=` or `size=`, is a type mismatch;
  - a member key, such as `height=` or `offset=`, refuses its member as `E_INVALID_MEMBER`;
  - a key that falls back to its default, such as `sym=` or `overhang=`, warns with
    `W_IGNORED_ARGUMENT`;
  - a coordinate component, a size extent, a stage count, an assertion's bound and a state
    literal's value are `E_PARSE` at the literal.
- *(core)* A `{` after any key's `=` opens an NBT compound, `nbt={...}`, which parses as the new
  `ValueKind::Nbt`, kept as written. It holds the part of Java's SNBT that every targeted version
  reads alike, on the line it opens on, and the lexer refuses the rest as `E_PARSE` where it
  starts, with what would be valid and how to write it: an unquoted string, a trailing or doubled
  comma, a key named twice, a list of mixed types, an array element of another type, a space
  inside an array's `[B;`, a number past its type's range, a whole number with a leading zero, a
  `.` with no digit on one side, an exponent, an escape other than `\` and the string's own quote,
  and nesting past 64 (`MAX_NBT_DEPTH`). No keyword reads `nbt=` yet, so on a header or a member it is
  `E_UNKNOWN_ARGUMENT` where it was `E_PARSE`.
- *(core)* `lex::scan_line` reads one line as the lexer does: where its comment opens, and whether
  it ends inside a string or an NBT compound.
- *(tree-sitter)* The grammar reads a decimal as a `decimal` node, highlighted as `@number.float`,
  and a compound as an `nbt_compound` of `nbt_entry` nodes, whose values are `nbt_compound`,
  `nbt_list`, `nbt_array`, `nbt_number`, `nbt_string` and `boolean` nodes.
- *(lsp)* Completion reads a line's NBT compound as the lexer does, so the line completes past it,
  and nothing is offered inside it.
- *(vscode)* Decimals are highlighted as numbers, and inside an `nbt={...}` compound its keys,
  strings, numbers, booleans and array types.

- *(cli)* `cairn diff-blocks STRUCTURE FILE` builds a lift at the target the structure file is
  stamped with and compares the two cell by cell, closing the loop `cairn import` opens. It prints
  the block IoU, the `state_accuracy` and the share of the build raw members still build, each
  against its threshold (≥ 0.985, ≥ 0.995, ≤ 5%); the regions of cells that are missing, extra,
  replaced or in another state, with their block and the member that likely caused each, the first
  ten of them; and up to three `edit` lines, each found by building the source with it appended,
  that bring the build nearer the file. Only blocks are compared, and a note says so when the file
  holds block entity data or entities. Short of convergence it exits 1 with `E_DECOMPILE_DIFF` on
  stderr; `--format json` prints the whole report, every region included, as one document whose
  `code` carries it instead. A source that does not build at the stamp, or builds what the target's
  backend cannot write, is refused before anything is compared.
- *(core)* `voxel_diff` compares a structure's grids with a build: `compare` counts the cells each
  side holds a block at, the matched ones and the residual ones, `Counts` turns them into
  `block_iou`, `state_accuracy` and `residual_ratio`, and `diff` clusters what differs into regions
  with a likely cause and searches for the `edit` lines that close them. A site is compared as one
  body laid from its arrays, however far apart its placements stand, and a source of one body is
  compared with a `.litematic`'s regions laid at their corners, so the file a site compiles to
  compares with that site. A Bedrock property either side leaves out reads as its state map's
  default, and `waterlogged` as `false`.

- *(core)* A `door` sets a door block into the opening it cuts, two rows tall, rather than leaving
  the opening as air. The block faces into the struct, is closed, and is hinged from the wall
  beside it once every opening is cut: on the right with a door on its left and none on its
  right, or with more wall on its right than its left, and on the left otherwise, left and right
  as seen from outside. `hinge=left|right` and `open=true|false` on the door's line replace what
  is derived and are recorded in its `intent_state`, and an unknown `hinge=` is
  `E_INVALID_MEMBER`.
- *(core)* A door's `mat_slot=` names its door block, and a door without one is built from the
  pack's `@door.default`, `oak_door` on Java and `wooden_door` on Bedrock. A block outside the
  door family is `E_INCOMPATIBLE_MATERIAL` with `required: "door"`, and the door is built from the
  default beside the error.
- *(core)* Two doors in one opening are a `W_PHASE_CONFLICT` when the blocks they would build
  differ, a derived hinge judged as built, and a `W_PHASE_CONFLICT` on an opening that takes one
  of a door's two cells says the door is left half built. A door's line and its material are
  judged together, so a refused material is reported beside a refused or deferred line, and a
  door whose material is a refused state literal is not built.
- *(formats)* Both built-in packs declare the tier-1 token `door.default`.

- *(core)* A `door` can name its column by number, `offset=N`, counted from 0 at its wall's left
  end as seen from outside, as a window's `offset=` is. It takes a column between the wall's
  corners, from 1 to the wall's length less 2. A corner column, which `at=left` and `at=right`
  name, or one of the wall's length or more, is `E_INVALID_MEMBER`, with a note naming the columns
  `offset=` takes. A door names its column once, so `at=` beside `offset=` is refused. `at=` takes
  an anchor and nothing else, and `at=3` is told to write `offset=3`, or `at=left` or `at=right`
  when the number names a corner. A walkway port on such a door reads the column the door stands
  in.
  Every refusal of a door's column now gives its fix in a note rather than in the message, and a
  door with neither key is told it has no `at=` or `offset=`.

- *(core)* A top-level `edit TARGET set key=value …` line changes the members of `struct` and
  `def` bodies before lowering, without rewriting their lines. The target is a selector in the
  grammar of a theme's selector rows, `window[class=vent][level=floor2]`, or an address,
  `window@front[0]`. Each edit selects among the members as their lines write them, the edits
  apply in source order, and each key lands where the member's line would have put it, never in
  `resolved_state`. An edit reaches no `site` row and no actuator patch. Every later pass reads
  the edited members, and a finding on the line of a member an edit changed notes each edit that
  changed it.
- *(core)* `E_EDIT_UNMATCHED` refuses an edit that selects no member, naming the addresses its
  keyword's members carry when the target is an address. `E_EDIT_UNKNOWN_KEY` refuses a key the
  edited keyword does not take, and `id=`, without dropping the edit's other keys.
- *(core)* `W_EDIT_RIPPLE` reports a member no edit selects, nor stands under one an edit
  selects, whose `resolved_state` the edits change, such as the chest an edit parts from its pair
  or the roof that taller walls lift, with the first cell that changed and the edits behind it.
  Commands that lower with a registry pack, `cairn synth` among them, see connection changes too;
  `cairn check` without `--target` and the language server see the changes in where blocks stand.
- *(core)* A theme selector row may chain its brackets, `window[class=small][side=front]`, and
  select by `level=NAME`, the `level` a member stands under.
- *(cli)* `cairn parse --format json` lists each `edit` line with its target and the keys it sets.
- *(lsp)* Completion offers `edit` at the start of a top-level line, the member keywords after it,
  `set` after its target, and the slots of the edited keyword after `mat_slot=`.
- *(tree-sitter)* The grammar parses `edit` lines, with `member_address` and `address_step`
  nodes, and highlights `edit` and `set` as keywords; the VS Code grammar highlights them too.

- *(core)* `@edition java` and `@edition bedrock` guards, on a line of their own in a `struct`,
  `def` or `site` body or under a member there, with the lines they guard indented under them. A
  guard holds the escape hatch, `raw_block` and `raw_fill`: any other member, a `logic` line or an
  `assert` line under one is the new `E_SEMANTIC_IN_EDITION_GUARD`, since the semantic layer is
  edition-neutral, and no build or other check reads the refused line. A guard opens no scope, so its lines are checked where it stands. A build that
  pins an edition keeps its own guards' lines and drops the other's, and checks the ids it keeps
  against the pinned version. Lines under guards for different editions may share an `id=`. A
  `cairn check` that pins no edition checks each edition's branch, and reports a finding on a
  guarded line as that edition's; its resolution pins no theme variant on either branch, so the
  rest of the file is judged as it is with no guard.
- *(cli)* `cairn lower`, which pins no edition, leaves out every member under a guard, and a note on
  stderr says how many it left out. It still reports each edition's findings on those lines, and
  exits 1 on an error there. `cairn info` counts each edition's branch in that edition's
  rows.
- *(lsp)* Completion offers `edition` after a line-opening `@` in a `struct`, `def` or `site`
  body outside a guard, the two editions after `@edition` there, and the raw keywords on a line
  under a guard in a `struct` or `def` body.
- *(tree-sitter)* The grammar reads a guard as an `edition_guard` node, with an `edition_name`
  highlighted as a built-in constant.
- *(vscode)* `@edition` is highlighted as a directive, and the edition after it as a constant.

- *(eval)* The evaluation harness the specification's Evaluation Framework calls for, run as
  `cargo eval run`. It asks a model each of 50 prompts with only the English spec pages as its
  system prompt, checks each reply with this checkout's `cairn check` and `cairn compile`, returns
  what they print for up to 3 corrections, and writes a JSON run record holding the zero-shot
  compile rate, fix convergence rate, token efficiency and edit stability. Generation prompts cover
  walls, openings, roofs, levels, members, themes, `def` and `repeat`, redstone, columns and arches,
  and interiors, and edit prompts restart from the program their base converged on. A run names its
  model, edition and target, asks the Anthropic Messages API with `ANTHROPIC_API_KEY`, or answers
  from recorded replies with `--replay`. `cargo eval compare` sets a baseline record beside a
  proposal record, as the Operating rule asks a proposal to cite them.
- *(cli)* `cairn lower --edition <edition> --target <version>` lowers against that version's id
  table, as `cairn check` does with the same pair, and prints the IR `cairn compile` writes at that
  target. An unshipped version is refused after the source's findings are reported, as `cairn
  check` refuses it, and `--target` without `--edition` is a usage error.

- *(formats)* The built-in registry packs are extracted from the game: Java's block tables from
  each version's server jar `--reports`, Bedrock's from the release's block palette as GeyserMC
  ships it, every state the game accepts. Each block now carries its state properties and the
  values each takes, as a `BlockStates` of the new `StateValue` (Java's as strings, Bedrock's
  typed as booleans, integers and strings). `BlocksIndex` answers `states_of`, `since` and
  `until`, the first and last carried version that declares an ID; a version between the two may
  lack it. `pack.json` records the file each table came from with its hash, and
  `.github/scripts/extract_registry.py` regenerates the tables or, with `--check`, fails when a
  committed one differs from the game and prints the start of the difference.
- *(formats)* Java 26.3 and Bedrock 1.26.60 are targets, and `--target latest` resolves to them. A
  26.3 `.nbt` names each palette entry's block and properties `id` and `properties`, the keys that
  version reads, and every example loads in the 26.3 server unchanged. `chain`, which both releases
  spell `iron_chain`, is answered with the new name.
- *(formats)* `RegistryError` and `BlocksError` gain a variant for each new refusal of a pack.

- *(core)* `fill` is a member keyword. Its `from=` and `to=` are two opposite corners of a box,
  coordinate triples measured from the footprint's low corner and written in either order. With a
  `mat_slot=`, the fill paints every cell of the box with that material in `massing`, where
  overlapping another massing member is `W_PHASE_CONFLICT`. With `fluid=water`, and `kind=source`
  or no `kind=`, it pours water in `fluids`, a phase after `fixtures`: a cell holding no block takes
  `minecraft:water[level=0]`, a block the target says can hold water takes `waterlogged=true` and
  stays its own member's, and any other block is left as it was painted. A corner outside the
  struct, another fluid or kind, or both `mat_slot=` and `fluid=` is `E_INVALID_MEMBER`, and a box
  reaching rows the struct as written reaches but does not build is `W_DEFERRED_MEMBER`.
- *(core)* `waterlogged=auto|true|false` on a `stair` or a `chest`. `true` and `false` are written
  into the block's state and kept wherever water overlaps it, `auto` leaves it to a water fill as
  no `waterlogged=` does, and any other word is `E_INVALID_MEMBER`. A chest records it in its
  `intent_state`, as a stair already did.
- *(core)* `TargetRegistry::holds_water` says whether a block takes `waterlogged=true` at the target.
  It defaults to `None`, under which a water fill waterlogs no block.
- *(core)* `Member::pours_fluid` says whether a member is a `fill` that writes `fluid=`, and so pours
  water in `fluids` instead of painting a material.
- *(formats)* The built-in packs answer `holds_water` from each block's `waterlogged` state, a view
  with no version pinned reading a block as every version that declares it agrees. A slab written
  `type=double` holds none, and neither does a block whose states the pack does not carry. A
  Bedrock build holds a waterlogged block's water in the structure's second layer.
- `examples/aquarium.crn` paints a sand bed and pours water around a pane divider and the chests of
  a tank.

- *(core)* A `place` line in a `struct` or `def` body builds a `def` inside it as a member of the
  body. `at=inside.<side> offset= y=` stands it against the inside of a wall, its back to the wall,
  and `at=X,Y,Z facing=<compass>` stands it at a cell, `south` by default. Its cells turn with it by
  quarter turns, and so do the `facing`, `axis`, `rotation`, side and rail `shape` states of its
  blocks. It paints in `fixtures`, its slots resolved against the body's theme. Only a sized `def`
  of slotted `fill` lines can be built so; any other, a cell outside the wall ring or the
  footprint, and a missing `use=` or `at=` are `E_INVALID_MEMBER`, and a def above walls that
  build nothing is `W_DEFERRED_MEMBER`. `theme=`, `east_of=`, `north_of=` and `gap=` on a body's
  `place` are `W_IGNORED_ARGUMENT`.
- *(core)* The compiler ships a furniture library: `table`, `chair`, `fireplace`, `bookcase`,
  `crafting_table`, `furnace`, `barrel`, `lectern`, `wall_torch` and `lantern`, with a theme of
  its own that builds any slot the body's theme leaves unbound. A body's `use=` names one when the
  file declares no `def` of that name. The library's blocks are Evolving.
- *(core)* A body's `place` that names no def of the file or the library is
  `E_UNRESOLVED_PLACE_REF` with the nearest name and the library's names. A def it names draws no
  `W_UNUSED_DEF`, and a body with no theme that places one of the file's defs draws
  `W_NO_THEME_BOUND`.
- *(lsp)* Completion offers `place` among a `struct` or `def` body's member keywords.
- *(xtask)* `cargo xtask lint furniture-library` holds each language's spec to printing the
  library the compiler ships.

- *(core)* A key every member takes, `id=`, `class=` or `mat_slot=`, written on a `struct` or `def`
  header is told in a note that it goes on a line in the body.

- *(core)* A bare value on a `struct`, `def`, `site` or `theme` header, a `theme` rule or an
  `assert` line is `E_UNEXPECTED_POSITIONAL` where it stands, with a note on how to fix that line,
  and the parse goes on to report the rest of the file. So is a `logic` line written without its
  `=`, on the whole line, and it binds nothing. Each was `E_PARSE`, which stopped at the first:
  `struct s size 3x3` is now told to write `size=3x3`. `cairn parse` runs no check, so it now exits
  0 on such a file and prints the bare values as the line's `positional`, and a `logic` line
  without its `=` as a `Statement::UnboundLogic`, which leaves every `Statement::Logic` a binding.
  A `key=value` on a line that takes none, a `site` or `theme` header, a `slot` row or an `assert`
  line, is still `E_PARSE`, and the message now says that line takes no `key=value` argument, what
  it holds instead, and to delete the argument. A block id among a header's bare values is refused
  at its `:`, naming the block id. A header's `size=9x` is now read as a member line reads it,
  `size=9` and a bare `x`, so it is `E_TYPE_MISMATCH_SIZE` and `E_UNEXPECTED_POSITIONAL` rather
  than `E_PARSE`.
- *(tree-sitter)* The grammar reads the bare values on a `struct` or `def` header, a `theme` rule
  and an `assert` line, and a `logic` line without its `=`, as core does, labelling those after a
  `slot` row or an `assert` form `positional`. A bare value on a `site` or `theme` header is still
  a syntax error there.

- *(cli)* `cairn import FILE` reads a `.nbt`, `.litematic`, `.schem` or `.mcstructure` file and
  writes `<stem>.raw.crn` beside it, or the path `--out` names: a `.crn` of raw members that
  compiles back to the blocks the file holds, so a structure saved by another tool becomes a source
  to lift. The source is stamped with the shipped target the file was saved at, or the nearest after
  it, in its header, `@requires` and `@intended_targets`, and the note printed last names the
  `cairn compile` that builds it. Every run warns with `W_SEMANTIC_LOSS` that it recovers blocks and
  their regularity rather than intent, then once for each kind of thing no raw member carries: block
  entity data, entities, structure voids, a `.nbt`'s extra palettes, and on Bedrock what the second
  layer holds and what `block_position_data` holds besides block entity data. A file saved past
  every shipped target, one the target cannot build back cell for cell, one whose blocks take more
  palette entries than a block array holds, and one holding a block no `mat=` can spell are refused
  with exit 1 and nothing written; an extension no format has, a missing file and an `--out` naming
  the file itself are exit 2.
- *(core)* `raw_repeat count=N step=dx,dy,dz` writes the `raw_block` and `raw_fill` lines indented
  under it again at each step, under a `level` or an `@edition` guard too. Each member is judged by
  its last copy, overlapping copies of one member raise no `W_PHASE_CONFLICT`, any other line under
  it is `E_UNSUPPORTED_NESTING`, and a missing or unreadable `count=` or `step=`, `step=0,0,0` over
  more than one copy, or a repeat with no raw member under it is `E_INVALID_MEMBER`.
- *(core)* `origin=imported` on a `raw_block` or `raw_fill` marks a line an import wrote: it sizes
  the struct's height, and its block takes the connection states its `mat=` leaves out from the
  blocks beside it. Any other value is `E_INVALID_MEMBER`.
- *(core)* `transliterate` writes block grids as a `.crn` of raw members: boxes grown along `x`,
  then `z`, then `y`, runs of equal boxes folded into `raw_repeat`, connection states left to the
  rules, and a body wider or deeper than 48 blocks split into a `site` of 48 by 48 chunks. It checks
  what it writes by lowering it back and comparing every cell.
- *(formats)* `read_structure` reads a Java `.nbt` and `read_mcstructure` a Bedrock `.mcstructure`,
  streaming as the `.litematic` and `.schem` readers do and refusing what they refuse: a list or
  array longer than the file could need before it is read, input past the root, and on a `.nbt` a
  gzip trailer that does not match and a field of the root stored twice. A `.nbt` is read from the
  first of its `palettes` when it has them, as the game reads it. A `BedrockVolume`, like a
  `BlockVolume`, is built only through `new`, which holds each voxel to its palette and each block
  entity to its box. `import::decode_structure` turns any of the four into block grids stamped with
  a target, each loss tagged with a `LossKind`, and `import::import_raw` writes them as the source
  `cairn import` writes.
- *(lsp)* Completion on a line under a `raw_repeat` offers only `raw_block` and `raw_fill`.

- *(cli,core)* `cairn info` reports, per requested edition, the interval of versions from the latest
  that first declares a block the build paints to the earliest that last declares one, as an
  `inferred range` row beside `registry compatibility` and an `inferred_range` field of `--format
  json`. It is read off pinned lowerings at the oldest and the newest version the pack carries, an
  open edge prints `0.0` or `latest`, a range no version can lie in prints `none`, and a `note:`
  names each block that sets an edge. `resolve::InferredRange`, `PaintedId`, `RequiresConflict` and
  `LastDeclaredId` carry the row.
- *(cli)* The reserved `E_REQUIRES_CONFLICT` is raised: an `@requires` floor above an edition's
  inferred range that a version the pack carries meets, so that every version it admits lacks a
  block the build paints. It names the block last declared earliest and offers that version as the
  floor. `cairn compile` refuses it whatever the `--target`, and `cairn info` prints it without
  changing the exit code. A floor above every version the pack carries is left to `E_VERSION_CAP`.

- *(cli,core)* `cairn info` reports the target the source's lockfile records, as a
  `verified target` row and a `verified_target` field of `--format json`: the `(edition, version,
  data_version)` the lock records, whether the source still hashes to its `source_hash`, and the
  `cairn_version` that wrote it. `--lock` reads another lockfile than `<source>.lock`, and the notes
  then name `cairn compile --lock <path>`. A missing lock prints `(no lock)`, one of a newer schema
  `(lock schema N, newer than this Cairn reads)` and any other it cannot read `(unreadable lock)`,
  with a JSON `kind` of `io` or `invalid`, each with a `note:` naming the path and the cause, and
  none of them changes the exit code. A lock refused only for an identifier an earlier Cairn
  allowed still reports its target and the `verified` it records. `lock::LockReading::of` and
  `LockReading::from_body` read a lock as the row reports it, and `lock::LockfileRead` classifies a
  lockfile's text the way `cairn compile` and `cairn info` both do.

- *(core)* An eave `stair` takes `shape=inner_left` and `shape=inner_right` beside `straight`,
  `outer_left` and `outer_right`, so it can name any of a stair's five shapes. Java writes the
  shape as named; a Bedrock version with no stair `shape` state drops it with `W_INTENT_DEGRADED`,
  as it drops an outer corner, and 1.26.60 writes it as `minecraft:corner`.

- *(cli)* `cairn install <file.nbt>... --world <world>` copies Java structure files
  `cairn compile` wrote into a world folder, where `/place template` and a structure block load
  them: `generated/<namespace>/structure/<name>.nbt`, or `structures/` in a world saved before
  26.1 Snapshot 6. It enforces cross-version application: a file stamped with a `DataVersion`
  newer than the one the world's `level.dat` records is `E_CROSS_VERSION_DOWNGRADE`, and one older
  is `E_CROSS_VERSION_UPGRADE` unless `--allow-cross-version` is given, which installs it byte for
  byte, keeping its stamp so the game's DataFixerUpper upgrades it, with
  `W_CROSS_VERSION_UPGRADE`. Either refusal names the `--target` to recompile at where one fits.
  `--namespace` (default `minecraft`) and `--name` set the structure id, which must be one the
  game loads and not end in `.nbt` (`E_INVALID_STRUCTURE_ID`); a file already there is
  `E_STRUCTURE_EXISTS` unless `--replace` is given, and so is a folder there or a file at its
  `.tmp` or `.bak` path, with or without it; a path the world cannot take is `E_WORLD_UNWRITABLE`;
  and `--dry-run` prints where each file would go and writes nothing. Every file is checked before
  any is written, a run reports each refusal it finds, and one that refuses a file installs none.
  A missing, unreadable or corrupted `level.dat` is `E_WORLD_UNREADABLE`, a file that is no Java
  structure `E_STRUCTURE_UNREADABLE`, and a Bedrock world or `.mcstructure`
  `E_INSTALL_EDITION_UNSUPPORTED`: a Bedrock world loads no structure from files in its folder.
  The subcommand and its codes are Evolving for their first three monthly minors.
- *(formats)* The `world` module reads what installing needs from a Java world:
  `read_level_dat` gives a world's `DataVersion` and release name, `read_structure_data_version`
  the stamp of a structure file without building its blocks, both checking the gzip checksum,
  `Namespace` and `StructureId` check an id against the game's path rules and name the file it
  loads from at the world's version, and `WorldVersion::cross_version` and `recompile_target` say
  how a structure stands to a world and which target to rebuild it at.

- *(core)* `lever`, `button`, `daylight` and `observer` are sensors and `lamp`, `piston` and
  `dispenser` actuators. Each sets one block by a wall, anchored with the `at=`, `offset=` and `y=`
  of a `pressure_plate` and placed, refused or deferred wherever the plate would be. A lever or
  button hangs on its wall cell facing away from it. An observer, piston or dispenser faces away
  from its wall unless `facing=up|down|in|out|left|right` turns it, and `facing` is recorded in its
  `intent_state`; another word is `E_INVALID_MEMBER`, and a compass direction gets a note naming
  the word that faces that way from its wall, as it now does for a `chest`. `sticky=true` builds a
  sticky piston. Every one is built unpowered.
- *(core)* A `button` reads `mat_slot=`, which must bind a `*_button` block, else
  `E_INCOMPATIBLE_MATERIAL` with `required: "button"`, and is built from `@button.default` without
  one. The other six take no material, so `mat_slot=` on them is `W_IGNORED_ARGUMENT`.
- *(core)* `lamp[id=…] lit_by=`, `piston[id=…] powered_by=` and `dispenser[id=…] fired_by=` are
  actuator patches, as `door[id=…] opened_by=` is. A component that is not placed says in a note
  that its binding still reaches the netlist, wherever synthesis reads one: a sensor's `->` tail,
  the component's own actuator key, or the key of a patch that binds it, naming a `sig.` signal.
- *(redstone)* Each new sensor's `->` tail feeds an input pad and each actuator key reads an output
  pad, and `E_LOGIC_UNRESOLVED_PATCH` and `E_LOGIC_DUPLICATE_BINDING` hold for every actuator.
- *(formats)* Both built-in packs declare the tier-1 tokens `lever.default`, `button.default`,
  `daylight.default`, `observer.default`, `lamp.default`, `piston.default`, `piston.sticky` and
  `dispenser.default`, and a Bedrock build writes each component's states through the state map.
- *(vscode)* The grammar highlights the seven keywords.
- `examples/control-room.crn` sets every sensor and actuator against the walls of one room and
  wires them through the logic layer.

- *(core)* A `door` or `window` directly under a `level` is a `connect` port. It sits one block
  outside its wall on that level's base row, so a building written with `level y=0` for its ground
  floor can have its front door joined by a walkway. The rows its opening needs are measured from
  the level, as the cut measures them. Two ports on one row are joined by a strip on that row,
  routed around what the placements take up there, and two ports on different rows lay nothing
  and are `W_DEFERRED_MEMBER`, since a walkway does not climb.
- *(core)* `stair` and `roof` are no longer reserved as port roles: neither opens a wall for a
  strip to enter by, so a port on one is refused for good, and the note no longer calls it
  reserved.

- *(cli)* `cairn compile --structure-format litematic` writes Java's artifacts as Litematica
  `.litematic` schematics: a struct to a file of its own, and a site to one file named after it,
  with a region per placement and walkway at its site origin, so Litematica loads a whole site as
  one placement. `nbt` stays the default. The naming rule, the collision guards and the lockfile
  are the same whichever format is written, and a site named after a struct is refused, as the one
  file both would write. Bedrock has one structure format, so the flag with `--edition bedrock`
  exits 2 before the file is read.
- *(formats)* The `.litematic` writer stamps `Version` 6 for 1.20.4 and 7 from 1.20.5, the version
  a Litematica for each release reads, writes block entities as the `.nbt` writer does, and leaves
  out the save times and preview image, so a source always compiles to the same bytes. A
  `.litematic` reader returns each region's voxels, palette and block entities, holding one
  region's NBT in memory at a time.
- *(nbt)* `NbtReader`, a pull reader for both dialects, yields a root one tag at a time, refuses
  malformed NBT with the byte offset where the fault starts, input that ends early with where it
  ends, and, through `finish`, input past the root, and fails every call after one that failed.
  `CompoundStream::long_array` writes a long array from an iterator without collecting it.

- *(core)* The built-in logic library holds `xor`, `nand` and `nor`, infix, and `mux`, called as
  `mux(sel=…, a=…, b=…)` with every operand named once in any order. `and` and `nand` group first,
  then `xor`, then `or` and `nor`, the order of the bitwise operators. A call that passes an operand
  by position, leaves one out, names one twice or names one `mux` does not take is `E_PARSE`, and
  the message names the operands `mux` takes, and for a positional or missing operand, the ones
  still to name.
- *(redstone)* Each new primitive synthesizes to its gate and its cell on both editions, built from
  torches: `nand` two inverters onto a common line, `nor` one torch on a block both operands power,
  `xor` and `mux` two torch NORs onto a common line. `nand` and `nor` take 1 tick from each port,
  `xor` and `mux` 2, and every one restores strength, so the wire into each of its ports ends there.
- *(tree-sitter)* The grammar reads the new primitives with the same ranks, and `mux` calls as
  `call_expression` nodes holding a `named_operand` per operand, its `operand_name` highlighted as
  a parameter.

- *(lsp)* An `@` token completes from every canonical id a built-in pack's blocks table declares,
  Java's and Bedrock's, so an id no materials catalog maps to, such as `@border_block`, is offered
  as well. `E_UNKNOWN_ID` still checks a pinned target against its own version's table, so an id
  offered can be unknown there. Each id's detail names the editions and versions that declare it,
  such as `java 1.21.4, 26.3; bedrock 1.21.60, 1.26.60` for `pale_oak_planks`, and each abstract
  token's detail names what it resolves to in each edition, overrides included. Only the tokens
  matching what is typed before the cursor are offered: those starting with it, then those that do
  after a `_` or `.`, then those holding its characters in order, so `@fwb` finds
  `floor.wood.broadleaf`. The server answers the catalogs' abstract tokens first and cuts the
  answer at 100, marking it incomplete so the editor asks again as the token grows; an editor that
  sorts by its own match score, as VS Code does, may show them in another order.
- *(formats)* `BlocksIndex::ids_by_version` yields each version an index describes with its ids.

- *(lsp)* `textDocument/codeAction` answers quick-fixes built from each diagnostic's `data`, never
  from its message: for an authored `E_UNKNOWN_ID`, each alias the pack declares, the first one
  preferred, then the nearest id; for `E_UNKNOWN_KEYWORD` and `E_UNKNOWN_ARGUMENT`, the keyword or
  key the note suggests; for `E_VERSION_CAP`, lowering the floor to the target and, for a client
  that declares the `cairn.setTarget` command, also pinning the lowest target the floors admit. A
  diagnostic whose range no longer holds what its payload names gets no fix.
- *(lsp)* The `cairn.edition` and `cairn.target` settings, read from
  `workspace/didChangeConfiguration`, pin what diagnostics are checked against: an edition alone as
  `cairn check --edition` checks, both as `cairn compile --target` does, the file's `@requires` and
  `requires` floors included, so `E_UNKNOWN_ID`, `E_STATE_DOMAIN`, `E_VERSION_CAP` and the other
  codes that need a target reach the editor. Every pin weighs `@intended_targets` as the CLI does. A
  setting the server cannot read is shown with `window/showMessage`, and a new pin re-reports every
  open document.
- *(core)* `E_UNKNOWN_KEYWORD` and `E_UNKNOWN_ARGUMENT` carry a `data` payload with the word as
  written and the suggestion their note offers, and `E_VERSION_CAP` one with the edition, the
  target, the floor and the targets the floors admit. `DiagnosticData` deserializes. For every
  front end, `check::weigh_target` holds a target to a module's floors, and
  `check::check_with_intended_targets` merges the `@intended_targets` findings into `check`'s.
- *(formats)* `resolve_target` resolves a `--target` in either edition's built-in table to a
  `ResolvedTarget`, and `builtin_version_tables` hands the built-in packs' version tables to core's
  passes.
- *(spec)* `spec/lint` describes the language server's pin, the three payloads and the quick-fixes
  read from them, in English and Japanese.

- *(lsp)* `cairn-lsp` runs `cairn.diffBlocks` through `workspace/executeCommand`, so a lift can be
  compared with its structure file while it is edited. Given an open document and a structure
  file's `file:` URI, it returns the JSON `cairn diff-blocks --format json` prints for the two: the
  report, or the `{"diagnostics": [...]}` document of a source refused by its findings. A run
  refused as a whole is answered with a `RequestFailed` error carrying the lines that refuse it.
  The source is the text the editor holds, saved or not.
- *(vscode)* **Cairn: Diff Blocks** asks for a structure file, then asks the server for that report
  on the active `.crn` file and opens it beside the editor. A run the server refuses as a whole,
  for either report command, shows the server's message.
- *(formats)* `diff_blocks::diff_blocks` builds a lift at its structure file's stamp, checks it
  with that stamp's backend as `cairn compile` does, and compares the two, and
  `import::decode_structure_file` reads a structure file from disk as its extension names, both
  shared by the CLI and the language server.

- *(lsp)* `textDocument/hover` is answered. A top-level item's or a member's keyword, and the key
  of a `key=`, show their entry in the keyword reference with the section that specifies them. A
  `@` token in a theme's `slot` row or a `connect`'s `path=` shows what binds it and the block it
  names on Java and on Bedrock. A member's line shows its `id=`, the `intent_state` it writes and,
  on each edition, the `resolved_state` each place it is built in holds, a `connect` row's walkway
  included, or the errors `cairn lower --edition` refuses the document for.
- *(spec)* `spec/syntax` gains "Keyword reference": every item and member keyword, and every
  `key=` each member accepts, in one line with the section that specifies it, in English and
  Japanese. `cairn docs spec/syntax` prints an entry by its name, such as `` "`door`" ``.

- *(lsp)* `cairn-lsp` runs `cairn.info` through `workspace/executeCommand`, so an editor can show
  a file's version range, edition portability and buildable targets without a terminal. For an
  open `file:` document, with an optional `editions` list, it returns the JSON
  `cairn info --format json` prints for that file: the report, or the `{"diagnostics": [...]}`
  document of a run a finding refused. A run a palette alone refused, whose document would be
  empty, is answered with a `RequestFailed` error that says why. The source is the text the editor
  holds, saved or not, and the lock is the `<source>.lock` beside it. The language server's
  commands take the tier of the `cairn` flags in `spec/compatibility`.
- *(vscode)* **Cairn: Show Info** asks the server for that report on the active `.crn` file and
  opens it beside the editor.
- *(formats)* `info::info` builds the `cairn info` report, its rows, the `note:` lines behind them
  and its JSON document, once for the CLI and the language server; its stderr side goes to an
  `InfoSink`.

- *(lsp)* `cairn-lsp` answers `textDocument/diagnostic`, so a client that pulls diagnostics, as VS
  Code does, asks for a document's findings when it needs them, and is answered `unchanged` when the
  report it holds is still the one for the document's text. A pull the client cancels before the
  server reaches it is answered `RequestCancelled` and never computed. A client whose `initialize`
  declares pulled diagnostics is no longer pushed `publishDiagnostics`; one that does not declare
  them is pushed them as before.

- *(core)* Every member of a `struct` or `def` body gets an address from where it stands and what
  its line writes, not from the order its lines are written in: `window@front[0]`,
  `level[1].window@front[0]`. A segment is the member's keyword, the wall its `side=` or dotted
  `at=` names, and its place among the members of that keyword on that wall under the same parent,
  counted along the wall (`offset=`, or the column an `at=` door anchor names), then up (`y=`), then
  by the cell a coordinate `at=` names or the box `from=` and `to=` span, and last by what the lines
  write other than `id=`, `class=` and a `[selector]`, compared as text. Adding an `id=`, a
  `class=` or a `[selector]` renumbers nothing, and an actuator patch and a `site` row take no
  address. `Member::address` holds it, and `IntentModule::addressed_members` lists every addressed
  member as an `AddressedMember`, with the item it stands in.
- *(cli)* `cairn parse --format json` writes each member line's `address`, and the ASCII dump of
  `cairn lower` lists each member that built a cell by its address, with its `id=` when it has one.

- *(core)* Lowering records each member's geometry beside its `resolved_state`: the cell its line
  places it by, the box its line declares, the box around every cell it holds once its body is
  painted, and the face of the wall or wall top it is set against. A roof declares its struct's
  footprint and holds its overhang past it, a window declares every rectangle its line places,
  mirror included, and a member a later phase took cells from keeps its declared box while its held
  box shrinks. `ResolvedMember::geometry` carries the four as a `MemberGeometry`, its boxes as
  `Bbox`, and `cairn lower --format json` prints them under each member's `geometry`.
- *(core)* A window's `anchor=` names the cell its `offset=` and `y=` place, one of `bottom_left`,
  `bottom_center`, `bottom_right`, `middle_left`, `center`, `middle_right`, `top_left`, `top_center`
  and `top_right`, seen from outside the wall, so `anchor=bottom_center offset=4 size=3x3` cuts the
  columns 3 to 5. Its mirror, its `repeat=` series and its `connect` port follow the rectangle the
  anchor places.
- *(core)* A roof reads `footprint=struct` and `bounds=expand`, the one geometry each names: the
  roof covers its struct's `size=` footprint, and its `overhang=` widens the body's block array past
  it.
- *(core)* `BlockArrayIr::attach_circuit` refuses a circuit that reserves no layer under the base
  plane with `AttachError::NoLayers`, leaving the structure as it was.

- *(core)* `E_PARITY_UNSUPPORTED`: a semantic member's `mat_slot=`, or a `connect … path=`, that
  resolves to a block only the other edition has is refused at a pinned target, with the registry
  pack's reason. A member is offered a per-edition theme or a `raw_block` under the other edition's
  `@edition` guard; a walkway's `path=` is asked for a block both editions have, or an abstract
  token each edition's catalog maps. A `raw_block` or `raw_fill` that names such a block stays
  `E_UNKNOWN_ID`, offers no nearest id, and gains the reason and a note naming the guard that would
  keep it; an id a pack's mapping reached gains the reason alone. Either payload carries the other
  edition as `declared_by`.
- *(formats)* Registry packs gain an optional `absent` component: the other edition's blocks the
  edition has no counterpart for under any id, each with its reason. The loader refuses an id the
  edition declares under that or another spelling of its alias group. Java's built-in pack lists
  Bedrock's world-building, Education Edition and chemistry blocks, its item-frame blocks and the
  Nether reactor; Bedrock's lists Java's test-framework blocks.
- *(cli)* `cairn info`'s `edition portability` row answers an entry the edition's `absent` lists
  with that reason instead of a `did you mean`, and `--format json` gives it the reason
  `no_counterpart` with the sentence as `detail`.

- *(core)* Once the coordinate solver has placed every `place` row of a site, lowering compares
  each pair of their boxes, and each walkway strip against every placement of its site but its two
  ends. Two rows whose boxes share a cell, or a strip that lays a cell inside the box of a third
  placement, as under that placement's eaves, are `E_PLACEMENT_OVERLAP`. A pair of rows is
  reported with both boxes, the box they share and, for a relative row, the `gap=` that moves it
  clear, and a strip with the placement's box and the box around the cells it lays there. Each
  structure file writes air where its body is empty, so two that overlap decide each other's
  shared cells by the order they are placed in. Between bodies the check holds only in part: the
  air a walkway's file writes beyond its strip, a strip under the eaves of a placement it joins,
  and two walkways against each other are not compared yet.

- *(redstone)* `verify_portable` reads each struct as built for an edition and refuses with
  `E_NO_PORTABLE_IMPL` the two shapes that depend on block-update order:
  - on every edition, an `observer` with a `->` tail whose front watches a `lamp`, `piston`,
    `dispenser` or `door` a binding drives, or the cell a driven piston's head moves into. It is
    reported at the observer, with a note at the binding and a fix naming the order-free
    `edge_rising(sig.x) or edge_falling(sig.x)`;
  - on Java, a driven `piston` or `dispenser` that a sensor powers through the cell above it and
    not directly, by giving off a signal into that cell or by powering whole a block beside it,
    which a block passes on when the target's `conductors` table says it conducts, or where the
    target cannot say, when it is any block but air, a sensor, a piston and a door. It is reported
    at the actuator, with a note at the sensor.

  Tier 0 parts and raw members are not checked.
- *(cli)* `cairn synth --experimental-logic-synth` runs the check at every edition-tagged stage and
  prints no IR when it refuses.

- *(core)* `raw_block` and `raw_fill` are member keywords, the escape hatch built in a `raw` phase
  after every other. `mat=` is a block id, `namespace:path` with an optional state literal touching
  it, as in `mat=minecraft:light[level=15]`. A `raw_block` puts it in the one cell its `at=` names,
  and a `raw_fill` in every cell of the box between `from=` and `to=`, measured as a `fill`'s
  corners are. The block replaces whatever another member put in its cells, air included, and is
  written as given: water poured before it does not waterlog it, and the connection rules neither
  join it to its neighbours nor pair it with a chest, though a neighbour still joins it, reading
  the connection states it writes and the block's defaults for the rest. Two raw members writing
  one cell contest it with `W_PHASE_CONFLICT`. A raw member needs no theme, and a build that pins
  a version checks its id and states as any block's, with `E_UNKNOWN_ID`, `E_STATE_DOMAIN` and
  `E_STATE_UNMAPPED`. A `mat=` that is missing or no block id, or a cell outside the footprint or
  above the struct, is `E_INVALID_MEMBER`, and a `mat_slot=` on the line is `W_IGNORED_ARGUMENT`.
  The `mat=` is judged even where the cells wait or are refused.
- *(core)* A block id is a `key=` value of its own, `ValueKind::BlockId`. A space on either side of
  its `:`, a path that is no identifier, and a block id on a theme's `slot` row are each `E_PARSE`,
  with a message naming the block id or canonical token to write instead.
- *(tree-sitter)* The grammar reads a block id as a `block_id` node and highlights it as a type.

- *(cli)* `cairn info` prints a `recommended test targets` row, the seventh of eight, before
  `verified target`. Per edition it lists the oldest and newest buildable versions, and the pair
  either side of each semantic-sensitivity boundary that falls between them (`Java: 1.20.4, 1.21,
  26.3` for a chest, whose item format changes at 1.20.5). `--format json` carries the row as
  `recommended_test_targets`, one `{edition, versions}` per edition.
- *(core)* `VersionAxes` gains `recommended_test_targets`, which `compute_axes` fills with one
  `RecommendedTestTargets` per edition.

- *(core)* Lowering records each member's `resolved_state`: every block state the member's cells
  hold once its body is painted, with those cells as runs along `x`. A cell belongs to the member
  that painted it last. Its block ids are those the lowering's target resolved, and its state names
  the canonical vocabulary's. `BlockArrayIr::members` holds the record for each struct and place
  body, keyed like `structures`, in the order of the first cell each member owns, so reordering
  lines that share no cell leaves it as it was. `cairn lower --format json` prints it under
  `members`, so the states a roof, a stair or an opening resolved to can be read, and compared
  between two builds, member by member.

- *(cli)* `cairn compile --structure-format schem` writes Java's artifacts as Sponge Schematic
  version 3 `.schem` files, which WorldEdit loads from 7.3.0: one per struct, placement and walkway,
  named as the `.nbt` files are, each with its origin in its site as its `Offset`, so pasting a
  site's files at one point rebuilds the site.
- *(formats)* The `.schem` writer streams the varint block data from the grid, writes block entities
  as the `.nbt` writer does, and leaves out the save date, so a source always compiles to the same
  bytes. A `.schem` reader takes versions 2 and 3 and returns a `SpongeSchematic` holding a
  `BlockVolume`. It holds a file to the layout its `Version` gives it, refusing by its path a field
  stored elsewhere, twice or as another type, and refuses input past the root and a list or array
  longer than a schematic could need before reading it.
- *(nbt)* `CompoundStream::byte_array` writes a byte array from an iterator without collecting it.

- *(core)* A `theme` selector row binds the block of a part of each member it selects.
  `walls[class=outer] -> trim=@spruce_log` stands a post at each of the walls' four corners, in
  every row the member paints. `window[class=small] -> frame=@spruce_wood`, and `frame=` on a
  `door` row, lays a ring one cell wide round each opening the member cuts, each rectangle of a
  `repeat=` series or `sym=true` mirror its own. A frame is laid once every opening is cut and
  every door hung, only on cells the walls still hold, clipped to the opening's wall course and off
  the wall's end columns, so it never closes another opening, turns a corner, covers a corner post
  or changes a hinge. The part is its member's: laid in its phase and owned by it, and two frames
  of different blocks on one cell are a `W_PHASE_CONFLICT` that names the two frames.
- *(core)* A binding's value resolves as a `slot` rule's value does, against the compile's target:
  a value that is no material token is `E_UNKNOWN_SLOT_TARGET`, and a block the target cannot build
  earns the finding a slot's value would (`E_UNKNOWN_ID`, `E_UNKNOWN_ABSTRACT_TOKEN`,
  `W_ABSTRACT_TOKEN_DEFERRED`, `E_PARITY_UNSUPPORTED`, `E_STATE_DOMAIN` or `E_STATE_UNMAPPED`), at
  the binding, and its member is built without the part. `MemberRole::binding_keys` and
  `BindingKey` name the keys each keyword binds.
- *(lsp)* Completion right of a theme selector row's arrow offers the keys its keyword binds, less
  any the row binds already.
- *(lsp)* Hover on a `@` token a selector row binds shows the block it names on Java and on
  Bedrock, as a `slot` row's does, or says it lays nothing when the row's keyword does not bind its
  key.

- *(core)* The built-in logic library holds the sequential macros. `latch` is called as
  `latch(set=…, reset=…)`, as `mux` is. `delay`, `pulse` and `counter` are applied to one operand
  by position and a stage count from 1 to 2^32 − 1, as in `pulse(sig.ring, 4)`, and `edge_rising`
  and `edge_falling` to one operand alone. A named operand, a missing or extra stage count, a
  count without its comma, of 0 or past 2^32 − 1 is `E_PARSE` where it is wrong, naming the form
  the macro takes.
- *(redstone)* Each macro synthesizes to one gate, carrying its stage count where it counts one,
  and to one cell of torches and repeaters on both editions. A `latch` or `counter` keeps its
  feedback inside its cell, so the Logic IR stays a DAG and a signal read back through a macro is
  still `E_LOGIC_CYCLE`. A stage of `delay` or `pulse` is two ticks: `delay(x, n)` takes `2n`
  ticks, `pulse(x, n)` `2n + 2`, `edge_rising` 4, `edge_falling` 3, a `counter` 4 and a `latch` 4
  from `set` and 5 from `reset`, counted to the last change one change at the port makes, and
  `assert latency` counts them on the path. Every one restores strength.
- *(tree-sitter)* The grammar reads `latch` as a `call_expression` and the other macros as
  `apply_expression` nodes with an `operand` field, and a `stages` field on those that count
  stages, each macro highlighted as a builtin.

- *(core)* `sign` is a member keyword. By a wall, with `at=`, `offset=` and `y=` as a `chest`
  takes them, it hangs on the wall's face as a wall sign facing away from it; at a coordinate
  triple it stands on the block below toward the front wall, or hangs on the block behind it when
  `facing=` names a compass direction. `text=` writes its front and `back=` its back, each one
  string or a list of up to four, and `glowing=true` lights both. Its `mat_slot=` names a standing
  sign, which hangs as the wall sign of the same wood, and a sign without one is built from
  `@sign.oak`.
- *(core)* `bed` is a member keyword, laying a bed's head and foot as two blocks with `part` and
  `facing`. By a wall its head takes the cell a `chest` would and lies against the wall, its foot
  behind it, and `facing=left|right` turns it along the wall; at a coordinate triple `facing=` is
  a compass direction and must be written. A foot in the walls or past the struct is
  `E_INVALID_MEMBER`. A block that is no bed is `E_INCOMPATIBLE_MATERIAL` with `required: "bed"`,
  and a bed without a `mat_slot=` is built from `@bed.default`, a red bed.
- *(core)* A sign's text and a bed's colour ride in the block array as block entities beside their
  cells, and a member that builds over one later takes it away. A member of the same phase that
  builds the same block over one with another block entity, such as a sign with other text, is
  `W_PHASE_CONFLICT`, and a fixture that takes one of a bed's two cells is told it leaves half a
  bed. `TargetRegistry::canonical_block` tells the lowering which Java bed a Bedrock `bed` token
  stands for.
- *(core)* `block_array` gains `SignText`, a face of at most `SIGN_FACE_LINES` lines, and
  `DyeColor`, the sixteen dyes in the order the game numbers them.
- *(formats)* The `.nbt`, `.litematic` and `.schem` writers save a sign's faces as `front_text`
  and `back_text`, its messages JSON strings before 1.21.5 and plain strings from it. The
  `.mcstructure` writer saves a sign's faces as `FrontText` and `BackText`, a bed's colour as the
  dye's number, each half of a chest pair with the cell of its other half, which keeps the pair
  joined, and a note block's `note`. A chest half with no other half beside it stands single on
  Bedrock and is reported as `W_INTENT_DEGRADED`. Every writer refuses sign text the NBT cannot
  carry, naming the sign's cell: `JavaStructureError` and `BedrockStructureError` gain
  `UnencodableSignText`.
- *(formats)* Both built-in packs declare `bed.default` and a `bed.<colour>` token for each of the
  sixteen dyes. Bedrock's resolve to its one `bed` block and name the Java bed each stands for with
  the new `canonical` field of a `materials` entry. A pack load refuses a `canonical` the state map
  does not map onto the entry's block, and any `canonical` in a Java pack, as `RegistryError`'s new
  `CanonicalUnmapped`, `CanonicalWithoutStates` and `CanonicalOnJava`.
- *(lsp)* Completion offers `sign` and `bed` with the other member keywords.
- *(vscode)* The grammar highlights the two keywords.
- `examples/workshop.crn` lays a brown bed against its back wall and hangs a sign by its door.

- *(redstone)* `verify_truth_and_temporal` checks each `assert truth` and `assert always` by
  running the legalized circuit for one edition, from rest, through every combination of the
  sensors the assertion's signals depend on, each switched on at tick 0 and held, an `observer`
  for the one tick of its pulse, each run lasting until the circuit rests again:
  - a truth table holds when, once the circuit rests, the output reads what every row whose
    pattern the inputs match says;
  - `always(a -> eventually b within N)` holds when `b` reads on within `N` ticks of every tick
    `a` does, `b` read at the torches under each actuator that reads it by that name, the slowest
    counting, or where it is driven when no actuator reads it.

  `build_circuits` and `cairn synth --stage legalize` run it after the latency check. The new
  warning `W_SIM_ASSERTION_UNCHECKED` reports an assertion left unchecked: one in a scope that
  lays no circuit, one on more than `MAX_ASSERTION_SENSORS` (10) sensors, one with a run still
  changing when its ticks run out, and the rows of a met truth table no run reaches.

- *(core,formats)* `E_STATE_DOMAIN` checks every property and value of a block state a member
  resolves to against the states its block takes at the pinned target: Java's from the block
  tables, Bedrock's from the canonical states its state map reads. `@oak_log[axis=q]` is refused at
  the literal, naming `x`, `y` and `z` and the nearest of them, and a member or walkway that binds
  it is not built. A pair another version of the edition takes names that version, as
  `@creaking_heart[active=true]` at Java 26.3 names 1.21.4, and a note block's
  `instrument=trumpet` at Bedrock 1.21.60, whose map follows a Java release without it, names
  1.26.60. A state lowering derives, such as a stair's `shape`, is checked at its member too.
  `cairn check --target`, `cairn compile` and the `buildable targets` row of `cairn info` raise
  it, and a `TargetRegistry` answers it through `state_domain`.

- *(core)* The structured entities are member keywords. `painting` and `item_frame` hang on a
  wall's face, placed by `at=`, `offset=` and `y=` as a `chest` is, or at a coordinate triple on
  the face `facing=` names; a painting runs right and up from that cell over the size its
  `variant=` has at the target. `armor_stand`, `villager` and the displays `text_display`,
  `block_display` and `item_display` stand by a wall facing away from it, or at a coordinate triple
  facing south or as `facing=` names. A `villager` takes `profession=` and `level=`, and each
  `trade` line names a villager's `id=` and adds an offer: `buy=` and `count=` for `sell=` and
  `sell_count=`, the item sold enchanted by `enchant=` and `enchant_level=`. A `text_display`
  shows its `text=` and takes `billboard=` and `scale=`, a `block_display` shows the block its
  `mat_slot=` resolves to, and an `item_display` the `item=` it names.
- *(core)* `spawn type=` places any other entity by its id. It is of the escape-hatch layer, so
  it stands under an `@edition` guard, and so does an entity's line that writes `nbt={...}`,
  whose top-level keys the writer puts over the fields it derives. A `raw_block` may write one for
  its block's block entity. A compound outside a guard is the new error
  `E_NBT_OUTSIDE_EDITION_GUARD`.
- *(core)* A theme's `slot` row may bind a member form, `text_display` with its `billboard=` and
  `scale=` or `sign` with its `glowing=`, and `hologram` is floating text built as the form its
  `mat_slot=` binds: a Java theme can build it as a text display and a Bedrock theme as a glowing
  sign. A display on Bedrock, or a hologram built as one, is `E_PARITY_UNSUPPORTED` with the
  Bedrock pack's reason, and a member form bound to a member other than a `hologram` is
  `E_INVALID_MEMBER`.
- *(core)* A build pinned to a target warns with the new `W_ENTITY_CLIPPING` on an entity whose
  box, from the constraint catalog, reaches into a full block, a door's cells or the box of an
  entity an earlier line places, and with `W_NO_ATTACHMENT_FACE` on a painting or item frame with
  air, water or lava behind a cell it covers. `TargetRegistry` gains `solid`, `entity_box`,
  `painting` and `absent_entity`, each with a default that answers nothing.
- *(formats)* The `.nbt` writer saves each entity in `entities` with its `pos`, `blockPos` and
  `nbt`, spelling an item, a display's text and its block state as the target's `DataVersion`
  reads them. The `.mcstructure` writer saves each in its `entities`, and builds an item frame as
  the frame block with its block entity.
- *(formats)* Both built-in packs carry `paintings.json`, each targetable version's paintings
  with their sizes in blocks, read through `RegistryPack::paintings`. Bedrock's `absent.json`, at
  schema 2, lists the display entities, and the constraint catalog's `entity_aabb` gives a box to
  every entity a member places.
- *(lsp)* Completion offers the ten keywords, and under an `@edition` guard `spawn` and the
  entities whose line may write `nbt=`.
- *(vscode)* The grammar highlights the ten keywords.
- *(tree-sitter)* A `slot` row that binds a bare word takes `key=value` arguments after it.
- `examples/trading-post.crn` furnishes a trading post with a villager and its trades, a painting,
  an item frame, an armor stand and a hologram each edition builds its own way.

- *(core)* `repeater`, `comparator`, `redstone_torch` and `redstone_dust` are member keywords, the
  Tier 0 parts, each one block placed by hand in a `struct` or `def` body or under an `@edition`
  guard. `at=x,y,z` names its cell as a `raw_block`'s does, and `at=<side>.outside` or
  `at=inside.<side>` with `offset=` and `y=` sets it by a wall. A repeater's or comparator's
  `facing=` is the way it drives: `in`, `out`, `left` or `right` by a wall, away from it when the
  line writes none, and `north`, `south`, `east` or `west` at a triple, where the line must write
  one. A torch by a wall hangs on it, and one at a triple stands, or hangs on the block behind it
  with a compass `facing=`. `delay=` takes 1 to 4, `mode=` `compare` or `subtract`, and
  `connect=none` or `connect=all` builds a dust as a dot or a cross. A missing or unreadable
  `at=`, a `facing=` the anchor does not take there, an `offset=` or `y=` beside a triple and a
  value no part takes are each `E_INVALID_MEMBER`; a value of the wrong kind and a `mat_slot=` are
  `W_IGNORED_ARGUMENT`. A part is in no netlist, so a `->` tail on one is `E_MISPLACED_BINDING`.
- *(core)* Once every member is painted, a redstone dust takes its `north`, `east`, `south` and
  `west` from the blocks beside it as the game sets them: `side` toward dust, a repeater along that
  side, an observer whose back faces it and a block that gives off a signal from any side, `up` or
  `side` toward dust a row up on a block whose top is whole, and `side` toward dust a row down,
  with a block over either diagonal taken to cut it. A dust joined on neither side of one axis is
  joined on both sides of the other.
- *(formats)* Both built-in packs declare `@repeater.default`, `@comparator.default`,
  `@redstone_torch.default`, `@redstone_torch.wall` and `@redstone_dust.default`. Their
  `connections` component reads `redstone_wire` as dust and records, per state, the sideways faces
  of each block that dust beside it joins, read from the `buttons` and `pressure_plates` tags and a
  list the extraction keeps of the game's other signal sources, which it refuses to run without.
- *(formats)* A Bedrock id that is a Java block's own and that other Java blocks map onto, such as
  `redstone_torch`, is read as the block whose states the entry carries, so a Java wall torch's
  `facing` writes Bedrock's `torch_facing_direction`.
- *(formats)* A Bedrock build warns `W_INTENT_DEGRADED` for each state a member's material or line
  wrote that its version works out itself from the blocks around it, such as
  `@glass_pane[north=true]` or a dust's `connect=` before 1.26.60, whose value Bedrock would not
  keep. A state the lowering derived still drops silently, and `cairn info` counts an entry that
  loses a written one as degraded.
- *(lsp)* Under an `@edition` guard, completion offers the four parts beside `raw_block` and
  `raw_fill`.
- *(vscode)* The grammar highlights the four parts' keywords.

- *(core,formats)* `E_UNKNOWN_ID` on a block the pinned version lacks but another version of the
  edition declares names the nearest targets that declare it: the first after the pinned one,
  offered as a `--target` and as the upper bound of an `@requires <edition> version>=` floor, and
  the last before it, where a dropped block was last declared. `@pale_oak_planks` on Java 1.21 is
  answered with 1.21.4, and `@chain` on Java 26.3 with 1.21.4 beside the alias table's
  `iron_chain`. The payload carries them as `since` and `until`, and a `TargetRegistry` answers
  them through `declared_elsewhere`.

- *(wasm)* `cairn-lang-wasm` exports the compiler to JavaScript, with the built-in registry packs
  embedded. `compile(source, edition, target)` answers what `cairn compile` would: its findings in
  the `--format json` shape, the run-level refusals and the warnings that name no span, the
  block-array IR, and each structure file's bytes. `info(source, editions)` answers the document
  `cairn info --format json` prints, for a source with no lock beside it, `targets(edition)` the
  versions an edition builds for, and `cairn_version()` the release. This JavaScript API is
  Evolving.
- The documentation site's playground compiles a source in the browser as it is typed. It colours
  the source with the VS Code extension's grammar, underlines and lists each finding, draws every
  structure layer by layer, and offers its `.nbt` or `.mcstructure` to download.
- *(formats)* The `build` module holds what a front end runs over a source for a build: the gate
  `cairn check` applies, the lowering at a target with each struct's circuit laid, the floors the
  registry contradicts, the run-level refusals, and one verdict on whether a build writes. The
  `info` report is built on it, and the `target` module checks a structure against the backend a
  resolved target selects. `cairn`, the language server and the playground all call them, so they
  report the same findings in the same words.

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

- *(spec)* The redstone DSL of chapter 14 turns Stable, and with it M6 is reached: `cairn compile`
  builds each struct's `logic` graph into the structure file, and a tick simulator checks
  `redstone-door`'s assertions against the circuit it built. The `logic`, `circuit` and `assert`
  lines, the built-in logic library, signal bindings and the sensors and actuators they bind, and
  the Tier 0 parts now break only after a release that warns with `W_DEPRECATED`. They turn Stable a
  release ahead of the rest of `.crn` syntax, which does at M3. The diagnostic codes the redstone
  passes raise stay Evolving until M3, as every code does. Syntax a chapter 14 section specifies and
  the compiler does not build yet is flagged subject to change, as in chapters 5 to 9 and §10.7, and
  stays Evolving; no section of the chapter needs the flag today.

- *(core)* `BlockArrayIr::artifact_stem` returns the file stem of any lowered scope, reading a
  walkway's from the `Walkway` lowering recorded for it.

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

- *(redstone)* `E_ATTENUATION_LIMIT` for an input no buffer repeater lifts names the input and the
  signal it reads, the strength it reads and needs, where the signal last starts and at what
  strength, and the blocks of dust it runs over from there, and says they are more than 15 only
  where they are: a `mux`'s `sel`, which needs 9, eight blocks of dust past a buffer repeater, was
  reported as dust running past 15 blocks. Its fix offers moving a sensor that drives the signal
  nearer the input or lining it up with it, and keeps a wider struct or a deeper `void`, the only
  option it offers where a cell drives the signal.

- *(core)* A Bedrock build refuses an `item_frame` hung in a cell a member has built a block in,
  or another frame an earlier line hangs in, with the new `E_FRAME_CELL_TAKEN` at the frame's line
  and a note at the line that built the block or hung the first frame, and leaves the frame out.
  `cairn check --edition bedrock`, a language server pinned to Bedrock and `cairn info` refuse
  what `cairn compile` refuses.

- *(formats)* A Bedrock import writes a state at its default when a line that leaves it out does
  not build the block, as one Bedrock block can be the form of several Java blocks. A redstone
  torch, torch or soul torch on a wall facing north, a wall head or wall hanging sign facing north,
  a stem attached to the north, the lower half of tall seagrass, and at 1.21.0 an upright quartz or
  purpur pillar and a `skull` on a wall facing north or on the floor were written by their id
  alone, under a `W_SEMANTIC_LOSS` that said they had no canonical state, and the import rebuilt a
  standing torch, a floor head, a plain block or a `skull` with no state in their place. They are
  now written as `minecraft:redstone_torch[facing=north]`, `minecraft:skull[rotation=0]` and the
  like, and rebuild as the file holds them, so `crossbar` and `control-room` survive a round trip
  at every Bedrock target. A line keeps the fewest such states that build its block; of a block
  with more than twelve states it would leave out, only the first 4096 sets are tried, and past
  them it keeps every one.
- *(formats)* `cairn diff-blocks` compares such a block in a Bedrock structure with the source that
  built it as agreeing, where it counted as differing states and the suggested patch turned it into
  the other block, so an example's Bedrock file now scores 1.0 in block IoU and state accuracy
  against the example. A lift that leaves out a state its block needs differs from the file, since
  it does not build that block, while one Bedrock does not read, such as a floor head's `rotation`
  at 1.21.0, agrees at any value the lift writes it at.

- *(core)* A `sign` bound to `@oak_sign` or `@dark_oak_sign` was refused at every Bedrock target,
  by a `cairn check` with no target, and in `cairn info`. It now stands as `standing_sign` or
  `darkoak_standing_sign` and hangs as `wall_sign` or `darkoak_wall_sign`.
- *(core)* With no version pinned, a wall sign no shipped version writes stands in for its block,
  and no sign is refused for it.
- *(core)* A standing sign whose wall sign a pinned target lacks is still refused, and the message
  names that wall sign.

- *(core)* A struct's block entities were listed in the order their members painted them, so
  swapping two `sign`, `bed` or `raw_block` with `nbt=` lines that share no voxel changed
  `resolved_ir_hash` on both editions and the bytes of the `.mcstructure`, although the built
  structure was the same. They are now listed in the order of their cells, a laid circuit's
  included, as the entities already are. This moves `resolved_ir_hash` for a build whose block
  entities were not already in that order, so its next build writes a different
  `resolved_ir_hash` than its lock holds.

- *(formats)* On Bedrock, a canonical token's state literal is checked against its own Java block's
  states, as on Java. `@torch[facing=east]` was written as a wall torch and is now `E_STATE_DOMAIN`
  at the token, and `@cauldron[level=2]`, which was `E_STATE_UNMAPPED` at the member, is now
  `E_STATE_DOMAIN` at the token.

- *(core)* A comment holding non-ASCII text, such as `# 日本語`, counted each of its bytes as a
  column, so the `Newline` token `lex` returns after it, and a `ParseError` at the end of that line,
  named a column past the line's end. Both now count the comment in characters, as every other
  position does.

- *(core)* A `level` whose `y=` is written but is not a row, such as `y=abc`, was told it had no
  `y=`. The message now names the value it read and asks for `y=N` in its place.
- *(core)* A door's `at=` or a port's `side=` written as a number, a string or a coordinate is named
  in the refusal as written.

- *(core)* A `@requires` or part-level `requires` floor at a pre-release spelled the way Mojang's
  date-based versions are, such as `26.3-rc-1`, `26.3-pre-1` or `26.3-snapshot-1`, was refused as
  `E_INVALID_REQUIRES`. A pre-release tag may now separate its runs with `-` as well as `.`, and a
  floor whose tag follows a release's number, a snapshot's among them, is placed at that release.
- *(core)* A pre-release tag now orders run by run, split at each `.` and `-` and where letters
  meet digits, a run of digits by its value, so `26.3-rc-2` sorts below `26.3-rc-10` and
  `1.13-pre2` below `1.13-pre10`, and `1.21.4-rc1` orders with `1.21.4-rc-1`.

- *(redstone)* A Java `and` whose rear operand is a sensor left out as `W_DEFERRED_MEMBER`, such
  as an `at=<side>.outside` plate beside a roof whose overhang draws nothing, made delay insertion
  step below strength 0, so `check`, `compile`, `lower --edition`, `synth`, `info`, `diff-blocks`
  and the language server's `cairn.info` panicked in debug builds. That `and` now drives no dust: no
  buffer goes on its net, and the inputs that net feeds are not held to a strength.

- *(core)* The `requires` floors a build inherits from its defs were read off the `place use=`
  lines as written, so an `edit` that set a body placement's `use=` changed which def was built
  but not which floor applied: `compile` built a target the edited def rules out and `info` listed
  it as buildable, or a def edited away still refused the build. The defs a body places are now
  read after every edit, and `E_VERSION_CAP` adds a note at each edit that placed the floored def.

- *(cli,lsp)* An unpinned `cairn check` fails a source every edition refuses for a reason of its
  own or at a line of its own, such as an `item_display` with no `item=`, which Java refuses for the
  item and Bedrock for the display: each edition's errors are reported, each with a note naming its
  edition. The language server reports them the same way when nothing is pinned, circuit findings
  aside.

- *(formats)* The `.nbt`, `.mcstructure`, `.litematic` and `.schem` readers hold at most 64 MiB of
  the NBT they read whole of one file: its entities, its block entities' data, its palettes and its
  metadata. A file past that is refused by the path of the field that passes it, so a few kilobytes
  of gzip that unpack to millions of tags no longer exhaust the memory of `cairn import`,
  `cairn diff-blocks` or `cairn-lsp`. A `.nbt` or `.mcstructure` palette longer than a block array
  holds is refused from the length its list declares, before any entry of it is read.
- *(nbt)* `NbtReader::read_rest_within` reads the rest of the open compound or list as `read_rest`
  does, refused with `NbtReadError::HeldTooMuch` once the tags it builds would take more memory
  than its limit.

- *(core)* A lockfile declaring `lock_schema_version: 0`, a `cairn_version` that names no Cairn
  release, or an `mc_version` holding a control character or a line break is refused as invalid,
  since no compile writes one, where it was read as written.
- *(cli)* `cairn compile` no longer warns that it is replacing a lockfile it could not read for an
  I/O reason, such as a directory at the lock path; it says the target is not compared, and the
  write that follows reports why it fails.

- *(formats)* `prepare_litematic` accepted a `LitematicFile` whose regions shared a name, and the
  file it wrote held that name twice in `Regions`, which is malformed NBT and loads as one region
  in Litematica. It now refuses the second region with `LitematicError::DuplicateRegion`.
  `cairn compile` names each region after a distinct `.nbt` stem, so only a file built through the
  library could reach this.

- *(cli)* Under `--structure-format litematic`, two sites, or a site and a struct, whose names
  differ only in case were compared as the file system in `--out` compares them, so they built on
  Linux and were refused on macOS and Windows. The names are now folded to lower case on every
  host, and the refusal says the two differ only in case and how to fix it, as
  `E_OUTPUT_NAME_COLLISION` does for `.nbt` names.

- *(cli)* `cairn compile --lock` naming the source being compiled is refused with exit 2 before the
  source is read, where the compile moved the source aside, wrote the lockfile in its place and
  exited 0, leaving no copy. Every path that reaches the source counts, whatever its spelling
  (`hut.crn`, `./hut.crn`, an absolute path, a symlinked directory, or another letter case where
  the directory folds case), and a symbolic link or a hard link to it:

  ```text
  error: `--lock hut.crn` names `hut.crn`, the source being compiled
    note: give `--lock` a `.lock` path, or leave it out to write `hut.crn.lock`
  ```

  For a `--lock` that reaches the source through a link, the note says that a link makes them one
  file and gives a `.lock` path elsewhere, and a note offers leaving the flag out only when
  `<source>.lock` is not refused too.
- *(cli)* `cairn compile` writes no artifact over the source it compiles, and no lock or artifact
  through a `.tmp` or `.bak` scratch file that is the source. A source named as one of its
  artifacts (`hut.nbt` building `struct hut`) was replaced by the structure file, a source named as
  a scratch file (`notes.tmp` with `--lock notes`) was deleted, and a `.tmp` scratch file linked to
  the source had the artifact or the lockfile written into the source. A `--lock` whose scratch
  file is the source is refused with exit 2 before the source is read, as the source itself is; an
  artifact, or a linked `<source>.lock`, is refused with exit 1 once the build knows where its
  files go, and no artifact or lock is written:

  ```text
  error: artifact `./hut.nbt` names `hut.nbt`, the source being compiled
    note: compile with `--out` naming another directory, or give the source a name ending in `.crn`
  ```

  An artifact a link makes the source gets `note: a link makes them one file; compile with --out
  naming another directory` instead. A path the file system cannot answer for, such as a loop of
  symbolic links, is refused with exit 1, naming the path and the file system's answer, rather
  than taken for a file other than the source.
- *(cli)* `cairn info` on a lock path `cairn compile` refuses to write, `--lock` naming the source
  or a path whose scratch file is the source, says that the compile refuses it and what to pass
  instead, where its note named the compile that would have overwritten the source as the remedy.
- *(cli)* `cairn import --out` reaching the file being imported, by a hard link, in another letter
  case where the directory folds case, or through the `.tmp` or `.bak` scratch path the source is
  written through, is refused with exit 2 as the file's own path is, and so is a `<stem>.raw.crn`
  a link makes the file. On Linux a name differing only in case let the import write its `.crn`
  over the structure file, and an `--out` whose `.tmp` was a link to the file wrote the source into
  it.

- *(nbt,formats)* Every writer refused a string holding NUL or a character outside ASCII. A sign,
  a text display or an `nbt=` compound with such a character did not build, and neither did a
  structure stem or region name given one through the library API. The Java writers (`.nbt`,
  `.litematic` and `.schem`) now write each string in the Modified UTF-8 the game reads, NUL and
  characters past U+FFFF included. The Bedrock writer writes UTF-8. Each writer refuses only a
  string longer than the 65,535 bytes an NBT string holds. The refusal gives the bytes counted, the
  encoding they were counted in and how to fix it. For a sign line that a release before 1.21.5
  saves as a JSON string, it says that the quotes and escapes were counted.

- *(cli)* A source or structure file named by a path that runs through a file, such as
  `hut.crn/x.crn`, exited 1 on Linux and macOS, as an unreadable file does, and 2 on Windows,
  which reports that path as not found. Every command reading a source or a structure file now
  takes such a path for one that cannot be located and exits 2 on every host, as a path through a
  missing directory already did. So does a file named with a separator at its end, such as
  `hut.crn/`, which asks for a directory and exited 1 on every host. `--lock` and `--world` already
  took a path through a file for one with nothing there.

- *(redstone)* Coupling reads the floor row and the row over it by block as well as by member. A
  block that power moves, such as a trapdoor, note block or fence gate, counts as an actuator
  whatever member lays it, and one that gives power, such as a redstone block, counts as a sensor.
  A lamp driven from under the floor with a trapdoor beside it is now
  `E_ROUTE_UNREACHABLE_COMPONENT`, and the top layer's dust stays out from under a floor of
  redstone blocks.

- *(core)* A `pressure_plate` whose `mat_slot=` binds a block that is no pressure plate, such as
  `@cobblestone`, is `E_INCOMPATIBLE_MATERIAL`, and the plate is built from
  `@pressure_plate.default`, as a `button` outside its family is. It used to paint the bound block
  where the plate should stand, still wired into the circuit, with no finding. Such a block with a
  state literal, such as `@oak_log[axis=x]`, is refused the same way instead of deferring the plate
  unbuilt, and only a pressure plate's own state literal still defers it. The payload's `required`
  takes the new value `pressure_plate`.

- *(formats)* On Bedrock, a `raw_block` chest half that pairs with its other half, or a note block
  off its default note, lost the compound its `nbt=` wrote: the writer built the pairing or the
  note from scratch over it, so a double chest's `Items` and a note block's `CustomName` were
  dropped without a diagnostic. The writer now puts the compound over what it fills, key by key,
  as it does over an entity's: a key the compound names stays as written and the writer adds the
  others.

- *(core)* A `raw_repeat` whose raw members all stand under `@edition` guards is dropped by a build
  that drops them all, rather than refused as empty: unpinned `cairn lower` and `cairn info` build
  a repeat over both editions' guarded lines, and a repeat over Bedrock's lines alone writes nothing
  on Java, as its guarded lines do.
- *(core)* An unpinned check, `cairn lower` without `--edition` and the language server report a
  finding on a line only one edition's build reads from that edition's lowering: a `raw_repeat`
  whose raw members all stand under its guards, a line indented under a guarded one, and a `trade`
  of a villager only its guards hold.

- *(core)* In a file that failed to parse, a character the lexer has no token for in a later
  `@cairn`, `@requires` or part-level `requires` value took the `E_PARSE` in place of the failure.
  A line the parse never reached is read as raw where one of those values stands, a header for the
  first two and the top of a `def` or `theme` body for the third, so the parse failure is the one
  reported.

- *(core)* `E_STATE_UNMAPPED` on a walkway's `path=` says to set `path=` to a block the target has
  a form for, where it said to bind the material.

- *(cli)* `cairn compile` created `--out`, and every missing directory above it, before its last
  checks, so a compile those refused, such as for two artifacts that would be one file, left those
  directories behind, empty. A compile that is refused or fails now removes the directories it
  made. An `--out` that cannot be made names the directory that failed, or the file in its way,
  with a note. No other directory is made for the lockfile: a `--lock` whose directory does not
  exist once `--out` is made, or is a file, used to be reported only once the artifacts were
  written to their scratch files, as a bare write error. It is now refused before any file is
  written, still with exit 1, with a note to create the missing directory or to give `--lock` a
  path in a directory.
- *(cli)* `cairn import` kept the directories it made for its source when the source could not be
  written. It now removes them, and names the directory it could not make, or the file in its way.
- *(cli)* A scratch file that could not be created, as on a read-only file system, was reported as
  a failure to write the file it stands for. The error now names the scratch file, the path the
  system refused, beside the file it was for: ``creating scratch file `out/hut.nbt.tmp` for
  artifact `out/hut.nbt` ``. `cairn import` and `cairn install` report it the same way.

- *(core)* A member line refused as `E_UNKNOWN_KEYWORD`, such as a misspelled `flor`, or as
  `E_MISPLACED_MEMBER`, such as a `connect` in a `struct` or `def` body, also drew a
  `W_DEFERRED_MEMBER` saying the keyword was not yet handled by block-array lowering, as if it were
  a feature to come. The refusal is now the line's only finding.

- *(cli)* `cairn compile` and `cairn import` wrote each file at its path with `.tmp` added and
  moved the file it replaced to its path with `.bak` added without checking either name. A user's
  `hut.nbt.bak` or `hut.crn.lock.tmp` was deleted in silence, and a symbolic link at `.tmp` had the
  file written into whatever it pointed at. An entry at either scratch path now refuses the run
  with exit 1 before any artifact, lockfile or source is written, as it already refused
  `cairn install`, and the refusal names each entry to move aside. The scratch file is created
  only where nothing is. A scratch file a run leaves behind, such as a `.bak` it could not remove,
  now refuses the next run too, so the warning that reports it says to remove it first.

- *(lsp)* An unknown ID the target split into several blocks, such as `light` at Bedrock 1.21.60 or
  `@stonebrick` there, offered its first alias as the preferred quick-fix, which an editor's
  auto-fix applies without showing the others. Only an ID with a single alias is preferred now;
  picking one of a split's blocks stays the author's choice.

- *(core)* A walkway routes around the floors of its own site only. A placement of another site,
  which is a layout of its own, no longer turns the walkway, buries its port with
  `W_WALKWAY_BLOCKED`, or stretches the router's search box.

### Performance

- *(core)* parse unlexable raw values in linear time

- *(core)* `parse` takes time linear in the number of `@cairn`, `@requires` and part `requires`
  values that hold a character the lexer has no token for, such as `version~=1.21`. It used to
  take time quadratic in them, and longer still past a parse failure: forty thousand such
  `requires` lines took about ten seconds in a debug build, and a minute behind a failure, where
  both now take a fraction of a second. The language server re-parses on every edit.

- *(formats)* The `.nbt` and `.litematic` writers buffer the bytes they stream before the gzip
  encoder compresses them, rather than compressing a few bytes at a time, so a 256×64×256 structure
  writes about four times faster as either.

### Build

- *(formats)* drop the build script, since Cargo already rebuilds on a pack file change

- *(formats)* The build script is gone. Cargo already rebuilds the crate when any built-in
  registry pack file it embeds changes, so the script, which named three of those files, only added
  a program to compile and run on every clean build.

### Docs

- *(spec)* [**breaking**] check `assert truth` and `always` by running the circuit
- *(spec)* [**breaking**] lay each struct's circuit at full size under its floor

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

### Build

- *(tree-sitter)* inherit the workspace lints and always compile the scanner ([#348](https://github.com/kage1020/Cairn/pull/348))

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

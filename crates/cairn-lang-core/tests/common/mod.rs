//! Helpers shared by the core integration test binaries.

use std::num::NonZeroU32;
use std::ops::Range;
use std::path::PathBuf;

use cairn_lang_core::ast::ValueKind;
use cairn_lang_core::block_array::{
    AbsentConcept, AbsentEntity, BlockArray, BlockArrayIr, BlockIdSet, BlockState, EditionTables,
    IdStanding, PaintingLookup, TargetRegistry, Walkway, lower_to_block_array,
};
use cairn_lang_core::suggest::{IdReading, NoTokens, TokenVocabulary};
use cairn_lang_core::{
    Diagnostic, DiagnosticCode, Edition, IntentModule, check, lower, parse, resolve,
};
use indexmap::IndexMap;

/// The number of `.crn` files `examples/` ships, pinned so a sweep cannot pass over fewer.
pub const SHIPPED_EXAMPLES: usize = 30;

/// `n` blocks, as a painting's side.
///
/// # Panics
///
/// When `n` is 0.
pub fn blocks(n: u32) -> NonZeroU32 {
    NonZeroU32::new(n).expect("a painting's side is a block or more")
}

/// The repository's `examples/` directory.
pub fn examples_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("examples")
}

/// The source of `examples/<name>`.
///
/// # Panics
///
/// When the file cannot be read.
pub fn read_example(name: &str) -> String {
    let path = examples_dir().join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// Every `.crn` under `examples/`, as `(file name, source)`, sorted by name.
///
/// # Panics
///
/// When `examples/` cannot be read, or holds other than [`SHIPPED_EXAMPLES`] files.
pub fn examples() -> Vec<(String, String)> {
    let dir = examples_dir();
    let entries =
        std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()));
    let mut found: Vec<(String, String)> = entries
        .map(|entry| {
            entry
                .unwrap_or_else(|e| panic!("cannot read an entry of {}: {e}", dir.display()))
                .path()
        })
        .filter(|path| path.extension().and_then(|e| e.to_str()) == Some("crn"))
        .map(|path| {
            let source = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
            (
                path.file_name().expect("named").to_string_lossy().into(),
                source,
            )
        })
        .collect();
    found.sort();
    assert_eq!(
        found.len(),
        SHIPPED_EXAMPLES,
        "found {} examples under {}, not the {SHIPPED_EXAMPLES} shipped; bump SHIPPED_EXAMPLES \
         when adding one",
        found.len(),
        dir.display(),
    );
    found
}

/// `source` parsed and lowered to the Intent IR.
///
/// # Panics
///
/// When `source` does not parse.
pub fn ir(source: &str) -> IntentModule {
    lower(&parse(source).unwrap_or_else(|e| panic!("parse failed: {e}\nsource:\n{source}")))
}

/// Parse, lower and check `source` with no registry pack.
///
/// # Panics
///
/// When `source` does not parse.
pub fn diagnose(source: &str) -> Vec<Diagnostic> {
    let module = parse(source).unwrap_or_else(|e| panic!("parse failed: {e}\nsource:\n{source}"));
    let ir = lower(&module);
    check(&module, &ir, None)
}

/// Every finding `check` and block-array lowering for `edition` raise over `source`, with no
/// registry pack.
///
/// # Panics
///
/// When `source` does not parse.
pub fn checked_and_lowered(source: &str, edition: Option<Edition>) -> Vec<Diagnostic> {
    let module = parse(source).unwrap_or_else(|e| panic!("parse failed: {e}\nsource:\n{source}"));
    let ir = lower(&module);
    let mut found = check(&module, &ir, edition);
    found.extend(lower_to_block_array(&ir, &resolve(&ir, edition), None).diagnostics);
    found
}

/// The findings `source` raises with `code`, in report order.
///
/// # Panics
///
/// When `source` does not parse.
pub fn of_code(source: &str, code: DiagnosticCode) -> Vec<Diagnostic> {
    diagnose(source)
        .into_iter()
        .filter(|d| d.code == code)
        .collect()
}

/// The single finding `source` raises with `code`.
///
/// # Panics
///
/// When `source` does not parse, or raises other than one such finding.
pub fn one_of_code(source: &str, code: DiagnosticCode) -> Diagnostic {
    exactly_one(of_code(source, code))
}

/// The codes of every finding `source` raises, in report order.
pub fn codes(source: &str) -> Vec<&'static str> {
    diagnose(source).iter().map(|d| d.code.as_str()).collect()
}

/// The `key=value` bindings matching theme selectors injected, for every member of every scope.
///
/// # Panics
///
/// When `source` does not parse.
pub fn selector_extras(source: &str) -> Vec<(String, ValueKind)> {
    resolve(&ir(source), None)
        .scopes
        .values()
        .flat_map(|scope| scope.members.values())
        .flat_map(|binding| {
            binding
                .selector_extras
                .iter()
                .map(|(key, value)| (key.clone(), value.value.kind.clone()))
        })
        .collect()
}

/// The text `diag` points at.
pub fn slice<'a>(source: &'a str, diag: &Diagnostic) -> &'a str {
    &source[diag.span.clone()]
}

/// Byte offset of the `n`th (0-based) occurrence of `needle`.
///
/// # Panics
///
/// When `source` holds fewer than `n + 1` occurrences.
pub fn nth(source: &str, needle: &str, n: usize) -> usize {
    source
        .match_indices(needle)
        .nth(n)
        .unwrap_or_else(|| panic!("occurrence {n} of `{needle}` not found in:\n{source}"))
        .0
}

/// The byte range of the `n`th (0-based) occurrence of `needle`.
///
/// # Panics
///
/// When `source` holds fewer than `n + 1` occurrences.
pub fn span_of(source: &str, needle: &str, n: usize) -> Range<usize> {
    let start = nth(source, needle, n);
    start..start + needle.len()
}

/// Each finding's code and span, in report order.
pub fn code_spans(found: &[Diagnostic]) -> Vec<(&'static str, Range<usize>)> {
    found
        .iter()
        .map(|d| (d.code.as_str(), d.span.clone()))
        .collect()
}

/// Each finding as its code and the 1-based `line:column` it starts at.
pub fn positioned(source: &str, found: &[Diagnostic]) -> Vec<(&'static str, String)> {
    found
        .iter()
        .map(|d| {
            let before = &source[..d.span.start];
            let line = before.matches('\n').count() + 1;
            let column = before.len() - before.rfind('\n').map_or(0, |i| i + 1) + 1;
            (d.code.as_str(), format!("{line}:{column}"))
        })
        .collect()
}

/// The primaries of `found`.
pub fn primaries(found: &[Diagnostic]) -> Vec<&str> {
    found.iter().map(|d| d.primary.as_str()).collect()
}

/// The messages of `diag`'s notes, in order.
pub fn notes(diag: &Diagnostic) -> Vec<&str> {
    diag.notes.iter().map(|n| n.message.as_str()).collect()
}

/// A finding as its code, the text it points at, its primary and its notes.
pub type Finding<'a> = (DiagnosticCode, &'a str, &'a str, Vec<&'a str>);

/// Each finding of `out` as a [`Finding`], in report order.
pub fn findings<'a>(source: &'a str, out: &'a BlockArrayIr) -> Vec<Finding<'a>> {
    findings_in(source, &out.diagnostics)
}

/// Each of `found`, raised over `source`, as a [`Finding`], in report order.
pub fn findings_in<'a>(source: &'a str, found: &'a [Diagnostic]) -> Vec<Finding<'a>> {
    found
        .iter()
        .map(|d| (d.code, slice(source, d), d.primary.as_str(), notes(d)))
        .collect()
}

/// The single finding in `found`.
///
/// # Panics
///
/// When there is not exactly one, listing what was there.
pub fn exactly_one(mut found: Vec<Diagnostic>) -> Diagnostic {
    assert_eq!(found.len(), 1, "expected one finding, got {found:#?}");
    found.remove(0)
}

/// `source` lowered to the block-array IR with no registry pack; only that pass's diagnostics.
///
/// # Panics
///
/// When `source` does not parse.
pub fn lowered(source: &str) -> BlockArrayIr {
    let ir = ir(source);
    lower_to_block_array(&ir, &resolve(&ir, None), None)
}

/// `source` lowered to the block-array IR against `registry`; only that pass's diagnostics.
///
/// # Panics
///
/// When `source` does not parse.
pub fn lowered_with(source: &str, registry: &dyn TargetRegistry) -> BlockArrayIr {
    let ir = ir(source);
    lower_to_block_array(&ir, &resolve(&ir, None), Some(registry))
}

/// Why a Java target lacks Bedrock's border block, as a test registry says it.
pub const BORDER_REASON: &str =
    "the border block, which Bedrock uses to wall players in; Java has no such block";

/// What a Java target that lacks Bedrock's border block says of `id`, as
/// [`TargetRegistry::absent_concept`] does.
pub fn border_block_absent(id: &str) -> Option<AbsentConcept> {
    (id == "minecraft:border_block").then(|| AbsentConcept {
        declared_by: Edition::Bedrock,
        reason: BORDER_REASON.to_owned(),
    })
}

/// Each edition's answers to a lowering with no target, as a test gives them.
pub struct Tables<'a> {
    /// What an edition's versions make of a block id.
    pub standing: &'a dyn Fn(Edition, &str) -> IdStanding,
    /// What an edition's painting table says of a variant.
    pub painting: &'a dyn Fn(Edition, &str) -> PaintingLookup,
    /// The other edition's entity an id names, when an edition has none.
    pub absent: &'a dyn Fn(Edition, &str) -> Option<AbsentEntity>,
}

impl TokenVocabulary for Tables<'_> {
    fn names(&self, token: &str) -> bool {
        NoTokens.names(token)
    }

    fn abstract_tokens(&self) -> &[String] {
        NoTokens.abstract_tokens()
    }

    fn readings(&self, id: &str, states: &IndexMap<String, String>) -> Vec<IdReading> {
        NoTokens.readings(id, states)
    }
}

impl EditionTables for Tables<'_> {
    fn id_standing(&self, edition: Edition, id: &str) -> IdStanding {
        (self.standing)(edition, id)
    }

    fn painting(&self, edition: Edition, variant: &str) -> PaintingLookup {
        (self.painting)(edition, variant)
    }

    fn absent_entity(&self, edition: Edition, id: &str) -> Option<AbsentEntity> {
        (self.absent)(edition, id)
    }
}

/// Tables that declare every id, record no painting and no absent entity, and name no token.
pub const DECLARED: Tables<'static> = Tables {
    standing: &|_, _| IdStanding::Declared,
    painting: &|_, _| PaintingLookup::Unrecorded,
    absent: &|_, _| None,
};

/// [`lowered`], with the resolver's diagnostics ahead of the block-array pass's.
///
/// # Panics
///
/// When `source` does not parse.
pub fn lowered_with_resolver_diagnostics(source: &str) -> BlockArrayIr {
    let ir = ir(source);
    let resolution = resolve(&ir, None);
    let mut out = lower_to_block_array(&ir, &resolution, None);
    let mut combined = resolution.diagnostics;
    combined.append(&mut out.diagnostics);
    out.diagnostics = combined;
    out
}

/// The primaries of the `W_DEFERRED_MEMBER` findings `ir` carries.
pub fn defers(ir: &BlockArrayIr) -> Vec<&str> {
    ir.diagnostics
        .iter()
        .filter(|d| d.code == DiagnosticCode::DeferredMember)
        .map(|d| d.primary.as_str())
        .collect()
}

/// The primaries of the `E_INVALID_MEMBER` findings `ir` carries.
pub fn refusals(ir: &BlockArrayIr) -> Vec<&str> {
    ir.diagnostics
        .iter()
        .filter(|d| d.code == DiagnosticCode::InvalidMember)
        .map(|d| d.primary.as_str())
        .collect()
}

/// Whether `source` lays its walkway rather than skipping it for an unplaceable port.
///
/// # Panics
///
/// When `source` does not parse, or a walkway was neither skipped nor laid.
pub fn walkway_was_laid(source: &str) -> bool {
    let out = lowered(source);
    let skipped = defers(&out)
        .iter()
        .any(|primary| primary.contains("was skipped because port"));
    assert_eq!(
        skipped,
        out.walkways.is_empty(),
        "a walkway that was not skipped has to have been laid",
    );
    !skipped
}

/// Whether two builds match in blocks, placements and walkways, leaving out the source spans the
/// walkways and the diagnostics carry.
pub fn same_build(left: &BlockArrayIr, right: &BlockArrayIr) -> bool {
    let laid = |ir: &BlockArrayIr| -> Vec<(String, Walkway)> {
        ir.walkways
            .iter()
            .map(|(key, walkway)| {
                let walkway = Walkway {
                    span: 0..0,
                    ..walkway.clone()
                };
                (key.to_string(), walkway)
            })
            .collect()
    };
    left.structures == right.structures
        && left.placements == right.placements
        && laid(left) == laid(right)
}

/// The cells of `array` that are not air.
pub fn solid_cells(array: &BlockArray) -> usize {
    array
        .voxels
        .iter()
        .filter(|slot| array.palette.entries[usize::from(slot.0)].builds())
        .count()
}

/// The block state at `(x, y, z)` of `array`.
///
/// # Panics
///
/// When the cell is outside `array`.
pub fn state_at(array: &BlockArray, x: u32, y: u32, z: u32) -> &BlockState {
    let i = array
        .dims
        .index(x, y, z)
        .unwrap_or_else(|| panic!("({x}, {y}, {z}) is outside {:?}", array.dims));
    &array.palette.entries[array.voxels[i].0 as usize]
}

/// The door standing with its lower half at `(x, y, z)` of `array`, as `id[properties]` per half.
///
/// # Panics
///
/// When either cell is outside `array`.
pub fn door_at(array: &BlockArray, x: u32, y: u32, z: u32) -> [String; 2] {
    [y, y + 1].map(|y| {
        let state = state_at(array, x, y, z);
        format!("{}[{}]", state.id, state.properties_text())
    })
}

/// The two halves of a closed oak door facing `facing`, hinged on `hinge`, as [`door_at`] reads.
pub fn oak_door(facing: &str, hinge: &str) -> [String; 2] {
    ["lower", "upper"].map(|half| {
        format!("minecraft:oak_door[facing={facing},half={half},hinge={hinge},open=false]")
    })
}

/// Each chest of `array`, by its cell, as `id[properties]`, in `(x, y, z)` order.
pub fn chests(array: &BlockArray) -> Vec<((u32, u32, u32), String)> {
    blocks_where(array, |id| id.ends_with("chest"))
}

/// Each cell of `array` whose block id `keep` accepts, as `id[properties]` (or a bare `id`), in
/// `(x, y, z)` order.
pub fn blocks_where(
    array: &BlockArray,
    keep: impl Fn(&str) -> bool,
) -> Vec<((u32, u32, u32), String)> {
    let mut found = Vec::new();
    for x in 0..array.dims.x {
        for y in 0..array.dims.y {
            for z in 0..array.dims.z {
                let state = state_at(array, x, y, z);
                if keep(&state.id) {
                    let written = if state.properties.is_empty() {
                        state.id.clone()
                    } else {
                        format!("{}[{}]", state.id, state.properties_text())
                    };
                    found.push(((x, y, z), written));
                }
            }
        }
    }
    found
}

/// The single structure `ir` holds.
///
/// # Panics
///
/// When `ir` holds more or fewer.
pub fn only_structure(ir: &BlockArrayIr) -> &BlockArray {
    assert_eq!(
        ir.structures.len(),
        1,
        "these sources declare exactly one struct",
    );
    ir.structures.values().next().expect("one structure")
}

/// A theme and a complete `def hut` for site fixtures to place.
pub const PRELUDE: &str = "theme plain:\n  \
slot floor -> @oak_planks\n  \
slot wall  -> @cobblestone\n\n\
def hut size=3x3:\n  \
floor id=floor mat_slot=floor\n  \
walls id=walls class=outer mat_slot=wall height=3\n  \
door  id=entry side=front at=center\n\n";

/// [`PRELUDE`] plus a struct whose body is a floor and then `row`.
pub fn struct_with(row: &str) -> String {
    format!("{PRELUDE}struct s size=5x5\n  floor mat_slot=floor\n  {row}\n")
}

/// [`PRELUDE`] plus a site placing `hut`s `anchor` and `peer`, then `row`.
pub fn duo_with(row: &str) -> String {
    format!(
        "{PRELUDE}site duo:\n  place id=anchor use=hut theme=plain at=origin\n  \
         place id=peer use=hut theme=plain east_of=anchor gap=4\n  {row}\n"
    )
}

/// `header` above a one-struct body.
pub fn with_header(header: &str) -> String {
    format!("{header}struct s size=2x2\n  floor mat_slot=f\n")
}

/// [`PRELUDE`] plus a `def` whose body is a floor and then `row`.
pub fn def_with(row: &str) -> String {
    format!("{PRELUDE}def lodge size=5x5:\n  floor mat_slot=floor\n  {row}\n")
}

/// A target on which panes, chests, stairs and trapdoors hold water and no other block does.
pub struct Wet;

impl TargetRegistry for Wet {
    fn lookup(&self, _token: &str) -> Option<BlockState> {
        None
    }

    fn known_tokens(&self) -> Vec<String> {
        Vec::new()
    }

    fn block_ids(&self) -> Option<BlockIdSet<'_>> {
        None
    }

    fn holds_water(&self, state: &BlockState) -> Option<bool> {
        let id = state.id.strip_prefix("minecraft:")?;
        Some(matches!(
            id,
            "glass_pane" | "chest" | "oak_stairs" | "oak_trapdoor"
        ))
    }
}

/// The theme [`bin`] builds under: `wall`, `stone`, `pane` and `step`.
pub const BIN_THEME: &str = "theme t:\n  \
                             slot wall  -> @cobblestone\n  \
                             slot stone -> @stone\n  \
                             slot pane  -> @glass_pane\n  \
                             slot step  -> @oak_stairs\n\n";

/// A 5x4 struct with 2-row cobblestone walls under a flat roof one voxel past them, `members`
/// after the roof; the overhang shifts the footprint's cells one voxel along `x` and `z`.
pub fn bin(members: &str) -> String {
    format!(
        "{BIN_THEME}struct s size=5x4\n  walls mat_slot=wall height=2\n  \
         roof kind=flat mat_slot=wall overhang=1\n  {members}\n"
    )
}

/// Row `y` of `array`, one string per `z`, one character per `x`: `.` air, `_` a structure void,
/// `~` water, `#` cobblestone, `=` stone, `+` oak planks, `p` a pane, `c` a chest, `s` a stair, each
/// upper-case when waterlogged.
///
/// # Panics
///
/// When a cell holds a block with no mark.
pub fn layer(array: &BlockArray, y: u32) -> Vec<String> {
    (0..array.dims.z)
        .map(|z| {
            (0..array.dims.x)
                .map(|x| {
                    let state = state_at(array, x, y, z);
                    let wet = state.properties.get("waterlogged").map(String::as_str);
                    let mark = match state.id.as_str() {
                        "air" | "minecraft:air" => '.',
                        "minecraft:structure_void" => '_',
                        "minecraft:water" => '~',
                        "minecraft:cobblestone" => '#',
                        "minecraft:stone" => '=',
                        "minecraft:oak_planks" => '+',
                        "minecraft:glass_pane" => 'p',
                        "minecraft:chest" => 'c',
                        "minecraft:oak_stairs" | "minecraft:spruce_stairs" => 's',
                        other => {
                            panic!("({x}, {y}, {z}) holds `{other}`, which `layer` has no mark for")
                        }
                    };
                    if wet == Some("true") {
                        mark.to_ascii_uppercase()
                    } else {
                        mark
                    }
                })
                .collect()
        })
        .collect()
}

/// The note on the `W_DEFERRED_MEMBER` of a `window` with `repeat=` above 1 and `sym=true`.
pub const MIRRORED_SERIES: &str = "mirroring a `repeat=` series is reserved for a later \
    extension; write `sym=false` to cut the series unmirrored, or one `window` line with \
    `sym=true` for each window of it";

/// The material tokens a test's packs name, and what each edition reads each block id as.
pub struct Vocabulary {
    tokens: Vec<String>,
    abstract_tokens: Vec<String>,
    readings: Vec<(String, IdReading)>,
}

impl Vocabulary {
    /// A vocabulary naming each of `tokens`, the dotted ones as abstract tokens.
    pub fn of(tokens: &[&str]) -> Self {
        let tokens: Vec<String> = tokens.iter().map(|token| (*token).to_owned()).collect();
        Self {
            abstract_tokens: tokens.iter().filter(|t| t.contains('.')).cloned().collect(),
            tokens,
            readings: Vec::new(),
        }
    }

    /// This vocabulary with `edition` reading the block id `id`, written with its state literal,
    /// as `token`.
    #[must_use]
    pub fn reading(mut self, id: &str, edition: Edition, token: &str) -> Self {
        self.readings.push((
            id.to_owned(),
            IdReading {
                edition,
                token: token.to_owned(),
            },
        ));
        self
    }
}

impl TokenVocabulary for Vocabulary {
    fn names(&self, token: &str) -> bool {
        self.tokens.iter().any(|known| known == token)
    }

    fn abstract_tokens(&self) -> &[String] {
        &self.abstract_tokens
    }

    fn readings(&self, id: &str, states: &IndexMap<String, String>) -> Vec<IdReading> {
        let written = if states.is_empty() {
            id.to_owned()
        } else {
            let pairs: Vec<String> = states.iter().map(|(k, v)| format!("{k}={v}")).collect();
            format!("{id}[{}]", pairs.join(","))
        };
        self.readings
            .iter()
            .filter(|(of, _)| *of == written)
            .map(|(_, reading)| reading.clone())
            .collect()
    }
}

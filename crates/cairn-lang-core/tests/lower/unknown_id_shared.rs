//! `E_UNKNOWN_ID` on a block the Bedrock state map writes only as a block it writes others as too
//! names that block and the material tokens that build it, in place of the nearest spelling
//! (`spec/versioning-editions` "Which registry an unknown ID is unknown to").

use cairn_lang_core::block_array::{
    BlockArrayIr, BlockIdSet, BlockState, DeclaredElsewhere, SharedSpelling, TargetRegistry,
    lower_to_block_array,
};
use cairn_lang_core::{DiagnosticCode, Edition, lower, parse, resolve};
use serde_json::{Value, json};

use crate::common::findings;

/// A pinned `bedrock 2.0` that writes dyed beds, potted plants, heads and banners under ids it
/// shares among them.
struct Sharing {
    ids: Vec<String>,
}

impl Sharing {
    fn new() -> Self {
        let mut ids: Vec<String> = [
            "bed",
            "cyan_quilt",
            "flower_pot",
            "oak_planks",
            "skull",
            "standing_banner",
        ]
        .iter()
        .map(|id| format!("minecraft:{id}"))
        .collect();
        ids.sort();
        Self { ids }
    }
}

/// Each id the fake writes alongside other blocks, the blocks it writes it as, and the tokens that
/// build it.
const SHARED: [(&str, &str, &[&str]); 8] = [
    ("black_bed", "bed", &["bed.black"]),
    ("red_bed", "bed", &["bed.default", "bed.red"]),
    ("lilac_bed", "bed", &["bed.lilac"]),
    ("cyan_bed", "bed", &["bed.cyan"]),
    ("pink_bed", "bed", &["bed.pink"]),
    ("potted_fern", "flower_pot", &[]),
    ("creeper_head", "skull", &[]),
    ("odd_banner", "standing_banner", &["banner.odd"]),
];

impl TargetRegistry for Sharing {
    fn lookup(&self, token: &str) -> Option<BlockState> {
        (token == "quilt.odd").then(|| BlockState::bare("minecraft:black_bed"))
    }

    fn known_tokens(&self) -> Vec<String> {
        vec!["quilt.odd".to_owned()]
    }

    fn block_ids(&self) -> Option<BlockIdSet<'_>> {
        Some(BlockIdSet::new("bedrock 2.0", &self.ids))
    }

    fn aliases_for(&self, id: &str) -> Vec<String> {
        match id {
            "minecraft:creeper_head" => vec!["minecraft:skull".to_owned()],
            "minecraft:cyan_bed" => vec!["minecraft:cyan_quilt".to_owned()],
            _ => Vec::new(),
        }
    }

    fn mapped_spellings(&self, state: &BlockState) -> Vec<BlockState> {
        (state.id == "minecraft:pink_bed")
            .then(|| BlockState::bare("minecraft:bed"))
            .into_iter()
            .collect()
    }

    fn shared_spelling(&self, id: &str) -> Option<SharedSpelling> {
        let (_, block, tokens) = SHARED
            .iter()
            .find(|(shared, ..)| id.strip_prefix("minecraft:") == Some(*shared))?;
        SharedSpelling::new(
            vec![format!("minecraft:{block}")],
            tokens.iter().map(|token| (*token).to_owned()).collect(),
        )
    }

    fn declared_elsewhere(&self, id: &str) -> Option<DeclaredElsewhere> {
        let since = (id == "minecraft:lilac_bed").then(|| "3.0".to_owned());
        DeclaredElsewhere::new(Edition::Bedrock, None, since)
    }
}

fn floored(token: &str) -> String {
    format!("theme t:\n  slot f -> @{token}\n\nstruct s size=3x3\n  floor mat_slot=f\n")
}

fn raw(id: &str) -> String {
    format!("struct s size=3x3\n  raw_block mat={id} at=1,0,1\n")
}

fn lowered(source: &str) -> BlockArrayIr {
    let module = parse(source).unwrap_or_else(|e| panic!("parse failed: {e}\nsource:\n{source}"));
    let ir = lower(&module);
    lower_to_block_array(&ir, &resolve(&ir, None), Some(&Sharing::new()))
}

/// The payload of `out`'s one finding.
fn payload(out: &BlockArrayIr) -> Value {
    assert_eq!(out.diagnostics.len(), 1, "{:#?}", out.diagnostics);
    serde_json::to_value(&out.diagnostics[0].data).expect("the payload serialises")
}

/// The payload of an `authored` finding on `id`, with `more` merged in.
fn authored(id: &str, more: Value) -> Value {
    let mut payload = json!({
        "kind": "unknown_id",
        "id": id,
        "registry": "bedrock 2.0",
        "origin": "authored",
    });
    if let (Some(payload), Value::Object(more)) = (payload.as_object_mut(), more) {
        payload.extend(more);
    }
    payload
}

#[test]
fn a_shared_block_one_token_builds_is_answered_with_that_token_in_its_place() {
    let source = floored("black_bed");
    let out = lowered(&source);
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::UnknownId,
            "@black_bed",
            "`minecraft:black_bed` is not a block in `bedrock 2.0`",
            vec![
                "`bedrock 2.0` writes `minecraft:black_bed` as `minecraft:bed` together with other \
                 blocks, so no block id there names it alone; a `bed` member builds it from the \
                 material token `@bed.black`: write that token in its place",
            ],
        )],
    );
    assert_eq!(
        payload(&out),
        authored("minecraft:black_bed", json!({})),
        "a block written as another is no typo, so nothing near it is suggested",
    );
}

#[test]
fn a_shared_block_two_tokens_build_is_answered_with_either() {
    let source = floored("red_bed");
    let out = lowered(&source);
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::UnknownId,
            "@red_bed",
            "`minecraft:red_bed` is not a block in `bedrock 2.0`",
            vec![
                "`bedrock 2.0` writes `minecraft:red_bed` as `minecraft:bed` together with other \
                 blocks, so no block id there names it alone; a `bed` member builds it from one of \
                 the material tokens `@bed.default`, `@bed.red`: write one of them in its place",
            ],
        )],
    );
    assert_eq!(payload(&out), authored("minecraft:red_bed", json!({})));
}

#[test]
fn a_shared_block_no_token_builds_is_answered_with_the_block_alone() {
    let source = raw("minecraft:potted_fern");
    let out = lowered(&source);
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::UnknownId,
            "minecraft:potted_fern",
            "`minecraft:potted_fern` is not a block in `bedrock 2.0`",
            vec![
                "`bedrock 2.0` writes `minecraft:potted_fern` as `minecraft:flower_pot` together \
                 with other blocks, so no block id there names it alone, and no material token \
                 builds it there",
            ],
        )],
    );
    assert_eq!(payload(&out), authored("minecraft:potted_fern", json!({})));
}

#[test]
fn a_raw_block_that_cannot_build_a_shared_block_is_pointed_at_the_member_that_can() {
    let source = raw("minecraft:black_bed");
    let out = lowered(&source);
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::UnknownId,
            "minecraft:black_bed",
            "`minecraft:black_bed` is not a block in `bedrock 2.0`",
            vec![
                "`bedrock 2.0` writes `minecraft:black_bed` as `minecraft:bed` together with other \
                 blocks, so no block id there names it alone; a raw block cannot build it, but a \
                 `bed` member builds it from the material token `@bed.black`, bound to a theme slot",
            ],
        )],
    );
    assert_eq!(payload(&out), authored("minecraft:black_bed", json!({})));
}

#[test]
fn a_shared_block_no_member_tells_apart_names_the_token_alone() {
    let source = floored("odd_banner");
    let out = lowered(&source);
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::UnknownId,
            "@odd_banner",
            "`minecraft:odd_banner` is not a block in `bedrock 2.0`",
            vec![
                "`bedrock 2.0` writes `minecraft:odd_banner` as `minecraft:standing_banner` \
                 together with other blocks, so no block id there names it alone; the material \
                 token `@banner.odd` builds it: write that token in its place",
            ],
        )],
    );
}

#[test]
fn a_shared_block_the_pack_chose_names_its_token_and_asks_for_no_fix_in_the_source() {
    let source = floored("quilt.odd");
    let out = lowered(&source);
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::UnknownId,
            "@quilt.odd",
            "`minecraft:black_bed` is not a block in `bedrock 2.0`",
            vec![
                "the registry pack maps `@quilt.odd` onto it; the token is fine and the pack's \
                 mapping is not, so this is not a fix you make here",
                "`bedrock 2.0` writes `minecraft:black_bed` as `minecraft:bed` together with other \
                 blocks, so no block id there names it alone; a `bed` member builds it from the \
                 material token `@bed.black`",
            ],
        )],
    );
}

#[test]
fn a_shared_block_a_later_version_writes_names_the_shared_block_then_the_version() {
    let source = floored("lilac_bed");
    let out = lowered(&source);
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::UnknownId,
            "@lilac_bed",
            "`minecraft:lilac_bed` is not a block in `bedrock 2.0`",
            vec![
                "`bedrock 2.0` writes `minecraft:lilac_bed` as `minecraft:bed` together with other \
                 blocks, so no block id there names it alone; a `bed` member builds it from the \
                 material token `@bed.lilac`: write that token in its place",
                "the first target that writes `minecraft:lilac_bed` is bedrock 3.0: build with \
                 `--target 3.0` or another target that writes it, or declare `@requires bedrock \
                 version>=V`, with V the first release that writes it (3.0 at the latest), so a \
                 target that does not write it is refused at the floor",
            ],
        )],
    );
    assert_eq!(
        payload(&out),
        authored("minecraft:lilac_bed", json!({ "since": "3.0" }))
    );
}

#[test]
fn an_alias_that_stands_for_other_blocks_too_is_no_answer() {
    let source = floored("creeper_head");
    let out = lowered(&source);
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::UnknownId,
            "@creeper_head",
            "`minecraft:creeper_head` is not a block in `bedrock 2.0`",
            vec![
                "`bedrock 2.0` writes `minecraft:creeper_head` as `minecraft:skull` together with \
                 other blocks, so no block id there names it alone, and no material token builds \
                 it there",
            ],
        )],
    );
    assert_eq!(
        payload(&out),
        authored("minecraft:creeper_head", json!({})),
        "a quick fix offers no `skull`, which would build a head of no kind",
    );
}

#[test]
fn an_alias_of_its_own_answers_a_shared_block_before_its_tokens() {
    let source = floored("cyan_bed");
    let out = lowered(&source);
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::UnknownId,
            "@cyan_bed",
            "`minecraft:cyan_bed` is not a block in `bedrock 2.0`",
            vec![
                "`bedrock 2.0` spells this block `minecraft:cyan_quilt`, per the registry pack's \
                 alias table",
            ],
        )],
    );
    assert_eq!(
        payload(&out),
        authored(
            "minecraft:cyan_bed",
            json!({ "aliases": ["minecraft:cyan_quilt"] })
        ),
    );
}

#[test]
fn a_state_map_spelling_answers_a_shared_block_before_its_tokens() {
    let source = floored("pink_bed");
    let out = lowered(&source);
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::UnknownId,
            "@pink_bed",
            "`minecraft:pink_bed` is not a block in `bedrock 2.0`",
            vec!["`bedrock 2.0` spells this block `minecraft:bed`, per the Bedrock state map"],
        )],
    );
    assert_eq!(
        payload(&out),
        authored("minecraft:pink_bed", json!({ "mapped": ["minecraft:bed"] })),
    );
}

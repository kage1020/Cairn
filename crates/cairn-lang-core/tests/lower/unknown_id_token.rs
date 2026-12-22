//! `E_UNKNOWN_ID` on a raw block whose canonical token the target's state map writes apart, under
//! an id it declares and a state a raw block cannot name, names that token in place of an alias or
//! the nearest spelling (`spec/materials-themes` "Raw blocks").

use cairn_lang_core::block_array::{
    BlockArrayIr, BlockIdSet, BlockState, DeclaredElsewhere, TargetRegistry, lower_to_block_array,
};
use cairn_lang_core::{DiagnosticCode, Edition, lower, parse, resolve};
use serde_json::{Value, json};

use crate::common::findings;

/// A pinned `bedrock 2.0` that writes mossy stone bricks and tuff bricks as `stonebrick` with a
/// state of its own, and declares a block one edit from the first.
struct Apart {
    ids: Vec<String>,
}

impl Apart {
    fn new() -> Self {
        let mut ids: Vec<String> = ["mossy_stone_brick", "oak_planks", "stonebrick"]
            .iter()
            .map(|id| format!("minecraft:{id}"))
            .collect();
        ids.sort();
        Self { ids }
    }
}

/// The ids whose canonical token the fake writes apart.
const APART: [&str; 2] = ["minecraft:mossy_stone_bricks", "minecraft:tuff_bricks"];

impl TargetRegistry for Apart {
    fn lookup(&self, token: &str) -> Option<BlockState> {
        (token == "brick.mossy").then(|| BlockState::bare("minecraft:mossy_stone_bricks"))
    }

    fn known_tokens(&self) -> Vec<String> {
        vec!["brick.mossy".to_owned()]
    }

    fn block_ids(&self) -> Option<BlockIdSet<'_>> {
        Some(BlockIdSet::new("bedrock 2.0", &self.ids))
    }

    fn aliases_for(&self, id: &str) -> Vec<String> {
        if APART.contains(&id) {
            vec!["minecraft:stonebrick".to_owned()]
        } else {
            Vec::new()
        }
    }

    fn respelled(&self, state: &BlockState) -> Option<BlockState> {
        APART.contains(&state.id.as_str()).then(|| state.clone())
    }

    fn declared_elsewhere(&self, id: &str) -> Option<DeclaredElsewhere> {
        let since = (id == "minecraft:tuff_bricks").then(|| "3.0".to_owned());
        DeclaredElsewhere::new(Edition::Bedrock, None, since)
    }
}

fn lowered(source: &str) -> BlockArrayIr {
    let module = parse(source).unwrap_or_else(|e| panic!("parse failed: {e}\nsource:\n{source}"));
    let ir = lower(&module);
    lower_to_block_array(&ir, &resolve(&ir, None), Some(&Apart::new()))
}

fn raw(id: &str) -> String {
    format!("struct s size=3x3\n  raw_block mat={id} at=1,0,1\n")
}

/// The payload of `out`'s one finding.
fn payload(out: &BlockArrayIr) -> Value {
    assert_eq!(out.diagnostics.len(), 1, "{:#?}", out.diagnostics);
    serde_json::to_value(&out.diagnostics[0].data).expect("the payload serialises")
}

#[test]
fn a_raw_block_whose_token_the_target_writes_apart_is_answered_with_the_token_alone() {
    let source = raw("minecraft:mossy_stone_bricks");
    let out = lowered(&source);
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::UnknownId,
            "minecraft:mossy_stone_bricks",
            "`minecraft:mossy_stone_bricks` is not a block in `bedrock 2.0`",
            vec![
                "the canonical token `@mossy_stone_bricks` writes this block at `bedrock 2.0`, \
                 where a raw block cannot: bind it to a theme slot instead",
            ],
        )],
    );
    assert_eq!(
        payload(&out),
        json!({
            "kind": "unknown_id",
            "id": "minecraft:mossy_stone_bricks",
            "registry": "bedrock 2.0",
            "origin": "authored",
        }),
        "the alias names the block the token is written under, which without its state is \
         another block, and the block one edit away is no answer either",
    );
}

#[test]
fn a_raw_block_whose_token_the_target_writes_apart_names_the_versions_that_write_its_id() {
    let source = raw("minecraft:tuff_bricks");
    let out = lowered(&source);
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::UnknownId,
            "minecraft:tuff_bricks",
            "`minecraft:tuff_bricks` is not a block in `bedrock 2.0`",
            vec![
                "the canonical token `@tuff_bricks` writes this block at `bedrock 2.0`, where a \
                 raw block cannot: bind it to a theme slot instead",
                "the first target that writes `minecraft:tuff_bricks` is bedrock 3.0: build with \
                 `--target 3.0` or another target that writes it, or declare `@requires bedrock \
                 version>=V`, with V the first release that writes it (3.0 at the latest), so a \
                 target that does not write it is refused at the floor",
            ],
        )],
    );
}

#[test]
fn a_catalog_token_mapped_onto_a_block_its_canonical_token_writes_is_the_packs_to_fix() {
    let source = "theme t:\n  slot f -> @brick.mossy\n\nstruct s size=3x3\n  floor mat_slot=f\n";
    let out = lowered(source);
    assert_eq!(
        findings(source, &out),
        [(
            DiagnosticCode::UnknownId,
            "@brick.mossy",
            "`minecraft:mossy_stone_bricks` is not a block in `bedrock 2.0`",
            vec![
                "the registry pack maps `@brick.mossy` onto it; the token is fine and the pack's \
                 mapping is not, so this is not a fix you make here",
            ],
        )],
    );
}

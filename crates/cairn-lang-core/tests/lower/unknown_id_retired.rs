//! `E_UNKNOWN_ID` on an id only releases older than any target used names what the target calls the
//! blocks it named, in place of the nearest spelling (`spec/versioning-editions` "Which registry an
//! unknown ID is unknown to").

use cairn_lang_core::block_array::{
    BlockArrayIr, BlockIdSet, BlockState, TargetRegistry, lower_to_block_array,
};
use cairn_lang_core::{DiagnosticCode, lower, parse, resolve};
use serde_json::{Value, json};

use crate::common::findings;

/// A pinned `java 2.0` declaring blocks one edit from the retired `grass`, `wool` and `slate`.
struct Retired {
    ids: Vec<String>,
}

impl Retired {
    fn new() -> Self {
        let mut ids: Vec<String> = ["glass", "grass_block", "red_wool", "short_grass", "slat"]
            .iter()
            .map(|id| format!("minecraft:{id}"))
            .collect();
        ids.sort();
        Self { ids }
    }
}

impl TargetRegistry for Retired {
    fn lookup(&self, _token: &str) -> Option<BlockState> {
        None
    }

    fn known_tokens(&self) -> Vec<String> {
        Vec::new()
    }

    fn block_ids(&self) -> Option<BlockIdSet<'_>> {
        Some(BlockIdSet::new("java 2.0", &self.ids))
    }

    fn retired_spellings(&self, id: &str) -> Option<Vec<String>> {
        let spellings: &[&str] = match id {
            "minecraft:grass" => &["minecraft:grass_block", "minecraft:short_grass"],
            "minecraft:wool" => &["minecraft:red_wool"],
            "minecraft:slate" => &[],
            _ => return None,
        };
        Some(spellings.iter().map(|id| (*id).to_owned()).collect())
    }
}

fn lowered(source: &str) -> BlockArrayIr {
    let module = parse(source).unwrap_or_else(|e| panic!("parse failed: {e}\nsource:\n{source}"));
    let ir = lower(&module);
    lower_to_block_array(&ir, &resolve(&ir, None), Some(&Retired::new()))
}

/// The one finding on `source`, which writes `written`, with its note and its payload.
fn assert_refused(source: &str, written: &str, id: &str, note: &str, payload: &Value) {
    let out = lowered(source);
    let primary = format!("`{id}` is not a block in `java 2.0`");
    assert_eq!(
        findings(source, &out),
        [(
            DiagnosticCode::UnknownId,
            written,
            primary.as_str(),
            vec![note],
        )],
        "{source}",
    );
    let data = serde_json::to_value(&out.diagnostics[0].data).expect("the payload serialises");
    assert_eq!(&data, payload, "{source}");
}

#[test]
fn a_retired_id_is_answered_with_every_block_it_named() {
    let note = "only releases older than any target used `minecraft:grass`, and the blocks it named \
                are `minecraft:grass_block`, `minecraft:short_grass` in `java 2.0`";
    let payload = json!({
        "kind": "unknown_id",
        "id": "minecraft:grass",
        "registry": "java 2.0",
        "origin": "authored",
        "retired": true,
        "aliases": ["minecraft:grass_block", "minecraft:short_grass"],
    });
    assert_refused(
        "theme t:\n  slot f -> @grass\n\nstruct s size=3x3\n  floor mat_slot=f\n",
        "@grass",
        "minecraft:grass",
        note,
        &payload,
    );
    assert_refused(
        "struct s size=3x3\n  raw_block mat=minecraft:grass at=1,0,1\n",
        "minecraft:grass",
        "minecraft:grass",
        note,
        &payload,
    );
}

#[test]
fn a_retired_id_that_named_one_block_is_answered_with_it() {
    assert_refused(
        "struct s size=3x3\n  raw_block mat=minecraft:wool at=1,0,1\n",
        "minecraft:wool",
        "minecraft:wool",
        "only releases older than any target used `minecraft:wool`, and the block it named is \
         `minecraft:red_wool` in `java 2.0`",
        &json!({
            "kind": "unknown_id",
            "id": "minecraft:wool",
            "registry": "java 2.0",
            "origin": "authored",
            "retired": true,
            "aliases": ["minecraft:red_wool"],
        }),
    );
}

#[test]
fn a_retired_id_the_target_has_no_block_for_is_answered_with_none() {
    assert_refused(
        "struct s size=3x3\n  raw_block mat=minecraft:slate at=1,0,1\n",
        "minecraft:slate",
        "minecraft:slate",
        "only releases older than any target used `minecraft:slate`, and no id in `java 2.0` \
         replaces it; pick a block this target has",
        &json!({
            "kind": "unknown_id",
            "id": "minecraft:slate",
            "registry": "java 2.0",
            "origin": "authored",
            "retired": true,
        }),
    );
}

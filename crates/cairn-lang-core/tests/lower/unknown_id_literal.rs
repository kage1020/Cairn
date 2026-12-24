//! `E_UNKNOWN_ID` on an id with a state literal carries the written pairs each block it names does
//! not take, so a quick-fix can leave them out (`spec/lint` "Machine-readable payload").

use cairn_lang_core::block_array::{
    BlockIdSet, BlockState, DomainFault, OutOfDomain, StateDomain, TargetRegistry,
    lower_to_block_array,
};
use cairn_lang_core::{lower, parse, resolve};
use serde_json::{Value, json};

/// A pinned `java 2.0` whose `oak_log` takes `axis`, whose `brick` takes no state, and which read
/// as a token gives `oak_log` a `skin` too.
struct Stated {
    ids: Vec<String>,
}

impl Stated {
    fn new() -> Self {
        Self {
            ids: vec!["minecraft:brick".to_owned(), "minecraft:oak_log".to_owned()],
        }
    }

    fn outside(state: &BlockState, taken: &[&str]) -> StateDomain {
        let properties = if state.id == "minecraft:oak_log" {
            taken
        } else {
            &[]
        };
        StateDomain::Checked(
            state
                .properties
                .iter()
                .filter(|(key, _)| !properties.contains(&key.as_str()))
                .map(|(key, value)| OutOfDomain {
                    key: key.clone(),
                    value: value.clone(),
                    fault: DomainFault::UnknownProperty {
                        properties: properties.iter().map(|key| (*key).to_owned()).collect(),
                    },
                    valid_at: Vec::new(),
                })
                .collect(),
        )
    }
}

impl TargetRegistry for Stated {
    fn lookup(&self, token: &str) -> Option<BlockState> {
        (token == "beam.old").then(|| BlockState {
            id: "minecraft:old_log".to_owned(),
            properties: [("skin".to_owned(), "bark".to_owned())]
                .into_iter()
                .collect(),
        })
    }

    fn known_tokens(&self) -> Vec<String> {
        vec!["beam.old".to_owned()]
    }

    fn block_ids(&self) -> Option<BlockIdSet<'_>> {
        Some(BlockIdSet::new("java 2.0", &self.ids))
    }

    fn aliases_for(&self, id: &str) -> Vec<String> {
        if id == "minecraft:timber" {
            self.ids.clone()
        } else {
            Vec::new()
        }
    }

    fn state_domain(&self, state: &BlockState) -> StateDomain {
        Self::outside(state, &["axis"])
    }

    fn token_state_domain(&self, state: &BlockState) -> StateDomain {
        Self::outside(state, &["axis", "skin"])
    }
}

/// The payload of the one finding on a floor bound to `written`, or on a raw block of it.
fn payload(written: &str) -> Value {
    let source = if written.starts_with('@') {
        format!("theme t:\n  slot f -> {written}\n\nstruct s size=3x3\n  floor mat_slot=f\n")
    } else {
        format!("struct s size=3x3\n  raw_block mat={written} at=1,0,1\n")
    };
    let module = parse(&source).unwrap_or_else(|e| panic!("parse failed: {e}\nsource:\n{source}"));
    let ir = lower(&module);
    let out = lower_to_block_array(&ir, &resolve(&ir, None), Some(&Stated::new()));
    assert_eq!(out.diagnostics.len(), 1, "{:#?}", out.diagnostics);
    serde_json::to_value(&out.diagnostics[0].data).expect("the payload serialises")
}

#[test]
fn each_alias_names_the_written_pairs_it_does_not_take() {
    let refused = |refused: Value| {
        json!({
            "kind": "unknown_id",
            "id": "minecraft:timber",
            "registry": "java 2.0",
            "origin": "authored",
            "aliases": ["minecraft:brick", "minecraft:oak_log"],
            "refused": refused,
        })
    };
    assert_eq!(
        payload("@timber[axis=x,skin=bark]"),
        refused(json!({ "minecraft:brick": ["axis=x", "skin=bark"] })),
        "a token is read as its own block's states",
    );
    assert_eq!(
        payload("minecraft:timber[axis=x,skin=bark]"),
        refused(json!({
            "minecraft:brick": ["axis=x", "skin=bark"],
            "minecraft:oak_log": ["skin=bark"],
        })),
        "a raw block as every block written under the id",
    );
}

#[test]
fn the_nearest_id_names_the_written_pairs_it_does_not_take() {
    assert_eq!(
        payload("@bricj[axis=x]"),
        json!({
            "kind": "unknown_id",
            "id": "minecraft:bricj",
            "registry": "java 2.0",
            "origin": "authored",
            "suggestion": "minecraft:brick",
            "refused": { "minecraft:brick": ["axis=x"] },
        }),
    );
}

#[test]
fn no_pair_is_refused_where_every_one_is_taken_or_the_line_wrote_none() {
    let nearest = |id: &str, written: &str| {
        assert_eq!(
            payload(written),
            json!({
                "kind": "unknown_id",
                "id": id,
                "registry": "java 2.0",
                "origin": "authored",
                "suggestion": "minecraft:oak_log",
            }),
            "{written}",
        );
    };
    nearest("minecraft:oak_lgo", "@oak_lgo[axis=x]");
    nearest("minecraft:oak_lgo", "@oak_lgo");
    assert_eq!(
        payload("@beam.old"),
        json!({
            "kind": "unknown_id",
            "id": "minecraft:old_log",
            "registry": "java 2.0",
            "origin": "catalog",
            "token": "beam.old",
            "suggestion": "minecraft:oak_log",
        }),
        "the pack wrote the pair, not the line",
    );
}

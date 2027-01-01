//! The canonical spelling of a Bedrock entry: which states a line needs, in hand-built packs, and
//! every entry the built-in Bedrock pack writes for a family's whole state, at every version it
//! maps, read back by its spelling.

use std::sync::OnceLock;

use cairn_lang_core::Edition;
use cairn_lang_core::block_array::{BlockState, TargetRegistry};
use indexmap::IndexMap;
use serde_json::json;

use super::{CanonicalSpelling, MOST_SEARCHED, NoCanonicalSpelling, subsets};
use crate::registry::blocks::{BlocksCatalog, BlocksIndex, StateValue};
use crate::registry::builtin_pack;
use crate::registry::states::{
    BedrockForm, ConstantRow, FamilyRow, LookupRow, RuleRow, SensitivityCatalog, StateMapIndex,
    StateRefusal, StatesCatalog,
};

/// One entry a version's map writes for some family's whole state.
struct Entry {
    version: String,
    form: BedrockForm,
    spelling: Result<CanonicalSpelling, NoCanonicalSpelling>,
    /// Whether it has no spelling though the line of a whole state the map writes as it, spelled
    /// whole with an id the version declares, its Java block's or the entry's, writes it.
    unspelled_but_written: bool,
}

/// Each entry the built-in Bedrock pack writes for a family's whole state, once per version, with
/// its canonical spelling there.
fn entries() -> &'static [Entry] {
    static ENTRIES: OnceLock<Vec<Entry>> = OnceLock::new();
    ENTRIES.get_or_init(|| {
        let pack = builtin_pack(Edition::Bedrock);
        let index = pack
            .states()
            .expect("the built-in Bedrock pack maps states");
        let mut out = Vec::new();
        for (version, map) in &index.by_version {
            let states = index.at(version).expect("a version the index maps");
            let view = pack.view(Some(version));
            let ids = view.block_ids().expect("a pinned id table");
            // Per entry, each whole state that writes it, spelled with its Java id and the entry's.
            let mut written: IndexMap<String, (BedrockForm, Vec<[BlockState; 2]>)> =
                IndexMap::new();
            for (java, forms) in &map.from {
                for (bedrock, at) in forms {
                    let family = &index.families[*at];
                    for full in whole_states(&family.java) {
                        let form = states.form(bedrock, java, family, &full, &full);
                        let lines = [java, bedrock].map(|id| BlockState {
                            id: id.clone(),
                            properties: full.clone(),
                        });
                        written
                            .entry(key(&form))
                            .or_insert((form, Vec::new()))
                            .1
                            .push(lines);
                    }
                }
            }
            for (form, lines) in written.into_values() {
                let spelling =
                    states.canonical_spelling(&form.id, &form.states, form.waterlogged, |id| {
                        ids.contains(id)
                    });
                let unspelled_but_written = spelling.is_err()
                    && lines
                        .iter()
                        .flatten()
                        .any(|line| ids.contains(&line.id) && writes(&states.resolve(line), &form));
                out.push(Entry {
                    version: version.clone(),
                    form,
                    spelling,
                    unspelled_but_written,
                });
            }
        }
        out
    })
}

/// Every whole state of a block with the properties `java`, each holding the values given.
fn whole_states(java: &IndexMap<String, Vec<String>>) -> Vec<IndexMap<String, String>> {
    let mut out = vec![IndexMap::new()];
    for (key, held) in java {
        out = out
            .into_iter()
            .flat_map(|state| {
                held.iter().map(move |value| {
                    let mut next = state.clone();
                    next.insert(key.clone(), value.clone());
                    next
                })
            })
            .collect();
    }
    out
}

/// `form` as one entry is told from another: its id, its states sorted and its water layer.
fn key(form: &BedrockForm) -> String {
    let mut states = form.states.clone();
    states.sort_by(|(a, _), (b, _)| a.cmp(b));
    format!("{}{states:?} water={}", form.id, form.waterlogged)
}

/// Whether `resolved` is the entry `form`.
fn writes(resolved: &Result<BedrockForm, StateRefusal>, form: &BedrockForm) -> bool {
    resolved.as_ref().is_ok_and(|got| key(got) == key(form))
}

/// `spelling` with `properties` of its state alone.
fn spelled_with(spelling: &CanonicalSpelling, properties: &[&String]) -> BlockState {
    BlockState {
        id: spelling.state.id.clone(),
        properties: spelling
            .state
            .properties
            .iter()
            .filter(|(key, _)| properties.contains(key))
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect(),
    }
}

/// The properties of `spelling` a line writes: each needed one, and each other read and off its
/// default.
fn written_keys(spelling: &CanonicalSpelling) -> Vec<&String> {
    spelling
        .state
        .properties
        .iter()
        .filter(|(key, value)| {
            spelling.needed.contains(key)
                || (!spelling.unread.contains(key) && spelling.defaults.get(*key) != Some(value))
        })
        .map(|(key, _)| key)
        .collect()
}

#[test]
#[ignore = "slow: every entry of the built-in Bedrock pack at every version"]
fn every_entry_a_whole_line_writes_has_a_canonical_spelling_whose_line_writes_it() {
    let pack = builtin_pack(Edition::Bedrock);
    let mut failures = Vec::new();
    let mut spelled = 0;
    for entry in entries() {
        let label = format!("{} {}", entry.version, key(&entry.form));
        if entry.unspelled_but_written {
            failures.push(format!(
                "{label}: no canonical spelling, though a whole line writes it"
            ));
        }
        if entry.spelling == Err(NoCanonicalSpelling::NoState) {
            failures.push(format!("{label}: no state, though a whole state writes it"));
        }
        let Ok(spelling) = &entry.spelling else {
            continue;
        };
        spelled += 1;
        let states = pack.states_at(&entry.version).expect("a version it maps");
        let line = spelled_with(spelling, &written_keys(spelling));
        let resolved = states.resolve(&line);
        if !writes(&resolved, &entry.form) {
            failures.push(format!("{label}: {line:?} writes {resolved:?}"));
        }
    }
    assert!(spelled > 0, "no entry has a canonical spelling");
    assert_eq!(failures, Vec::<String>::new());
}

#[test]
#[ignore = "slow: every entry of the built-in Bedrock pack at every version"]
fn the_needed_states_are_the_first_of_the_fewest_whose_line_writes_the_entry() {
    let pack = builtin_pack(Edition::Bedrock);
    let mut failures = Vec::new();
    let mut needing = 0;
    for entry in entries() {
        let Some(spelling) = entry
            .spelling
            .as_ref()
            .ok()
            .filter(|s| !s.needed.is_empty())
        else {
            continue;
        };
        needing += 1;
        let states = pack.states_at(&entry.version).expect("a version it maps");
        let kept: Vec<&String> = written_keys(spelling)
            .into_iter()
            .filter(|key| !spelling.needed.contains(key))
            .collect();
        let left_out: Vec<&String> = spelling
            .state
            .properties
            .keys()
            .filter(|key| !kept.contains(key))
            .collect();
        let needed: Vec<usize> = (0..left_out.len())
            .filter(|&i| spelling.needed.contains(left_out[i]))
            .collect();
        let earlier = subsets(left_out.len())
            .take(1 << MOST_SEARCHED)
            .take_while(|set| *set != needed);
        for set in earlier {
            let chosen: Vec<&String> = set.iter().map(|&i| left_out[i]).collect();
            let line = spelled_with(spelling, &[kept.as_slice(), &chosen].concat());
            if writes(&states.resolve(&line), &entry.form) {
                failures.push(format!(
                    "{} {}: {line:?} writes it before the needed {:?}",
                    entry.version,
                    key(&entry.form),
                    spelling.needed
                ));
            }
        }
    }
    assert!(needing > 0, "no entry needs a state at its default");
    assert_eq!(failures, Vec::<String>::new());
}

/// A pack mapping each Java block of `blocks` onto Bedrock's `post` at 1.0, given as its id, the
/// `kind` it is written at, and its properties in order, each holding only `a`.
fn posts(blocks: &[(&str, i64, Vec<&str>)]) -> StateMapIndex {
    let families = blocks
        .iter()
        .map(|(java, kind, properties)| FamilyRow {
            mc_versions: vec!["1.0".to_owned()],
            ids: vec![if *java == "post" {
                "post".to_owned()
            } else {
                format!("post={java}")
            }],
            java: properties
                .iter()
                .map(|p| ((*p).to_owned(), vec!["a".to_owned()]))
                .collect(),
            defaults: properties
                .iter()
                .map(|p| ((*p).to_owned(), "a".to_owned()))
                .collect(),
            states: IndexMap::from([(
                "kind".to_owned(),
                RuleRow::Constant(ConstantRow {
                    value: StateValue::Int(*kind),
                }),
            )]),
            dropped: Vec::new(),
        })
        .collect();
    post_index(families, &json!({ "kind": [0, 1] }))
}

/// A pack mapping Java `post` onto Bedrock's at 1.0 as [`wide_family`] does.
fn wide_post(n: usize) -> StateMapIndex {
    let states: serde_json::Map<String, serde_json::Value> =
        (0..n).map(|i| (format!("s{i}"), json!([0, 1]))).collect();
    post_index(vec![wide_family(n)], &serde_json::Value::Object(states))
}

/// Java `post` mapped onto Bedrock's at 1.0, with the properties `p0` to `p<n - 1>`, each holding
/// `a` and `b` and read alone by the Bedrock state of its number, which is 0 at `a`.
fn wide_family(n: usize) -> FamilyRow {
    let keys: Vec<String> = (0..n).map(|i| format!("p{i}")).collect();
    FamilyRow {
        mc_versions: vec!["1.0".to_owned()],
        ids: vec!["post".to_owned()],
        java: keys
            .iter()
            .map(|key| (key.clone(), vec!["a".to_owned(), "b".to_owned()]))
            .collect(),
        defaults: keys
            .iter()
            .map(|key| (key.clone(), "a".to_owned()))
            .collect(),
        states: keys
            .iter()
            .enumerate()
            .map(|(i, key)| {
                let map = IndexMap::from([
                    ("a".to_owned(), StateValue::Int(0)),
                    ("b".to_owned(), StateValue::Int(1)),
                ]);
                let reads = vec![key.clone()];
                (format!("s{i}"), RuleRow::Lookup(LookupRow { reads, map }))
            })
            .collect(),
        dropped: Vec::new(),
    }
}

/// The map of `families` at 1.0 over a Bedrock pack whose one block, `post`, takes `states`.
fn post_index(families: Vec<FamilyRow>, states: &serde_json::Value) -> StateMapIndex {
    let states_catalog = StatesCatalog {
        schema_version: 1,
        namespace: "minecraft".to_owned(),
        refused: IndexMap::new(),
        in_water: Vec::new(),
        families,
    };
    let sensitivity = SensitivityCatalog {
        schema_version: 1,
        namespace: "minecraft".to_owned(),
        dropped_states: IndexMap::new(),
    };
    let blocks: BlocksCatalog = serde_json::from_value(json!({
        "schema_version": 2,
        "namespace": "minecraft",
        "base": { "mc_version": "1.0", "blocks": { "post": states } }
    }))
    .expect("the fixture's blocks parse");
    let blocks =
        BlocksIndex::from_catalog(blocks, Edition::Bedrock).expect("the fixture's blocks fold");
    StateMapIndex::from_catalogs(states_catalog, sensitivity, &blocks).expect("the fixture loads")
}

/// The canonical spelling of `post` with `states` in `index`, at 1.0, where `declares` takes ids.
fn post_with(
    index: &StateMapIndex,
    states: &[(String, StateValue)],
    declares: impl Fn(&str) -> bool,
) -> Result<CanonicalSpelling, NoCanonicalSpelling> {
    index
        .at("1.0")
        .expect("the fixture maps 1.0")
        .canonical_spelling("minecraft:post", states, false, declares)
}

/// The canonical spelling of `post` at `kind` 1 in `index`, which declares no other id.
fn post_spelling(index: &StateMapIndex) -> Result<CanonicalSpelling, NoCanonicalSpelling> {
    post_with(index, &[("kind".to_owned(), StateValue::Int(1))], |id| {
        id == "minecraft:post"
    })
}

/// `minecraft:post` with each of `keys` at `a`, and those defaults.
fn post_at_a(keys: &[&str]) -> (BlockState, IndexMap<String, String>) {
    let properties: IndexMap<String, String> = keys
        .iter()
        .map(|key| ((*key).to_owned(), "a".to_owned()))
        .collect();
    let state = BlockState {
        id: "minecraft:post".to_owned(),
        properties: properties.clone(),
    };
    (state, properties)
}

fn names(keys: &[&str]) -> Vec<String> {
    keys.iter().map(|key| (*key).to_owned()).collect()
}

#[test]
fn of_states_that_each_pick_the_block_alone_the_first_in_its_order_is_needed() {
    let index = posts(&[("post", 0, vec![]), ("tall_post", 1, vec!["q", "p"])]);
    let (state, defaults) = post_at_a(&["q", "p"]);
    assert_eq!(
        post_spelling(&index),
        Ok(CanonicalSpelling {
            state,
            defaults,
            unread: names(&["q", "p"]),
            needed: names(&["q"]),
            waterlogged: false,
        })
    );
}

#[test]
fn past_the_sets_searched_a_line_needs_every_state_it_leaves_out() {
    let keys: Vec<String> = (0..13).map(|i| format!("p{i}")).collect();
    let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
    let shorts: Vec<String> = (0..7).map(|k| format!("short_post_{k}")).collect();
    // Each short post lacks one of `p0` to `p6`, so only a line naming all seven is the tall post,
    // and the 4096 sets searched of thirteen properties are those of at most six.
    let mut blocks = vec![("tall_post", 1, keys.clone())];
    for (k, short) in shorts.iter().enumerate() {
        let mut lacking = keys.clone();
        lacking.remove(k);
        blocks.push((short, 0, lacking));
    }
    let (state, defaults) = post_at_a(&keys);
    assert_eq!(
        post_spelling(&posts(&blocks)),
        Ok(CanonicalSpelling {
            state,
            defaults,
            unread: names(&keys),
            needed: names(&keys),
            waterlogged: false,
        })
    );
}

#[test]
fn a_block_whose_read_values_take_more_combinations_than_are_searched_is_unsearched() {
    let entry = |n: usize| -> Vec<(String, StateValue)> {
        (0..n)
            .map(|i| (format!("s{i}"), StateValue::Int(1)))
            .collect()
    };
    let declares = |id: &str| id == "minecraft:post";
    let keys: Vec<String> = (0..16).map(|i| format!("p{i}")).collect();
    assert_eq!(
        post_with(&wide_post(16), &entry(16), declares).map(|spelling| spelling.state),
        Ok(BlockState {
            id: "minecraft:post".to_owned(),
            properties: keys.into_iter().map(|key| (key, "b".to_owned())).collect(),
        })
    );
    let past = wide_post(17);
    assert_eq!(
        post_with(&past, &entry(17), declares),
        Err(NoCanonicalSpelling::Unsearched {
            java: "minecraft:post".to_owned()
        })
    );
    assert_eq!(
        post_with(&past, &entry(16), declares),
        Err(NoCanonicalSpelling::NoState)
    );
}

#[test]
fn a_state_written_as_the_entry_under_ids_the_target_does_not_declare_is_undeclared() {
    let index = posts(&[("tall_post", 1, vec![])]);
    assert_eq!(
        post_with(&index, &[("kind".to_owned(), StateValue::Int(1))], |_| {
            false
        }),
        Err(NoCanonicalSpelling::Undeclared {
            ids: vec![
                "minecraft:tall_post".to_owned(),
                "minecraft:post".to_owned()
            ]
        })
    );
}

/// A pack mapping onto `post` at 1.0, whose states `s0` to `s16` each take 0 and 1: Java
/// `huge_post`, too wide to search, then each block of `constant`, given as its id and properties,
/// each holding only `a`, which writes every state at 1.
fn crowded_post(constant: &[(&str, Vec<&str>)]) -> StateMapIndex {
    let mut huge = wide_family(17);
    huge.ids = vec!["post=huge_post".to_owned()];
    let mut families = vec![huge];
    families.extend(constant.iter().map(|(java, properties)| {
        FamilyRow {
            mc_versions: vec!["1.0".to_owned()],
            ids: vec![format!("post={java}")],
            java: properties
                .iter()
                .map(|p| ((*p).to_owned(), vec!["a".to_owned()]))
                .collect(),
            defaults: properties
                .iter()
                .map(|p| ((*p).to_owned(), "a".to_owned()))
                .collect(),
            states: (0..17)
                .map(|i| {
                    let one = RuleRow::Constant(ConstantRow {
                        value: StateValue::Int(1),
                    });
                    (format!("s{i}"), one)
                })
                .collect(),
            dropped: Vec::new(),
        }
    }));
    let states: serde_json::Map<String, serde_json::Value> =
        (0..17).map(|i| (format!("s{i}"), json!([0, 1]))).collect();
    post_index(families, &serde_json::Value::Object(states))
}

/// `tall_post` and `tower_post` are as near their defaults, and the first in the map wins.
#[test]
fn the_nearest_state_found_says_why_it_is_not_written_over_a_block_not_searched() {
    let index = crowded_post(&[("tall_post", vec![]), ("tower_post", vec!["p"])]);
    let ones: Vec<(String, StateValue)> = (0..17)
        .map(|i| (format!("s{i}"), StateValue::Int(1)))
        .collect();
    assert_eq!(
        post_with(&index, &ones, |_| false),
        Err(NoCanonicalSpelling::Undeclared {
            ids: vec![
                "minecraft:tall_post".to_owned(),
                "minecraft:post".to_owned()
            ]
        })
    );
    let alone = crowded_post(&[("tall_post", vec![])]);
    assert_eq!(
        post_with(&alone, &ones, |id| id == "minecraft:post"),
        Err(NoCanonicalSpelling::JavaUndeclared {
            java: "minecraft:tall_post".to_owned(),
            line: Box::new(BlockState::bare("minecraft:post")),
            written: Box::new(Ok(BedrockForm {
                id: "minecraft:post".to_owned(),
                states: Vec::new(),
                waterlogged: false,
                dropped: Vec::new(),
                rederived: Vec::new(),
                in_entity: None,
            })),
        })
    );
}

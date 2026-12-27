//! Another edition's spelling of a block, which `E_UNKNOWN_ID` answers from the Bedrock state map,
//! and the blocks only Bedrock declares, which the Java pack answers one way or another
//! (`spec/versioning-editions` "Which registry an unknown ID is unknown to").

use std::collections::BTreeSet;

use cairn_lang_core::block_array::{BlockState, TargetRegistry};
use cairn_lang_core::check::DiagnosticData;
use cairn_lang_core::{DiagnosticCode, Edition};
use cairn_lang_formats::registry::builtin_pack;
use indexmap::IndexMap;

use crate::common::{latest, lower_source, supported_versions};

/// Blocks Bedrock 1.26.60 adds from a drop no Java version the pack carries has reached yet.
const AHEAD_OF_JAVA: [&str; 3] = [
    "minecraft:disc_press",
    "minecraft:ice_crystal",
    "minecraft:icicle",
];

/// Each finding's code, the source text it points at, its primary message and its notes.
fn findings<'s>(
    source: &'s str,
    edition: Edition,
    version: &str,
) -> Vec<(DiagnosticCode, &'s str, String, Vec<String>)> {
    lower_source(source, edition, Some(version))
        .diagnostics
        .into_iter()
        .map(|d| {
            let notes = d.notes.into_iter().map(|note| note.message).collect();
            (d.code, &source[d.span], d.primary, notes)
        })
        .collect()
}

/// A finding's code, the source text it points at, its primary message, its notes and its payload.
type FindingWithData<'s> = (
    DiagnosticCode,
    &'s str,
    String,
    Vec<String>,
    Option<DiagnosticData>,
);

/// Each finding as a [`FindingWithData`].
fn findings_with_data<'s>(
    source: &'s str,
    edition: Edition,
    version: &str,
) -> Vec<FindingWithData<'s>> {
    lower_source(source, edition, Some(version))
        .diagnostics
        .into_iter()
        .map(|d| {
            let notes = d.notes.into_iter().map(|note| note.message).collect();
            (d.code, &source[d.span], d.primary, notes, d.data)
        })
        .collect()
}

/// The payload of an `E_UNKNOWN_ID` the author wrote, on an id that no table answers with a block,
/// and that the edition writes from `since` on.
fn unanswered(id: &str, registry: &str, since: Option<&str>) -> DiagnosticData {
    DiagnosticData::UnknownId {
        id: id.to_owned(),
        registry: registry.to_owned(),
        origin: "authored".to_owned(),
        token: None,
        suggestion: None,
        aliases: Vec::new(),
        retired: false,
        refused: Vec::new(),
        mapped: Vec::new(),
        since: since.map(str::to_owned),
        until: None,
        declared_by: None,
    }
}

/// A raw block `mat` with stone under it and a wall to its south, which a wall torch facing north
/// hangs on.
fn on_a_wall(mat: &str) -> String {
    format!(
        "struct wt size=3x3\n  \
         raw_fill mat=minecraft:stone from=0,0,0 to=2,0,2 origin=imported\n  \
         raw_fill mat=minecraft:stone from=0,1,2 to=2,1,2 origin=imported\n  \
         raw_block mat={mat} at=0,1,1 origin=imported\n"
    )
}

#[test]
fn a_java_id_bedrock_writes_under_another_is_answered_with_that_id_and_the_lines_states() {
    let pack = builtin_pack(Edition::Bedrock);
    for version in supported_versions(pack) {
        for (wrote, spelled) in [
            (
                "minecraft:redstone_wall_torch[facing=north,lit=false]",
                "minecraft:unlit_redstone_torch[facing=north,lit=false]",
            ),
            // A bare `redstone_torch` is the standing torch, so the answer spells every state.
            (
                "minecraft:redstone_wall_torch",
                "minecraft:redstone_torch[facing=north,lit=true]",
            ),
            // A pair outside the Java block's states is left out of the answer.
            (
                "minecraft:redstone_wall_torch[facing=up]",
                "minecraft:redstone_torch[facing=north,lit=true]",
            ),
            (
                "minecraft:redstone_wall_torch[facing=north,lit=false,waterlogged=true]",
                "minecraft:unlit_redstone_torch[facing=north,lit=false]",
            ),
        ] {
            let source = on_a_wall(wrote);
            assert_eq!(
                findings(&source, Edition::Bedrock, version),
                [(
                    DiagnosticCode::UnknownId,
                    wrote,
                    format!(
                        "`minecraft:redstone_wall_torch` is not a block in `bedrock {version}`"
                    ),
                    vec![format!(
                        "`bedrock {version}` spells this block `{spelled}`, per the Bedrock state \
                         map"
                    )],
                )],
                "{wrote} at {version}",
            );
            assert_eq!(
                findings(&on_a_wall(spelled), Edition::Bedrock, version),
                [],
                "{spelled} at {version}",
            );
        }
    }
}

#[test]
fn a_java_id_a_later_bedrock_version_writes_is_answered_with_this_versions_spelling_and_that_one() {
    let source = "struct s size=3x3\n  raw_block mat=minecraft:dandelion at=1,0,1\n";
    assert_eq!(
        findings(source, Edition::Bedrock, "1.21.0"),
        [(
            DiagnosticCode::UnknownId,
            "minecraft:dandelion",
            "`minecraft:dandelion` is not a block in `bedrock 1.21.0`".to_owned(),
            vec![
                "`bedrock 1.21.0` spells this block `minecraft:yellow_flower`, per the Bedrock \
                 state map"
                    .to_owned(),
                "the first target that writes `minecraft:dandelion` is bedrock 1.21.40: build \
                 with `--target 1.21.40` or another target that writes it, or declare `@requires \
                 bedrock version>=V`, with V the first release that writes it (1.21.40 at the \
                 latest), so a target that does not write it is refused at the floor"
                    .to_owned(),
            ],
        )],
    );
}

/// Bedrock keeps a bed's colour in its block entity, so no state of `bed` is one colour alone.
#[test]
fn a_bed_bedrock_tells_apart_only_in_its_block_entity_is_answered_with_its_token_not_a_spelling() {
    let pack = builtin_pack(Edition::Bedrock);
    // `red_bed` is near `red_sand`, `blue_bed` near `blue_ice` and `gray_bed` near `straw_bed`.
    for (colour, from, pick) in [
        (
            "red",
            "one of the material tokens `@bed.default`, `@bed.red`",
            "one of them",
        ),
        ("blue", "the material token `@bed.blue`", "that token"),
        ("gray", "the material token `@bed.gray`", "that token"),
        ("black", "the material token `@bed.black`", "that token"),
    ] {
        let id = format!("minecraft:{colour}_bed");
        let slot = format!(
            "theme t:\n  slot wall -> @cobblestone\n  slot floor -> @oak_planks\n  slot quilt -> \
             @{colour}_bed\nstruct s size=7x7\n  floor mat_slot=floor\n  walls mat_slot=wall \
             height=3\n  bed id=cot at=inside.back offset=1 y=1 mat_slot=quilt\n"
        );
        let raw = format!("struct s size=3x3\n  raw_block mat={id} at=1,0,1\n");
        for version in supported_versions(pack) {
            let registry = format!("bedrock {version}");
            let shared = format!(
                "`{registry}` writes `{id}` as `minecraft:bed` together with other blocks, so no \
                 block id there names it alone"
            );
            for (source, written, note) in [
                (
                    &slot,
                    format!("@{colour}_bed"),
                    format!(
                        "{shared}; a `bed` member builds it from {from}: write {pick} in its place"
                    ),
                ),
                (
                    &raw,
                    id.clone(),
                    format!(
                        "{shared}; a raw block cannot build it, but a `bed` member builds it from \
                         {from}, bound to a theme slot"
                    ),
                ),
            ] {
                assert_eq!(
                    findings_with_data(source, Edition::Bedrock, version),
                    [(
                        DiagnosticCode::UnknownId,
                        written.as_str(),
                        format!("`{id}` is not a block in `{registry}`"),
                        vec![note],
                        Some(unanswered(&id, &registry, None)),
                    )],
                    "{written} at {version}",
                );
            }
        }
    }
}

/// Bedrock keeps a flower pot's plant in its block entity, and no material token names a potted
/// plant.
#[test]
fn a_block_bedrock_writes_alongside_others_is_answered_with_the_block_it_shares_and_no_token() {
    let pack = builtin_pack(Edition::Bedrock);
    let id = "minecraft:potted_poppy";
    let source = format!("struct s size=3x3\n  raw_block mat={id} at=1,0,1\n");
    for version in supported_versions(pack) {
        let registry = format!("bedrock {version}");
        assert_eq!(
            findings_with_data(&source, Edition::Bedrock, version),
            [(
                DiagnosticCode::UnknownId,
                id,
                format!("`{id}` is not a block in `{registry}`"),
                vec![format!(
                    "`{registry}` writes `{id}` as `minecraft:flower_pot` together with other \
                     blocks, so no block id there names it alone, and no material token builds it \
                     there"
                )],
                Some(unanswered(id, &registry, None)),
            )],
            "at {version}",
        );
    }
}

/// Bedrock 1.21.0 keeps a head's kind in its block entity, and its alias table spells every floor
/// head `skull`, which would build a head of no kind; 1.21.60 writes each head as its own block.
#[test]
fn a_head_bedrock_writes_as_a_skull_of_any_kind_is_offered_no_skull() {
    let version = "1.21.0";
    let registry = format!("bedrock {version}");
    let since = "1.21.60";
    for head in [
        "creeper_head",
        "dragon_head",
        "piglin_head",
        "player_head",
        "skeleton_skull",
        "wither_skeleton_skull",
        "zombie_head",
    ] {
        let id = format!("minecraft:{head}");
        let source = format!("struct s size=3x3\n  raw_block mat={id} at=1,0,1\n");
        assert_eq!(
            findings_with_data(&source, Edition::Bedrock, version),
            [(
                DiagnosticCode::UnknownId,
                id.as_str(),
                format!("`{id}` is not a block in `{registry}`"),
                vec![
                    format!(
                        "`{registry}` writes `{id}` as `minecraft:skull` together with other \
                         blocks, so no block id there names it alone, and no material token builds \
                         it there"
                    ),
                    format!(
                        "the first target that writes `{id}` is bedrock {since}: build with \
                         `--target {since}` or another target that writes it, or declare \
                         `@requires bedrock version>=V`, with V the first release that writes it \
                         ({since} at the latest), so a target that does not write it is refused at \
                         the floor"
                    ),
                ],
                Some(unanswered(&id, &registry, Some(since))),
            )],
            "{head}",
        );
    }
}

/// On every Bedrock version, every Java block a raw line names is answered from the tables, never
/// with a block whose id is merely near its own.
#[test]
fn no_java_block_is_answered_on_bedrock_with_the_nearest_spelling() {
    let java = builtin_pack(Edition::Java);
    let bedrock = builtin_pack(Edition::Bedrock);
    let ids: BTreeSet<&str> = java.blocks().declared_ids().collect();
    let side = ids.len().isqrt() + 1;
    let mut source = format!("struct s size={side}x{side}\n");
    source.extend(
        ids.iter()
            .enumerate()
            .map(|(at, id)| format!("  raw_block mat={id} at={},0,{}\n", at % side, at / side)),
    );
    for version in supported_versions(bedrock) {
        let suggested: Vec<(&str, String)> = lower_source(&source, Edition::Bedrock, Some(version))
            .diagnostics
            .into_iter()
            .filter_map(|d| match d.data {
                Some(DiagnosticData::UnknownId {
                    suggestion: Some(suggestion),
                    ..
                }) => Some((&source[d.span], suggestion)),
                _ => None,
            })
            .collect();
        assert_eq!(suggested, [], "at {version}");
    }
}

#[test]
fn a_bedrock_id_is_answered_with_each_java_block_the_state_map_writes_as_it() {
    let version = latest(Edition::Java);
    for (wrote, spellings) in [
        (
            "minecraft:oak_double_slab",
            "`minecraft:oak_slab[type=double]`",
        ),
        ("minecraft:portal", "`minecraft:nether_portal`"),
        (
            "minecraft:unlit_redstone_torch",
            "`minecraft:redstone_torch[lit=false]`, `minecraft:redstone_wall_torch[lit=false]`",
        ),
        // The line's states narrow the blocks to those that take them, and are kept.
        (
            "minecraft:unlit_redstone_torch[facing=east]",
            "`minecraft:redstone_wall_torch[facing=east,lit=false]`",
        ),
        (
            "minecraft:powered_repeater[delay=2,facing=east]",
            "`minecraft:repeater[delay=2,facing=east,powered=true]`",
        ),
        // Bedrock's states narrow them too, and fix the Java states they are written from.
        (
            "minecraft:unlit_redstone_torch[torch_facing_direction=north]",
            "`minecraft:redstone_wall_torch[facing=south,lit=false]`",
        ),
        // A state no block takes leaves every block the map writes as the ID.
        (
            "minecraft:unlit_redstone_torch[torch_facing_direction=up]",
            "`minecraft:redstone_torch[lit=false]`, `minecraft:redstone_wall_torch[lit=false]`",
        ),
        // A bare `water` is the source block, which Bedrock writes as `water`.
        ("minecraft:flowing_water", "`minecraft:water[level=1]`"),
        ("minecraft:flowing_lava", "`minecraft:lava[level=1]`"),
    ] {
        let source = format!("struct s size=3x3\n  raw_block mat={wrote} at=1,0,1\n");
        let id = wrote.split('[').next().unwrap_or(wrote);
        assert_eq!(
            findings(&source, Edition::Java, version),
            [(
                DiagnosticCode::UnknownId,
                wrote,
                format!("`{id}` is not a block in `java {version}`"),
                vec![format!(
                    "`java {version}` spells this block {spellings}, per the Bedrock state map"
                )],
            )],
            "{wrote}",
        );
    }
}

#[test]
fn a_canonical_token_of_a_bedrock_id_is_answered_with_the_java_block_the_state_map_writes_as_it() {
    let source = "theme t:\n  slot floor -> @light_block_5\nstruct s size=2x2\n  floor \
                  mat_slot=floor\n";
    assert_eq!(
        findings(source, Edition::Java, "1.21.4"),
        [(
            DiagnosticCode::UnknownId,
            "@light_block_5",
            "`minecraft:light_block_5` is not a block in `java 1.21.4`".to_owned(),
            vec![
                "`java 1.21.4` spells this block `minecraft:light[level=5]`, per the Bedrock \
                 state map"
                    .to_owned(),
            ],
        )],
    );
}

#[test]
fn a_java_block_the_target_does_not_declare_is_no_answer() {
    let java = builtin_pack(Edition::Java);
    let state = BlockState::bare("minecraft:pale_oak_double_slab");
    assert_eq!(java.view(Some("1.21")).mapped_spellings(&state), []);
    let mut slab = BlockState::bare("minecraft:pale_oak_slab");
    slab.properties
        .insert("type".to_owned(), "double".to_owned());
    assert_eq!(java.view(Some("1.21.4")).mapped_spellings(&state), [slab]);
}

#[test]
fn a_bedrock_literal_is_answered_with_the_java_blocks_it_picks_and_the_states_it_fixes() {
    let java = builtin_pack(Edition::Java);
    let view = java.view(Some("1.21.4"));
    let answers = |id: &str, pairs: &[(&str, &str)]| -> Vec<String> {
        view.mapped_spellings(&BlockState {
            id: format!("minecraft:{id}"),
            properties: pairs
                .iter()
                .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
                .collect(),
        })
        .iter()
        .map(|block| format!("{}[{}]", block.id, block.properties_text()))
        .collect()
    };
    for (id, pairs, expected) in [
        (
            "stonebrick",
            &[("stone_brick_type", "mossy")][..],
            &["minecraft:mossy_stone_bricks[]"][..],
        ),
        (
            "unlit_redstone_torch",
            &[("torch_facing_direction", "north")],
            &["minecraft:redstone_wall_torch[facing=south,lit=false]"],
        ),
        (
            "unlit_redstone_torch",
            &[("torch_facing_direction", "south")],
            &["minecraft:redstone_wall_torch[facing=north,lit=false]"],
        ),
        (
            "unlit_redstone_torch",
            &[("torch_facing_direction", "top")],
            &["minecraft:redstone_torch[lit=false]"],
        ),
        (
            "standing_sign",
            &[("ground_sign_direction", "4")],
            &["minecraft:oak_sign[rotation=4]"],
        ),
        (
            "snow_layer",
            &[("height", "3")],
            &["minecraft:snow[layers=4]"],
        ),
        // A pair no Java block is written with is read past, and one of Java's stands beside
        // Bedrock's.
        (
            "snow_layer",
            &[("height", "3"), ("covered_bit", "true")],
            &["minecraft:snow[layers=4]"],
        ),
        (
            "coral_fan_hang3",
            &[("coral_direction", "0"), ("dead_bit", "false")],
            &["minecraft:horn_coral_wall_fan[facing=west]"],
        ),
        (
            "coral_fan_hang3",
            &[
                ("coral_direction", "0"),
                ("coral_hang_type_bit", "true"),
                ("dead_bit", "false"),
            ],
            &["minecraft:horn_coral_wall_fan[facing=west]"],
        ),
        (
            "unlit_redstone_torch",
            &[("torch_facing_direction", "north"), ("lit", "false")],
            &["minecraft:redstone_wall_torch[facing=south,lit=false]"],
        ),
        (
            "unlit_redstone_torch",
            &[("facing", "north"), ("torch_facing_direction", "north")],
            &["minecraft:redstone_wall_torch[facing=north,lit=false]"],
        ),
    ] {
        assert_eq!(answers(id, pairs), expected, "{id} {pairs:?}");
    }
}

/// Every state of every block Java declares at `version`.
fn java_states(version: &str) -> Vec<BlockState> {
    let blocks = builtin_pack(Edition::Java).blocks();
    let ids: BTreeSet<&str> = blocks.declared_ids().collect();
    ids.into_iter()
        .filter_map(|id| Some((id, blocks.states_of(version, id)?)))
        .flat_map(|(id, table)| {
            table
                .properties()
                .fold(vec![BlockState::bare(id)], |states, (key, values)| {
                    states
                        .iter()
                        .flat_map(|state| {
                            values.iter().map(move |value| {
                                let mut state = state.clone();
                                state.properties.insert(key.to_owned(), value.to_string());
                                state
                            })
                        })
                        .collect()
                })
        })
        .collect()
}

#[test]
fn a_pair_some_java_state_is_written_with_is_answered_only_with_blocks_that_build_it() {
    let maps = builtin_pack(Edition::Bedrock)
        .states()
        .expect("the Bedrock pack carries state maps");
    let java = builtin_pack(Edition::Java).blocks();
    let written_by = |state: &BlockState| -> BTreeSet<(String, String, String)> {
        maps.versions()
            .filter_map(|version| maps.at(version)?.resolve(state).ok())
            .flat_map(|form| {
                let id = form.id;
                form.states
                    .into_iter()
                    .map(move |(key, value)| (id.clone(), key, value.to_string()))
            })
            .collect()
    };
    let written: BTreeSet<_> = java_states(latest(Edition::Java))
        .iter()
        .flat_map(written_by)
        .filter(|(id, ..)| java.declared_by_some_version(id) == Some(false))
        .collect();
    assert!(!written.is_empty(), "no form is spelled as Bedrock's alone");
    for pair in written {
        let (id, key, value) = &pair;
        let answers = maps.written_as(id, &IndexMap::from([(key.clone(), value.clone())]));
        assert!(!answers.is_empty(), "{id}[{key}={value}] has no answer");
        for block in answers {
            assert!(
                written_by(&block).contains(&pair),
                "{id}[{key}={value}] is answered `{}[{}]`",
                block.id,
                block.properties_text(),
            );
        }
    }
}

#[test]
fn every_block_only_bedrock_declares_is_answered_at_the_newest_java_target() {
    let java = builtin_pack(Edition::Java);
    let view = java.view(Some(latest(Edition::Java)));
    let mut unanswered: Vec<&str> = builtin_pack(Edition::Bedrock)
        .blocks()
        .declared_ids()
        .filter(|id| java.blocks().declared_by_some_version(id) == Some(false))
        .filter(|id| {
            view.mapped_spellings(&BlockState::bare(*id)).is_empty()
                && view.aliases_for(id).is_empty()
                && view.absent_concept(id).is_none()
        })
        .collect();
    unanswered.sort_unstable();
    unanswered.dedup();
    assert_eq!(unanswered, AHEAD_OF_JAVA);
}

/// The state maps of 1.21.40 and 1.21.60 write Java's unstable TNT as `underwater_tnt`, a product
/// of Bedrock's Education chemistry, which Java has no counterpart for.
#[test]
fn a_block_java_lists_as_absent_is_answered_with_its_reason_though_a_state_map_pairs_it() {
    let maps = builtin_pack(Edition::Bedrock)
        .states()
        .expect("the Bedrock pack carries state maps");
    let mut unstable = BlockState::bare("minecraft:tnt");
    unstable
        .properties
        .insert("unstable".to_owned(), "true".to_owned());
    assert_eq!(
        maps.written_as("minecraft:underwater_tnt", &IndexMap::new()),
        [unstable],
    );
    let version = latest(Edition::Java);
    let source = "struct s size=3x3\n  raw_block mat=minecraft:underwater_tnt at=1,0,1\n";
    let refused = lower_source(source, Edition::Java, Some(version));
    let payloads: Vec<_> = refused
        .diagnostics
        .iter()
        .map(|d| {
            let notes: Vec<&str> = d.notes.iter().map(|note| note.message.as_str()).collect();
            (d.code, notes, d.data.clone())
        })
        .collect();
    assert_eq!(
        payloads,
        [(
            DiagnosticCode::UnknownId,
            vec![
                "`minecraft:underwater_tnt` is a block only Bedrock has: a product of Bedrock's \
                 Education chemistry; Java has no chemistry; put this line under `@edition \
                 bedrock`, so that only a Bedrock build keeps it",
            ],
            Some(DiagnosticData::UnknownId {
                id: "minecraft:underwater_tnt".to_owned(),
                registry: format!("java {version}"),
                origin: "authored".to_owned(),
                token: None,
                suggestion: None,
                aliases: Vec::new(),
                retired: false,
                refused: Vec::new(),
                mapped: Vec::new(),
                since: None,
                until: None,
                declared_by: Some("bedrock".to_owned()),
            }),
        )],
    );
}

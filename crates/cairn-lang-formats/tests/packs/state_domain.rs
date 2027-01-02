//! What a pinned view of a built-in pack says about a block state's properties: Java's from the
//! block tables, Bedrock's from the canonical vocabulary its state map reads
//! (`spec/versioning-editions` "A state is checked against its block's states at the target").

use std::fmt::Write as _;

use cairn_lang_core::block_array::{
    BlockArrayIr, BlockState, DomainFault, OutOfDomain, StateDomain, TargetRegistry,
};
use cairn_lang_core::{DiagnosticCode, Edition};
use cairn_lang_formats::registry::builtin_pack;

use crate::common::{lower_source, supported_versions};

fn state(id: &str, pairs: &[(&str, &str)]) -> BlockState {
    BlockState {
        id: format!("minecraft:{id}"),
        properties: pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect(),
    }
}

fn domain(edition: Edition, version: &str, id: &str, pairs: &[(&str, &str)]) -> StateDomain {
    builtin_pack(edition)
        .view(Some(version))
        .state_domain(&state(id, pairs))
}

fn owned(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

fn outside(key: &str, value: &str, fault: DomainFault, valid_at: &[&str]) -> StateDomain {
    StateDomain::Checked(vec![OutOfDomain {
        key: key.to_owned(),
        value: value.to_owned(),
        fault,
        valid_at: owned(valid_at),
    }])
}

#[test]
fn a_java_state_is_checked_against_the_pinned_versions_block_table() {
    assert_eq!(
        domain(Edition::Java, "1.21.4", "oak_log", &[("axis", "q")]),
        outside(
            "axis",
            "q",
            DomainFault::ValueOutside {
                values: owned(&["x", "y", "z"]),
            },
            &[],
        ),
    );
    assert_eq!(
        domain(Edition::Java, "1.21.4", "oak_planks", &[("axis", "x")]),
        outside(
            "axis",
            "x",
            DomainFault::UnknownProperty {
                properties: Vec::new(),
            },
            &[],
        ),
    );
    let stair = [
        ("facing", "east"),
        ("half", "top"),
        ("shape", "outer_left"),
        ("waterlogged", "true"),
    ];
    assert_eq!(
        domain(Edition::Java, "1.21.4", "oak_stairs", &stair),
        StateDomain::Checked(Vec::new()),
    );
}

#[test]
fn a_java_pair_names_the_other_versions_whose_tables_take_it() {
    assert_eq!(
        domain(
            Edition::Java,
            "26.3",
            "creaking_heart",
            &[("active", "true")]
        ),
        outside(
            "active",
            "true",
            DomainFault::UnknownProperty {
                properties: owned(&["axis", "creaking_heart_state", "natural"]),
            },
            &["1.21.4"],
        ),
    );
    assert_eq!(
        domain(
            Edition::Java,
            "1.20.4",
            "trial_spawner",
            &[("ominous", "true")]
        ),
        outside(
            "ominous",
            "true",
            DomainFault::UnknownProperty {
                properties: owned(&["trial_spawner_state"]),
            },
            &["1.21", "1.21.4", "26.3", "26.4.1"],
        ),
    );
}

#[test]
fn an_id_the_target_does_not_declare_is_left_to_the_id_check() {
    assert_eq!(
        domain(Edition::Java, "1.21", "pale_oak_log", &[("axis", "x")]),
        StateDomain::AnsweredElsewhere,
    );
}

#[test]
fn a_bedrock_state_is_checked_against_the_canonical_states_its_map_reads() {
    assert_eq!(
        domain(
            Edition::Bedrock,
            "1.21.60",
            "oak_stairs",
            &[("facing", "up")]
        ),
        outside(
            "facing",
            "up",
            DomainFault::ValueOutside {
                values: owned(&["north", "south", "west", "east"]),
            },
            &[],
        ),
    );
    // A double slab is another Bedrock block, but still a state of the Java slab.
    assert_eq!(
        domain(
            Edition::Bedrock,
            "1.21.60",
            "oak_slab",
            &[("type", "double")]
        ),
        StateDomain::Checked(Vec::new()),
    );
    // `wooden_door` is Bedrock's spelling, read as the Java door mapped onto it.
    assert_eq!(
        domain(
            Edition::Bedrock,
            "1.21.60",
            "wooden_door",
            &[("hinge", "sideways")]
        ),
        outside(
            "hinge",
            "sideways",
            DomainFault::ValueOutside {
                values: owned(&["left", "right"]),
            },
            &[],
        ),
    );
}

#[test]
fn a_property_split_over_several_bedrock_blocks_lists_its_values_as_java_does() {
    let levels: Vec<String> = (0..16).map(|level| level.to_string()).collect();
    let pack = builtin_pack(Edition::Bedrock);
    for version in supported_versions(pack) {
        let view = pack.view(Some(version));
        for (id, key, values) in [
            ("light", "level", levels.clone()),
            ("water", "level", levels.clone()),
            ("oak_slab", "type", owned(&["top", "bottom", "double"])),
            ("furnace", "lit", owned(&["true", "false"])),
        ] {
            let written = state(id, &[(key, "none")]);
            let refused = outside(key, "none", DomainFault::ValueOutside { values }, &[]);
            assert_eq!(view.state_domain(&written), refused, "{id} at {version}");
            assert_eq!(
                view.token_state_domain(&written),
                refused,
                "the token {id} at {version}",
            );
        }
    }
}

#[test]
fn a_bedrock_id_that_is_its_own_java_block_takes_the_states_of_every_block_it_reads_as() {
    assert_eq!(
        domain(
            Edition::Bedrock,
            "1.21.60",
            "redstone_torch",
            &[("facing", "north"), ("lit", "true")],
        ),
        StateDomain::Checked(Vec::new()),
    );
    assert_eq!(
        domain(
            Edition::Bedrock,
            "1.21.60",
            "redstone_torch",
            &[("facing", "up")]
        ),
        outside(
            "facing",
            "up",
            DomainFault::ValueOutside {
                values: owned(&["north", "south", "west", "east"]),
            },
            &[],
        ),
    );
}

#[test]
fn a_canonical_tokens_literal_takes_its_java_blocks_states_on_every_version_of_both_editions() {
    let source = "theme t:\n  slot a -> @torch[facing=east]\n  \
                  slot b -> @redstone_torch[facing=east]\n  slot c -> @cauldron[level=2]\n\n\
                  struct s size=3x3\n  fill from=0,0,0 to=0,0,0 mat_slot=a\n  \
                  fill from=1,0,1 to=1,0,1 mat_slot=b\n  fill from=2,0,2 to=2,0,2 mat_slot=c\n";
    let at = |offset: usize| {
        let before = &source[..offset];
        let line = before.matches('\n').count() + 1;
        (
            line,
            offset - before.rfind('\n').map_or(0, |newline| newline + 1) + 1,
        )
    };
    for (edition, name) in [(Edition::Java, "java"), (Edition::Bedrock, "bedrock")] {
        for version in supported_versions(builtin_pack(edition)) {
            let target = format!("{name} {version}");
            let found: Vec<_> = lower_source(source, edition, Some(version))
                .diagnostics
                .into_iter()
                .map(|d| (d.code, at(d.span.start), d.primary))
                .collect();
            let refused = |line: usize, block: &str, key: &str, takes: &str| {
                (
                    DiagnosticCode::StateDomain,
                    (line, 13),
                    format!("`minecraft:{block}` has no state `{key}` at {target}; {takes}"),
                )
            };
            assert_eq!(
                found,
                [
                    refused(2, "torch", "facing", "it takes no state"),
                    refused(3, "redstone_torch", "facing", "its states are lit"),
                    refused(4, "cauldron", "level", "its states are fluid"),
                ],
                "{target}",
            );
        }
    }
}

#[test]
fn a_bedrock_torch_entry_reads_every_block_its_id_writes_and_its_token_only_its_own() {
    let bedrock = builtin_pack(Edition::Bedrock);
    let torch = state("torch", &[("facing", "east")]);
    let no_facing = outside(
        "facing",
        "east",
        DomainFault::UnknownProperty {
            properties: Vec::new(),
        },
        &[],
    );
    for version in supported_versions(bedrock) {
        let view = bedrock.view(Some(version));
        assert_eq!(view.token_state_domain(&torch), no_facing, "{version}");
        assert_eq!(
            view.state_domain(&torch),
            StateDomain::Checked(Vec::new()),
            "{version}"
        );
        assert_eq!(
            view.token_state_domain(&state("wall_torch", &[("facing", "east")])),
            StateDomain::Checked(Vec::new()),
            "{version}",
        );
    }
}

#[test]
fn a_bedrock_block_its_map_names_no_states_for_is_left_to_the_state_map() {
    let refused = state("cherry_wood", &[("axis", "x")]);
    let pinned = builtin_pack(Edition::Bedrock).view(Some("1.21.40"));
    assert_eq!(
        pinned.state_domain(&refused),
        StateDomain::AnsweredElsewhere
    );
    assert!(pinned.unmapped_state(&refused).is_some());
    // No Java block maps onto `frame`, so the map names none of its states.
    let frame = state("frame", &[("facing", "north")]);
    let at_1_21_60 = builtin_pack(Edition::Bedrock).view(Some("1.21.60"));
    assert_eq!(
        at_1_21_60.state_domain(&frame),
        StateDomain::AnsweredElsewhere
    );
    assert!(at_1_21_60.unmapped_state(&frame).is_some());
    assert_eq!(
        domain(Edition::Bedrock, "1.21.60", "cherry_wood", &[("axs", "x")]),
        outside(
            "axs",
            "x",
            DomainFault::UnknownProperty {
                properties: owned(&["axis"]),
            },
            &[],
        ),
    );
}

#[test]
fn an_unpinned_view_leaves_every_state_to_a_pinned_one() {
    for edition in [Edition::Java, Edition::Bedrock] {
        assert_eq!(
            builtin_pack(edition)
                .view(None)
                .state_domain(&state("oak_log", &[("axis", "q")])),
            StateDomain::Unpinned,
            "{edition:?}",
        );
    }
}

/// Each finding of `out` as its code, the text of `source` it points at, its message and notes.
fn findings<'a>(
    source: &'a str,
    out: &'a BlockArrayIr,
) -> Vec<(DiagnosticCode, &'a str, &'a str, Vec<&'a str>)> {
    out.diagnostics
        .iter()
        .map(|d| {
            let notes = d.notes.iter().map(|n| n.message.as_str()).collect();
            (d.code, &source[d.span.clone()], d.primary.as_str(), notes)
        })
        .collect()
}

/// Each state the palette of `out`'s one structure holds, as the palette prints it.
fn palette(out: &BlockArrayIr) -> Vec<String> {
    let [array] = out.structures.values().collect::<Vec<_>>()[..] else {
        panic!("one structure, got {}", out.structures.len());
    };
    array
        .palette
        .entries
        .iter()
        .map(|entry| {
            if entry.properties.is_empty() {
                entry.id.clone()
            } else {
                format!("{}[{}]", entry.id, entry.properties_text())
            }
        })
        .collect()
}

#[test]
fn a_beam_on_a_block_bedrock_writes_beside_its_pillar_is_built_from_the_default_beam() {
    for token in ["quartz_block", "purpur_block"] {
        let source = format!(
            "theme t:\n  slot w -> @stone\n  slot frame -> @{token}\n\nstruct hut size=5x5\n  \
             walls mat_slot=w height=3\n  beam kind=pillar mat_slot=frame at=front.top\n"
        );
        let binding = format!("@{token}");
        let refusal = format!(
            "beam derives `axis` from the wall it lies along and `minecraft:{token}` is not a \
             pillar, so those states have nowhere to go"
        );
        for edition in [Edition::Java, Edition::Bedrock] {
            for version in supported_versions(builtin_pack(edition)) {
                let out = lower_source(&source, edition, Some(version));
                assert_eq!(
                    findings(&source, &out),
                    [(
                        DiagnosticCode::IncompatibleMaterial,
                        binding.as_str(),
                        refusal.as_str(),
                        vec![
                            "bind the slot to a block whose `axis` takes `x`, `y` and `z`, such \
                             as a log — the registry pack's `beam.default` resolves to one",
                            "reached through `mat_slot=frame`, so every member reading that slot \
                             has it too",
                        ],
                    )],
                    "{token} at {edition} {version}",
                );
                assert_eq!(
                    palette(&out),
                    [
                        "minecraft:air",
                        "minecraft:oak_log[axis=x]",
                        "minecraft:stone",
                    ],
                    "{token} at {edition} {version}",
                );
            }
        }
    }
}

#[test]
fn a_raw_block_bedrock_writes_beside_its_pillar_takes_the_pillars_axis() {
    let source = "struct s size=2x1\n  raw_block mat=minecraft:quartz_block[axis=x] at=0,0,0\n  \
                  raw_block mat=minecraft:purpur_block[axis=z] at=1,0,0\n";
    let out = lower_source(source, Edition::Bedrock, Some("1.21.0"));
    assert_eq!(out.diagnostics, []);
    assert_eq!(
        palette(&out),
        [
            "minecraft:air",
            "minecraft:purpur_block[axis=z]",
            "minecraft:quartz_block[axis=x]",
        ],
    );
}

#[test]
fn a_wall_torch_takes_the_facing_its_palette_entry_holds_on_every_target() {
    let source = "theme t:\n  slot wall -> @cobblestone\n\nstruct s size=5x5\n  \
                  walls mat_slot=wall height=3\n  redstone_torch at=inside.back offset=1 y=2\n";
    for (edition, torch) in [
        (Edition::Java, "minecraft:redstone_wall_torch[facing=south]"),
        (Edition::Bedrock, "minecraft:redstone_torch[facing=south]"),
    ] {
        for version in supported_versions(builtin_pack(edition)) {
            let out = lower_source(source, edition, Some(version));
            assert_eq!(out.diagnostics, [], "{edition} {version}");
            assert_eq!(
                palette(&out),
                ["minecraft:air", "minecraft:cobblestone", torch],
                "{edition} {version}",
            );
        }
    }
}

#[test]
fn a_bedrock_variant_state_on_a_raw_block_is_answered_with_the_token_that_writes_it() {
    let source = "struct s size=4x1\n  \
                  raw_block mat=minecraft:stonebrick[stone_brick_type=mossy] at=0,0,0\n  \
                  raw_block mat=minecraft:sand[sand_type=red] at=1,0,0\n  \
                  raw_block mat=minecraft:stonebrick[stone_brick_type=smooth] at=2,0,0\n  \
                  raw_block mat=minecraft:mossy_stone_bricks at=3,0,0\n";
    let out = lower_source(source, Edition::Bedrock, Some("1.21.0"));
    let why = |key: &str, id: &str| {
        format!(
            "`{key}` is bedrock 1.21.0's own name for a state of `minecraft:{id}`, but a state \
             literal names the block's canonical states, which the state map writes as bedrock \
             1.21.0's"
        )
    };
    let (stonebrick, sand) = (
        why("stone_brick_type", "stonebrick"),
        why("sand_type", "sand"),
    );
    assert_eq!(
        findings(source, &out),
        [
            (
                DiagnosticCode::StateDomain,
                "minecraft:stonebrick[stone_brick_type=mossy]",
                "`minecraft:stonebrick` has no state `stone_brick_type` at bedrock 1.21.0; it \
                 takes no state",
                vec![
                    stonebrick.as_str(),
                    "bedrock 1.21.0 writes `minecraft:mossy_stone_bricks` as \
                     `minecraft:stonebrick[stone_brick_type=mossy]`: bind the canonical token \
                     `@mossy_stone_bricks` to a theme slot instead",
                ],
            ),
            (
                DiagnosticCode::StateDomain,
                "minecraft:sand[sand_type=red]",
                "`minecraft:sand` has no state `sand_type` at bedrock 1.21.0; it takes no state",
                vec![
                    sand.as_str(),
                    "bedrock 1.21.0 writes `minecraft:red_sand` as `minecraft:sand[sand_type=red]`: \
                     bind the canonical token `@red_sand` to a theme slot instead",
                ],
            ),
            // No Java block is Bedrock's smooth stone bricks, so only the state can go.
            (
                DiagnosticCode::StateDomain,
                "minecraft:stonebrick[stone_brick_type=smooth]",
                "`minecraft:stonebrick` has no state `stone_brick_type` at bedrock 1.21.0; it \
                 takes no state",
                vec![
                    stonebrick.as_str(),
                    "remove `stone_brick_type` from the state literal",
                ],
            ),
            (
                DiagnosticCode::UnknownId,
                "minecraft:mossy_stone_bricks",
                "`minecraft:mossy_stone_bricks` is not a block in `bedrock 1.21.0`",
                // The alias, `stonebrick`, builds plain stone bricks without the state.
                vec![
                    "the canonical token `@mossy_stone_bricks` writes this block at `bedrock \
                     1.21.0`, where a raw block cannot: bind it to a theme slot instead",
                    "the first target that writes `minecraft:mossy_stone_bricks` is bedrock \
                     1.21.40: build with `--target 1.21.40` or another target that writes it, or \
                     declare `@requires bedrock version>=V`, with V the first release that writes \
                     it (1.21.40 at the latest), so a target that does not write it is refused at \
                     the floor",
                ],
            ),
        ],
    );
}

/// A source raising one `raw_block` of each of `mats` along `x`.
fn raw_blocks(mats: &[&str]) -> String {
    let mut source = format!("struct s size={}x1\n", mats.len());
    for (x, mat) in mats.iter().enumerate() {
        writeln!(source, "  raw_block mat={mat} at={x},0,0").expect("a String takes every write");
    }
    source
}

/// Each finding of `out` as its code, the text of `source` it points at and its notes.
fn noted<'a>(
    source: &'a str,
    out: &'a BlockArrayIr,
) -> Vec<(DiagnosticCode, &'a str, Vec<&'a str>)> {
    findings(source, out)
        .into_iter()
        .map(|(code, at, _, notes)| (code, at, notes))
        .collect()
}

/// The note saying `key` is bedrock 1.21.0's own name for a state of `id`.
fn own_name(key: &str, id: &str) -> String {
    format!(
        "`{key}` is bedrock 1.21.0's own name for a state of `minecraft:{id}`, but a state literal \
         names the block's canonical states, which the state map writes as bedrock 1.21.0's"
    )
}

#[test]
fn a_bedrock_state_a_block_is_written_with_or_that_says_how_it_stands_is_removed() {
    let rows = [
        ("sand", "sand_type", "normal"),
        ("anvil", "damage", "undamaged"),
        ("kelp", "kelp_age", "0"),
        ("stone_button", "facing_direction", "2"),
        ("stone_button", "facing_direction", "3"),
        ("quartz_block", "pillar_axis", "x"),
        ("melon_stem", "growth", "7"),
        ("cauldron", "fill_level", "6"),
        (
            "double_stone_block_slab2",
            "stone_slab_type_2",
            "red_sandstone",
        ),
    ];
    let mats: Vec<String> = rows
        .iter()
        .map(|(id, key, value)| format!("minecraft:{id}[{key}={value}]"))
        .collect();
    let source = raw_blocks(&mats.iter().map(String::as_str).collect::<Vec<_>>());
    let out = lower_source(&source, Edition::Bedrock, Some("1.21.0"));
    let why: Vec<String> = rows.iter().map(|(id, key, _)| own_name(key, id)).collect();
    let removed: Vec<String> = rows
        .iter()
        .map(|(id, key, _)| match *id {
            "sand" => format!("remove `{key}` from the state literal"),
            _ => format!(
                "remove `{key}` from the state literal, or correct it to a state bedrock 1.21.0 \
                 takes"
            ),
        })
        .collect();
    assert_eq!(
        noted(&source, &out),
        mats.iter()
            .zip(why.iter().zip(&removed))
            .map(|(mat, (why, removed))| {
                (
                    DiagnosticCode::StateDomain,
                    mat.as_str(),
                    vec![why.as_str(), removed.as_str()],
                )
            })
            .collect::<Vec<_>>(),
    );
}

#[test]
fn bedrock_variant_states_in_one_literal_name_only_the_blocks_that_carry_them_all() {
    let source = raw_blocks(&[
        "minecraft:coral_fan_hang[coral_hang_type_bit=true]",
        "minecraft:coral_fan_hang[dead_bit=1]",
        "minecraft:coral_fan_hang[coral_hang_type_bit=true,dead_bit=true]",
    ]);
    let out = lower_source(&source, Edition::Bedrock, Some("1.21.0"));
    let (hang, dead) = (
        own_name("coral_hang_type_bit", "coral_fan_hang"),
        own_name("dead_bit", "coral_fan_hang"),
    );
    let both = "bedrock 1.21.0 writes `minecraft:dead_brain_coral_wall_fan` as \
                `minecraft:coral_fan_hang[coral_hang_type_bit=true,dead_bit=true]`: bind the \
                canonical token `@dead_brain_coral_wall_fan` to a theme slot instead";
    assert_eq!(
        noted(&source, &out),
        [
            (
                DiagnosticCode::StateDomain,
                "minecraft:coral_fan_hang[coral_hang_type_bit=true]",
                vec![
                    hang.as_str(),
                    "bedrock 1.21.0 writes `minecraft:dead_brain_coral_wall_fan`, \
                     `minecraft:brain_coral_wall_fan` as \
                     `minecraft:coral_fan_hang[coral_hang_type_bit=true]`: bind one of the \
                     canonical tokens `@dead_brain_coral_wall_fan`, `@brain_coral_wall_fan` to a \
                     theme slot instead",
                ],
            ),
            (
                DiagnosticCode::StateDomain,
                "minecraft:coral_fan_hang[dead_bit=1]",
                vec![
                    dead.as_str(),
                    "bedrock 1.21.0 writes `minecraft:dead_tube_coral_wall_fan`, \
                     `minecraft:dead_brain_coral_wall_fan` as \
                     `minecraft:coral_fan_hang[dead_bit=1]`: bind one of the canonical tokens \
                     `@dead_tube_coral_wall_fan`, `@dead_brain_coral_wall_fan` to a theme slot \
                     instead",
                ],
            ),
            (
                DiagnosticCode::StateDomain,
                "minecraft:coral_fan_hang[coral_hang_type_bit=true,dead_bit=true]",
                vec![hang.as_str(), both],
            ),
            (
                DiagnosticCode::StateDomain,
                "minecraft:coral_fan_hang[coral_hang_type_bit=true,dead_bit=true]",
                vec![dead.as_str(), both],
            ),
        ],
    );
}

#[test]
fn a_bedrock_state_named_off_the_block_table_is_not_answered_as_the_targets_own() {
    let source = raw_blocks(&[
        "minecraft:stonebrick[stone_brick_type=mosy]",
        "minecraft:stonebrick[stone_brick_typ=mossy]",
        "minecraft:bell[attachment=hanging]",
    ]);
    let out = lower_source(&source, Edition::Bedrock, Some("1.21.0"));
    let why = own_name("stone_brick_type", "stonebrick");
    assert_eq!(
        noted(&source, &out),
        [
            (
                DiagnosticCode::StateDomain,
                "minecraft:stonebrick[stone_brick_type=mosy]",
                vec![
                    why.as_str(),
                    "`mosy` is none of the values bedrock 1.21.0 gives `stone_brick_type`, which \
                     are default, mossy, cracked, chiseled, smooth",
                    "did you mean `stone_brick_type=mossy`?",
                    "correct `stone_brick_type` to one of its values",
                ],
            ),
            (
                DiagnosticCode::StateDomain,
                "minecraft:stonebrick[stone_brick_typ=mossy]",
                vec!["remove `stone_brick_typ` from the state literal"],
            ),
            // A canonical state's value, not a state the canonical vocabulary lacks.
            (
                DiagnosticCode::StateDomain,
                "minecraft:bell[attachment=hanging]",
                vec![
                    "correct the state literal to a value bedrock 1.21.0 takes, or leave \
                     `attachment` out for the block's default",
                ],
            ),
        ],
    );
}

#[test]
fn a_bedrock_variant_state_on_a_token_names_the_token_to_write_in_its_place() {
    let source = "theme t:\n  slot f -> @sand[sand_type=red]\n\n\
                  struct s size=3x3\n  floor mat_slot=f\n";
    let out = lower_source(source, Edition::Bedrock, Some("1.21.0"));
    let why = own_name("sand_type", "sand");
    assert_eq!(
        noted(source, &out),
        [(
            DiagnosticCode::StateDomain,
            "@sand[sand_type=red]",
            vec![
                why.as_str(),
                "bedrock 1.21.0 writes `minecraft:red_sand` as `minecraft:sand[sand_type=red]`: \
                 write the canonical token `@red_sand` in its place",
            ],
        )],
    );
}

#[test]
fn a_raw_block_whose_token_the_target_spells_otherwise_keeps_the_alias_and_no_token_note() {
    let source = raw_blocks(&["minecraft:chain"]);
    let out = lower_source(&source, Edition::Bedrock, Some("1.26.60"));
    assert_eq!(
        noted(&source, &out),
        [(
            DiagnosticCode::UnknownId,
            "minecraft:chain",
            vec![
                "`bedrock 1.26.60` spells this block `minecraft:iron_chain`, per the registry \
                 pack's alias table",
                "the last target that writes `minecraft:chain` is bedrock 1.21.60: build with \
                 `--target 1.21.60` or another target that writes it, or pick a block `bedrock \
                 1.26.60` has",
            ],
        )],
    );
}

#[test]
fn the_token_a_bedrock_variant_state_names_builds_that_block() {
    let source = "theme t:\n  slot a -> @mossy_stone_bricks\n  slot b -> @red_sand\n\
                  struct s size=2x1\n  fill mat_slot=a from=0,0,0 to=0,0,0\n  \
                  fill mat_slot=b from=1,0,0 to=1,0,0\n";
    let out = lower_source(source, Edition::Bedrock, Some("1.21.0"));
    assert_eq!(findings(source, &out), []);
    assert_eq!(
        palette(&out),
        [
            "minecraft:air",
            "minecraft:mossy_stone_bricks",
            "minecraft:red_sand"
        ],
    );
}

//! `E_STATE_DOMAIN`: a property or value of a block state its block does not take at the pinned
//! target (`spec/versioning-editions` "A state is checked against its block's states at the
//! target").

use cairn_lang_core::block_array::{
    BlockArrayIr, BlockIdSet, BlockState, DomainFault, NativePair, NativeState, OutOfDomain,
    StateDomain, TargetRegistry, lower_to_block_array,
};
use cairn_lang_core::{DiagnosticCode, lower, parse, resolve};
use serde_json::json;

use crate::common::{Finding, duo_with, findings, lowered, only_structure, solid_cells};

/// A block's states as a test table lists them.
type Table = &'static [(
    &'static str,
    &'static [(&'static str, &'static [&'static str])],
)];

/// The states each block takes at the pinned target; a block missing here is unrecorded.
const PINNED: Table = &[
    (
        "minecraft:chest",
        &[
            ("facing", &["north", "south", "west", "east"]),
            ("type", &["single", "left", "right"]),
            ("waterlogged", &["true", "false"]),
        ],
    ),
    ("minecraft:cobblestone", &[]),
    (
        "minecraft:creaking_heart",
        &[
            ("axis", &["x", "y", "z"]),
            ("creaking_heart_state", &["uprooted", "dormant", "awake"]),
            ("natural", &["true", "false"]),
        ],
    ),
    (
        "minecraft:oak_door",
        &[
            ("facing", &["north", "south", "west", "east"]),
            ("half", &["upper", "lower"]),
            ("hinge", &["left", "right"]),
            ("open", &["true", "false"]),
            ("powered", &["true", "false"]),
        ],
    ),
    ("minecraft:oak_log", &[("axis", &["x", "y", "z"])]),
    (
        "minecraft:note_block",
        &[("instrument", &["harp", "bit"]), ("note", &["0", "12"])],
    ),
    (
        "minecraft:oak_button",
        &[
            ("face", &["floor", "wall", "ceiling"]),
            ("facing", &["north", "south", "west", "east"]),
            ("powered", &["true", "false"]),
        ],
    ),
    ("minecraft:oak_planks", &[]),
    (
        "minecraft:oak_sign",
        &[("rotation", &["0", "4", "8", "12"])],
    ),
    ("minecraft:oak_wall_sign", &[]),
    (
        "minecraft:oak_pressure_plate",
        &[("powered", &["true", "false"])],
    ),
    (
        "minecraft:oak_trapdoor",
        &[
            ("facing", &["north", "south", "west", "east"]),
            ("half", &["top", "bottom"]),
            ("open", &["true", "false"]),
            ("powered", &["true", "false"]),
            ("waterlogged", &["true", "false"]),
        ],
    ),
    (
        "minecraft:oak_stairs",
        &[
            ("facing", &["north", "south", "west", "east"]),
            ("half", &["top", "bottom"]),
            ("waterlogged", &["true", "false"]),
        ],
    ),
    (
        "minecraft:spruce_stairs",
        &[
            ("facing", &["north", "south", "west", "east"]),
            ("half", &["top", "bottom"]),
        ],
    ),
];

/// The edition's other version, which the pinned one dropped `active`, a stair's `shape` and the
/// `trumpet` instrument from.
const OLDER: Table = &[
    ("minecraft:cobblestone", &[("variant", &["lichen"])]),
    (
        "minecraft:note_block",
        &[("instrument", &["harp", "bit", "trumpet"])],
    ),
    (
        "minecraft:creaking_heart",
        &[
            ("active", &["true", "false"]),
            ("axis", &["x", "y", "z"]),
            ("natural", &["true", "false"]),
        ],
    ),
    (
        "minecraft:spruce_stairs",
        &[
            ("facing", &["north", "south", "west", "east"]),
            ("half", &["top", "bottom"]),
            ("shape", &["straight"]),
        ],
    ),
];

/// The states other blocks the pinned target writes under a block's id add to it, which a block a
/// canonical token's binding names is read without, as Bedrock 1.21.0 adds `quartz_pillar`'s
/// `axis` to `quartz_block`.
const SHARED: Table = &[
    ("minecraft:cobblestone", &[("axis", &["x", "y", "z"])]),
    ("minecraft:oak_stairs", &[("shape", &["straight"])]),
    (
        "minecraft:oak_wall_sign",
        &[("facing", &["north", "south", "west", "east"])],
    ),
    ("minecraft:spruce_stairs", &[("shape", &["straight"])]),
];

/// The pinned target's own names for states of cobblestone, which no canonical state names: each
/// key and value with the blocks that carry it in every form, or `None` for the value bare
/// cobblestone is written with.
const NATIVE: &[(&str, &str, Option<&[&str]>)] = &[
    ("variant", "plain", None),
    ("variant", "mossy", Some(&["minecraft:mossy_cobblestone"])),
    (
        "variant",
        "cracked",
        Some(&[
            "minecraft:cracked_cobblestone",
            "minecraft:crumbled_cobblestone",
        ]),
    ),
    ("variant", "lichen", Some(&["minecraft:lichen_cobblestone"])),
    ("variant", "smooth", Some(&[])),
    ("weathering", "fresh", None),
    (
        "weathering",
        "old",
        Some(&["minecraft:crumbled_cobblestone"]),
    ),
];

/// The registry pack materials of [`Tables::with_materials`], and the block each resolves to.
type Materials = &'static [(&'static str, &'static str)];

/// A target whose tables are [`PINNED`], [`SHARED`] and [`OLDER`], or no version at all.
struct Tables {
    ids: Vec<String>,
    pinned: bool,
    materials: Materials,
}

impl Tables {
    fn pinned() -> Self {
        let mut ids: Vec<String> = PINNED.iter().map(|(id, _)| (*id).to_owned()).collect();
        ids.push("minecraft:gravel".to_owned());
        ids.sort();
        Self {
            ids,
            pinned: true,
            materials: &[],
        }
    }

    /// [`Self::pinned`], whose pack declares `materials`.
    fn with_materials(materials: Materials) -> Self {
        Self {
            materials,
            ..Self::pinned()
        }
    }
}

fn domain(table: Table, id: &str) -> Option<&'static [(&'static str, &'static [&'static str])]> {
    table
        .iter()
        .find(|(listed, _)| *listed == id)
        .map(|(_, states)| *states)
}

impl TargetRegistry for Tables {
    fn lookup(&self, token: &str) -> Option<BlockState> {
        self.materials
            .iter()
            .find(|(material, _)| *material == token)
            .map(|(_, id)| BlockState::bare(*id))
    }

    fn known_tokens(&self) -> Vec<String> {
        self.materials
            .iter()
            .map(|(material, _)| (*material).to_owned())
            .collect()
    }

    fn block_ids(&self) -> Option<BlockIdSet<'_>> {
        self.pinned.then(|| BlockIdSet::new("test 2.0", &self.ids))
    }

    fn state_domain(&self, state: &BlockState) -> StateDomain {
        self.checked(state, true)
    }

    fn token_state_domain(&self, state: &BlockState) -> StateDomain {
        self.checked(state, false)
    }

    /// Cobblestone's pairs [`NATIVE`] names, the blocks of the picking ones crossed.
    fn native_state(&self, state: &BlockState, faults: &[OutOfDomain]) -> Option<NativeState> {
        if state.id != "minecraft:cobblestone" {
            return None;
        }
        let mut picked: Option<Vec<String>> = None;
        let pairs: Vec<(String, NativePair)> = faults
            .iter()
            .filter(|fault| matches!(fault.fault, DomainFault::UnknownProperty { .. }))
            .filter(|fault| NATIVE.iter().any(|(key, ..)| *key == fault.key))
            .map(|fault| {
                let row = NATIVE
                    .iter()
                    .find(|(key, value, _)| *key == fault.key && *value == fault.value);
                let pair = match row {
                    None => NativePair::Outside {
                        values: NATIVE
                            .iter()
                            .filter(|(key, ..)| *key == fault.key)
                            .map(|(_, value, _)| (*value).to_owned())
                            .collect(),
                    },
                    Some((.., None)) => NativePair::Default,
                    Some((.., Some([]))) => NativePair::Unpicked,
                    Some((.., Some(blocks))) => {
                        let carrying = blocks.iter().map(|block| (*block).to_owned());
                        picked = Some(match picked.take() {
                            None => carrying.collect(),
                            Some(seen) => carrying.filter(|block| seen.contains(block)).collect(),
                        });
                        NativePair::Picks
                    }
                };
                (fault.key.clone(), pair)
            })
            .collect();
        (!pairs.is_empty()).then(|| NativeState {
            pairs,
            blocks: picked.unwrap_or_default(),
        })
    }
}

impl Tables {
    /// What the pinned target's tables say of `state`: its block's states, joined where `shared`
    /// by those [`SHARED`] adds to them.
    fn checked(&self, state: &BlockState, shared: bool) -> StateDomain {
        if !self.pinned {
            return StateDomain::Unpinned;
        }
        let Some(own) = domain(PINNED, &state.id) else {
            return StateDomain::Unrecorded;
        };
        let mut states = own.to_vec();
        if shared {
            states.extend(domain(SHARED, &state.id).unwrap_or_default());
        }
        let owned = |names: &[&str]| names.iter().map(|n| (*n).to_owned()).collect();
        let outside = state.properties.iter().filter_map(|(key, value)| {
            let fault = match states.iter().find(|(property, _)| property == key) {
                None => DomainFault::UnknownProperty {
                    properties: owned(&states.iter().map(|(p, _)| *p).collect::<Vec<_>>()),
                },
                Some((_, values)) if !values.contains(&value.as_str()) => {
                    DomainFault::ValueOutside {
                        values: owned(values),
                    }
                }
                Some(_) => return None,
            };
            let older = domain(OLDER, &state.id).is_some_and(|older| {
                older
                    .iter()
                    .any(|(property, values)| property == key && values.contains(&value.as_str()))
            });
            Some(OutOfDomain {
                key: key.clone(),
                value: value.clone(),
                fault,
                valid_at: if older {
                    vec!["1.0".to_owned()]
                } else {
                    Vec::new()
                },
            })
        });
        StateDomain::Checked(outside.collect())
    }
}

fn lowered_at(source: &str, registry: &Tables) -> BlockArrayIr {
    let module = parse(source).unwrap_or_else(|e| panic!("parse failed: {e}\nsource:\n{source}"));
    let ir = lower(&module);
    lower_to_block_array(&ir, &resolve(&ir, None), Some(registry))
}

fn floored(target: &str) -> String {
    format!("theme t:\n  slot f -> {target}\n\nstruct s size=3x3\n  floor mat_slot=f\n")
}

/// Whether any structure's palette holds `state`, as the palette prints it.
fn painted(out: &BlockArrayIr, state: &str) -> bool {
    out.structures.values().any(|array| {
        array.palette.entries.iter().any(|entry| {
            let printed = if entry.properties.is_empty() {
                entry.id.clone()
            } else {
                format!("{}[{}]", entry.id, entry.properties_text())
            };
            printed == state
        })
    })
}

#[test]
fn a_property_the_block_lacks_is_refused_at_the_literal() {
    let source = floored("@oak_log[axs=x]");
    let out = lowered_at(&source, &Tables::pinned());
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::StateDomain,
            "@oak_log[axs=x]",
            "`minecraft:oak_log` has no state `axs` at test 2.0; its states are axis",
            vec![
                "did you mean `axis=x`?",
                "remove `axs` from the state literal, or correct it to a state test 2.0 takes",
            ],
        )],
    );
    // `spec/lint` "Machine-readable payload".
    assert_eq!(
        serde_json::to_value(&out.diagnostics[0].data).expect("the payload serialises"),
        json!({
            "kind": "state_domain",
            "id": "minecraft:oak_log",
            "key": "axs",
            "value": "x",
            "registry": "test 2.0",
            "reason": "unknown_property",
            "valid": ["axis"],
            "origin": "literal",
            "suggestion": "axis",
        }),
    );
    assert_eq!(
        solid_cells(only_structure(&out)),
        0,
        "the floor is not built"
    );
}

#[test]
fn a_property_on_a_block_with_no_states_is_only_removed() {
    let source = floored("@oak_planks[axis=x]");
    let out = lowered_at(&source, &Tables::pinned());
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::StateDomain,
            "@oak_planks[axis=x]",
            "`minecraft:oak_planks` has no state `axis` at test 2.0; it takes no state",
            vec!["remove `axis` from the state literal"],
        )],
    );
    assert_eq!(
        solid_cells(only_structure(&out)),
        0,
        "the floor is not built"
    );
}

/// The note every finding on a pair of cobblestone [`NATIVE`] names opens with.
const OWN_NAME: &str = "`{key}` is test 2.0's own name for a state of `minecraft:cobblestone`, but a \
                        state literal names the block's canonical states, which the state map \
                        writes as test 2.0's";

fn own_name(key: &str) -> String {
    OWN_NAME.replace("{key}", key)
}

/// A struct whose one raw block is `mat`.
fn raw(mat: &str) -> String {
    format!("struct s size=3x3\n  raw_block mat={mat} at=1,0,1\n")
}

#[test]
fn the_targets_own_name_for_a_state_on_a_token_names_the_token_of_the_block_it_picks() {
    let source = floored("@cobblestone[variant=mossy]");
    let out = lowered_at(&source, &Tables::pinned());
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::StateDomain,
            "@cobblestone[variant=mossy]",
            "`minecraft:cobblestone` has no state `variant` at test 2.0; it takes no state",
            vec![
                own_name("variant").as_str(),
                "test 2.0 writes `minecraft:mossy_cobblestone` as \
                 `minecraft:cobblestone[variant=mossy]`: write the canonical token \
                 `@mossy_cobblestone` in its place",
            ],
        )],
    );
}

#[test]
fn the_targets_own_name_for_a_state_on_a_raw_block_binds_the_token_to_a_slot() {
    let source = raw("minecraft:cobblestone[variant=mossy]");
    let out = lowered_at(&source, &Tables::pinned());
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::StateDomain,
            "minecraft:cobblestone[variant=mossy]",
            "`minecraft:cobblestone` has no state `variant` at test 2.0; its states are axis",
            vec![
                own_name("variant").as_str(),
                "test 2.0 writes `minecraft:mossy_cobblestone` as \
                 `minecraft:cobblestone[variant=mossy]`: bind the canonical token \
                 `@mossy_cobblestone` to a theme slot instead",
            ],
        )],
    );
}

#[test]
fn the_targets_own_name_for_a_state_that_picks_several_blocks_names_each_token() {
    let source = raw("minecraft:cobblestone[variant=cracked]");
    let out = lowered_at(&source, &Tables::pinned());
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::StateDomain,
            "minecraft:cobblestone[variant=cracked]",
            "`minecraft:cobblestone` has no state `variant` at test 2.0; its states are axis",
            vec![
                own_name("variant").as_str(),
                "test 2.0 writes `minecraft:cracked_cobblestone`, \
                 `minecraft:crumbled_cobblestone` as `minecraft:cobblestone[variant=cracked]`: \
                 bind one of the canonical tokens `@cracked_cobblestone`, \
                 `@crumbled_cobblestone` to a theme slot instead",
            ],
        )],
    );
}

#[test]
fn the_targets_own_names_in_one_literal_name_only_the_blocks_that_carry_them_all() {
    let source = raw("minecraft:cobblestone[variant=cracked,weathering=old]");
    let out = lowered_at(&source, &Tables::pinned());
    let both = "test 2.0 writes `minecraft:crumbled_cobblestone` as \
                `minecraft:cobblestone[variant=cracked,weathering=old]`: bind the canonical token \
                `@crumbled_cobblestone` to a theme slot instead";
    assert_eq!(
        findings(&source, &out),
        [
            (
                DiagnosticCode::StateDomain,
                "minecraft:cobblestone[variant=cracked,weathering=old]",
                "`minecraft:cobblestone` has no state `variant` at test 2.0; its states are axis",
                vec![own_name("variant").as_str(), both],
            ),
            (
                DiagnosticCode::StateDomain,
                "minecraft:cobblestone[variant=cracked,weathering=old]",
                "`minecraft:cobblestone` has no state `weathering` at test 2.0; its states are \
                 axis",
                vec![own_name("weathering").as_str(), both],
            ),
        ],
    );
}

#[test]
fn the_targets_own_names_no_block_carries_together_keep_the_fix_that_removes_them() {
    let source = raw("minecraft:cobblestone[variant=mossy,weathering=old]");
    let out = lowered_at(&source, &Tables::pinned());
    let remove = |key: &str| {
        format!("remove `{key}` from the state literal, or correct it to a state test 2.0 takes")
    };
    assert_eq!(
        findings(&source, &out),
        [
            (
                DiagnosticCode::StateDomain,
                "minecraft:cobblestone[variant=mossy,weathering=old]",
                "`minecraft:cobblestone` has no state `variant` at test 2.0; its states are axis",
                vec![own_name("variant").as_str(), remove("variant").as_str()],
            ),
            (
                DiagnosticCode::StateDomain,
                "minecraft:cobblestone[variant=mossy,weathering=old]",
                "`minecraft:cobblestone` has no state `weathering` at test 2.0; its states are \
                 axis",
                vec![
                    own_name("weathering").as_str(),
                    remove("weathering").as_str()
                ],
            ),
        ],
    );
}

#[test]
fn the_targets_own_name_for_the_state_its_block_is_written_with_is_removed() {
    let source = floored("@cobblestone[variant=plain]");
    let out = lowered_at(&source, &Tables::pinned());
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::StateDomain,
            "@cobblestone[variant=plain]",
            "`minecraft:cobblestone` has no state `variant` at test 2.0; it takes no state",
            vec![
                own_name("variant").as_str(),
                "remove `variant` from the state literal",
            ],
        )],
    );
}

#[test]
fn the_targets_own_name_for_a_state_that_picks_no_block_is_said_and_removed() {
    let source = floored("@cobblestone[variant=smooth]");
    let out = lowered_at(&source, &Tables::pinned());
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::StateDomain,
            "@cobblestone[variant=smooth]",
            "`minecraft:cobblestone` has no state `variant` at test 2.0; it takes no state",
            vec![
                own_name("variant").as_str(),
                "remove `variant` from the state literal",
            ],
        )],
    );
}

#[test]
fn a_value_the_target_gives_its_own_state_none_of_is_corrected_not_removed() {
    let source = floored("@cobblestone[variant=mosy]");
    let out = lowered_at(&source, &Tables::pinned());
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::StateDomain,
            "@cobblestone[variant=mosy]",
            "`minecraft:cobblestone` has no state `variant` at test 2.0; it takes no state",
            vec![
                own_name("variant").as_str(),
                "`mosy` is none of the values test 2.0 gives `variant`, which are plain, mossy, \
                 cracked, lichen, smooth",
                "did you mean `variant=mossy`?",
                "correct `variant` to one of its values",
            ],
        )],
    );
}

#[test]
fn the_versions_that_take_the_targets_own_name_are_named_beside_the_token() {
    let source = floored("@cobblestone[variant=lichen]");
    let out = lowered_at(&source, &Tables::pinned());
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::StateDomain,
            "@cobblestone[variant=lichen]",
            "`minecraft:cobblestone` has no state `variant` at test 2.0; it takes no state",
            vec![
                own_name("variant").as_str(),
                "`variant=lichen` is valid at 1.0: pass that version as `--target`",
                "test 2.0 writes `minecraft:lichen_cobblestone` as \
                 `minecraft:cobblestone[variant=lichen]`: write the canonical token \
                 `@lichen_cobblestone` in its place",
            ],
        )],
    );
}

/// The findings of `source`, which binds `@oak_stairs[facing=up]` once, when the literal is all
/// it reports.
fn the_stair_literal_alone(source: &str, out: &BlockArrayIr) {
    assert_eq!(
        findings(source, out),
        [(
            DiagnosticCode::StateDomain,
            "@oak_stairs[facing=up]",
            "`minecraft:oak_stairs` takes no `facing=up` at test 2.0; `facing` takes north, \
             south, west, east",
            vec![
                "correct the state literal to a value test 2.0 takes, or leave `facing` out for \
                 the block's default",
            ],
        )],
    );
}

#[test]
fn a_roof_whose_material_is_outside_its_block_is_not_built() {
    let source = "theme t:\n  slot r -> @oak_stairs[facing=up]\n\nstruct s size=3x3\n  roof kind=gable mat_slot=r\n";
    let out = lowered_at(source, &Tables::pinned());
    the_stair_literal_alone(source, &out);
    assert_eq!(solid_cells(only_structure(&out)), 0, "no roof falls back");
}

#[test]
fn walls_gain_no_row_under_a_roof_whose_material_is_outside_its_block() {
    let body = |walls: &str| {
        format!(
            "theme t:\n  slot wall -> @cobblestone\n  slot r -> @oak_stairs[facing=up]\n\n\
             struct s size=7x5\n  walls mat_slot=wall height=3{walls}\n  \
             roof kind=gable mat_slot=r overhang=1\n"
        )
    };
    let source = body(" to_roof=true");
    let out = lowered_at(&source, &Tables::pinned());
    the_stair_literal_alone(&source, &out);
    assert_eq!(
        only_structure(&out),
        only_structure(&lowered_at(&body(""), &Tables::pinned())),
        "the walls end at their `height=` rows",
    );
}

#[test]
fn an_eave_stair_whose_material_is_outside_its_block_is_not_built() {
    let roofed = "theme t:\n  slot wall -> @cobblestone\n  slot eave -> @oak_stairs[facing=up]\n\n\
                  struct s size=3x1\n  walls mat_slot=wall height=1\n  \
                  roof kind=flat mat_slot=wall overhang=1\n";
    let source = format!(
        "{roofed}  stair id=eave kind=stairs mat_slot=eave side=front half=top facing=out\n"
    );
    let out = lowered_at(&source, &Tables::pinned());
    the_stair_literal_alone(&source, &out);
    assert_eq!(
        only_structure(&out),
        only_structure(&lowered_at(roofed, &Tables::pinned())),
        "no eave band falls back",
    );
}

#[test]
fn a_pressure_plate_whose_material_is_outside_its_block_is_not_placed() {
    let plated = |state: &str| {
        format!(
            "theme t:\n  slot p -> {state}\n\nstruct s size=3x3\n  \
             pressure_plate at=inside.front offset=1 mat_slot=p\n"
        )
    };
    let source = plated("@oak_log[axis=q]");
    let out = lowered_at(&source, &Tables::pinned());
    let found: Vec<(DiagnosticCode, &str)> = findings(&source, &out)
        .into_iter()
        .map(|(code, at, ..)| (code, at))
        .collect();
    assert_eq!(found, [(DiagnosticCode::StateDomain, "@oak_log[axis=q]")]);
    assert_eq!(solid_cells(only_structure(&out)), 0, "no default plate");

    // A literal the target takes on a plate still defers, since a plate's states are its own.
    let source = plated("@oak_pressure_plate[powered=true]");
    let out = lowered_at(&source, &Tables::pinned());
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::DeferredMember,
            "pressure_plate at=inside.front offset=1 mat_slot=p",
            "pressure_plate does not honour bracketed state literals; the `mat_slot=` binding to \
             `minecraft:oak_pressure_plate[...]` was not applied",
            vec![
                "drop the bracketed states from the slot's binding, so that it binds \
                 `minecraft:oak_pressure_plate` alone",
            ],
        )]
    );
    assert_eq!(solid_cells(only_structure(&out)), 0);

    // One on a block that is no plate falls back to the default plate.
    let source = plated("@oak_log[axis=x]");
    let out = lowered_at(&source, &Tables::pinned());
    let found: Vec<(DiagnosticCode, &str)> = findings(&source, &out)
        .into_iter()
        .map(|(code, at, ..)| (code, at))
        .collect();
    assert_eq!(
        found,
        [(DiagnosticCode::IncompatibleMaterial, "@oak_log[axis=x]")]
    );
    assert!(painted(&out, "minecraft:oak_pressure_plate"));
}

#[test]
fn a_door_whose_material_is_outside_its_block_is_not_set_in_the_wall() {
    let walled = "theme t:\n  slot wall -> @cobblestone\n  slot d -> @oak_door[hinge=up]\n\n\
                  struct s size=3x5\n  walls mat_slot=wall height=3\n";
    let source = format!("{walled}  door side=front at=center mat_slot=d\n");
    let out = lowered_at(&source, &Tables::pinned());
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::StateDomain,
            "@oak_door[hinge=up]",
            "`minecraft:oak_door` takes no `hinge=up` at test 2.0; `hinge` takes left, right",
            vec![
                "correct the state literal to a value test 2.0 takes, or leave `hinge` out for \
                 the block's default",
            ],
        )],
    );
    assert_eq!(
        only_structure(&out),
        only_structure(&lowered_at(walled, &Tables::pinned())),
        "no default door stands in the wall",
    );
}

#[test]
fn a_button_whose_material_is_outside_its_block_is_not_hung() {
    let walled = "theme t:\n  slot wall -> @cobblestone\n  slot knob -> @oak_log[axis=q]\n\n\
                  struct s size=5x5\n  walls mat_slot=wall height=3\n";
    let source = format!("{walled}  button at=inside.back offset=1 y=1 mat_slot=knob\n");
    let out = lowered_at(&source, &Tables::pinned());
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::StateDomain,
            "@oak_log[axis=q]",
            "`minecraft:oak_log` takes no `axis=q` at test 2.0; `axis` takes x, y, z",
            vec![
                "did you mean `axis=x`?",
                "correct the state literal to a value test 2.0 takes, or leave `axis` out for \
                 the block's default",
            ],
        )],
    );
    assert_eq!(
        only_structure(&out),
        only_structure(&lowered_at(walled, &Tables::pinned())),
        "no default button hangs on the wall",
    );

    // A literal the target takes falls back to the default button, a log being no button.
    let source = source.replace("axis=q", "axis=x");
    let out = lowered_at(&source, &Tables::pinned());
    let found: Vec<(DiagnosticCode, &str)> = findings(&source, &out)
        .into_iter()
        .map(|(code, at, ..)| (code, at))
        .collect();
    assert_eq!(
        found,
        [(DiagnosticCode::IncompatibleMaterial, "@oak_log[axis=x]")]
    );
    assert!(painted(
        &out,
        "minecraft:oak_button[face=wall,facing=south]"
    ));
}

#[test]
fn a_chest_whose_material_is_outside_its_block_is_not_set_against_the_wall() {
    let walled = "theme t:\n  slot wall -> @cobblestone\n  slot c -> @chest[type=double]\n\n\
                  struct s size=5x5\n  walls mat_slot=wall height=3\n";
    let source = format!("{walled}  chest at=inside.back offset=2 y=1 mat_slot=c\n");
    let out = lowered_at(&source, &Tables::pinned());
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::StateDomain,
            "@chest[type=double]",
            "`minecraft:chest` takes no `type=double` at test 2.0; `type` takes single, left, right",
            vec![
                "correct the state literal to a value test 2.0 takes, or leave `type` out for \
                 the block's default",
            ],
        )],
    );
    assert_eq!(
        only_structure(&out),
        only_structure(&lowered_at(walled, &Tables::pinned())),
        "no default chest stands against the wall",
    );
}

#[test]
fn a_value_outside_the_property_names_the_values_it_takes() {
    let source = floored("@oak_log[axis=q]");
    let out = lowered_at(&source, &Tables::pinned());
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::StateDomain,
            "@oak_log[axis=q]",
            "`minecraft:oak_log` takes no `axis=q` at test 2.0; `axis` takes x, y, z",
            vec![
                "did you mean `axis=x`?",
                "correct the state literal to a value test 2.0 takes, or leave `axis` out for \
                 the block's default",
            ],
        )],
    );
    assert_eq!(
        serde_json::to_value(&out.diagnostics[0].data).expect("the payload serialises"),
        json!({
            "kind": "state_domain",
            "id": "minecraft:oak_log",
            "key": "axis",
            "value": "q",
            "registry": "test 2.0",
            "reason": "value_outside",
            "valid": ["x", "y", "z"],
            "origin": "literal",
            "suggestion": "x",
        }),
    );
}

#[test]
fn a_pair_another_version_takes_offers_that_version_as_the_target() {
    let source = floored("@creaking_heart[active=true]");
    let out = lowered_at(&source, &Tables::pinned());
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::StateDomain,
            "@creaking_heart[active=true]",
            "`minecraft:creaking_heart` has no state `active` at test 2.0; its states are axis, \
             creaking_heart_state, natural",
            vec![
                "`active=true` is valid at 1.0: pass that version as `--target`, or correct the \
                 state literal to a state test 2.0 takes",
            ],
        )],
    );
    assert_eq!(
        serde_json::to_value(&out.diagnostics[0].data).expect("the payload serialises"),
        json!({
            "kind": "state_domain",
            "id": "minecraft:creaking_heart",
            "key": "active",
            "value": "true",
            "registry": "test 2.0",
            "reason": "unknown_property",
            "valid": ["axis", "creaking_heart_state", "natural"],
            "origin": "literal",
            "valid_at": ["1.0"],
        }),
    );
}

#[test]
fn each_pair_outside_is_its_own_finding() {
    let source = floored("@oak_log[lit=true,axis=q]");
    let out = lowered_at(&source, &Tables::pinned());
    let found: Vec<(DiagnosticCode, &str, &str)> = findings(&source, &out)
        .into_iter()
        .map(|(code, at, primary, _)| (code, at, primary))
        .collect();
    assert_eq!(
        found,
        [
            (
                DiagnosticCode::StateDomain,
                "@oak_log[lit=true,axis=q]",
                "`minecraft:oak_log` takes no `axis=q` at test 2.0; `axis` takes x, y, z",
            ),
            (
                DiagnosticCode::StateDomain,
                "@oak_log[lit=true,axis=q]",
                "`minecraft:oak_log` has no state `lit` at test 2.0; its states are axis",
            ),
        ],
    );
}

#[test]
fn a_walkway_whose_path_is_outside_its_block_is_not_laid() {
    let duo = |axis: &str| {
        duo_with(&format!(
            "connect anchor.entry to peer.entry path=@oak_log[axis={axis}]"
        ))
    };
    let source = duo("q");
    let out = lowered_at(&source, &Tables::pinned());
    let found: Vec<(DiagnosticCode, &str)> = findings(&source, &out)
        .into_iter()
        .map(|(code, at, ..)| (code, at))
        .collect();
    assert_eq!(found, [(DiagnosticCode::StateDomain, "@oak_log[axis=q]")]);
    assert!(out.walkways.is_empty(), "{:?}", out.walkways.keys());

    let laid = lowered_at(&duo("z"), &Tables::pinned());
    assert_eq!(laid.walkways.len(), 1, "{:?}", laid.diagnostics);
    assert_eq!(laid.diagnostics, []);
}

#[test]
fn a_state_lowering_derives_outside_its_block_is_refused_at_the_member() {
    let source = "theme t:\n  slot wall -> @cobblestone\n  slot eave -> @oak_stairs\n\n\
                  struct s size=3x1\n  walls mat_slot=wall height=1\n  \
                  roof kind=flat mat_slot=wall overhang=1\n  \
                  stair id=eave kind=stairs mat_slot=eave side=front half=top facing=out\n";
    let out = lowered_at(source, &Tables::pinned());
    assert_eq!(
        findings(source, &out),
        [(
            DiagnosticCode::StateDomain,
            "stair id=eave kind=stairs mat_slot=eave side=front half=top facing=out",
            "`minecraft:oak_stairs` has no state `shape` at test 2.0; its states are facing, \
             half, waterlogged",
            vec![
                "lowering derived this state for the member, so Cairn's derivation or the \
                 registry pack's table for the block is wrong; bind the member's material to \
                 another block",
            ],
        )],
    );
    assert_eq!(
        serde_json::to_value(&out.diagnostics[0].data).expect("the payload serialises"),
        json!({
            "kind": "state_domain",
            "id": "minecraft:oak_stairs",
            "key": "shape",
            "value": "straight",
            "registry": "test 2.0",
            "reason": "unknown_property",
            "valid": ["facing", "half", "waterlogged"],
            "origin": "derived",
        }),
    );
}

#[test]
fn an_instrument_the_target_lacks_is_refused_on_its_value_and_builds_no_note_block() {
    let source = "struct s size=3x3\n  note_block at=1,0,1 instrument=trumpet\n  \
                  note_block at=0,0,0 instrument=bitt\n";
    let out = lowered_at(source, &Tables::pinned());
    assert_eq!(
        findings(source, &out),
        [
            (
                DiagnosticCode::StateDomain,
                "trumpet",
                "`minecraft:note_block` takes no `instrument=trumpet` at test 2.0; `instrument` \
                 takes harp, bit",
                vec![
                    "`instrument=trumpet` is valid at 1.0: pass that version as `--target`, or \
                     give `instrument=` a value test 2.0 takes",
                ],
            ),
            (
                DiagnosticCode::StateDomain,
                "bitt",
                "`minecraft:note_block` takes no `instrument=bitt` at test 2.0; `instrument` takes \
                 harp, bit",
                vec![
                    "did you mean `instrument=bit`?",
                    "give `instrument=` a value test 2.0 takes, or leave `instrument=` out",
                ],
            ),
        ],
    );
    assert_eq!(
        serde_json::to_value(&out.diagnostics[1].data).expect("the payload serialises"),
        json!({
            "kind": "state_domain",
            "id": "minecraft:note_block",
            "key": "instrument",
            "value": "bitt",
            "registry": "test 2.0",
            "reason": "value_outside",
            "valid": ["harp", "bit"],
            "origin": "argument",
            "suggestion": "bit",
        }),
    );
    assert_eq!(solid_cells(only_structure(&out)), 0);
}

#[test]
fn a_beam_bound_to_a_block_whose_axis_is_not_xyz_is_built_from_the_default_beam() {
    let source = "theme t:\n  slot wall -> @cobblestone\n\n\
                  struct s size=3x3\n  walls mat_slot=wall height=1\n  \
                  beam kind=pillar mat_slot=wall at=front.top\n";
    let out = lowered_at(source, &Tables::pinned());
    assert_eq!(
        findings(source, &out),
        [(
            DiagnosticCode::IncompatibleMaterial,
            "@cobblestone",
            "beam derives `axis` from the wall it lies along and `minecraft:cobblestone` is not a \
             pillar, so those states have nowhere to go",
            vec![
                "bind the slot to a block whose `axis` takes `x`, `y` and `z`, such as a log — the \
                 registry pack's `beam.default` resolves to one",
                "reached through `mat_slot=wall`, so every member reading that slot has it too",
            ],
        )],
    );
    assert!(painted(&out, "minecraft:oak_log[axis=x]"));
}

#[test]
fn a_state_lowering_derives_on_a_members_default_block_is_read_with_every_block_its_id_writes() {
    let source = "theme t:\n  slot wall -> @cobblestone\n\n\
                  struct s size=3x1\n  walls mat_slot=wall height=1\n  \
                  roof kind=flat mat_slot=wall overhang=1\n  \
                  stair id=eave kind=stairs side=front half=top facing=out\n";
    let out = lowered_at(source, &Tables::pinned());
    assert_eq!(findings(source, &out), []);
    assert!(painted(
        &out,
        "minecraft:spruce_stairs[facing=south,half=top,shape=straight]"
    ));
}

#[test]
fn a_raw_blocks_state_is_read_with_every_block_its_id_writes() {
    let source = "struct s size=3x3\n  raw_block mat=minecraft:cobblestone[axis=x] at=0,0,0\n";
    let out = lowered_at(source, &Tables::pinned());
    assert_eq!(findings(source, &out), []);
    assert!(painted(&out, "minecraft:cobblestone[axis=x]"));
}

/// A beam laid on the block `slot` binds `b` to.
fn framed(slot: &str) -> String {
    format!(
        "theme t:\n  slot wall -> @cobblestone\n  slot b -> {slot}\n\n\
         struct s size=3x3\n  walls mat_slot=wall height=1\n  \
         beam kind=pillar mat_slot=b at=front.top\n"
    )
}

/// The refusal of [`framed`]'s beam on `@cobblestone`, which is no pillar.
fn no_pillar() -> Finding<'static> {
    (
        DiagnosticCode::IncompatibleMaterial,
        "@cobblestone",
        "beam derives `axis` from the wall it lies along and `minecraft:cobblestone` is not a \
         pillar, so those states have nowhere to go",
        vec![
            "bind the slot to a block whose `axis` takes `x`, `y` and `z`, such as a log — the \
             registry pack's `beam.default` resolves to one",
            "reached through `mat_slot=b`, so every member reading that slot has it too",
        ],
    )
}

/// An eave stair on the block `slot` binds `eave` to.
fn eaved(slot: &str) -> String {
    format!(
        "theme t:\n  slot wall -> @cobblestone\n  slot eave -> {slot}\n\n\
         struct s size=3x1\n  walls mat_slot=wall height=1\n  \
         roof kind=flat mat_slot=wall overhang=1\n  {EAVE}\n"
    )
}

/// The eave stair of [`eaved`].
const EAVE: &str = "stair id=eave kind=stairs mat_slot=eave side=front half=top facing=out";

#[test]
fn a_beam_is_a_pillar_through_a_pack_material_where_through_its_canonical_token_it_is_not() {
    let tables = Tables::with_materials(&[("frame.stone", "minecraft:cobblestone")]);
    let source = framed("@frame.stone");
    let out = lowered_at(&source, &tables);
    assert_eq!(findings(&source, &out), []);
    assert!(painted(&out, "minecraft:cobblestone[axis=x]"));
    let source = framed("@cobblestone");
    let out = lowered_at(&source, &tables);
    assert_eq!(findings(&source, &out), [no_pillar()]);
    assert!(painted(&out, "minecraft:oak_log[axis=x]"));
}

#[test]
fn an_eave_takes_a_shape_through_a_pack_material_where_through_its_canonical_token_it_does_not() {
    let tables = Tables::with_materials(&[("roof.warm", "minecraft:oak_stairs")]);
    let source = eaved("@roof.warm");
    let out = lowered_at(&source, &tables);
    assert_eq!(findings(&source, &out), []);
    assert!(painted(
        &out,
        "minecraft:oak_stairs[facing=south,half=top,shape=straight]"
    ));
    let source = eaved("@oak_stairs");
    let out = lowered_at(&source, &tables);
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::StateDomain,
            EAVE,
            "`minecraft:oak_stairs` has no state `shape` at test 2.0; its states are facing, \
             half, waterlogged",
            vec![
                "lowering derived this state for the member, so Cairn's derivation or the \
                 registry pack's table for the block is wrong; bind the member's material to \
                 another block",
            ],
        )],
    );
}

#[test]
fn an_eave_whose_binding_is_refused_is_built_from_a_default_read_with_every_block_its_id_writes() {
    let source = eaved("@cobblestone");
    let out = lowered_at(&source, &Tables::pinned());
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::IncompatibleMaterial,
            "@cobblestone",
            "eave `stair` derives `facing` / `half` / `shape` from its own arguments and \
             `minecraft:cobblestone` is not a stair, so those states have nowhere to go",
            vec![
                "bind the slot to a `*_stairs` material — the registry pack's `roof.dark_wood`, \
                 `roof.light_wood`, `roof.warm_wood`, `roof.cool_wood` and `arch.default` all \
                 resolve to one",
                "reached through `mat_slot=eave`, so every member reading that slot has it too",
            ],
        )],
    );
    assert!(painted(
        &out,
        "minecraft:spruce_stairs[facing=south,half=top,shape=straight]"
    ));
}

#[test]
fn a_default_beam_of_the_refused_bindings_own_id_is_read_with_every_block_its_id_writes() {
    let tables = Tables::with_materials(&[("beam.default", "minecraft:cobblestone")]);
    let source = framed("@cobblestone");
    let out = lowered_at(&source, &tables);
    assert_eq!(findings(&source, &out), [no_pillar()]);
    assert!(painted(&out, "minecraft:cobblestone[axis=x]"));
}

#[test]
fn a_wall_sign_a_standing_signs_binding_hangs_is_read_with_every_block_its_id_writes() {
    let source = "theme t:\n  slot wall -> @cobblestone\n  slot sign -> @oak_sign\n\n\
                  struct s size=5x5\n  walls mat_slot=wall height=3\n  \
                  sign mat_slot=sign at=inside.front offset=2 y=1\n";
    let out = lowered_at(source, &Tables::pinned());
    assert_eq!(findings(source, &out), []);
    assert!(painted(&out, "minecraft:oak_wall_sign[facing=north]"));
}

#[test]
fn a_beam_whose_line_writes_axis_says_its_axis_comes_from_that_line() {
    let source = "theme t:\n  slot wall -> @cobblestone\n\n\
                  struct s size=3x3\n  walls mat_slot=wall height=1\n  \
                  beam kind=pillar mat_slot=wall at=front.top axis=y\n";
    let out = lowered_at(source, &Tables::pinned());
    assert_eq!(
        findings(source, &out),
        [(
            DiagnosticCode::IncompatibleMaterial,
            "@cobblestone",
            "beam derives `axis` from its line's `axis=` and `minecraft:cobblestone` is not a \
             pillar, so those states have nowhere to go",
            vec![
                "bind the slot to a block whose `axis` takes `x`, `y` and `z`, such as a log — the \
                 registry pack's `beam.default` resolves to one",
                "reached through `mat_slot=wall`, so every member reading that slot has it too",
            ],
        )],
    );
    assert!(painted(&out, "minecraft:oak_log[axis=y]"));
}

#[test]
fn a_beam_is_laid_from_any_block_where_the_target_cannot_say_whether_it_is_a_pillar() {
    let unpinned = Tables {
        ids: Vec::new(),
        pinned: false,
        materials: &[],
    };
    for (registry, slot) in [(unpinned, "cobblestone"), (Tables::pinned(), "gravel")] {
        let source = format!(
            "theme t:\n  slot wall -> @cobblestone\n  slot b -> @{slot}\n\n\
             struct s size=3x3\n  walls mat_slot=wall height=1\n  \
             beam kind=pillar mat_slot=b at=front.top\n"
        );
        let out = lowered_at(&source, &registry);
        assert_eq!(findings(&source, &out), [], "{slot}");
        assert!(
            painted(&out, &format!("minecraft:{slot}[axis=x]")),
            "{slot}"
        );
    }
}

#[test]
fn a_material_its_target_refuses_builds_no_beam_trapdoor_or_chest_and_their_unread_states_say_so() {
    for (slot, line, refused, unread) in [
        (
            "@oak_log[axis=w]",
            "beam kind=pillar mat_slot=m at=front.top axis=3",
            (
                "`minecraft:oak_log` takes no `axis=w` at test 2.0; `axis` takes x, y, z",
                vec![
                    "did you mean `axis=x`?",
                    "correct the state literal to a value test 2.0 takes, or leave `axis` out for \
                     the block's default",
                ],
            ),
            (
                "`axis=` must be `x`, `y` or `z`, not integer `3`; the value was ignored",
                "this beam is not laid either way — see the finding on the material its \
                 `mat_slot=` names",
            ),
        ),
        (
            "@oak_trapdoor[half=middle]",
            "trapdoor mat_slot=m at=1,1,1 open=3",
            (
                "`minecraft:oak_trapdoor` takes no `half=middle` at test 2.0; `half` takes top, \
                 bottom",
                vec![
                    "correct the state literal to a value test 2.0 takes, or leave `half` out for \
                     the block's default",
                ],
            ),
            (
                "`open=` must be `true` or `false`, not integer `3`; the value was ignored",
                "this trapdoor is not built either way — see the finding on the material its \
                 `mat_slot=` names",
            ),
        ),
        (
            "@chest[type=double]",
            "chest mat_slot=m at=inside.back offset=2 y=1 size=3",
            (
                "`minecraft:chest` takes no `type=double` at test 2.0; `type` takes single, left, \
                 right",
                vec![
                    "correct the state literal to a value test 2.0 takes, or leave `type` out for \
                     the block's default",
                ],
            ),
            (
                "`size=` must be `single`, not integer `3`; the value was ignored",
                "this chest is not built either way — see the finding on the material its \
                 `mat_slot=` names",
            ),
        ),
    ] {
        let walled = format!(
            "theme t:\n  slot wall -> @cobblestone\n  slot m -> {slot}\n\n\
             struct s size=5x5\n  walls mat_slot=wall height=3\n"
        );
        let source = format!("{walled}  {line}\n");
        let out = lowered_at(&source, &Tables::pinned());
        assert_eq!(
            findings(&source, &out),
            [
                (DiagnosticCode::StateDomain, slot, refused.0, refused.1),
                (
                    DiagnosticCode::IgnoredArgument,
                    "3",
                    unread.0,
                    vec![unread.1]
                ),
            ],
            "{line}",
        );
        assert_eq!(
            only_structure(&out),
            only_structure(&lowered_at(&walled, &Tables::pinned())),
            "{line}",
        );
    }
}

#[test]
fn a_derived_pair_another_version_takes_names_it_and_offers_no_literal() {
    let source = "theme t:\n  slot wall -> @cobblestone\n  slot eave -> @spruce_stairs\n\n\
                  struct s size=3x1\n  walls mat_slot=wall height=1\n  \
                  roof kind=flat mat_slot=wall overhang=1\n  \
                  stair id=eave kind=stairs mat_slot=eave side=front half=top facing=out\n";
    let out = lowered_at(source, &Tables::pinned());
    assert_eq!(
        findings(source, &out),
        [(
            DiagnosticCode::StateDomain,
            "stair id=eave kind=stairs mat_slot=eave side=front half=top facing=out",
            "`minecraft:spruce_stairs` has no state `shape` at test 2.0; its states are facing, \
             half",
            vec![
                "`shape=straight` is valid at 1.0, but lowering derived this state for the \
                 member, so Cairn's derivation or the registry pack's table for the block is \
                 wrong; bind the member's material to another block",
            ],
        )],
    );
}

#[test]
fn a_walkway_whose_path_the_target_records_no_states_for_is_laid_unchecked() {
    let source = duo_with("connect anchor.entry to peer.entry path=@gravel[waterlogged=true]");
    let out = lowered_at(&source, &Tables::pinned());
    let found: Vec<(DiagnosticCode, &str)> = findings(&source, &out)
        .into_iter()
        .map(|(code, at, ..)| (code, at))
        .collect();
    assert_eq!(
        found,
        [(
            DiagnosticCode::StateLiteralUnchecked,
            "@gravel[waterlogged=true]"
        )]
    );
    assert_eq!(out.walkways.len(), 1, "{:?}", out.walkways.keys());
}

#[test]
fn a_block_the_target_records_no_states_for_is_written_unchecked() {
    let source = floored("@gravel[waterlogged=true]");
    let out = lowered_at(&source, &Tables::pinned());
    assert_eq!(
        findings(&source, &out),
        [(
            DiagnosticCode::StateLiteralUnchecked,
            "@gravel[waterlogged=true]",
            "`minecraft:gravel` is written with `waterlogged=true` unchecked: test 2.0's \
             registry pack records no states for the block",
            vec![
                "a property the block does not have, or a value outside its domain, reaches the \
                 structure file unchanged; check each one against the block's states in the \
                 target edition and version",
            ],
        )],
    );
    assert!(painted(&out, "minecraft:gravel[waterlogged=true]"));
}

#[test]
fn a_lowering_with_no_version_pinned_leaves_the_literal_to_one_that_pins() {
    let source = floored("@oak_log[axis=q]");
    let unpinned = Tables {
        pinned: false,
        ..Tables::pinned()
    };
    for out in [lowered(&source), lowered_at(&source, &unpinned)] {
        assert_eq!(out.diagnostics, []);
        assert!(painted(&out, "minecraft:oak_log[axis=q]"));
    }
}

#[test]
fn a_raw_blocks_id_and_states_are_checked_as_any_blocks_are() {
    // `spec/materials-themes` "Raw blocks".
    let source = "struct s size=3x3\n  raw_block mat=minecraft:oak_log[axs=x] at=1,0,1\n  \
                  raw_fill mat=minecraft:stonee from=0,0,0 to=0,0,2\n  \
                  raw_block mat=minecraft:oak_log[axis=z] at=2,0,1\n";
    let out = lowered_at(source, &Tables::pinned());
    assert_eq!(
        findings(source, &out),
        [
            (
                DiagnosticCode::StateDomain,
                "minecraft:oak_log[axs=x]",
                "`minecraft:oak_log` has no state `axs` at test 2.0; its states are axis",
                vec![
                    "did you mean `axis=x`?",
                    "remove `axs` from the state literal, or correct it to a state test 2.0 takes",
                ],
            ),
            (
                DiagnosticCode::UnknownId,
                "minecraft:stonee",
                "`minecraft:stonee` is not a block in `test 2.0`",
                vec![
                    "no block in `test 2.0` is near enough to suggest; pick a block this target \
                     has",
                ],
            ),
        ],
    );
    assert!(painted(&out, "minecraft:oak_log[axis=z]"));
    assert!(!painted(&out, "minecraft:oak_log[axs=x]"));
}

#[test]
fn a_raw_member_whose_cells_wait_is_still_checked_against_the_pinned_target() {
    // `spec/materials-themes` "Raw blocks": no theme binds the walls, so the rows above 0 wait.
    let source = "struct s size=3x3\n  walls height=3 mat_slot=w\n  \
                  raw_block mat=minecraft:oak_log[axs=x] at=1,1,1\n  \
                  raw_fill mat=minecraft:stonee from=0,1,0 to=0,1,2\n";
    let out = lowered_at(source, &Tables::pinned());
    let mut found = findings(source, &out);
    assert_eq!(found.remove(0).0, DiagnosticCode::NoThemeBound);
    assert_eq!(
        found,
        [
            (
                DiagnosticCode::DeferredMember,
                "raw_block mat=minecraft:oak_log[axs=x] at=1,1,1",
                "raw_block `at=1,1,1` does not fit in the struct (dims.y=1)",
                vec![
                    "a `walls` member that would reach this row paints nothing; the block is \
                     placed once that member's material resolves to a block",
                ],
            ),
            (
                DiagnosticCode::StateDomain,
                "minecraft:oak_log[axs=x]",
                "`minecraft:oak_log` has no state `axs` at test 2.0; its states are axis",
                vec![
                    "did you mean `axis=x`?",
                    "remove `axs` from the state literal, or correct it to a state test 2.0 takes",
                ],
            ),
            (
                DiagnosticCode::DeferredMember,
                "raw_fill mat=minecraft:stonee from=0,1,0 to=0,1,2",
                "raw_fill `to=0,1,2` does not fit in the struct (dims.y=1)",
                vec![
                    "a `walls` member that would reach these rows paints nothing; the box is \
                     filled once that member's material resolves to a block",
                ],
            ),
            (
                DiagnosticCode::UnknownId,
                "minecraft:stonee",
                "`minecraft:stonee` is not a block in `test 2.0`",
                vec![
                    "no block in `test 2.0` is near enough to suggest; pick a block this target \
                     has",
                ],
            ),
        ],
    );
}

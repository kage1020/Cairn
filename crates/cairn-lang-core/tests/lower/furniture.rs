//! A body's `place` builds a def inside it, turned to face away from its wall or the way its
//! `facing=` names, from the file's defs or the furniture library (`spec/components-editing-sites`
//! "A `def` placed in a body").

use cairn_lang_core::DiagnosticCode;
use cairn_lang_core::block_array::{
    AbsentConcept, BlockArrayIr, BlockIdSet, BlockState, DomainFault, OutOfDomain, StateDomain,
    TargetRegistry, UnmappedState,
};

use crate::common::{
    BORDER_REASON, Finding, blocks_where, border_block_absent, findings, lowered, lowered_with,
    lowered_with_resolver_diagnostics, only_structure,
};

const THEME: &str = "theme t:\n  slot wall -> @cobblestone\n  slot post -> @spruce_log\n\n";

/// A 7x5 struct with a floor and 3-row walls under `theme`, `members` after them.
fn hall_under(theme: &str, members: &str) -> String {
    format!(
        "{theme}struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  \
         {members}\n"
    )
}

/// A block as `id[properties]`, or its bare id, with its cell.
type Placed = ((u32, u32, u32), String);

/// The blocks other than cobblestone and air that `out` builds.
fn built(out: &BlockArrayIr) -> Vec<Placed> {
    blocks_where(only_structure(out), |id| {
        !matches!(id, "minecraft:cobblestone" | "minecraft:air")
    })
}

/// The blocks other than cobblestone and air that `src` builds, with no finding.
fn stood_in(src: &str) -> Vec<Placed> {
    let out = lowered(src);
    assert_eq!(findings(src, &out), Vec::<Finding<'_>>::new(), "{src}");
    built(&out)
}

/// [`stood_in`] the hall under [`THEME`].
fn stood(members: &str) -> Vec<Placed> {
    stood_in(&hall_under(THEME, members))
}

/// A finding as `(code, the text it spans, primary, notes)`.
type Owned = (DiagnosticCode, String, String, Vec<String>);

/// Each of `found` as an [`Owned`].
fn owned(found: Vec<Finding<'_>>) -> Vec<Owned> {
    found
        .into_iter()
        .map(|(code, at, primary, notes)| {
            (
                code,
                at.to_owned(),
                primary.to_owned(),
                notes.into_iter().map(str::to_owned).collect(),
            )
        })
        .collect()
}

/// Every finding lowering `src` raises.
fn found(src: &str) -> Vec<Owned> {
    owned(findings(src, &lowered(src)))
}

/// The findings `members` raises in the hall under `theme`, which builds nothing else.
fn refused_under(theme: &str, members: &str) -> Vec<Owned> {
    let src = hall_under(theme, members);
    assert_eq!(built(&lowered(&src)), [], "{members}");
    found(&src)
}

/// One `E_INVALID_MEMBER` on `line` with `primary` and `notes`.
fn invalid(line: &str, primary: &str, notes: &[&str]) -> Vec<Owned> {
    vec![(
        DiagnosticCode::InvalidMember,
        line.to_owned(),
        primary.to_owned(),
        notes.iter().map(|note| (*note).to_owned()).collect(),
    )]
}

/// [`refused_under`] [`THEME`].
fn refused(members: &str) -> Vec<Owned> {
    refused_under(THEME, members)
}

fn at(cell: (u32, u32, u32), block: &str) -> Placed {
    (cell, block.to_owned())
}

/// The note every refusal of a line's `at=` closes with.
const AT_FORMS: &str = "write `at=inside.<side>` to stand the def against the inside of a wall, \
                        where `<side>` is front, back, left or right, or `at=X,Y,Z` to stand it \
                        at a cell";

#[test]
fn a_library_table_stands_at_the_cell_it_names() {
    assert_eq!(
        stood("place use=table at=3,1,2"),
        [
            at((3, 1, 2), "minecraft:oak_fence"),
            at((3, 2, 2), "minecraft:oak_pressure_plate"),
        ],
    );
}

#[test]
fn a_chair_turns_its_back_away_from_the_way_it_faces() {
    let chair = |facing: &str| stood(&format!("place use=chair at=3,1,2{facing}"));
    let stair = |facing: &str| {
        [at(
            (3, 1, 2),
            &format!("minecraft:oak_stairs[facing={facing}]"),
        )]
    };
    assert_eq!(chair(""), stair("north"));
    assert_eq!(chair(" facing=south"), stair("north"));
    assert_eq!(chair(" facing=west"), stair("east"));
    assert_eq!(chair(" facing=north"), stair("south"));
    assert_eq!(chair(" facing=east"), stair("west"));
}

#[test]
fn by_a_wall_a_def_stands_one_cell_in_with_its_back_to_the_wall() {
    let chair = |side: &str| stood(&format!("place use=chair at=inside.{side} offset=2 y=1"));
    assert_eq!(
        chair("back"),
        [at((4, 1, 1), "minecraft:oak_stairs[facing=north]")],
    );
    assert_eq!(
        chair("front"),
        [at((2, 1, 3), "minecraft:oak_stairs[facing=south]")],
    );
    assert_eq!(
        chair("left"),
        [at((1, 1, 2), "minecraft:oak_stairs[facing=west]")],
    );
    assert_eq!(
        chair("right"),
        [at((5, 1, 2), "minecraft:oak_stairs[facing=east]")],
    );
}

#[test]
fn a_fireplace_spans_three_columns_of_its_wall() {
    let hearth = "minecraft:bricks";
    assert_eq!(
        stood("place use=fireplace at=inside.front offset=2 y=1"),
        [
            at((2, 1, 3), hearth),
            at((2, 2, 3), hearth),
            at((2, 3, 3), hearth),
            at((3, 1, 3), "minecraft:campfire[facing=north]"),
            at((3, 3, 3), hearth),
            at((4, 1, 3), hearth),
            at((4, 2, 3), hearth),
            at((4, 3, 3), hearth),
        ],
    );
}

#[test]
fn a_def_of_the_file_turns_its_cells_and_their_axes() {
    let theme = "theme t:\n  slot wall -> @cobblestone\n  slot beam -> @spruce_log[axis=x]\n  \
                 slot cap -> @oak_planks\n\n";
    let src = format!(
        "{theme}def bench size=2x1:\n  fill mat_slot=beam from=0,0,0 to=0,0,0\n  \
         fill mat_slot=cap from=1,0,0 to=1,0,0\n\n{}",
        hall_under("", "place use=bench at=2,1,1 facing=west"),
    );
    assert_eq!(
        stood_in(&src),
        [
            at((2, 1, 1), "minecraft:spruce_log[axis=z]"),
            at((2, 1, 2), "minecraft:oak_planks"),
        ],
    );
}

#[test]
fn the_body_theme_rebinds_a_library_slot() {
    let theme = "theme t:\n  slot wall -> @cobblestone\n  slot chair_seat -> @spruce_stairs[facing=north]\n\n";
    assert_eq!(
        stood_in(&hall_under(theme, "place use=chair at=3,1,2 facing=west")),
        [at((3, 1, 2), "minecraft:spruce_stairs[facing=east]")],
    );
}

#[test]
fn a_def_of_the_file_shadows_the_library_def_of_its_name() {
    let src = format!(
        "def table size=1x1:\n  fill mat_slot=post from=0,0,0 to=0,0,0\n\n{}",
        hall_under(THEME, "place use=table at=3,1,2"),
    );
    assert_eq!(stood_in(&src), [at((3, 1, 2), "minecraft:spruce_log")]);
}

/// A pinned `java 2.0` that declares the hall's cobblestone, the chair's stairs and an oak log,
/// and lacks Bedrock's border block. Its tables, when they record states, refuse a `facing=` that
/// is no compass direction or a `half=` other than top or bottom and check no other property;
/// its state map has no form for a log lying along `x`.
struct Pinned {
    ids: Vec<String>,
    recorded: bool,
}

impl Pinned {
    fn new() -> Self {
        let ids = ["cobblestone", "oak_log", "oak_stairs"].map(|id| format!("minecraft:{id}"));
        Self {
            ids: ids.to_vec(),
            recorded: true,
        }
    }

    /// [`Pinned::new`], with tables that record no block's states.
    fn unrecorded() -> Self {
        Self {
            recorded: false,
            ..Self::new()
        }
    }
}

impl TargetRegistry for Pinned {
    fn lookup(&self, _: &str) -> Option<BlockState> {
        None
    }

    fn known_tokens(&self) -> Vec<String> {
        Vec::new()
    }

    fn block_ids(&self) -> Option<BlockIdSet<'_>> {
        Some(BlockIdSet::new("java 2.0", &self.ids))
    }

    fn absent_concept(&self, id: &str) -> Option<AbsentConcept> {
        border_block_absent(id)
    }

    fn state_domain(&self, state: &BlockState) -> StateDomain {
        if !self.recorded {
            return StateDomain::Unrecorded;
        }
        let compass = ["north", "south", "west", "east"].map(str::to_owned);
        let halves = ["top", "bottom"].map(str::to_owned);
        StateDomain::Checked(
            state
                .properties
                .iter()
                .filter_map(|(key, value)| {
                    let values = match key.as_str() {
                        "facing" => &compass[..],
                        "half" => &halves[..],
                        _ => return None,
                    };
                    (!values.contains(value)).then(|| OutOfDomain {
                        key: key.clone(),
                        value: value.clone(),
                        fault: DomainFault::ValueOutside {
                            values: values.to_vec(),
                        },
                        valid_at: Vec::new(),
                    })
                })
                .collect(),
        )
    }

    fn unmapped_state(&self, state: &BlockState) -> Option<UnmappedState> {
        let sideways = state.properties.get("axis").is_some_and(|axis| axis == "x");
        (state.id == "minecraft:oak_log" && sideways).then(|| UnmappedState {
            registry: "java 2.0".to_owned(),
            reason: "its map has no sideways log".to_owned(),
            mapped_at: Vec::new(),
        })
    }
}

/// A `def chair` of the file, which shadows the library's and reads the same slot.
const FILE_CHAIR: &str = "def chair size=1x1:\n  fill mat_slot=chair_seat from=0,0,0 to=0,0,0\n\n";

/// The note that closes each finding on a binding of the slot the library's `chair` reads, when
/// the body's theme binds it and no line of the file reads it.
const CHAIR_READS: &str = "the furniture library's `chair` reads this slot; drop the row so the \
                           library's own theme binds it";

/// The findings `members` raise in the hall, after `def`, when the body's theme binds
/// `chair_seat` to `binding`, lowered against [`Pinned`] or with no target; none is built.
fn seat_refused_in(def: &str, members: &str, binding: &str, pinned: bool) -> Vec<Owned> {
    let theme =
        format!("theme t:\n  slot wall -> @cobblestone\n  slot chair_seat -> {binding}\n\n");
    let src = format!("{def}{}", hall_under(&theme, members));
    let out = if pinned {
        lowered_with(&src, &Pinned::new())
    } else {
        lowered(&src)
    };
    assert_eq!(built(&out), [], "{binding}");
    owned(findings(&src, &out))
}

/// [`seat_refused_in`] for a lone `place use=chair`.
fn seat_refused(def: &str, binding: &str, pinned: bool) -> Vec<Owned> {
    seat_refused_in(def, "place use=chair at=3,1,2", binding, pinned)
}

/// One finding of `code` on `at`, with `primary` and `notes`.
fn one(code: DiagnosticCode, at: &str, primary: &str, notes: &[&str]) -> Vec<Owned> {
    vec![(
        code,
        at.to_owned(),
        primary.to_owned(),
        notes.iter().map(|note| (*note).to_owned()).collect(),
    )]
}

/// The note an unknown abstract token on a member's slot closes with.
const CATALOG: &str = "abstract material tokens must be declared in the pack's `materials` \
                       catalog (see `spec/materials-themes` \"Canonical vocabulary\")";

#[test]
fn a_target_s_refusal_of_a_library_slot_s_binding_closes_by_naming_the_library_def() {
    let unknown_id =
        "no block in `java 2.0` is near enough to suggest; pick a block this target has";
    let correct = "correct the state literal to a value java 2.0 takes, or leave `facing` out for \
                   the block's default";
    for (binding, code, primary, note) in [
        (
            "@floor.wood",
            DiagnosticCode::UnknownAbstractToken,
            "abstract token `@floor.wood` is not declared by the registry pack's materials catalog",
            CATALOG,
        ),
        (
            "@not_a_block",
            DiagnosticCode::UnknownId,
            "`minecraft:not_a_block` is not a block in `java 2.0`",
            unknown_id,
        ),
        (
            "@oak_stairs[facing=up]",
            DiagnosticCode::StateDomain,
            "`minecraft:oak_stairs` takes no `facing=up` at java 2.0; `facing` takes north, south, \
             west, east",
            correct,
        ),
    ] {
        assert_eq!(
            seat_refused("", binding, true),
            one(code, binding, primary, &[note, CHAIR_READS]),
        );
        assert_eq!(
            seat_refused(FILE_CHAIR, binding, true),
            one(code, binding, primary, &[note]),
        );
    }
}

#[test]
fn a_member_form_on_a_library_slot_is_refused_for_the_slot_and_no_fill() {
    let bind = "bind `chair_seat` to a block, as `slot chair_seat -> @oak_planks`";
    assert_eq!(
        seat_refused("", "text_display", false),
        invalid(
            "text_display",
            "slot `chair_seat` binds the member form `text_display`, which only a `hologram` is \
             built as",
            &[bind, CHAIR_READS],
        ),
    );
    assert_eq!(
        seat_refused(FILE_CHAIR, "text_display", false),
        invalid(
            "text_display",
            "fill `mat_slot=chair_seat` binds the member form `text_display`, which only a \
             `hologram` is built as",
            &[&format!("{bind}, or give the fill a slot that binds one")],
        ),
    );
}

#[test]
fn a_deferred_token_on_a_library_slot_leaves_the_library_s_def_unbuilt_and_no_fill() {
    let deferred = "abstract token `@wall.stone` cannot be lowered without the registry pack;";
    let canonical =
        "use a canonical block token (e.g. `@oak_planks`) until the registry pack ships";
    assert_eq!(
        seat_refused("", "@wall.stone", false),
        one(
            DiagnosticCode::AbstractTokenDeferred,
            "@wall.stone",
            &format!("{deferred} the library's def builds no block from it"),
            &[canonical, CHAIR_READS],
        ),
    );
    assert_eq!(
        seat_refused(FILE_CHAIR, "@wall.stone", false),
        one(
            DiagnosticCode::AbstractTokenDeferred,
            "@wall.stone",
            &format!("{deferred} the fill paints none of its box"),
            &[canonical],
        ),
    );
}

#[test]
fn the_other_edition_s_block_on_a_library_slot_is_offered_no_guard() {
    let primary =
        "`minecraft:border_block` is a block only Bedrock has, so `java 2.0` cannot build it";
    let theme = "the semantic layer is edition-neutral: bind this slot from a `theme NAME_bedrock` \
                 and give `theme NAME_java` a block Java has";
    let code = DiagnosticCode::ParityUnsupported;
    assert_eq!(
        seat_refused("", "@border_block", true),
        one(
            code,
            "@border_block",
            primary,
            &[BORDER_REASON, theme, CHAIR_READS]
        ),
    );
    let guard = format!(
        "{theme}, or place the block with a `raw_block` under `@edition bedrock`, which only a \
         Bedrock build keeps"
    );
    assert_eq!(
        seat_refused(FILE_CHAIR, "@border_block", true),
        one(code, "@border_block", primary, &[BORDER_REASON, &guard]),
    );
}

/// The note an `E_STATE_DOMAIN` on a state literal's `key=` closes with at [`Pinned`].
fn correct(key: &str) -> String {
    format!(
        "correct the state literal to a value java 2.0 takes, or leave `{key}` out for the \
         block's default"
    )
}

/// The `E_STATE_DOMAIN` on a chair's `facing=up` at [`Pinned`].
const FACING_UP: &str = "`minecraft:oak_stairs` takes no `facing=up` at java 2.0; `facing` takes \
                         north, south, west, east";

#[test]
fn each_finding_on_a_library_slot_s_binding_closes_with_the_library_note() {
    let binding = "@oak_stairs[facing=up,half=middle]";
    let code = DiagnosticCode::StateDomain;
    let half =
        "`minecraft:oak_stairs` takes no `half=middle` at java 2.0; `half` takes top, bottom";
    let mut found = one(code, binding, FACING_UP, &[&correct("facing"), CHAIR_READS]);
    found.extend(one(code, binding, half, &[&correct("half"), CHAIR_READS]));
    assert_eq!(seat_refused("", binding, true), found);
}

#[test]
fn a_binding_a_line_of_the_file_reads_too_is_refused_with_no_library_note() {
    let stool = "def stool size=1x1:\n  fill mat_slot=chair_seat from=0,0,0 to=0,0,0\n\n";
    let deferred = "abstract token `@wall.stone` cannot be lowered without the registry pack;";
    let canonical =
        "use a canonical block token (e.g. `@oak_planks`) until the registry pack ships";
    for (def, line) in [
        ("", "fill mat_slot=chair_seat from=1,1,1 to=1,1,1"),
        (stool, "place use=stool at=1,1,1"),
    ] {
        let members = format!("{line}\n  place use=chair at=3,1,2");
        let refused = |binding: &str, pinned: bool| seat_refused_in(def, &members, binding, pinned);
        assert_eq!(
            refused("@oak_stairs[facing=up]", true),
            one(
                DiagnosticCode::StateDomain,
                "@oak_stairs[facing=up]",
                FACING_UP,
                &[&correct("facing")],
            ),
            "{line}",
        );
        assert_eq!(
            refused("@not_a_block", true),
            one(
                DiagnosticCode::UnknownId,
                "@not_a_block",
                "`minecraft:not_a_block` is not a block in `java 2.0`",
                &["no block in `java 2.0` is near enough to suggest; pick a block this target has"],
            ),
            "{line}",
        );
        // Each reader degrades its own way, so each says how.
        let mut found = one(
            DiagnosticCode::AbstractTokenDeferred,
            "@wall.stone",
            &format!("{deferred} the fill paints none of its box"),
            &[canonical],
        );
        found.extend(one(
            DiagnosticCode::AbstractTokenDeferred,
            "@wall.stone",
            &format!("{deferred} the library's def builds no block from it"),
            &[canonical],
        ));
        assert_eq!(refused("@wall.stone", false), found, "{line}");
    }
}

#[test]
fn a_target_s_refusal_of_the_library_theme_s_own_binding_stands_on_the_place_and_names_the_slot() {
    let src = hall_under(THEME, "place use=table at=3,1,2");
    let out = lowered_with(&src, &Pinned::new());
    assert_eq!(built(&out), []);
    let refused = |id: &str, slot: &str| {
        one(
            DiagnosticCode::UnknownId,
            "place use=table at=3,1,2",
            &format!("`minecraft:{id}` is not a block in `java 2.0`"),
            &[
                "no block in `java 2.0` is near enough to suggest; pick a block this target has",
                &format!(
                    "the furniture library's `table` reads slot `{slot}`, which the library's own \
                     theme binds; bind `{slot}` in the body's theme to build that part from \
                     another block"
                ),
            ],
        )
    };
    let mut found = refused("oak_fence", "table_leg");
    found.extend(refused("oak_pressure_plate", "table_top"));
    assert_eq!(owned(findings(&src, &out)), found);
}

#[test]
fn an_unchecked_state_literal_on_a_library_slot_builds_with_no_library_note() {
    let theme =
        "theme t:\n  slot wall -> @cobblestone\n  slot chair_seat -> @oak_stairs[facing=north]\n\n";
    let src = hall_under(theme, "place use=chair at=3,1,2");
    let out = lowered_with(&src, &Pinned::unrecorded());
    assert_eq!(
        built(&out),
        [at((3, 1, 2), "minecraft:oak_stairs[facing=north]")]
    );
    assert_eq!(
        owned(findings(&src, &out)),
        one(
            DiagnosticCode::StateLiteralUnchecked,
            "@oak_stairs[facing=north]",
            "`minecraft:oak_stairs` is written with `facing=north` unchecked: java 2.0's registry \
             pack records no states for the block",
            &[
                "a property the block does not have, or a value outside its domain, reaches the \
               structure file unchanged; check each one against the block's states in the target \
               edition and version"
            ],
        ),
    );
}

#[test]
fn a_library_slot_bound_to_no_token_is_refused_by_the_theme_row_alone() {
    let theme = "theme t:\n  slot wall -> @cobblestone\n  slot chair_seat -> text_dsplay\n\n";
    let src = hall_under(theme, "place use=chair at=3,1,2");
    let out = lowered_with_resolver_diagnostics(&src);
    assert_eq!(built(&out), []);
    assert_eq!(
        owned(findings(&src, &out)),
        one(
            DiagnosticCode::UnknownSlotTarget,
            "text_dsplay",
            "slot `chair_seat` in theme `t` does not bind to a canonical or abstract material token",
            &[
                "did you mean `text_display`?",
                "expected a `@canonical_block` or `@abstract.material` value, or the member form \
                 `text_display` or `sign`, which a `hologram` is built as",
            ],
        ),
    );
}

#[test]
fn a_turned_library_state_the_target_has_no_form_for_stands_on_the_place() {
    let theme =
        "theme t:\n  slot wall -> @cobblestone\n  slot bookcase_shelves -> @oak_log[axis=z]\n\n";
    let src = hall_under(theme, "place use=bookcase at=3,1,2 facing=east");
    assert_eq!(
        owned(findings(&src, &lowered_with(&src, &Pinned::new()))),
        one(
            DiagnosticCode::StateUnmapped,
            "place use=bookcase at=3,1,2 facing=east",
            "`minecraft:oak_log[axis=x]` has no form at java 2.0: its map has no sideways log",
            &[
                "bind the material to a block java 2.0 has a form for, or build for the other edition"
            ],
        ),
    );
}

#[test]
fn a_slot_three_lines_of_a_library_def_read_is_refused_once_and_the_others_build() {
    let theme =
        "theme t:\n  slot wall -> @cobblestone\n  slot fireplace_hearth -> text_display\n\n";
    let src = hall_under(theme, "place use=fireplace at=inside.back offset=2 y=1");
    assert_eq!(
        built(&lowered(&src)),
        [at((3, 1, 1), "minecraft:campfire[facing=south]")],
    );
    assert_eq!(
        found(&src),
        invalid(
            "text_display",
            "slot `fireplace_hearth` binds the member form `text_display`, which only a \
             `hologram` is built as",
            &[
                "bind `fireplace_hearth` to a block, as `slot fireplace_hearth -> @oak_planks`",
                "the furniture library's `fireplace` reads this slot; drop the row so the \
                 library's own theme binds it",
            ],
        ),
    );
}

#[test]
fn a_body_with_no_theme_builds_the_library_from_its_own() {
    assert_eq!(
        stood_in("struct s size=3x3\n  place use=lantern at=1,0,1\n"),
        [at((1, 0, 1), "minecraft:lantern[hanging=true]")],
    );
}

#[test]
fn a_body_with_no_theme_builds_nothing_of_a_def_of_the_file() {
    let src = "def post size=1x1:\n  fill mat_slot=post from=0,0,0 to=0,0,0\n\n\
               struct s size=3x3\n  place use=post at=1,0,1\n";
    let out = lowered(src);
    assert_eq!(
        findings(src, &out)
            .into_iter()
            .map(|(code, at, primary, _)| (code, at, primary))
            .collect::<Vec<_>>(),
        [(
            DiagnosticCode::NoThemeBound,
            "struct s size=3x3\n  place use=post at=1,0,1",
            "struct `s` has no theme bound, so no `mat_slot=` in it resolves to a block",
        )],
    );
    assert_eq!(
        blocks_where(only_structure(&out), |id| id != "minecraft:air"),
        []
    );
}

#[test]
fn a_place_without_an_at_is_refused() {
    assert_eq!(
        refused("place use=table"),
        [(
            DiagnosticCode::InvalidMember,
            "place use=table".to_owned(),
            "place has no `at=`, so nothing says where the def stands".to_owned(),
            vec![AT_FORMS.to_owned()],
        )],
    );
}

#[test]
fn a_def_by_a_wall_stands_strictly_inside_the_ring() {
    let ring = |wall: &str, last: u32, rows: u32| {
        format!(
            "a def by a wall stands strictly inside the wall ring: along the {wall} wall, \
             columns 1 to {last}, and at most {rows} rows into the struct"
        )
    };
    assert_eq!(
        refused("place use=table at=inside.back offset=0 y=1"),
        [(
            DiagnosticCode::InvalidMember,
            "place use=table at=inside.back offset=0 y=1".to_owned(),
            "def `table` is 1 wide and 1 deep, so by the back wall at `offset=0` it takes \
             column 0 and 1 row in"
                .to_owned(),
            vec![ring("back", 5, 3)],
        )],
    );
    assert_eq!(
        refused("place use=fireplace at=inside.left offset=2 y=1"),
        [(
            DiagnosticCode::InvalidMember,
            "place use=fireplace at=inside.left offset=2 y=1".to_owned(),
            "def `fireplace` is 3 wide and 1 deep, so by the left wall at `offset=2` it takes \
             columns 2 to 4 and 1 row in"
                .to_owned(),
            vec![ring("left", 3, 5)],
        )],
    );
}

#[test]
fn a_def_by_a_wall_at_the_last_offset_names_the_columns_it_takes_in_order() {
    let ring = "a def by a wall stands strictly inside the wall ring: along the back wall, \
                columns 1 to 5, and at most 3 rows into the struct";
    assert_eq!(
        refused("place use=table at=inside.back offset=4294967295 y=1"),
        invalid(
            "place use=table at=inside.back offset=4294967295 y=1",
            "def `table` is 1 wide and 1 deep, so by the back wall at `offset=4294967295` it \
             takes column 4294967295 and 1 row in",
            &[ring],
        ),
    );
    assert_eq!(
        refused("place use=fireplace at=inside.back offset=4294967295 y=1"),
        invalid(
            "place use=fireplace at=inside.back offset=4294967295 y=1",
            "def `fireplace` is 3 wide and 1 deep, so by the back wall at `offset=4294967295` \
             it takes columns 4294967295 to 4294967297 and 1 row in",
            &[ring],
        ),
    );
}

#[test]
fn a_ring_one_cell_inside_is_named_as_one_column_and_one_row() {
    let src = format!(
        "{THEME}struct s size=3x3\n  walls mat_slot=wall height=3\n  \
         place use=fireplace at=inside.back offset=1 y=1\n"
    );
    assert_eq!(
        found(&src),
        invalid(
            "place use=fireplace at=inside.back offset=1 y=1",
            "def `fireplace` is 3 wide and 1 deep, so by the back wall at `offset=1` it takes \
             columns 1 to 3 and 1 row in",
            &[
                "a def by a wall stands strictly inside the wall ring: along the back wall, \
               column 1, and at most 1 row into the struct"
            ],
        ),
    );
}

#[test]
fn a_struct_with_no_interior_names_its_thin_axis_for_a_def_by_either_wall() {
    let thin_w = [
        "the struct's size.w is 2, so it has no interior; an interior needs a size of at least 3 \
         on both axes",
        "grow `size.w` to at least 3",
    ];
    for side in ["back", "left"] {
        let line = format!("place use=table at=inside.{side} offset=1 y=1");
        let src = format!("{THEME}struct s size=2x7\n  walls mat_slot=wall height=3\n  {line}\n");
        assert_eq!(
            found(&src),
            invalid(
                &line,
                &format!(
                    "def `table` is 1 wide and 1 deep, so by the {side} wall at `offset=1` it \
                     takes column 1 and 1 row in"
                ),
                &thin_w,
            ),
        );
    }
}

#[test]
fn a_def_by_a_wall_stands_at_the_innermost_columns_and_rows_of_the_ring() {
    let table = |x: u32| {
        [
            at((x, 1, 1), "minecraft:oak_fence"),
            at((x, 2, 1), "minecraft:oak_pressure_plate"),
        ]
    };
    assert_eq!(
        stood("place use=table at=inside.back offset=1 y=1"),
        table(5)
    );
    assert_eq!(
        stood("place use=table at=inside.back offset=5 y=1"),
        table(1)
    );
    let hearth = "minecraft:bricks";
    assert_eq!(
        stood("place use=fireplace at=inside.back offset=3 y=1"),
        [
            at((1, 1, 1), hearth),
            at((1, 2, 1), hearth),
            at((1, 3, 1), hearth),
            at((2, 1, 1), "minecraft:campfire[facing=south]"),
            at((2, 3, 1), hearth),
            at((3, 1, 1), hearth),
            at((3, 2, 1), hearth),
            at((3, 3, 1), hearth),
        ],
    );
    let deep = "def deep size=1x3:\n  fill mat_slot=a from=0,0,0 to=0,0,0\n  \
                fill mat_slot=b from=0,0,2 to=0,0,2";
    assert_eq!(
        four_placed(deep, "place use=deep at=inside.back offset=2 y=1"),
        [
            at((4, 1, 1), "minecraft:oak_planks"),
            at((4, 1, 3), "minecraft:spruce_planks"),
        ],
    );
}

#[test]
fn a_def_a_row_deeper_than_the_ring_is_refused() {
    let line = "place use=deep at=inside.back offset=2 y=1";
    let src = format!(
        "{FOUR}def deep size=1x4:\n  fill mat_slot=a from=0,0,0 to=0,0,0\n\n{}",
        hall_under("", line)
    );
    assert_eq!(
        found(&src),
        invalid(
            line,
            "def `deep` is 1 wide and 4 deep, so by the back wall at `offset=2` it takes column 2 \
             and 4 rows in",
            &[
                "a def by a wall stands strictly inside the wall ring: along the back wall, \
               columns 1 to 5, and at most 3 rows into the struct"
            ],
        ),
    );
}

#[test]
fn a_def_stands_only_inside_a_wall() {
    assert_eq!(
        refused("place use=chair at=back.outside offset=2"),
        [(
            DiagnosticCode::InvalidMember,
            "place use=chair at=back.outside offset=2".to_owned(),
            "place `at=back.outside` stands the def outside its wall, and a def stands only \
             inside one"
                .to_owned(),
            vec!["write `at=inside.back` to stand it against the inside of that wall".to_owned()],
        )],
    );
}

#[test]
fn a_def_reaching_past_the_footprint_is_refused() {
    assert_eq!(
        refused("place use=fireplace at=5,1,1"),
        [(
            DiagnosticCode::InvalidMember,
            "place use=fireplace at=5,1,1".to_owned(),
            "def `fireplace` takes 3x1 cells as it faces, so at `at=5,1,1` it reaches past the \
             struct's `size=7x5` footprint"
                .to_owned(),
            vec![
                "the low corner of its footprint lies at `at=`, and the struct's `x` runs from 0 \
                 to 6 and its `z` from 0 to 4"
                    .to_owned(),
            ],
        )],
    );
    // Turned, it takes one column and three rows.
    assert_eq!(
        stood("place use=fireplace at=5,1,1 facing=west")
            .into_iter()
            .map(|(cell, _)| cell)
            .collect::<Vec<_>>(),
        [
            (5, 1, 1),
            (5, 1, 2),
            (5, 1, 3),
            (5, 2, 1),
            (5, 2, 3),
            (5, 3, 1),
            (5, 3, 2),
            (5, 3, 3),
        ],
    );
}

#[test]
fn a_def_reaching_above_the_struct_is_refused() {
    assert_eq!(
        refused("place use=bookcase at=3,2,2"),
        [(
            DiagnosticCode::InvalidMember,
            "place use=bookcase at=3,2,2".to_owned(),
            "def `bookcase` placed here reaches row 4, which does not fit in the struct (dims.y=4)"
                .to_owned(),
            vec![
                "the struct's top row is 3".to_owned(),
                "stand the def lower, or raise the `walls` to reach its rows".to_owned(),
            ],
        )],
    );
}

#[test]
fn a_def_above_walls_that_build_nothing_is_deferred() {
    // `shell` is bound to no block, so the walls paint nothing and the struct is one row tall.
    let src = format!(
        "{THEME}struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=shell height=3\n  \
         place use=table at=3,1,2\n"
    );
    assert_eq!(
        found(&src),
        [(
            DiagnosticCode::DeferredMember,
            "place use=table at=3,1,2".to_owned(),
            "def `table` placed here reaches row 2, which does not fit in the struct (dims.y=1)"
                .to_owned(),
            vec![
                "a `walls` member that would reach these rows paints nothing; the def is built \
                 once that member's material resolves to a block"
                    .to_owned(),
            ],
        )],
    );
}

#[test]
fn a_facing_that_is_no_compass_word_is_refused() {
    assert_eq!(
        refused("place use=chair at=3,1,2 facing=up"),
        [(
            DiagnosticCode::InvalidMember,
            "place use=chair at=3,1,2 facing=up".to_owned(),
            "place `facing=` must be a compass word, not identifier `up`".to_owned(),
            vec![
                "`facing=` names the way the def's front looks: `north`, `east`, `south` or \
                 `west`, and `south` when absent"
                    .to_owned(),
            ],
        )],
    );
}

#[test]
fn a_def_a_body_cannot_build_is_refused_at_its_line() {
    let src = format!(
        "def booth size=2x2:\n  walls mat_slot=wall height=2\n\n{}",
        hall_under(THEME, "place use=booth at=2,1,1"),
    );
    assert_eq!(
        found(&src),
        invalid(
            "place use=booth at=2,1,1",
            "def `booth` holds a `walls` line, which a def placed in a body cannot build",
            &[UNBUILDABLE, "the line it cannot build"],
        ),
    );
    let sizeless = format!(
        "def stool:\n  fill mat_slot=post from=0,0,0 to=0,0,0\n\n{}",
        hall_under(THEME, "place use=stool at=2,1,1"),
    );
    assert_eq!(
        found(&sizeless),
        invalid(
            "place use=stool at=2,1,1",
            "def `stool` declares no `size=`, so nothing says how much floor it takes",
            &["give it a footprint, as in `def stool size=1x1:`"],
        ),
    );
}

/// The note on a def a body cannot build, saying what one is built from.
const UNBUILDABLE: &str = "a def placed in a body is built from `fill` lines that each write a \
                           `mat_slot=` and a box inside its footprint; a def of any other line \
                           is placed from a `site`";

/// A theme binding four planks, one to each of the slots `a` to `d`.
const FOUR: &str = "theme t:\n  slot wall -> @cobblestone\n  slot a -> @oak_planks\n  \
                    slot b -> @spruce_planks\n  slot c -> @birch_planks\n  \
                    slot d -> @jungle_planks\n\n";

/// The blocks a def of the file `def` builds, placed by `place` in the hall under [`FOUR`].
fn four_placed(def: &str, place: &str) -> Vec<Placed> {
    stood_in(&format!("{FOUR}{def}\n\n{}", hall_under("", place)))
}

#[test]
fn a_deep_def_at_a_cell_turns_both_its_extents() {
    let quad = "def quad size=2x2:\n  fill mat_slot=a from=0,0,0 to=0,0,0\n  \
                fill mat_slot=b from=1,0,0 to=1,0,0\n  fill mat_slot=c from=0,0,1 to=0,0,1\n  \
                fill mat_slot=d from=1,0,1 to=1,0,1";
    let faced =
        |facing: &str| four_placed(quad, &format!("place use=quad at=2,1,1 facing={facing}"));
    let planks = |[low, near, far, high]: [&str; 4]| {
        vec![
            at((2, 1, 1), &format!("minecraft:{low}_planks")),
            at((2, 1, 2), &format!("minecraft:{near}_planks")),
            at((3, 1, 1), &format!("minecraft:{far}_planks")),
            at((3, 1, 2), &format!("minecraft:{high}_planks")),
        ]
    };
    assert_eq!(faced("south"), planks(["oak", "birch", "spruce", "jungle"]));
    assert_eq!(faced("west"), planks(["birch", "jungle", "oak", "spruce"]));
    assert_eq!(faced("north"), planks(["jungle", "spruce", "birch", "oak"]));
    assert_eq!(faced("east"), planks(["spruce", "oak", "jungle", "birch"]));
}

#[test]
fn a_deep_def_by_each_wall_stands_its_back_row_against_it() {
    let shelf = "def shelf size=1x2:\n  fill mat_slot=a from=0,0,0 to=0,0,0\n  \
                 fill mat_slot=b from=0,0,1 to=0,0,1";
    let by = |side: &str| {
        four_placed(
            shelf,
            &format!("place use=shelf at=inside.{side} offset=2 y=1"),
        )
    };
    let (back, front) = ("minecraft:oak_planks", "minecraft:spruce_planks");
    assert_eq!(by("back"), [at((4, 1, 1), back), at((4, 1, 2), front)]);
    assert_eq!(by("front"), [at((2, 1, 2), front), at((2, 1, 3), back)]);
    assert_eq!(by("left"), [at((1, 1, 2), back), at((2, 1, 2), front)]);
    assert_eq!(by("right"), [at((4, 1, 2), front), at((5, 1, 2), back)]);
}

#[test]
fn the_library_s_blocks_turn_with_the_def_and_its_cubes_do_not() {
    let faced = |piece: &str, x: u32| format!("place use={piece} at={x},1,1 facing=west");
    let members = [
        faced("furnace", 1),
        faced("lectern", 2),
        faced("barrel", 3),
        faced("crafting_table", 4),
        faced("wall_torch", 5),
    ]
    .join("\n  ");
    assert_eq!(
        stood(&members),
        [
            at((1, 1, 1), "minecraft:furnace[facing=west]"),
            at((2, 1, 1), "minecraft:lectern[facing=west]"),
            at((3, 1, 1), "minecraft:barrel[facing=up]"),
            at((4, 1, 1), "minecraft:crafting_table"),
            at((5, 1, 1), "minecraft:wall_torch[facing=west]"),
        ],
    );
}

#[test]
fn an_overhang_moves_a_placed_def_with_the_footprint() {
    let src = format!(
        "{THEME}struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  \
         roof kind=flat mat_slot=wall overhang=1\n  place use=table at=3,1,2\n  \
         place use=chair at=inside.back offset=2 y=1\n"
    );
    assert_eq!(
        stood_in(&src),
        [
            at((4, 1, 3), "minecraft:oak_fence"),
            at((4, 2, 3), "minecraft:oak_pressure_plate"),
            at((5, 1, 2), "minecraft:oak_stairs[facing=north]"),
        ],
    );
}

#[test]
fn a_place_under_a_level_stands_on_the_level_s_row() {
    let src = format!(
        "{THEME}struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=5\n  \
         level id=upper y=2\n    place use=table at=3,0,2\n    \
         place use=chair at=inside.back offset=2 y=1\n"
    );
    assert_eq!(
        stood_in(&src),
        [
            at((3, 2, 2), "minecraft:oak_fence"),
            at((3, 3, 2), "minecraft:oak_pressure_plate"),
            at((4, 3, 1), "minecraft:oak_stairs[facing=north]"),
        ],
    );
}

#[test]
fn a_place_that_takes_a_cell_from_another_of_its_phase_conflicts() {
    let conflict = |line: &str, earlier: &str| {
        vec![(
            DiagnosticCode::PhaseConflict,
            line.to_owned(),
            format!(
                "`place` overwrites 1 voxel that `{earlier}` painted in the same phase, so which \
                 block the build keeps is decided by the order the two lines are written in"
            ),
            vec![
                "overwritten member declared here".to_owned(),
                "If the override is deliberate this is the local-override rule of \
                 spec/compilation \"Phase evaluation\" and the later line wins as written. If it \
                 is not, move one of the two so their footprints do not meet."
                    .to_owned(),
                "Members in different phases may overlap — a `door` cut through a `walls` is the \
                 evaluation model working — so this overwrite is reported because the same phase \
                 evaluates both members."
                    .to_owned(),
            ],
        )]
    };
    let chair = "place use=chair at=3,1,2";
    let src = hall_under(THEME, &format!("place use=table at=3,1,2\n  {chair}"));
    assert_eq!(found(&src), conflict(chair, "place"));
    let chair = "place use=chair at=inside.back offset=2 y=1";
    let src = hall_under(
        THEME,
        &format!("chest at=inside.back offset=2 y=1\n  {chair}"),
    );
    assert_eq!(found(&src), conflict(chair, "chest"));
}

#[test]
fn a_tall_def_is_refused_before_its_cells_are_listed() {
    let src = format!(
        "def tall size=1x1:\n  fill mat_slot=post from=0,0,0 to=0,4000000000,0\n\n{}",
        hall_under(THEME, "place use=tall at=2,1,2"),
    );
    assert_eq!(
        found(&src),
        invalid(
            "place use=tall at=2,1,2",
            "def `tall` placed here reaches row 4000000001, which does not fit in the struct \
             (dims.y=4)",
            &[
                "the struct's top row is 3",
                "stand the def lower, or raise the `walls` to reach its rows",
            ],
        ),
    );
}

#[test]
fn a_def_on_a_cell_of_an_opening_is_refused() {
    let door = "door side=front at=center";
    let window = "window side=back offset=3 y=2 size=1x1 mat_slot=wall";
    for (opening, place, keyword) in [
        (door, "place use=bookcase at=3,1,4", "door"),
        (window, "place use=bookcase at=3,1,0", "window"),
    ] {
        let src = hall_under(THEME, &format!("{opening}\n  {place}"));
        assert_eq!(
            found(&src),
            invalid(
                place,
                &format!(
                    "def `bookcase` placed here takes a cell the `{keyword}` holds, and would \
                     erase it"
                ),
                &[
                    &format!("the `{keyword}` whose cell it takes"),
                    "stand the def clear of every `door`, `window` and `arch`",
                ],
            ),
            "{opening}",
        );
        let bookshelves = blocks_where(only_structure(&lowered(&src)), |id| {
            id == "minecraft:bookshelf"
        });
        assert_eq!(bookshelves, [], "{opening}");
    }
}

#[test]
fn a_def_a_body_cannot_build_is_refused_for_each_kind_of_line() {
    let refusal = |def: &str, what: &str| {
        let src = format!("{def}\n\n{}", hall_under(THEME, "place use=odd at=2,1,1"));
        assert_eq!(
            found(&src),
            invalid(
                "place use=odd at=2,1,1",
                &format!("def `odd` holds {what}, which a def placed in a body cannot build"),
                &[UNBUILDABLE, "the line it cannot build"],
            ),
            "{def}",
        );
    };
    refusal(
        "def odd size=1x1:\n  fill mat_slot=post from=0,0,0 to=1,0,0",
        "a `fill` reaching past its 1x1 footprint",
    );
    refusal(
        "def odd size=1x1:\n  fill mat_slot=post from=0,0,0 to=up",
        "a `fill` whose `from=` and `to=` are not two coordinate triples",
    );
    refusal(
        "def odd size=1x1:\n  fill fluid=water from=0,0,0 to=0,0,0",
        "a water `fill`",
    );
    refusal(
        "def odd size=1x1:\n  fill from=0,0,0 to=0,0,0",
        "a `fill` with no `mat_slot=`",
    );
    refusal(
        "def odd size=1x1:\n  place use=table at=0,0,0",
        "a `place` line",
    );
}

#[test]
fn a_place_that_stands_its_def_nowhere_is_refused() {
    assert_eq!(
        refused("place at=3,1,2"),
        invalid(
            "place at=3,1,2",
            "place has no `use=`, so nothing says which def it builds",
            &["name a def of this file or of the furniture library, as in `use=table`"],
        ),
    );
    assert_eq!(
        refused("place use=table at=origin"),
        invalid(
            "place use=table at=origin",
            "place `at=` must be `inside.<side>` or a coordinate triple, not identifier `origin`",
            &[AT_FORMS],
        ),
    );
    assert_eq!(
        refused("place use=table at=inside.top"),
        invalid(
            "place use=table at=inside.top",
            "place `at=inside.top`: `top` is not a wall side",
            &["a side is one of front, back, left, right, as in `at=inside.front`"],
        ),
    );
    assert_eq!(
        refused("place use=table at=inside.back offset=wide y=1"),
        invalid(
            "place use=table at=inside.back offset=wide y=1",
            "place `offset=` must be a non-negative integer that fits in u32, not identifier \
             `wide`",
            &["`offset=` counts cells along the wall from 0, its left end seen from outside"],
        ),
    );
    assert_eq!(
        refused("place use=table at=inside.back offset=2 y=high"),
        invalid(
            "place use=table at=inside.back offset=2 y=high",
            "place `y=` must be a non-negative integer that fits in u32, not identifier `high`",
            &["`y=` counts rows up from 0, the base row of the struct or of the def's `level`"],
        ),
    );
}

#[test]
fn a_misspelt_anchor_is_offered_only_the_inside_of_a_wall() {
    assert_eq!(
        refused("place use=table at=insde.back offset=2 y=1"),
        invalid(
            "place use=table at=insde.back offset=2 y=1",
            "place `at=insde.back` is not an anchor",
            &[AT_FORMS, "did you mean `at=inside.back`?"],
        ),
    );
    assert_eq!(
        refused("place use=table at=bakc.outside offset=2 y=1"),
        invalid(
            "place use=table at=bakc.outside offset=2 y=1",
            "place `at=bakc.outside`: `bakc` is not a wall side",
            &[
                "a side is one of front, back, left, right, as in `at=inside.front`",
                "did you mean `at=inside.back`?",
            ],
        ),
    );
}

#[test]
fn a_slot_of_the_file_named_like_a_library_part_leaves_the_library_alone() {
    let theme = "theme t:\n  slot wall -> @cobblestone\n  slot torch -> @torch\n\n";
    assert_eq!(
        stood_in(&hall_under(
            theme,
            "fill mat_slot=torch from=1,1,1 to=1,1,1\n  place use=wall_torch at=inside.back offset=3 y=2",
        )),
        [
            at((1, 1, 1), "minecraft:torch"),
            at((3, 2, 1), "minecraft:wall_torch[facing=south]"),
        ],
    );
}

//! Lowering with no target (`spec/lint` "Error vs warning"): the findings every target that reads
//! their line raises, weighed as if every id some version declares, and every canonical token some
//! version writes, were declared, and none whose verdict is a target's pack's to give.

use cairn_lang_core::block_array::{
    AbsentEntity, IdStanding, PaintingLookup, PaintingVariant, findings_without_target,
    lower_to_block_array,
};
use cairn_lang_core::{Diagnostic, Edition, check, lower, parse, resolve};

use crate::common::{DECLARED, Tables, blocks, lowered, notes, positioned, slice};

/// `source`'s findings lowered with no target, for `edition` or for both, `standing` saying what
/// the versions of an edition make of an id.
fn without_target_declaring(
    source: &str,
    edition: Option<Edition>,
    standing: &dyn Fn(Edition, &str) -> IdStanding,
) -> Vec<Diagnostic> {
    let module = parse(source).unwrap_or_else(|e| panic!("parse failed: {e}\nsource:\n{source}"));
    findings_without_target(
        &lower(&module),
        edition,
        &Tables {
            standing,
            ..DECLARED
        },
    )
}

/// [`without_target_declaring`] with every id declared.
fn without_target(source: &str, edition: Option<Edition>) -> Vec<Diagnostic> {
    without_target_declaring(source, edition, &|_, _| IdStanding::Declared)
}

/// What Java and Bedrock make of an id Java alone declares.
fn java_only(edition: Edition, _: &str) -> IdStanding {
    match edition {
        Edition::Java => IdStanding::Declared,
        Edition::Bedrock => IdStanding::Unknown,
    }
}

/// `source`'s findings lowered for `edition` with no registry pack.
fn lowered_for(source: &str, edition: Edition) -> Vec<Diagnostic> {
    let module = parse(source).unwrap_or_else(|e| panic!("parse failed: {e}\nsource:\n{source}"));
    let ir = lower(&module);
    lower_to_block_array(&ir, &resolve(&ir, Some(edition)), None).diagnostics
}

/// Each finding as its code and the text it covers.
fn located<'a>(source: &'a str, found: &[Diagnostic]) -> Vec<(&'static str, &'a str)> {
    found
        .iter()
        .map(|d| (d.code.as_str(), slice(source, d)))
        .collect()
}

/// A shed roof outside the stair family, and a door whose side is a number.
const SHED_ON_COBBLESTONE: &str = concat!(
    "theme t:\n",
    "  slot wall -> @cobblestone\n",
    "  slot roof -> @cobblestone\n\n",
    "struct hut size=5x5\n",
    "  walls mat_slot=wall height=3 to_roof=false\n",
    "  roof kind=shed slope_to=front mat_slot=roof\n",
    "  door side=3\n",
);

#[test]
fn a_finding_every_target_raises_is_worded_as_a_lowering_with_no_pack_words_it() {
    let found = without_target(SHED_ON_COBBLESTONE, None);
    assert_eq!(
        located(SHED_ON_COBBLESTONE, &found),
        [
            ("E_INCOMPATIBLE_MATERIAL", "@cobblestone"),
            ("E_INVALID_MEMBER", "door side=3"),
        ],
    );
    for edition in [Edition::Java, Edition::Bedrock] {
        assert_eq!(
            found,
            lowered_for(SHED_ON_COBBLESTONE, edition),
            "{edition:?}"
        );
        assert_eq!(
            without_target(SHED_ON_COBBLESTONE, Some(edition)),
            found,
            "{edition:?}"
        );
    }
}

#[test]
fn an_abstract_token_is_not_deferred_and_defers_nothing_built_on_it() {
    let source = concat!(
        "theme t:\n",
        "  slot wall -> @wall.stone.cobble\n\n",
        "struct s size=5x5\n",
        "  walls mat_slot=wall height=3\n",
        "  door side=front at=center\n",
    );
    assert_eq!(
        located(source, &lowered(source).diagnostics),
        [
            ("W_ABSTRACT_TOKEN_DEFERRED", "@wall.stone.cobble"),
            ("W_DEFERRED_MEMBER", "door side=front at=center"),
        ],
        "premise: with no pack at all the token cannot paint, and the door has no wall",
    );
    assert_eq!(without_target(source, None), []);
}

#[test]
fn whether_an_abstract_token_is_a_stair_is_the_targets_to_say() {
    let source = concat!(
        "theme t:\n",
        "  slot wall -> @cobblestone\n",
        "  slot roof -> @wall.stone.cobble\n\n",
        "struct s size=5x5\n",
        "  walls mat_slot=wall height=3 to_roof=false\n",
        "  roof kind=gable mat_slot=roof\n",
    );
    assert_eq!(without_target(source, None), []);
}

#[test]
fn whether_the_default_plate_token_is_a_pressure_plate_is_the_targets_to_say() {
    let source = concat!(
        "theme t:\n",
        "  slot p -> @pressure_plate.default\n\n",
        "struct s size=3x3\n",
        "  pressure_plate at=inside.front offset=1 mat_slot=p\n",
    );
    assert_eq!(without_target(source, None), []);
}

#[test]
fn whether_an_eave_stair_is_bound_to_a_stair_is_the_targets_to_say_only_for_a_token() {
    let eave = |block: &str| {
        format!(
            "theme t:\n  slot wall -> @cobblestone\n  slot roof -> @oak_stairs\n  \
             slot eave -> {block}\n\nstruct s size=5x5\n  walls mat_slot=wall height=3 to_roof=false\n  \
             roof kind=gable mat_slot=roof overhang=1\n  \
             stair kind=stairs mat_slot=eave side=front half=top facing=out\n"
        )
    };
    assert_eq!(without_target(&eave("@wall.stone.cobble"), None), []);
    let canonical = eave("@cobblestone");
    assert_eq!(
        located(&canonical, &without_target(&canonical, None)),
        [("E_INCOMPATIBLE_MATERIAL", "@cobblestone")],
    );
}

#[test]
fn an_id_or_token_only_a_pack_can_judge_is_not_reported() {
    let source = concat!(
        "theme t:\n",
        "  slot floor -> @totally_not_a_block\n",
        "  slot wall -> @wall.stone.cobbel\n\n",
        "struct s size=3x3\n",
        "  floor mat_slot=floor\n",
        "  walls mat_slot=wall height=2\n",
    );
    assert_eq!(without_target(source, None), []);
}

#[test]
fn an_id_no_edition_sharing_the_lowering_declares_is_left_to_a_pinned_check() {
    let source = concat!(
        "theme t:\n",
        "  slot wall -> @cobblestone\n",
        "  slot roof -> @oak_stair\n\n",
        "struct hut size=5x5\n",
        "  walls mat_slot=wall height=3 to_roof=false\n",
        "  roof kind=gable mat_slot=roof\n",
    );
    let not_a_stair = [("E_INCOMPATIBLE_MATERIAL", "@oak_stair")];
    assert_eq!(
        located(source, &without_target(source, None)),
        not_a_stair,
        "premise: an id some version declares is weighed as that block",
    );
    assert_eq!(
        without_target_declaring(source, None, &|_, _| IdStanding::Unknown),
        []
    );
    assert_eq!(without_target_declaring(source, None, &java_only), []);
    assert_eq!(
        located(
            source,
            &without_target_declaring(source, Some(Edition::Java), &java_only),
        ),
        not_a_stair,
    );
    assert_eq!(
        without_target_declaring(source, Some(Edition::Bedrock), &java_only),
        [],
    );
}

/// What Java and Bedrock make of an id when Bedrock declares no `oak_sign` or `oak_wall_sign` but
/// writes the canonical tokens naming them under other ids, as its state map does.
fn bedrock_writes_signs(edition: Edition, id: &str) -> IdStanding {
    match (edition, id) {
        (Edition::Bedrock, "minecraft:oak_sign" | "minecraft:oak_wall_sign") => {
            IdStanding::Respelled
        }
        _ => IdStanding::Declared,
    }
}

#[test]
fn a_token_an_edition_writes_under_another_id_is_weighed_as_its_block() {
    let source = concat!(
        "theme t:\n",
        "  slot wall -> @cobblestone\n",
        "  slot roof -> @oak_sign\n\n",
        "struct hut size=5x5\n",
        "  walls mat_slot=wall height=3 to_roof=false\n",
        "  roof kind=shed slope_to=front mat_slot=roof\n",
    );
    for edition in [None, Some(Edition::Java), Some(Edition::Bedrock)] {
        assert_eq!(
            located(
                source,
                &without_target_declaring(source, edition, &bedrock_writes_signs),
            ),
            [("E_INCOMPATIBLE_MATERIAL", "@oak_sign")],
            "{edition:?}",
        );
    }
}

/// A sign bound to `@<token>`, standing on the floor and hanging on the front wall.
fn signs_of(token: &str) -> String {
    format!(
        "theme t:\n  slot wall -> @cobblestone\n  slot board -> @{token}\n\n\
         struct hut size=5x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  \
         sign at=2,1,2 mat_slot=board\n  sign at=inside.front offset=1 y=1 mat_slot=board\n"
    )
}

#[test]
fn a_wall_sign_an_edition_writes_under_another_id_is_weighed_as_its_block() {
    let source = signs_of("oak_sign");
    for edition in [None, Some(Edition::Java), Some(Edition::Bedrock)] {
        assert_eq!(
            without_target_declaring(&source, edition, &bedrock_writes_signs),
            [],
            "{edition:?}",
        );
    }
}

#[test]
fn a_wall_sign_an_edition_lacks_stands_in_and_refuses_no_sign() {
    let source = signs_of("birch_sign");
    let lacks_birch_wall_sign = |edition: Edition, id: &str| match (edition, id) {
        (Edition::Bedrock, "minecraft:birch_wall_sign") => IdStanding::Unknown,
        _ => IdStanding::Declared,
    };
    for edition in [None, Some(Edition::Java), Some(Edition::Bedrock)] {
        assert_eq!(
            without_target_declaring(&source, edition, &lacks_birch_wall_sign),
            [],
            "{edition:?}",
        );
    }
}

#[test]
fn a_raw_block_of_an_id_an_edition_only_writes_as_a_token_stands_in_there() {
    let source = concat!(
        "struct s size=3x3\n",
        "  raw_block mat=minecraft:stone at=1,0,1\n",
        "  raw_block mat=minecraft:oak_sign at=1,0,1\n",
    );
    assert_eq!(
        located(
            source,
            &without_target_declaring(source, Some(Edition::Java), &bedrock_writes_signs),
        ),
        [(
            "W_PHASE_CONFLICT",
            "raw_block mat=minecraft:oak_sign at=1,0,1"
        )],
        "premise: two blocks a target names in one cell conflict",
    );
    assert_eq!(
        without_target_declaring(source, Some(Edition::Bedrock), &bedrock_writes_signs),
        [],
    );
}

/// Two `walls` rows painting the same ring, the second over the first.
fn overwritten_walls(first: &str, second: &str) -> String {
    format!(
        "theme t:\n  slot a -> {first}\n  slot b -> {second}\n\n\
         struct s size=3x3\n  walls mat_slot=a height=2\n  walls mat_slot=b height=2\n"
    )
}

#[test]
fn a_phase_conflict_is_reported_only_between_blocks_no_target_changes() {
    let canonical = overwritten_walls("@cobblestone", "@stone");
    assert_eq!(
        located(&canonical, &without_target(&canonical, None)),
        [("W_PHASE_CONFLICT", "walls mat_slot=b height=2")],
    );
    for (first, second) in [
        ("@cobblestone", "@wall.stone.cobble"),
        ("@wall.stone.cobble", "@cobblestone"),
    ] {
        let source = overwritten_walls(first, second);
        assert_eq!(without_target(&source, None), [], "{first} then {second}");
    }
}

#[test]
fn a_stand_in_under_one_member_leaves_the_conflict_between_two_others() {
    let source = concat!(
        "theme t:\n",
        "  slot ground -> @wall.stone.cobble\n",
        "  slot a -> @cobblestone\n",
        "  slot b -> @stone\n\n",
        "struct s size=3x3\n",
        "  floor mat_slot=ground\n",
        "  walls mat_slot=a height=2\n",
        "  walls mat_slot=b height=2\n",
    );
    assert_eq!(
        located(source, &without_target(source, None)),
        [("W_PHASE_CONFLICT", "walls mat_slot=b height=2")],
    );
}

#[test]
fn a_stand_in_overwritten_by_air_is_a_conflict_at_every_target() {
    let source = concat!(
        "theme t:\n",
        "  slot wall -> @stone\n",
        "  slot glass -> @wood.light\n\n",
        "struct s size=7x5\n",
        "  walls mat_slot=wall height=4\n",
        "  window side=front mat_slot=glass offset=2 y=1 size=2x2\n",
        "  window side=front offset=2 y=1 size=2x2\n",
    );
    assert_eq!(
        located(source, &without_target(source, None)),
        [(
            "W_PHASE_CONFLICT",
            "window side=front offset=2 y=1 size=2x2"
        )],
    );
}

/// `t_java` and `t_bedrock` binding the roof slot to `java` and `bedrock`, under a gable roof and
/// a door whose side is a number.
fn variant_roofs(java: &str, bedrock: &str) -> String {
    format!(
        "@cairn 2026.06\n\ntheme t_java:\n  slot wall -> @stone\n  slot roof -> {java}\n\n\
         theme t_bedrock:\n  slot wall -> @stone\n  slot roof -> {bedrock}\n\n\
         struct s size=5x5\n  walls mat_slot=wall height=3 to_roof=false\n  roof kind=gable mat_slot=roof\n  \
         door side=3\n"
    )
}

/// Each edition's own findings on `source`, and what a check with no edition reports.
fn by_edition(source: &str) -> [Vec<(&'static str, String)>; 3] {
    [Some(Edition::Java), Some(Edition::Bedrock), None]
        .map(|edition| positioned(source, &without_target(source, edition)))
}

#[test]
fn a_finding_each_edition_raises_on_its_own_variant_is_reported_for_each() {
    let source = variant_roofs("@cobblestone", "@cobblestone");
    let java = [
        ("E_INCOMPATIBLE_MATERIAL", "5:16".to_owned()),
        ("E_INVALID_MEMBER", "14:3".to_owned()),
    ];
    let bedrock = [
        ("E_INCOMPATIBLE_MATERIAL", "9:16".to_owned()),
        ("E_INVALID_MEMBER", "14:3".to_owned()),
    ];
    assert_eq!(
        by_edition(&source),
        [
            java.to_vec(),
            bedrock.to_vec(),
            vec![java[0].clone(), bedrock[0].clone(), java[1].clone()],
        ],
    );
    for edition in [Edition::Java, Edition::Bedrock] {
        assert_eq!(
            without_target(&source, Some(edition)),
            lowered_for(&source, edition),
            "{edition:?}",
        );
    }
}

#[test]
fn a_finding_one_edition_variant_raises_is_that_editions_verdict() {
    let door = ("E_INVALID_MEMBER", "14:3".to_owned());
    let java_roof = ("E_INCOMPATIBLE_MATERIAL", "5:16".to_owned());
    assert_eq!(
        by_edition(&variant_roofs("@cobblestone", "@oak_stairs")),
        [
            vec![java_roof.clone(), door.clone()],
            vec![door.clone()],
            vec![java_roof, door.clone()],
        ],
    );
    let bedrock_roof = ("E_INCOMPATIBLE_MATERIAL", "9:16".to_owned());
    assert_eq!(
        by_edition(&variant_roofs("@oak_stairs", "@cobblestone")),
        [
            vec![door.clone()],
            vec![bedrock_roof.clone(), door.clone()],
            vec![bedrock_roof, door],
        ],
    );
}

#[test]
fn a_finding_outside_the_variants_is_reported_once_as_each_edition_words_it() {
    let source = variant_roofs("@oak_stairs", "@spruce_stairs");
    let found = without_target(&source, None);
    assert_eq!(
        located(&source, &found),
        [("E_INVALID_MEMBER", "door side=3")]
    );
    for edition in [Edition::Java, Edition::Bedrock] {
        assert_eq!(found, lowered_for(&source, edition), "{edition:?}");
    }
}

/// A roof reading a slot theme `t` binds and neither edition's variant of it does, and a floor
/// reading a slot no theme binds.
const ROOF_NO_VARIANT_BINDS: &str = concat!(
    "theme t:\n",
    "  slot w -> @cobblestone\n",
    "  slot r -> @birch_stairs\n\n",
    "theme t_java:\n",
    "  slot w -> @cobblestone\n\n",
    "theme t_bedrock:\n",
    "  slot w -> @cobblestone\n\n",
    "struct s size=7x7\n",
    "  walls mat_slot=w height=4 to_roof=false\n",
    "  roof kind=gable mat_slot=r overhang=1\n\n",
    "struct other size=3x3\n",
    "  floor mat_slot=nosuch\n",
);

#[test]
fn a_slot_every_variant_refuses_is_reported_with_no_edition_beside_another_error() {
    let source = ROOF_NO_VARIANT_BINDS;
    let module = parse(source).unwrap_or_else(|e| panic!("parse failed: {e}"));
    let ir = lower(&module);
    let checked: Vec<(&str, &str, String)> = check(&module, &ir, None)
        .iter()
        .map(|d| (d.code.as_str(), slice(source, d), d.primary.clone()))
        .collect();
    assert_eq!(
        checked,
        [(
            "E_UNRESOLVED_SLOT",
            "floor mat_slot=nosuch",
            "`mat_slot=nosuch` is not declared in any variant of theme `t`".to_owned(),
        )],
    );
    let found: Vec<(&str, &str, String)> = without_target(source, None)
        .iter()
        .map(|d| (d.code.as_str(), slice(source, d), d.primary.clone()))
        .collect();
    let roof = "roof kind=gable mat_slot=r overhang=1";
    assert_eq!(
        found,
        ["t_java", "t_bedrock"].map(|theme| (
            "E_UNRESOLVED_SLOT",
            roof,
            format!("`mat_slot=r` is not declared in theme `{theme}`"),
        )),
    );
}

/// Two huts whose doors are walled in by a pressure plate on each port cell, `plate_a` and
/// `plate_b` naming each plate's `mat_slot=` row argument.
fn plated_huts(plate_a: &str, plate_b: &str) -> String {
    let hut = |name: &str, plate: &str| {
        format!(
            "def {name} size=5x5:\n  floor id=f mat_slot=wall\n  \
             walls id=w mat_slot=wall height=3\n  roof kind=flat mat_slot=wall overhang=1\n  \
             door id=e side=front at=center\n  \
             pressure_plate id=pp at=front.outside offset=2 y=0{plate}\n\n"
        )
    };
    format!(
        "{}{}theme t:\n  slot wall -> @cobblestone\n  slot plate -> @stone_pressure_plate\n\n\
         site s:\n  place id=a use=hut_a theme=t at=origin\n  \
         place id=b use=hut_b theme=t east_of=a gap=4\n  connect a.e to b.e path=@gravel\n",
        hut("hut_a", plate_a),
        hut("hut_b", plate_b),
    )
}

#[test]
fn a_blocked_walkway_is_reported_whichever_plate_buries_its_port() {
    let authored = " mat_slot=plate";
    let controlled = plated_huts(authored, authored);
    assert_eq!(
        without_target(&controlled, None),
        lowered_for(&controlled, Edition::Java),
        "premise: with every plate named, the finding is the one a lowering with no pack raises",
    );
    let buried = |port: &str, block: &str| {
        format!(
            "port `{port}.e` sits on {block} its own placement `{port}` lays on that cell; \
             move that block or the door/window"
        )
    };
    let stone = "the `minecraft:stone_pressure_plate`";
    for (plate_a, plate_b, block_a, block_b) in [
        (authored, authored, stone, stone),
        ("", authored, "a block", stone),
        (authored, "", stone, "a block"),
        (" mat_slot=nosuch", authored, "a block", stone),
    ] {
        let source = plated_huts(plate_a, plate_b);
        let found = without_target(&source, None);
        assert_eq!(
            located(&source, &found),
            [("W_WALKWAY_BLOCKED", "connect a.e to b.e path=@gravel")],
            "{plate_a:?} / {plate_b:?}",
        );
        assert_eq!(
            notes(&found[0]),
            [format!(
                "{}; {}",
                buried("a", block_a),
                buried("b", block_b)
            )],
            "{plate_a:?} / {plate_b:?}",
        );
    }
}

#[test]
fn two_placements_that_share_a_cell_are_reported_with_no_target() {
    let source = "theme t:\n  slot wall -> @cobblestone\n\n\
                  def hut size=3x3:\n  floor mat_slot=wall\n  walls mat_slot=wall height=2\n\n\
                  site s:\n  place id=a use=hut theme=t at=origin\n  \
                  place id=b use=hut theme=t at=origin\n";
    let found = without_target(source, None);
    assert_eq!(
        located(source, &found),
        [(
            "E_PLACEMENT_OVERLAP",
            "place id=b use=hut theme=t at=origin"
        )],
    );
    for edition in [Edition::Java, Edition::Bedrock] {
        assert_eq!(found, lowered_for(source, edition), "{edition:?}");
    }
}

/// A room with a frame hung in the cell `block` builds a block in.
fn framed_block(block: &str) -> String {
    format!(
        "theme t:\n  slot wall -> @cobblestone\n\n\
         struct s size=5x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  \
         {block}\n  item_frame at=2,1,2 facing=up\n"
    )
}

#[test]
fn a_frame_only_bedrock_refuses_is_reported_for_bedrock_and_where_its_guard_holds_the_block() {
    let source = framed_block("fill mat_slot=wall from=2,1,2 to=2,1,2");
    assert_eq!(
        positioned(&source, &without_target(&source, Some(Edition::Bedrock))),
        [("E_FRAME_CELL_TAKEN", "8:3".to_owned())],
    );
    assert_eq!(without_target(&source, Some(Edition::Java)), []);
    assert_eq!(
        without_target(&source, None),
        [],
        "Java reads the frame's line and raises nothing there",
    );

    let guarded = framed_block("@edition bedrock\n    raw_block mat=minecraft:stone at=2,1,2");
    assert_eq!(
        positioned(&guarded, &without_target(&guarded, None)),
        [("E_FRAME_CELL_TAKEN", "9:3".to_owned())],
        "its note is on a line only Bedrock reads",
    );
}

#[test]
fn a_frame_in_a_stand_in_s_cell_says_a_block_holds_it() {
    let source = "theme t:\n  slot a -> @floor.stone.smooth\n  slot b -> @wall.wood.conifer\n\n\
                  struct room size=9x9:\n  floor mat_slot=a\n  walls mat_slot=a height=3\n  \
                  fill mat_slot=a from=1,1,1 to=1,1,1\n  fill mat_slot=b from=4,1,4 to=4,1,4\n  \
                  item_frame id=f at=4,1,4 facing=up\n";
    let found = without_target(source, Some(Edition::Bedrock));
    assert_eq!(
        worded(source, &found),
        [(
            "E_FRAME_CELL_TAKEN",
            "item_frame id=f at=4,1,4 facing=up",
            "`item_frame` hangs `minecraft:item_frame` at 4,1,4, a cell that holds a block, and \
             Bedrock builds an item frame as a block of its cell",
            vec![
                "`fill` builds a block at 4,1,4",
                "on Bedrock, an item frame hangs only in a cell that holds air and no other frame",
                "move the frame, or the block, to a cell of its own",
            ],
        )],
    );
}

#[test]
fn a_finding_on_a_line_both_editions_read_needs_each_to_raise_it_there() {
    // Java's roof alone drops its state literal's properties, on the shared `roof` line.
    let source = variant_roofs("@oak_stairs[half=top]", "@spruce_stairs");
    let roof = ("W_DEFERRED_MEMBER", "13:3".to_owned());
    let door = ("E_INVALID_MEMBER", "14:3".to_owned());
    assert_eq!(
        by_edition(&source),
        [vec![roof, door.clone()], vec![door.clone()], vec![door]],
    );
}

#[test]
fn a_theme_both_editions_bind_is_no_ones_own() {
    let source = concat!(
        "@cairn 2026.06\n\n",
        "theme t_java:\n  slot wall -> @stone\n\n",
        "theme t_bedrock:\n  slot wall -> @cobblestone\n\n",
        "theme roofs:\n  slot wall -> @stone\n  slot roof -> @oak_stair\n\n",
        "def house size=5x5:\n  walls mat_slot=wall height=3 to_roof=false\n\n",
        "def hut size=5x5:\n  walls mat_slot=wall height=3 to_roof=false\n  roof kind=gable mat_slot=roof\n\n",
        "site s:\n  place id=a use=house theme=t at=origin\n  \
         place id=b use=hut theme=roofs east_of=a gap=2\n",
    );
    assert_eq!(
        positioned(
            source,
            &without_target_declaring(source, Some(Edition::Java), &java_only),
        ),
        [("E_INCOMPATIBLE_MATERIAL", "11:16".to_owned())],
        "premise: Java declares the id, so its lowering weighs the roof",
    );
    assert_eq!(without_target_declaring(source, None, &java_only), []);
}

#[test]
fn a_plate_its_own_line_puts_nowhere_is_refused_whichever_edition_paints_its_walls() {
    let plate = "pressure_plate at=inside.front offset=0 y=2 -> sig.a";
    let source = format!(
        "theme t_java:\n  slot wall -> @stone\n\nstruct s size=5x5\n  \
         walls mat_slot=wall height=3\n  {plate}\n"
    );
    let refused = ("E_INVALID_MEMBER", "6:3".to_owned());
    assert_eq!(
        by_edition(&source),
        [
            vec![refused.clone()],
            vec![("W_NO_THEME_BOUND", "4:1".to_owned()), refused.clone()],
            vec![refused],
        ],
        "premise: only Java binds a theme, so only Java paints the walls",
    );
    let found = without_target(&source, None);
    assert_eq!(found, lowered_for(&source, Edition::Java));
    assert_eq!(
        (
            located(&source, &found),
            found[0].primary.as_str(),
            notes(&found[0])
        ),
        (
            vec![("E_INVALID_MEMBER", plate)],
            "pressure_plate `at=inside.front offset=0` is at a corner of the front wall, so the \
             voxel inside it belongs to the neighbouring wall",
            vec![
                "use an `offset=` from 1 to 3 to reach an interior voxel",
                "its signal binding still reaches the netlist, with no plate placed to drive it",
            ],
        ),
    );
}

/// A 7x5 room with 3-row walls, its front wall `z=4`, and `member` in it.
fn room_with(member: &str) -> String {
    format!(
        "theme t:\n  slot wall -> @cobblestone\n\n\
         struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  {member}\n"
    )
}

/// What each edition's painting table says of `variant`: both have a 1x1 `kebab`, and Java a
/// 4x4 `pointer` too.
fn paintings(edition: Edition, variant: &str) -> PaintingLookup {
    let known: &[(&str, u32)] = match edition {
        Edition::Java => &[("kebab", 1), ("pointer", 4)],
        Edition::Bedrock => &[("kebab", 1)],
    };
    match known.iter().find(|(name, _)| *name == variant) {
        Some(&(name, side)) => PaintingLookup::Known(PaintingVariant {
            spelling: format!("minecraft:{name}"),
            width: blocks(side),
            height: blocks(side),
        }),
        None => PaintingLookup::Unknown {
            registry: edition.as_str().to_owned(),
            known: known.iter().map(|(name, _)| (*name).to_owned()).collect(),
            elsewhere: Vec::new(),
        },
    }
}

/// `source`'s findings with no target, for `edition` or for both, as [`paintings`] answers.
fn without_target_hanging(source: &str, edition: Option<Edition>) -> Vec<Diagnostic> {
    let module = parse(source).unwrap_or_else(|e| panic!("parse failed: {e}\nsource:\n{source}"));
    let tables = Tables {
        painting: &paintings,
        ..DECLARED
    };
    findings_without_target(&lower(&module), edition, &tables)
}

/// Each finding as its code, the text it covers, its message and its notes.
fn worded<'a>(
    source: &'a str,
    found: &'a [Diagnostic],
) -> Vec<(&'static str, &'a str, &'a str, Vec<&'a str>)> {
    found
        .iter()
        .map(|d| {
            (
                d.code.as_str(),
                slice(source, d),
                d.primary.as_str(),
                notes(d),
            )
        })
        .collect()
}

#[test]
fn a_painting_no_version_of_the_edition_has_is_refused_by_that_edition_s_tables() {
    let line = "painting at=inside.front offset=2 y=1 variant=kebabb";
    let source = room_with(line);
    let refusal = |edition: &'static str| {
        (
            "E_INVALID_MEMBER",
            line,
            format!("painting `variant=kebabb` is no painting `{edition}` has"),
        )
    };
    for (edition, expected) in [
        (Some(Edition::Java), vec![refusal("java")]),
        (Some(Edition::Bedrock), vec![refusal("bedrock")]),
        (None, vec![refusal("java"), refusal("bedrock")]),
    ] {
        let found = without_target_hanging(&source, edition);
        let found: Vec<_> = worded(&source, &found)
            .into_iter()
            .map(|(code, text, primary, _)| (code, text, primary.to_owned()))
            .collect();
        assert_eq!(found, expected, "{edition:?}");
    }
    let found = without_target_hanging(&source, Some(Edition::Java));
    assert_eq!(
        notes(&found[0]),
        [
            "did you mean `variant=kebab`?",
            "`java` has the paintings kebab, pointer"
        ],
    );
}

#[test]
fn a_painting_hangs_at_the_size_its_edition_s_tables_give_it() {
    let line = "painting at=inside.front offset=2 y=1 variant=pointer";
    let source = room_with(line);
    let java = without_target_hanging(&source, Some(Edition::Java));
    assert_eq!(
        (located(&source, &java), java[0].primary.as_str()),
        (
            vec![("E_INVALID_MEMBER", line)],
            "painting `variant=pointer` covers 4 by 4 cells, so its last column and its top row \
             leave the struct",
        ),
        "a 4x4 painting from y=1 reaches above the 4-row array",
    );
    assert_eq!(
        notes(&java[0]),
        [
            "a painting runs right and up from the cell its line names, seen from in front of \
             it, and the struct as written is 7x4x5 cells; hang a smaller `variant=`, or move it \
             along the wall with `offset=` and lower it with `y=`, so that every cell of it lies \
             inside"
        ],
    );
    let bedrock = without_target_hanging(&source, Some(Edition::Bedrock));
    assert_eq!(located(&source, &bedrock), [("E_INVALID_MEMBER", line)]);
    // Each edition refuses the line, so neither passes it as the other's to judge.
    let unpinned = without_target_hanging(&source, None);
    assert_eq!(
        worded(&source, &unpinned),
        [worded(&source, &java), worded(&source, &bedrock)].concat(),
    );
    let kebab = room_with("painting at=inside.front offset=2 y=1 variant=kebab");
    assert_eq!(without_target_hanging(&kebab, None), []);
}

#[test]
fn a_painting_at_a_triple_that_leaves_the_array_is_moved_with_at() {
    let line = "painting at=0,1,1 facing=north variant=pointer";
    let source = room_with(line);
    let java = without_target_hanging(&source, Some(Edition::Java));
    assert_eq!(
        worded(&source, &java),
        [(
            "E_INVALID_MEMBER",
            line,
            "painting `variant=pointer` covers 4 by 4 cells, so its last 3 columns and its top \
             row leave the struct",
            vec![
                "a painting runs right and up from the cell its line names, seen from in front \
                 of it, and the struct as written is 7x4x5 cells; hang a smaller `variant=`, or \
                 move it with `at=`, so that every cell of it lies inside",
            ],
        )],
    );
}

#[test]
fn a_painting_says_which_of_its_columns_and_rows_leave_and_how_to_move_it() {
    let move_it = |shift: &str| {
        format!(
            "a painting runs right and up from the cell its line names, seen from in front of it, \
             and the struct as written is 7x4x5 cells; hang a smaller `variant=`, or {shift}, so \
             that every cell of it lies inside"
        )
    };
    for (line, leaving, shift) in [
        (
            "painting at=inside.right offset=2 y=0 variant=pointer",
            "its last column leaves",
            "move it along the wall with `offset=`",
        ),
        (
            "painting at=1,1,1 facing=south variant=pointer",
            "its top row leaves",
            "move it with `at=`",
        ),
        (
            "painting at=5,0,1 facing=south variant=pointer",
            "its last 2 columns leave",
            "move it with `at=`",
        ),
    ] {
        let source = room_with(line);
        let java = without_target_hanging(&source, Some(Edition::Java));
        assert_eq!(
            worded(&source, &java),
            [(
                "E_INVALID_MEMBER",
                line,
                format!("painting `variant=pointer` covers 4 by 4 cells, so {leaving} the struct")
                    .as_str(),
                vec![move_it(shift).as_str()],
            )],
            "{line}",
        );
    }
    let exact = room_with("painting at=inside.front offset=4 y=0 variant=pointer");
    assert_eq!(without_target_hanging(&exact, Some(Edition::Java)), []);
}

/// A painting taller than the array, or wider than its wall, fits nowhere a move can take it.
#[test]
fn a_painting_no_move_can_fit_is_told_only_to_hang_a_smaller_variant() {
    let line = "painting at=inside.back offset=4 y=0 variant=pointer";
    let source = format!(
        "theme t:\n  slot wall -> @cobblestone\n\n\
         struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=2\n  {line}\n"
    );
    let java = without_target_hanging(&source, Some(Edition::Java));
    assert_eq!(
        worded(&source, &java),
        [(
            "E_INVALID_MEMBER",
            line,
            "painting `variant=pointer` covers 4 by 4 cells, so its top row leaves the struct",
            vec![
                "a painting runs right and up from the cell its line names, seen from in front \
                 of it, and the struct as written is 7x3x5 cells; hang a smaller `variant=`, so \
                 that every cell of it lies inside",
            ],
        )],
    );
}

/// A 7x5 struct whose `walls` and `roof` lines `members` writes, `line` after them, with a theme
/// binding `wall` when `themed`.
fn painted_room(themed: bool, members: &str, line: &str) -> String {
    let theme = if themed {
        "theme t:\n  slot wall -> @cobblestone\n\n"
    } else {
        ""
    };
    format!("{theme}struct s size=7x5\n  {members}\n  {line}\n")
}

/// The note on a painting whose own line puts it past the struct as written, `size` cells.
fn smaller_or(size: &str, shift: &str) -> String {
    format!(
        "a painting runs right and up from the cell its line names, seen from in front of it, and \
         the struct as written is {size} cells; hang a smaller `variant=`{shift}, so that every \
         cell of it lies inside"
    )
}

/// The note on the rows that wait on `walls` that paint nothing.
fn waiting_rows(rows: &str) -> String {
    format!("{rows} on a `walls` member that paints nothing")
}

/// The struct as written holds the painting, so the repair is on the member that did not build.
#[test]
fn a_painting_only_an_unbuilt_member_keeps_out_is_deferred_to_that_member() {
    let walls_note = |row: u32, outcome: &str| {
        format!(
            "a `walls` member that would reach row {row} paints nothing; {outcome} once that \
             member's material resolves to a block"
        )
    };
    let walls = "walls mat_slot=wall height=3 to_roof=false";
    let shed =
        "walls mat_slot=wall height=3 to_roof=false\n  roof kind=shed overhang=1 mat_slot=wall";
    let two_roofs = "walls mat_slot=wall height=3 to_roof=false\n  roof kind=flat overhang=1 mat_slot=wall\n  \
                     roof kind=shed overhang=2 mat_slot=wall";
    let pointer = |leaving: &str| {
        format!(
            "painting `variant=pointer` covers 4 by 4 cells, so {leaving} the struct's block array"
        )
    };
    let roof_note = "a `roof` written with an `overhang=` wide enough to hold the painting draws \
                     nothing; it hangs once that roof draws";
    for (themed, members, line, leaving, expected_notes, roof) in [
        (
            false,
            walls,
            "painting at=1,0,1 facing=south variant=pointer",
            "its top 3 rows leave",
            vec![walls_note(3, "the painting hangs")],
            None,
        ),
        (
            true,
            shed,
            "painting at=4,0,1 facing=south variant=pointer",
            "its last column leaves",
            vec![roof_note.to_owned()],
            Some(1),
        ),
        (
            false,
            shed,
            "painting at=4,0,1 facing=south variant=pointer",
            "its last column and its top 3 rows leave",
            vec![
                walls_note(3, "its top row lies inside"),
                "a `roof` written with an `overhang=` wide enough to hold the painting draws \
                 nothing too; it hangs once that roof draws as well"
                    .to_owned(),
            ],
            Some(1),
        ),
        (
            true,
            two_roofs,
            "painting at=5,0,1 facing=south variant=pointer",
            "its last column leaves",
            vec![roof_note.to_owned()],
            Some(2),
        ),
    ] {
        let source = painted_room(themed, members, line);
        let found = without_target_hanging(&source, Some(Edition::Java));
        let roof_line =
            roof.map(|overhang| format!("roof kind=shed overhang={overhang} mat_slot=wall"));
        let mut expected = Vec::new();
        if !themed {
            expected.push(("W_NO_THEME_BOUND", source.trim_end()));
        }
        expected.extend(roof_line.as_deref().map(|text| ("E_INVALID_MEMBER", text)));
        expected.push(("W_DEFERRED_MEMBER", line));
        assert_eq!(located(&source, &found), expected, "{line} under {members}");
        let painting = found.last().expect("the painting's finding is the last");
        assert_eq!(
            (painting.primary.as_str(), notes(painting)),
            (
                pointer(leaving).as_str(),
                expected_notes
                    .iter()
                    .map(String::as_str)
                    .collect::<Vec<_>>()
            ),
            "{line} under {members}",
        );
    }
}

/// A `walls` member under a `level` that is not placed may reach the painting's rows.
#[test]
fn a_painting_a_level_that_is_not_placed_may_hold_is_deferred_to_that_level() {
    let line = "painting at=1,0,1 facing=south variant=pointer";
    let source = format!(
        "theme t:\n  slot wall -> @cobblestone\n\n\
         struct s size=7x5\n  floor mat_slot=wall\n  level\n    walls mat_slot=wall height=4\n  \
         {line}\n"
    );
    let found = without_target_hanging(&source, Some(Edition::Java));
    let painting: Vec<_> = worded(&source, &found)
        .into_iter()
        .filter(|(_, text, ..)| *text == line)
        .collect();
    assert_eq!(
        (located(&source, &found), painting),
        (
            vec![("W_DEFERRED_MEMBER", line)],
            vec![(
                "W_DEFERRED_MEMBER",
                line,
                "painting `variant=pointer` covers 4 by 4 cells, so its top 3 rows leave the \
                 struct's block array",
                vec![
                    "a `level` that is not placed holds a `walls` member that may reach row 3; \
                     the painting hangs once that `level` is placed",
                ],
            )],
        ),
    );
}

/// The struct as written does not hold the painting, so its own line is at fault whatever else
/// is unbuilt, and the repair it is given fits that struct.
#[test]
fn a_painting_its_own_line_puts_past_the_struct_as_written_is_refused_beside_unbuilt_members() {
    let unpainted = "walls mat_slot=wall height=3 to_roof=false";
    let shed =
        "walls mat_slot=wall height=3 to_roof=false\n  roof kind=shed overhang=1 mat_slot=wall";
    let flat = "walls mat_slot=wall height=3\n  roof kind=flat overhang=1 mat_slot=wall";
    for (themed, members, line, leaving, expected_notes) in [
        (
            false,
            unpainted,
            "painting at=5,0,1 facing=south variant=pointer",
            "its last 2 columns leave",
            vec![
                smaller_or("7x4x5", ", or move it with `at=`"),
                waiting_rows("rows 1 to 3 wait"),
            ],
        ),
        (
            true,
            shed,
            "painting at=5,0,1 facing=south variant=pointer",
            "its last column leaves",
            vec![smaller_or("9x4x7", ", or move it with `at=`")],
        ),
        (
            true,
            flat,
            "painting at=5,0,1 facing=south variant=pointer",
            "its last column leaves",
            vec![smaller_or("9x5x7", ", or move it with `at=`")],
        ),
    ] {
        let source = painted_room(themed, members, line);
        let found = without_target_hanging(&source, Some(Edition::Java));
        let painting = found
            .iter()
            .find(|d| slice(&source, d) == line)
            .expect("the painting is refused");
        assert_eq!(
            (
                painting.code.as_str(),
                painting.primary.as_str(),
                notes(painting)
            ),
            (
                "E_INVALID_MEMBER",
                format!("painting `variant=pointer` covers 4 by 4 cells, so {leaving} the struct")
                    .as_str(),
                expected_notes
                    .iter()
                    .map(String::as_str)
                    .collect::<Vec<_>>(),
            ),
            "{line} under {members}",
        );
    }
}

/// Every cell of the painting is judged against the struct as written before the deferral of
/// its first cell's row, which only an unbuilt member keeps out.
#[test]
fn a_painting_whose_first_row_waits_is_refused_for_its_own_line_first() {
    let room = |line: &str| {
        format!(
            "struct room size=9x9\n  walls mat_slot=wall height=4\n  \
             raw_block at=0,0,0 mat=minecraft:stone\n  {line}\n"
        )
    };
    let pointer = |leaving: &str| {
        format!("painting `variant=pointer` covers 4 by 4 cells, so {leaving} the struct")
    };
    for (line, primary, expected_notes) in [
        (
            "painting at=inside.back offset=1 y=1 variant=pointer",
            pointer("its last 2 columns leave"),
            vec![
                smaller_or("9x5x9", ", or move it along the wall with `offset=`"),
                waiting_rows("rows 1 to 4 wait"),
            ],
        ),
        (
            "painting at=1,2,1 facing=south variant=pointer",
            pointer("its top row leaves"),
            vec![
                smaller_or("9x5x9", ", or move it with `at=`"),
                waiting_rows("rows 3 to 4 wait"),
            ],
        ),
        (
            "painting at=1,1,1 facing=south variant=nosuch",
            "painting `variant=nosuch` is no painting `java` has".to_owned(),
            vec!["`java` has the paintings kebab, pointer".to_owned()],
        ),
    ] {
        let source = room(line);
        let found = without_target_hanging(&source, Some(Edition::Java));
        assert_eq!(
            worded(&source, &found),
            [
                (
                    "W_NO_THEME_BOUND",
                    source.trim_end(),
                    found[0].primary.as_str(),
                    notes(&found[0]),
                ),
                (
                    "E_INVALID_MEMBER",
                    line,
                    primary.as_str(),
                    expected_notes.iter().map(String::as_str).collect(),
                ),
            ],
            "{line}",
        );
    }
}

/// With nothing built above row 0, the numbers and the move a refusal gives are the struct's as
/// written.
#[test]
fn a_painting_refused_beside_unbuilt_walls_is_given_the_struct_as_written() {
    for (size, height, line, primary, expected_notes) in [
        (
            "9x9",
            2,
            "painting at=1,0,1 facing=south variant=pointer",
            "its top row leaves",
            vec![smaller_or("9x3x9", ""), waiting_rows("rows 1 to 2 wait")],
        ),
        (
            "5x9",
            6,
            "painting at=3,0,1 facing=south variant=pointer",
            "its last 2 columns leave",
            vec![
                smaller_or("5x7x9", ", or move it with `at=`"),
                waiting_rows("rows 1 to 3 wait"),
            ],
        ),
    ] {
        let source =
            format!("struct s size={size}\n  walls mat_slot=wall height={height}\n  {line}\n");
        let found = without_target_hanging(&source, Some(Edition::Java));
        assert_eq!(
            (
                located(&source, &found),
                found[1].primary.as_str(),
                notes(&found[1])
            ),
            (
                vec![
                    ("W_NO_THEME_BOUND", source.trim_end()),
                    ("E_INVALID_MEMBER", line)
                ],
                format!("painting `variant=pointer` covers 4 by 4 cells, so {primary} the struct")
                    .as_str(),
                expected_notes
                    .iter()
                    .map(String::as_str)
                    .collect::<Vec<_>>(),
            ),
            "{line}",
        );
    }
}

/// An `at=<side>.outside` painting too wide for its wall is refused though the roof whose
/// overhang it would hang in draws nothing.
#[test]
fn an_outside_painting_too_wide_for_its_wall_is_refused_beside_a_roof_that_draws_nothing() {
    let line = "painting at=front.outside offset=5 variant=pointer";
    let source = room_with(&format!(
        "roof kind=shed overhang=1 mat_slot=wall\n  {line}"
    ));
    let found = without_target_hanging(&source, Some(Edition::Java));
    let painting: Vec<_> = worded(&source, &found)
        .into_iter()
        .filter(|(_, text, ..)| *text == line)
        .collect();
    assert_eq!(
        (located(&source, &found), painting),
        (
            vec![
                (
                    "E_INVALID_MEMBER",
                    "roof kind=shed overhang=1 mat_slot=wall"
                ),
                ("E_INVALID_MEMBER", line),
            ],
            vec![(
                "E_INVALID_MEMBER",
                line,
                "painting `variant=pointer` covers 4 by 4 cells, so its last column leaves the \
                 struct",
                vec![smaller_or("9x4x7", ", or move it along the wall with `offset=`").as_str()],
            )],
        ),
    );
    let roof_note = "a `roof` written with an `overhang=` wide enough to hold the painting draws \
                     nothing; it hangs once that roof draws";
    for (line, primary) in [
        (
            "painting at=front.outside offset=4 variant=pointer",
            "painting `variant=pointer` covers 4 by 4 cells, so its last column leaves the \
             struct's block array",
        ),
        (
            "painting at=front.outside offset=0 variant=pointer",
            "painting `at=front.outside` at y=0 has no exterior voxel to sit on",
        ),
    ] {
        let source = room_with(&format!(
            "roof kind=shed overhang=1 mat_slot=wall\n  {line}"
        ));
        let found = without_target_hanging(&source, Some(Edition::Java));
        assert_eq!(
            (located(&source, &found), &worded(&source, &found)[1..]),
            (
                vec![
                    (
                        "E_INVALID_MEMBER",
                        "roof kind=shed overhang=1 mat_slot=wall"
                    ),
                    ("W_DEFERRED_MEMBER", line),
                ],
                &[("W_DEFERRED_MEMBER", line, primary, vec![roof_note])][..],
            ),
            "{line}",
        );
    }
}

/// What a text display is on Bedrock, which has none.
fn no_bedrock_displays(edition: Edition, id: &str) -> Option<AbsentEntity> {
    (edition == Edition::Bedrock && id == "minecraft:text_display").then(|| AbsentEntity {
        registry: "bedrock".to_owned(),
        declared_by: Edition::Java,
        reason: "Bedrock has no display entities".to_owned(),
    })
}

#[test]
fn an_entity_the_edition_lacks_is_refused_by_a_check_that_pins_that_edition() {
    let line = "text_display at=3,1,2 text=\"Inn\"";
    let source = room_with(line);
    let module = parse(&source).expect("parses");
    let ir = lower(&module);
    let tables = Tables {
        absent: &no_bedrock_displays,
        ..DECLARED
    };
    let bedrock = findings_without_target(&ir, Some(Edition::Bedrock), &tables);
    assert_eq!(
        worded(&source, &bedrock),
        [(
            "E_PARITY_UNSUPPORTED",
            line,
            "`minecraft:text_display` is an entity only Java has, so `bedrock` cannot build it",
            vec![
                "Bedrock has no display entities",
                "the semantic layer is edition-neutral: write floating text as a `hologram` whose \
                 slot a `theme NAME_java` binds to `text_display` and a `theme NAME_bedrock` to \
                 `sign`, or place a block or an `item_frame`, which both editions have",
            ],
        )],
    );
    assert_eq!(
        findings_without_target(&ir, Some(Edition::Java), &tables),
        []
    );
    assert_eq!(findings_without_target(&ir, None, &tables), []);
}

#[test]
fn a_spawn_of_an_entity_one_edition_lacks_is_weighed_by_each_edition_apart() {
    let line = "spawn at=3,1,2 type=text_display facing=sideways";
    let source = room_with(line);
    let module = parse(&source).expect("parses");
    let ir = lower(&module);
    let tables = Tables {
        absent: &no_bedrock_displays,
        ..DECLARED
    };
    let facing = "`facing=` takes one of north, south, east, west: north toward the `back` wall \
                  and east toward the `right` one";
    let refused = [
        "Bedrock has no display entities",
        "the semantic layer is edition-neutral: write floating text as a `hologram` whose slot a \
         `theme NAME_java` binds to `text_display` and a `theme NAME_bedrock` to `sign`, or place \
         a block or an `item_frame`, which both editions have",
        "or, since a `spawn` is the escape hatch, hold the line under `@edition java`, so that \
         only Java's build places it",
    ];
    let unknown_facing = "unknown spawn `facing=sideways` at a coordinate triple";
    let parity =
        "`minecraft:text_display` is an entity only Java has, so `bedrock` cannot build it";
    let java = findings_without_target(&ir, Some(Edition::Java), &tables);
    assert_eq!(
        worded(&source, &java),
        [("E_INVALID_MEMBER", line, unknown_facing, vec![facing])],
    );
    let bedrock = findings_without_target(&ir, Some(Edition::Bedrock), &tables);
    assert_eq!(
        worded(&source, &bedrock),
        [("E_PARITY_UNSUPPORTED", line, parity, refused.to_vec())],
    );
    // Java's `E_INVALID_MEMBER` and Bedrock's `E_PARITY_UNSUPPORTED` fall on one line, so the
    // editions share no finding.
    assert_eq!(findings_without_target(&ir, None, &tables), []);
}

/// A struct with the hologram `line`, whose slot Java binds to a `text_display` and Bedrock to a
/// `sign`.
fn hologram_room(line: &str) -> String {
    format!(
        "theme t_java:\n  slot wall -> @stone\n  slot holo -> text_display billboard=center\n\n\
         theme t_bedrock:\n  slot wall -> @stone\n  slot holo -> sign glowing=true\n\n\
         struct room size=7x7\n  floor mat_slot=wall\n  walls mat_slot=wall height=4\n  {line}\n"
    )
}

#[test]
fn a_hologram_misplaced_alike_as_either_form_is_reported_once() {
    for (keys, primary) in [
        (
            "at=9,1,9",
            "hologram `at=9,1,9` lies outside the struct's `size=7x7` footprint",
        ),
        (
            "at=3,1,2 offset=1",
            "hologram `offset=` beside a coordinate triple, which names the cell whole",
        ),
        (
            "at=inside.back offset=30",
            "hologram `offset=30` runs past the back wall (length 7)",
        ),
        (
            "y=1",
            "hologram has no `at=`, so nothing says where it stands",
        ),
        (
            "at=3,1,2 facing=in",
            "unknown hologram `facing=in` at a coordinate triple",
        ),
    ] {
        let line = format!("hologram {keys} text=\"Yo\" mat_slot=holo");
        let source = hologram_room(&line);
        let found = without_target(&source, None);
        assert_eq!(
            worded(&source, &found)
                .iter()
                .map(|(code, at, primary, _)| (*code, *at, *primary))
                .collect::<Vec<_>>(),
            [("E_INVALID_MEMBER", line.as_str(), primary)],
        );
        for edition in [Edition::Java, Edition::Bedrock] {
            assert_eq!(without_target(&source, Some(edition)), found, "{edition:?}");
        }
    }
}

#[test]
fn a_hologram_finding_whose_rule_is_its_form_s_says_which_form_it_is_built_as() {
    let line = "hologram at=inside.back offset=3 y=1 text=\"Yo\" mat_slot=holo facing=east";
    let source = hologram_room(line);
    assert_eq!(
        worded(&source, &without_target(&source, None)),
        [
            (
                "E_INVALID_MEMBER",
                line,
                "hologram `facing=east` by a wall: it stands by the wall and faces away from it, \
                 so `facing=` has nothing to choose",
                vec![
                    "drop `facing=`, or place it at a coordinate triple, which takes one",
                    "the hologram is built as a `text_display`, the member form its slot binds",
                ],
            ),
            (
                "E_INVALID_MEMBER",
                line,
                "hologram `facing=east` by a wall: the sign hangs on the wall's face, so \
                 `facing=` has nothing to choose",
                vec![
                    "drop `facing=`; the sign faces away from the wall it hangs on",
                    "the hologram is built as a `sign`, the member form its slot binds",
                ],
            ),
        ],
    );
    let line = "hologram at=3,1,2 text=[\"a\", \"b\", \"c\", \"d\", \"e\"] mat_slot=holo";
    let source = hologram_room(line);
    assert_eq!(
        worded(&source, &without_target(&source, Some(Edition::Bedrock))),
        [(
            "E_INVALID_MEMBER",
            line,
            "hologram `text=` writes 5 lines, more than a face of a sign holds",
            vec![
                "a face holds at most four lines; write `text=` as a list of up to four strings",
                "the hologram is built as a `sign`, the member form its slot binds",
            ],
        )],
    );
}

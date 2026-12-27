//! Quick-fixes for what `compute_diagnostics` reports, applied to the text they were offered for.

use std::str::FromStr;

use serde_json::json;

use super::*;
use crate::diagnostics::compute_diagnostics;
use crate::pin::Pin;
use crate::test_fixtures::{PALE_OAK, SIGN, bedrock, java};

/// A part whose own floor is Java 1.21.4.
const HUT: &str = "\
def hut size=3x3:
  requires java version>=1.21.4
  walls mat_slot=wall height=3

theme t:
  slot wall -> @oak_planks

site v:
  place id=a use=hut theme=t at=origin
";

fn uri() -> lsp_types::Uri {
    lsp_types::Uri::from_str("file:///test.crn").expect("valid uri")
}

/// What a quick-fix does: the text its edit leaves, or the command it has the client run.
#[derive(Debug, PartialEq)]
enum Does {
    Edit(String),
    Run(String, Vec<serde_json::Value>),
}

/// Each quick-fix for what `pin` reports in `source`: its title, whether it is preferred, and
/// what it does.
fn offered(source: &str, pin: &Pin, runs_set_target: bool) -> Vec<(String, bool, Does)> {
    fixed(
        source,
        &compute_diagnostics(&uri(), source, pin),
        runs_set_target,
    )
}

/// Each quick-fix for `diagnostics` in `source`, as [`offered`] lists them, after checking that
/// each names the diagnostic it was built from and nothing else.
fn fixed(
    source: &str,
    diagnostics: &[lsp_types::Diagnostic],
    runs_set_target: bool,
) -> Vec<(String, bool, Does)> {
    let actions = code_actions(&uri(), source, diagnostics, runs_set_target);
    let one_by_one: Vec<_> = diagnostics
        .iter()
        .flat_map(|diagnostic| {
            let alone = std::slice::from_ref(diagnostic);
            let actions = code_actions(&uri(), source, alone, runs_set_target);
            for action in &actions {
                let lsp_types::CodeActionOrCommand::CodeAction(action) = action else {
                    panic!("a bare command: {action:?}");
                };
                assert_eq!(action.diagnostics.as_deref(), Some(alone), "{action:?}");
            }
            actions
        })
        .collect();
    assert_eq!(actions, one_by_one, "each diagnostic's fixes, in its order");
    actions
        .into_iter()
        .map(|action| {
            let lsp_types::CodeActionOrCommand::CodeAction(action) = action else {
                panic!("a bare command: {action:?}");
            };
            assert_eq!(action.kind, Some(lsp_types::CodeActionKind::QUICKFIX));
            let does = match (action.edit, action.command) {
                (Some(edit), None) => Does::Edit(applied(source, edit)),
                (None, Some(command)) => {
                    assert_eq!(command.title, action.title);
                    Does::Run(command.command, command.arguments.unwrap_or_default())
                }
                neither_or_both => panic!("{neither_or_both:?}"),
            };
            (action.title, action.is_preferred == Some(true), does)
        })
        .collect()
}

/// `source` with `edit`, which changes one range of this document, applied.
fn applied(source: &str, edit: lsp_types::WorkspaceEdit) -> String {
    let changes: Vec<_> = edit.changes.expect("a change").into_iter().collect();
    let [(target, edits)] = changes.as_slice() else {
        panic!("one document changed: {changes:?}");
    };
    assert_eq!(*target, uri());
    let [edit] = edits.as_slice() else {
        panic!("one range changed: {edits:?}");
    };
    let start = offset_of(source, edit.range.start);
    let end = offset_of(source, edit.range.end);
    format!("{}{}{}", &source[..start], edit.new_text, &source[end..])
}

/// Where `position` falls in `source`, whose lines end in `\n`, its character counted in UTF-16
/// code units as the protocol counts it.
fn offset_of(source: &str, position: lsp_types::Position) -> usize {
    let line = usize::try_from(position.line).expect("fits usize");
    let character = usize::try_from(position.character).expect("fits usize");
    let start: usize = source.split_inclusive('\n').take(line).map(str::len).sum();
    let mut units = 0;
    for (at, c) in source[start..].char_indices() {
        if units == character {
            return start + at;
        }
        units += c.len_utf16();
    }
    panic!("{position:?} is past the text");
}

fn edit(title: &str, preferred: bool, text: String) -> (String, bool, Does) {
    (title.to_owned(), preferred, Does::Edit(text))
}

#[test]
fn an_ids_only_alias_replaces_it_and_is_the_preferred_fix() {
    let source = SIGN.replace("@standing_sign", "@colored_torch_blue");
    assert_eq!(
        offered(&source, &bedrock("1.21.0"), false),
        [edit(
            "Replace `colored_torch_blue` with its alias `colored_torch_bp`",
            true,
            SIGN.replace("@standing_sign", "@colored_torch_bp"),
        )],
    );
}

#[test]
fn a_retired_ids_only_block_replaces_it_and_is_not_the_preferred_fix() {
    let source = "struct s size=3x3\n  raw_block mat=minecraft:stickyPistonArmCollision at=1,0,1\n";
    assert_eq!(
        offered(source, &java("26.3"), false),
        [edit(
            "Replace `minecraft:stickyPistonArmCollision` with `minecraft:piston_head`, a block \
             it named",
            false,
            source.replace("stickyPistonArmCollision", "piston_head"),
        )],
    );
}

#[test]
fn a_retired_ids_block_that_does_not_take_a_written_pair_replaces_it_without_the_pair() {
    let source = "struct s size=3x3\n  raw_block mat=minecraft:grass[snowy=true] at=1,0,1\n";
    assert_eq!(
        offered(source, &java("26.3"), false),
        [
            edit(
                "Replace `minecraft:grass` with `minecraft:grass_block`, a block it named",
                false,
                source.replace("minecraft:grass", "minecraft:grass_block"),
            ),
            edit(
                "Replace `minecraft:grass[snowy=true]` with `minecraft:short_grass`, a block it \
                 named, dropping `snowy=true`",
                false,
                source.replace("minecraft:grass[snowy=true]", "minecraft:short_grass"),
            ),
        ],
    );
}

#[test]
fn an_id_written_with_its_namespace_is_replaced_with_one_and_keeps_its_state_literal() {
    let source = "struct s size=3x3\n  raw_block mat=minecraft:chain[axis=x] at=1,0,1\n";
    assert_eq!(
        offered(source, &java("26.3"), false),
        [edit(
            "Replace `minecraft:chain` with its alias `minecraft:iron_chain`",
            true,
            source.replace("minecraft:chain", "minecraft:iron_chain"),
        )],
    );
}

#[test]
fn the_one_block_the_state_map_pairs_with_an_id_replaces_it_in_place_of_its_alias() {
    assert_eq!(
        offered(SIGN, &java("1.21.4"), false),
        [edit(
            "Replace `standing_sign` with `oak_sign`",
            true,
            SIGN.replace("@standing_sign", "@oak_sign"),
        )],
    );
}

#[test]
fn the_one_block_the_state_map_pairs_with_a_canonical_token_keeps_its_state_literal() {
    let source = SIGN.replace("@standing_sign", "@standing_sign[rotation=4]");
    assert_eq!(
        offered(&source, &java("1.21.4"), false),
        [edit(
            "Replace `standing_sign[rotation=4]` with `oak_sign[rotation=4]`",
            true,
            SIGN.replace("@standing_sign", "@oak_sign[rotation=4]"),
        )],
    );
}

#[test]
fn the_one_block_the_state_map_pairs_with_an_id_is_not_preferred_when_it_lacks_a_written_pair() {
    for (written, block) in [
        (
            "minecraft:standing_sign[ground_sign_direction=4]",
            "minecraft:oak_sign[rotation=4]",
        ),
        (
            "minecraft:stonebrick[stone_brick_type=mossy]",
            "minecraft:mossy_stone_bricks",
        ),
        (
            "minecraft:unlit_redstone_torch[torch_facing_direction=north]",
            "minecraft:redstone_wall_torch[facing=south,lit=false]",
        ),
        (
            "minecraft:standing_sign[rotation=4,waterlogged=maybe]",
            "minecraft:oak_sign[rotation=4]",
        ),
    ] {
        let source = format!("struct s size=3x3\n  raw_block mat={written} at=1,0,1\n");
        assert_eq!(
            offered(&source, &java("1.21.4"), false),
            [edit(
                &format!("Replace `{written}` with `{block}`"),
                false,
                source.replace(written, block),
            )],
        );
    }
}

#[test]
fn a_block_the_state_map_pairs_with_an_id_replaces_the_id_and_its_state_literal() {
    let source = "struct s size=3x3\n  \
                  raw_block mat=minecraft:redstone_wall_torch[facing=north,lit=false] at=1,0,1\n";
    assert_eq!(
        offered(source, &bedrock("1.21.60"), false),
        [edit(
            "Replace `minecraft:redstone_wall_torch[facing=north,lit=false]` with \
             `minecraft:unlit_redstone_torch[facing=north,lit=false]`",
            true,
            source.replace("redstone_wall_torch", "unlit_redstone_torch"),
        )],
    );
}

#[test]
fn each_block_the_state_map_pairs_with_an_id_is_offered_and_none_is_preferred() {
    let source = "struct s size=3x3\n  raw_block mat=minecraft:unlit_redstone_torch at=1,0,1\n";
    let replaced = |block: &str| {
        edit(
            &format!("Replace `minecraft:unlit_redstone_torch` with `{block}`"),
            false,
            source.replace("minecraft:unlit_redstone_torch", block),
        )
    };
    assert_eq!(
        offered(source, &java("1.21.4"), false),
        [
            replaced("minecraft:redstone_torch[lit=false]"),
            replaced("minecraft:redstone_wall_torch[lit=false]"),
        ],
    );
}

#[test]
fn a_split_ids_aliases_are_each_offered_and_none_is_preferred() {
    let source = SIGN.replace("@standing_sign", "@stonebrick");
    let replaced = |alias: &str| {
        edit(
            &format!("Replace `stonebrick` with its alias `{alias}`"),
            false,
            SIGN.replace("@standing_sign", &format!("@{alias}")),
        )
    };
    assert_eq!(
        offered(&source, &bedrock("1.21.60"), false),
        [
            replaced("stone_bricks"),
            replaced("chiseled_stone_bricks"),
            replaced("cracked_stone_bricks"),
            replaced("mossy_stone_bricks"),
        ],
    );
}

#[test]
fn the_nearest_spelling_of_an_id_is_offered_but_not_preferred() {
    let source = SIGN.replace("@standing_sign", "@oak_plank");
    assert_eq!(
        offered(&source, &java("1.21.4"), false),
        [edit(
            "Replace `oak_plank` with `oak_planks`",
            false,
            SIGN.replace("@standing_sign", "@oak_planks"),
        )],
    );
}

#[test]
fn a_pair_an_alias_does_not_take_is_dropped_from_the_literal_and_named_in_the_title() {
    let written = "@stonebrick[stone_brick_type=mossy]";
    let source = SIGN.replace("@standing_sign", written);
    let replaced = |alias: &str| {
        edit(
            &format!(
                "Replace `stonebrick[stone_brick_type=mossy]` with its alias `{alias}`, dropping \
                 `stone_brick_type=mossy`"
            ),
            false,
            SIGN.replace("@standing_sign", &format!("@{alias}")),
        )
    };
    assert_eq!(
        offered(&source, &bedrock("1.21.60"), false),
        [
            replaced("stone_bricks"),
            replaced("chiseled_stone_bricks"),
            replaced("cracked_stone_bricks"),
            replaced("mossy_stone_bricks"),
        ],
    );
}

#[test]
fn an_ids_only_alias_that_drops_a_pair_keeps_the_others_and_is_not_preferred() {
    let source = "struct s size=3x3\n  raw_block mat=minecraft:chain[axis=x, lit=true] at=1,0,1\n";
    assert_eq!(
        offered(source, &java("26.3"), false),
        [edit(
            "Replace `minecraft:chain[axis=x, lit=true]` with its alias \
             `minecraft:iron_chain[axis=x]`, dropping `lit=true`",
            false,
            source.replace(
                "minecraft:chain[axis=x, lit=true]",
                "minecraft:iron_chain[axis=x]"
            ),
        )],
    );
}

#[test]
fn a_pair_the_nearest_spelling_does_not_take_is_dropped_from_the_literal() {
    let source = SIGN.replace("@standing_sign", "@oak_plank[axis=x]");
    assert_eq!(
        offered(&source, &java("1.21.4"), false),
        [edit(
            "Replace `oak_plank[axis=x]` with `oak_planks`, dropping `axis=x`",
            false,
            SIGN.replace("@standing_sign", "@oak_planks"),
        )],
    );
}

#[test]
fn a_pair_of_the_block_a_meaning_picks_stays_in_the_literal() {
    for (written, title, fixed) in [
        (
            "@cauldren[fluid=water,level=3]",
            "Replace `cauldren` with `cauldron`",
            "@cauldron[fluid=water,level=3]",
        ),
        (
            "@cauldren[fluid=water,level=9]",
            "Replace `cauldren[fluid=water,level=9]` with `cauldron[fluid=water]`, dropping \
             `level=9`",
            "@cauldron[fluid=water]",
        ),
        (
            "@cauldren[level=3]",
            "Replace `cauldren[level=3]` with `cauldron`, dropping `level=3`",
            "@cauldron",
        ),
    ] {
        let source = SIGN.replace("@standing_sign", written);
        for pin in [java("1.20.4"), java("26.3"), bedrock("1.26.60")] {
            assert_eq!(
                offered(&source, &pin, false),
                [edit(title, false, SIGN.replace("@standing_sign", fixed))],
                "{written}",
            );
        }
    }
}

#[test]
fn an_only_alias_that_takes_no_state_drops_the_literal_and_is_not_preferred() {
    let source = SIGN.replace("@standing_sign", "@colored_torch_blue[facing=east]");
    assert_eq!(
        offered(&source, &bedrock("1.21.0"), false),
        [edit(
            "Replace `colored_torch_blue[facing=east]` with its alias `colored_torch_bp`, \
             dropping `facing=east`",
            false,
            SIGN.replace("@standing_sign", "@colored_torch_bp"),
        )],
    );
}

#[test]
fn a_literal_that_no_longer_writes_a_refused_pair_is_offered_nothing() {
    let written = "@stonebrick[stone_brick_type=mossy,axis=x]";
    let source = SIGN.replace("@standing_sign", written);
    let diagnostics = compute_diagnostics(&uri(), &source, &bedrock("1.21.60"));
    assert_eq!(fixed(&source, &diagnostics, false).len(), 4);
    for edited in [
        "@stonebrick[stone_brick_type=mossx,axis=x]",
        "@stonebrick[stone_brick_typx=mossy,axis=x]",
        "@stonebrick[stone_brick_type=mossy,axis=z]",
        "@stonebrick                               ",
    ] {
        assert_eq!(
            fixed(&source.replace(written, edited), &diagnostics, false),
            [],
            "{edited}",
        );
    }
}

#[test]
fn a_misspelled_keyword_is_offered_the_one_it_resembles() {
    let source = "struct s size=3x3\n  wals height=2\n";
    assert_eq!(
        offered(source, &Pin::Nothing, false),
        [edit(
            "Change `wals` to `walls`",
            false,
            source.replace("wals", "walls"),
        )],
    );
}

#[test]
fn a_misspelled_key_is_offered_the_one_it_resembles_wherever_the_line_writes_it() {
    for (source, written, key) in [
        ("struct s size=3x3\n  walls hieght=2\n", "hieght", "height"),
        (
            "struct s size=3x3\n  walls hieght = 2\n",
            "hieght",
            "height",
        ),
        ("struct s siz=3x3\n  walls height=2\n", "siz", "size"),
        (
            "struct s size=9x7\n  window[clas=outer] side=front offset=2 y=2 size=2x2\n",
            "clas",
            "class",
        ),
    ] {
        assert_eq!(
            offered(source, &Pin::Nothing, false),
            [edit(
                &format!("Change `{written}=` to `{key}=`"),
                false,
                source.replacen(written, key, 1),
            )],
            "{source}",
        );
    }
}

#[test]
fn each_of_two_findings_on_one_document_is_offered_its_own_fix() {
    let source = "struct s size=3x3\n  wals height=2\n  walls hieght=2\n";
    assert_eq!(
        offered(source, &Pin::Nothing, false),
        [
            edit(
                "Change `wals` to `walls`",
                false,
                source.replacen("wals", "walls", 1),
            ),
            edit(
                "Change `hieght=` to `height=`",
                false,
                source.replace("hieght", "height"),
            ),
        ],
    );
}

#[test]
fn an_edit_after_a_character_outside_the_basic_plane_lands_on_its_utf16_column() {
    let source = "struct s size=3x3\n  door id=\"🚪\" sid=front\n";
    assert_eq!(
        offered(source, &Pin::Nothing, false),
        [edit(
            "Change `sid=` to `side=`",
            false,
            source.replace("sid=", "side="),
        )],
    );
}

#[test]
fn a_misspelling_nothing_resembles_is_offered_nothing() {
    for source in [
        "struct s size=3x3\n  qqzx height=2\n",
        "struct s size=3x3\n  walls qqzx=2\n",
    ] {
        assert_eq!(offered(source, &Pin::Nothing, false), [], "{source}");
    }
}

#[test]
fn a_floor_that_refuses_the_target_is_offered_lowering_to_it() {
    assert_eq!(
        offered(PALE_OAK, &java("1.21"), false),
        [edit(
            "Lower the floor to `version>=1.21`",
            false,
            PALE_OAK.replacen("version>=1.21.4", "version>=1.21", 1),
        )],
    );
}

#[test]
fn a_client_that_runs_set_target_is_offered_the_lowest_target_the_floor_admits() {
    assert_eq!(
        offered(PALE_OAK, &java("1.21"), true),
        [
            edit(
                "Lower the floor to `version>=1.21`",
                false,
                PALE_OAK.replacen("version>=1.21.4", "version>=1.21", 1),
            ),
            (
                "Build against java 1.21.4".to_owned(),
                false,
                Does::Run(SET_TARGET.to_owned(), vec![json!("java"), json!("1.21.4")]),
            ),
        ],
    );
}

#[test]
fn a_part_s_floor_is_lowered_on_its_requires_line_with_its_edition() {
    assert_eq!(
        offered(HUT, &java("1.20.4"), true),
        [
            edit(
                "Lower the floor to `java version>=1.20.4`",
                false,
                HUT.replace("version>=1.21.4", "version>=1.20.4"),
            ),
            (
                "Build against java 1.21.4".to_owned(),
                false,
                Does::Run(SET_TARGET.to_owned(), vec![json!("java"), json!("1.21.4")]),
            ),
        ],
    );
}

#[test]
fn a_floor_no_target_meets_is_offered_no_target() {
    let source = PALE_OAK.replace("1.21.4", "99.0");
    assert_eq!(
        offered(&source, &java("26.3"), true),
        [edit(
            "Lower the floor to `version>=26.3`",
            false,
            source.replace("99.0", "26.3"),
        )],
    );
}

#[test]
fn a_diagnostic_whose_range_no_longer_holds_what_its_payload_names_is_offered_nothing() {
    for (source, pin, written, edited) in [
        (SIGN, java("1.21.4"), "standing_sign", "standing_sigx"),
        (
            "struct s size=3x3\n  wals height=2\n",
            Pin::Nothing,
            "wals",
            "walx",
        ),
        (
            "struct s size=3x3\n  wals height=2\n",
            Pin::Nothing,
            "wals ",
            "walsx",
        ),
        (
            "struct s size=3x3\n  walls hieght=2\n",
            Pin::Nothing,
            "hieght",
            "hieghx",
        ),
        (
            "struct s size=3x3\n  walls hieght=2\n",
            Pin::Nothing,
            "s hieght",
            "sxhieght",
        ),
        (PALE_OAK, java("1.21"), "1.21.4", "1.21.5"),
        (SIGN, java("1.21.4"), "@standing_sign", "@standing_signs"),
        (
            &SIGN.replace("@standing_sign", "@standing_sign[rotation=4]"),
            java("1.21.4"),
            "rotation=4]",
            "rotation=42]",
        ),
        (
            "struct s size=3x3\n  raw_block mat= minecraft:standing_sign at=1,0,1\n",
            java("1.21.4"),
            "= minecraft",
            "=xminecraft",
        ),
        (
            "struct s size=3x3\n  wals height=2\n",
            Pin::Nothing,
            "  wals",
            " xwals",
        ),
        (PALE_OAK, java("1.21"), "1.21.4", "1.21.40"),
        (PALE_OAK, java("1.21"), ">=1.21.4", ">11.21.4"),
    ] {
        let diagnostics = compute_diagnostics(&uri(), source, &pin);
        assert_eq!(fixed(source, &diagnostics, false).len(), 1, "{source}");
        assert_eq!(
            fixed(&source.replace(written, edited), &diagnostics, true),
            [],
            "{source}",
        );
    }
}

#[test]
fn a_finding_another_server_made_or_whose_payload_names_no_authored_id_is_offered_nothing() {
    let [finding] = <[_; 1]>::try_from(compute_diagnostics(&uri(), SIGN, &java("1.21.4")))
        .expect("one finding");
    let foreign = lsp_types::Diagnostic {
        source: Some("another-server".to_owned()),
        ..finding.clone()
    };
    let mut from_a_catalog = finding.clone();
    from_a_catalog.data.as_mut().expect("a payload")["origin"] = json!("catalog");
    let unreadable = lsp_types::Diagnostic {
        data: Some(json!({ "kind": "unknown_id" })),
        ..finding.clone()
    };
    let unpaired = lsp_types::Diagnostic {
        code: Some(lsp_types::NumberOrString::String(
            "E_UNKNOWN_KEYWORD".to_owned(),
        )),
        ..finding
    };
    assert_eq!(
        fixed(SIGN, &[foreign, from_a_catalog, unreadable, unpaired], true),
        [],
    );
}

//! The built-in retired spellings, as each edition's targets answer them (`spec/versioning-editions`
//! "Which registry an unknown ID is unknown to").

use cairn_lang_core::block_array::TargetRegistry;
use cairn_lang_core::check::DiagnosticData;
use cairn_lang_core::{DiagnosticCode, Edition};
use cairn_lang_formats::registry::builtin_pack;

use crate::common::{lower_source, supported_versions};

/// What `edition version` declares for the blocks `minecraft:{id}` named, without the namespace.
fn answered(edition: Edition, version: &str, id: &str) -> Vec<String> {
    builtin_pack(edition)
        .view(Some(version))
        .retired_spellings(&format!("minecraft:{id}"))
        .unwrap_or_else(|| panic!("`{id}` is retired"))
        .into_iter()
        .map(|spelling| spelling.trim_start_matches("minecraft:").to_owned())
        .collect()
}

#[test]
fn grass_and_wood_are_answered_at_every_target_with_the_blocks_they_named() {
    let woods = ["oak", "spruce", "birch", "jungle", "acacia", "dark_oak"];
    let wood: Vec<String> = woods
        .iter()
        .map(|wood| format!("{wood}_wood"))
        .chain(woods.iter().map(|wood| format!("stripped_{wood}_wood")))
        .collect();
    for edition in [Edition::Java, Edition::Bedrock] {
        for version in supported_versions(builtin_pack(edition)) {
            assert_eq!(
                answered(edition, version, "grass"),
                ["grass_block", "short_grass"],
                "{edition} {version}",
            );
            assert_eq!(
                answered(edition, version, "wood"),
                wood,
                "{edition} {version}"
            );
        }
    }
}

#[test]
fn an_answer_keeps_the_spellings_the_target_declares() {
    for (edition, version, id, expected) in [
        (Edition::Java, "26.3", "sign", &["oak_sign"][..]),
        (Edition::Bedrock, "1.26.60", "sign", &["standing_sign"]),
        (Edition::Java, "26.3", "movingBlock", &["moving_piston"]),
        (
            Edition::Bedrock,
            "1.26.60",
            "movingBlock",
            &["moving_block"],
        ),
        (Edition::Java, "26.3", "double_wooden_slab", &[]),
        (
            Edition::Bedrock,
            "1.21.0",
            "stone_slab2",
            &["stone_block_slab2"],
        ),
        (
            Edition::Bedrock,
            "1.26.60",
            "leaves2",
            &["acacia_leaves", "dark_oak_leaves"],
        ),
    ] {
        assert_eq!(
            answered(edition, version, id),
            expected,
            "{edition} {version} `{id}`"
        );
    }
}

/// Each of these is within the cap of another block in at least one target's table.
#[test]
fn a_retired_id_gets_no_guess_whatever_block_is_near_it() {
    for path in [
        "carpet",
        "coral",
        "grass",
        "leaves",
        "log2",
        "stained_glass",
        "stone_slab2",
        "tallgrass",
        "wood",
        "wool",
    ] {
        let id = format!("minecraft:{path}");
        let source = format!("struct s size=3x3\n  raw_block mat={id} at=1,0,1\n");
        for edition in [Edition::Java, Edition::Bedrock] {
            for version in supported_versions(builtin_pack(edition)) {
                let found: Vec<_> = lower_source(&source, edition, Some(version))
                    .diagnostics
                    .into_iter()
                    .map(|d| (d.code, d.data))
                    .collect();
                assert_eq!(
                    found,
                    [(
                        DiagnosticCode::UnknownId,
                        Some(DiagnosticData::UnknownId {
                            id: id.clone(),
                            registry: format!("{edition} {version}"),
                            origin: "authored".to_owned(),
                            token: None,
                            suggestion: None,
                            aliases: answered(edition, version, path)
                                .into_iter()
                                .map(|spelling| format!("minecraft:{spelling}"))
                                .collect(),
                            retired: true,
                            refused: Vec::new(),
                            mapped: Vec::new(),
                            since: None,
                            until: None,
                            declared_by: None,
                        })
                    )],
                    "{edition} {version} `{id}`",
                );
            }
        }
    }
}

//! The Bedrock figures for a Java block the built-in state map writes as a Bedrock block of its
//! own, per `spec/materials-themes` "Mappings across version and edition", and for a raw block
//! naming it, which "Raw blocks" leaves unread by that mapping, as for a raw block whose states
//! mix two Java blocks written under one Bedrock block.

use cairn_lang_core::Edition;
use cairn_lang_core::resolve::UnsupportedReason;
use cairn_lang_formats::bedrock_state::BedrockStateError;
use cairn_lang_formats::portability::{
    InvalidPalette, PortabilityCounts, PortabilityReport, portability_for_bedrock,
};
use cairn_lang_formats::registry::builtin_pack;

use crate::common::lower_source;

/// Bedrock keeps a pot's plant in its block entity, so no block it writes says which plant.
#[test]
fn a_java_block_bedrock_writes_apart_is_portable_and_one_it_cannot_tell_apart_is_not() {
    let ir = lower_source(
        "theme t:\n  slot floor -> @oak_sign\n  slot wall -> @potted_poppy\nstruct s size=3x3\n  \
         floor mat_slot=floor\n  walls mat_slot=wall height=1\n",
        Edition::Bedrock,
        None,
    );
    let pack = builtin_pack(Edition::Bedrock);
    let report = portability_for_bedrock(
        &ir,
        pack.blocks(),
        pack.aliases(),
        pack.absent(),
        pack.states(),
    )
    .expect("the palette carries no blockstate a pack would have refused");
    assert_eq!(
        report.counts(),
        PortabilityCounts {
            portable: 1,
            degraded: 0,
            unsupported: 1,
        },
    );
    let unsupported: Vec<(&str, &UnsupportedReason)> = report
        .unsupported()
        .iter()
        .map(|entry| (entry.id.as_str(), &entry.reason))
        .collect();
    assert_eq!(
        unsupported,
        [(
            "minecraft:potted_poppy",
            &UnsupportedReason::AbsentFromEdition {
                suggestion: None,
                aliases: Vec::new(),
            }
        )],
    );
}

/// A raw block names the id it writes, so only a version declaring `oak_sign` could build it.
#[test]
fn a_raw_block_bedrock_only_writes_as_a_token_is_unsupported() {
    let ir = lower_source(
        "theme t:\n  slot floor -> @oak_sign\nstruct s size=3x3\n  floor mat_slot=floor\n\
         struct r size=3x3\n  raw_block mat=minecraft:oak_sign at=1,0,1\n",
        Edition::Bedrock,
        None,
    );
    let pack = builtin_pack(Edition::Bedrock);
    let report = portability_for_bedrock(
        &ir,
        pack.blocks(),
        pack.aliases(),
        pack.absent(),
        pack.states(),
    )
    .expect("the palette carries no blockstate a pack would have refused");
    assert_eq!(
        report.counts(),
        PortabilityCounts {
            portable: 1,
            degraded: 0,
            unsupported: 1,
        },
    );
    let unsupported: Vec<(&str, &UnsupportedReason)> = report
        .unsupported()
        .iter()
        .map(|entry| (entry.id.as_str(), &entry.reason))
        .collect();
    assert_eq!(
        unsupported,
        [(
            "minecraft:oak_sign",
            &UnsupportedReason::AbsentFromEdition {
                suggestion: Some("minecraft:oak_log".to_owned()),
                aliases: vec!["minecraft:standing_sign".to_owned()],
            }
        )],
    );
}

/// The Bedrock report of a raw block written `oak_hanging_sign[states]`, built for no target.
fn hanging_sign_report(states: &str) -> Result<PortabilityReport, InvalidPalette> {
    let ir = lower_source(
        &format!(
            "struct r size=3x3\n  raw_block mat=minecraft:oak_hanging_sign[{states}] at=1,0,1\n"
        ),
        Edition::Bedrock,
        None,
    );
    let pack = builtin_pack(Edition::Bedrock);
    portability_for_bedrock(
        &ir,
        pack.blocks(),
        pack.aliases(),
        pack.absent(),
        pack.states(),
    )
}

/// Two Java blocks are written as the Bedrock `oak_hanging_sign`, so their states are all its own.
#[test]
fn a_raw_block_mixing_two_blocks_written_under_one_id_is_unsupported_naming_the_other() {
    let report = hanging_sign_report("rotation=0,facing=north")
        .expect("the palette carries no blockstate a pack would have refused");
    let unsupported: Vec<(&str, &UnsupportedReason)> = report
        .unsupported()
        .iter()
        .map(|entry| (entry.id.as_str(), &entry.reason))
        .collect();
    assert_eq!(
        unsupported,
        [(
            "minecraft:oak_hanging_sign",
            &UnsupportedReason::StatesUnmapped {
                states: "facing=north,rotation=0".to_owned(),
                detail: "its state map there reads these states as the Java block \
                         `minecraft:oak_hanging_sign`, which has no `facing`: only \
                         `minecraft:oak_wall_hanging_sign`, written as \
                         `minecraft:oak_hanging_sign` too, has it"
                    .to_owned(),
            }
        )],
    );
}

/// A property no block written as the id has leaks whichever key sorts first.
#[test]
fn a_raw_block_mixing_two_blocks_and_a_property_neither_has_leaks_it_whatever_its_name() {
    for key in ["aaa", "zzz"] {
        let refused = hanging_sign_report(&format!("rotation=0,facing=north,{key}=1"))
            .expect_err("a property no block has leaks");
        assert_eq!(
            refused.leaks(),
            [BedrockStateError::UnknownProperty {
                id: "minecraft:oak_hanging_sign".to_owned(),
                key: key.to_owned(),
                valid: "attached, rotation, waterlogged".to_owned(),
            }],
            "{key}",
        );
    }
}

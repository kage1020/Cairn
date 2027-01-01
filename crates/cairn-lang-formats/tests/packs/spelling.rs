//! The id a target spells a state with when that state makes it another block there, as Bedrock
//! spells an unlit torch, a powered repeater and a powered comparator each as a block of its own.

use cairn_lang_core::block_array::{BlockState, TargetRegistry};
use cairn_lang_core::{DiagnosticCode, Edition};
use cairn_lang_formats::registry::builtin_pack;

use crate::common::{lower_source, supported_versions};

fn state(id: &str, properties: &[(&str, &str)]) -> BlockState {
    let mut state = BlockState::bare(id);
    for (key, value) in properties {
        state
            .properties
            .insert((*key).to_owned(), (*value).to_owned());
    }
    state.properties.sort_keys();
    state
}

/// Each state a Bedrock circuit rests in, with the id Bedrock spells it with when not its own.
fn circuit_states() -> [(BlockState, Option<&'static str>); 6] {
    let torch = |lit| {
        state(
            "minecraft:redstone_torch",
            &[("facing", "north"), ("lit", lit)],
        )
    };
    let repeater = |powered| {
        let properties = [
            ("delay", "1"),
            ("facing", "east"),
            ("locked", "false"),
            ("powered", powered),
        ];
        state("minecraft:unpowered_repeater", &properties)
    };
    let comparator = |powered| {
        let properties = [
            ("facing", "east"),
            ("mode", "compare"),
            ("powered", powered),
        ];
        state("minecraft:unpowered_comparator", &properties)
    };
    [
        (torch("false"), Some("minecraft:unlit_redstone_torch")),
        (torch("true"), None),
        (repeater("true"), Some("minecraft:powered_repeater")),
        (repeater("false"), None),
        (comparator("true"), Some("minecraft:powered_comparator")),
        (comparator("false"), None),
    ]
}

#[test]
fn bedrock_spells_a_lit_or_powered_state_with_the_block_that_holds_it() {
    let pack = builtin_pack(Edition::Bedrock);
    let versions = supported_versions(pack);
    for (state, spelled) in circuit_states() {
        for version in &versions {
            let pinned = pack.view(Some(version)).spelling(&state);
            assert_eq!(pinned.as_deref(), spelled, "{state:?} at {version}");
        }
        assert_eq!(
            pack.view(None).spelling(&state).as_deref(),
            spelled,
            "{state:?} unpinned"
        );
    }
}

/// A wall-mounted unlit redstone torch written as a raw block under `id`.
fn raw_unlit_wall_torch(id: &str) -> String {
    format!(
        "struct wt size=3x3\n  \
         raw_fill mat=minecraft:stone from=0,0,0 to=2,0,2 origin=imported\n  \
         raw_fill mat=minecraft:stone from=0,1,2 to=2,1,2 origin=imported\n  \
         raw_block mat=minecraft:{id}[facing=north,lit=false] at=0,1,1 origin=imported\n"
    )
}

#[test]
fn a_raw_block_whose_states_bedrock_writes_under_another_id_is_refused_naming_that_id() {
    let pack = builtin_pack(Edition::Bedrock);
    let source = raw_unlit_wall_torch("redstone_torch");
    for version in supported_versions(pack) {
        let refused = lower_source(&source, Edition::Bedrock, Some(version));
        let found: Vec<(DiagnosticCode, &str, &str, Vec<&str>)> = refused
            .diagnostics
            .iter()
            .map(|d| {
                let notes = d.notes.iter().map(|n| n.message.as_str()).collect();
                (d.code, &source[d.span.clone()], d.primary.as_str(), notes)
            })
            .collect();
        let primary = format!(
            "`minecraft:redstone_torch[facing=north,lit=false]` has no form at bedrock {version}: \
             its state map there writes `minecraft:redstone_wall_torch` with these states as \
             `minecraft:unlit_redstone_torch`"
        );
        let note = format!(
            "set `mat=` to a block bedrock {version} has a form for, or build for the other edition"
        );
        assert_eq!(
            found,
            [(
                DiagnosticCode::StateUnmapped,
                "raw_block mat=minecraft:redstone_torch[facing=north,lit=false] at=0,1,1 \
                 origin=imported",
                primary.as_str(),
                vec![note.as_str()]
            )],
            "at {version}",
        );
        let spelled = lower_source(
            &raw_unlit_wall_torch("unlit_redstone_torch"),
            Edition::Bedrock,
            Some(version),
        );
        assert_eq!(spelled.diagnostics, [], "at {version}");
    }
}

#[test]
fn java_spells_every_state_with_its_own_id() {
    let pack = builtin_pack(Edition::Java);
    for lit in ["false", "true"] {
        let torch = state(
            "minecraft:redstone_wall_torch",
            &[("facing", "north"), ("lit", lit)],
        );
        for version in [None, Some("1.21.4")] {
            assert_eq!(
                pack.view(version).spelling(&torch),
                None,
                "{torch:?} at {version:?}"
            );
        }
    }
}

#[test]
fn a_state_mixing_two_blocks_written_under_one_bedrock_id_is_refused_naming_the_other_block() {
    let pack = builtin_pack(Edition::Bedrock);
    let line = "raw_block mat=minecraft:oak_hanging_sign[rotation=0,facing=north] at=1,1,1 \
                origin=imported";
    let source = format!(
        "struct s size=3x3\n  \
           raw_fill mat=minecraft:stone from=0,0,0 to=2,0,2 origin=imported\n  \
           {line}\n"
    );
    for version in supported_versions(pack) {
        let refused = lower_source(&source, Edition::Bedrock, Some(version));
        let found: Vec<(DiagnosticCode, &str, &str, Vec<&str>)> = refused
            .diagnostics
            .iter()
            .map(|d| {
                let notes = d.notes.iter().map(|n| n.message.as_str()).collect();
                (d.code, &source[d.span.clone()], d.primary.as_str(), notes)
            })
            .collect();
        let primary = format!(
            "`minecraft:oak_hanging_sign[facing=north,rotation=0]` has no form at bedrock \
             {version}: its state map there reads these states as the Java block \
             `minecraft:oak_hanging_sign`, which has no `facing`: only \
             `minecraft:oak_wall_hanging_sign`, written as `minecraft:oak_hanging_sign` too, has it"
        );
        let note = format!(
            "set `mat=` to a block bedrock {version} has a form for, or build for the other edition"
        );
        assert_eq!(
            found,
            [(
                DiagnosticCode::StateUnmapped,
                line,
                primary.as_str(),
                vec![note.as_str()]
            )],
            "at {version}",
        );
    }
}

#[test]
fn a_token_mixing_two_blocks_written_under_one_bedrock_id_is_outside_its_own_blocks_states() {
    let pack = builtin_pack(Edition::Bedrock);
    let source = "theme t:\n  slot sign -> @oak_hanging_sign[rotation=0,facing=north]\n\
                  struct s size=3x3\n  floor mat_slot=sign\n";
    for version in supported_versions(pack) {
        let refused = lower_source(source, Edition::Bedrock, Some(version));
        let codes: Vec<DiagnosticCode> = refused.diagnostics.iter().map(|d| d.code).collect();
        assert_eq!(codes, [DiagnosticCode::StateDomain], "at {version}");
    }
}

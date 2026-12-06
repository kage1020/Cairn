//! An eave `stair` lies on the row its `y=` names and carries the `shape=` it names, any of a
//! stair's five (`spec/compilation` "Gable roof voxel rules").

use cairn_lang_core::BlockState;

use crate::common::{blocks_where, lowered, only_structure};

/// A one-row struct under a flat roof whose overhang leaves a ring for the band, then `body`.
fn under_a_flat_roof(body: &str) -> String {
    format!(
        "theme t:\n  slot wall -> @cobblestone\n  slot eave -> @oak_stairs\n\n\
         struct s size=3x1\n  \
         walls mat_slot=wall height=1\n  \
         roof kind=flat mat_slot=wall overhang=1\n{body}"
    )
}

#[test]
fn an_eave_stair_carries_each_shape_a_stair_has() {
    for shape in [
        "straight",
        "inner_left",
        "inner_right",
        "outer_left",
        "outer_right",
    ] {
        let out = lowered(&under_a_flat_roof(&format!(
            "  stair kind=stairs mat_slot=eave side=front half=top facing=out shape={shape}\n"
        )));
        assert_eq!(out.diagnostics, [], "shape={shape}");
        let stairs: Vec<String> = only_structure(&out)
            .palette
            .entries
            .iter()
            .filter(|state| state.id == "minecraft:oak_stairs")
            .map(BlockState::properties_text)
            .collect();
        assert_eq!(
            stairs,
            [format!("facing=south,half=top,shape={shape}")],
            "shape={shape}",
        );
    }
}

#[test]
fn an_eave_stair_with_no_y_lies_on_the_base_plane_of_its_body_or_its_level() {
    for (body, row) in [
        ("  stair kind=stairs mat_slot=eave side=front\n", 0),
        (
            "  level y=1\n    stair kind=stairs mat_slot=eave side=front\n",
            1,
        ),
    ] {
        let out = lowered(&under_a_flat_roof(body));
        assert_eq!(out.diagnostics, [], "{body:?}");
        let band: Vec<_> = (1..=3)
            .map(|x| {
                (
                    (x, row, 2),
                    "minecraft:oak_stairs[facing=south,half=top,shape=straight]".to_owned(),
                )
            })
            .collect();
        assert_eq!(
            blocks_where(only_structure(&out), |id| id == "minecraft:oak_stairs"),
            band,
            "{body:?}",
        );
    }
}

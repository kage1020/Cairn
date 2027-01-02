use cairn_lang_core::CAIRN_VERSION;

use super::*;

/// The lock of two sites whose placements and walkways are listed by turns.
fn lock() -> Lockfile {
    let zero = "0".repeat(64);
    Lockfile::from_yaml(&format!(
        "lock_schema_version: 1
source_hash: sha256:{zero}
cairn_version: {CAIRN_VERSION}
target: {{ edition: java, mc_version: 1.21.4, data_version: 4189 }}
inputs: {{ registry_pack_hash: 'sha256:{zero}', constraint_catalog_hash: 'sha256:{zero}' }}
resolved_ir_hash: sha256:{zero}
verified: true
member_version_sensitivity: []
placements:
- {{ site: east, id: a, def: hut, theme: t, origin: [0, 0, 0], dims: [5, 4, 5] }}
- {{ site: west, id: c, def: hut, theme: t, origin: [0, 0, 0], dims: [5, 4, 5] }}
- {{ site: east, id: b, def: hut, theme: t, origin: [9, 0, -3], dims: [7, 4, 5] }}
walkways:
- site: east
  from: {{ place: a, port: door }}
  to: {{ place: b, port: gate }}
  path_material: minecraft:gravel
  origin: [2, 0, 5]
  dims: [8, 1, 1]
"
    ))
    .expect("a lockfile")
}

#[test]
fn each_site_lists_its_placements_then_its_walkways() {
    let part = |name: &str, offset, size| SitePart {
        name: name.to_owned(),
        offset,
        size,
    };
    assert_eq!(
        site_layouts(&lock()),
        [
            SiteLayout {
                site: SiteName::new("east").expect("valid"),
                parts: vec![
                    part("a", [0, 0, 0], [5, 4, 5]),
                    part("b", [9, 0, -3], [7, 4, 5]),
                    part("east_walkway_a_door__b_gate", [2, 0, 5], [8, 1, 1]),
                ],
            },
            SiteLayout {
                site: SiteName::new("west").expect("valid"),
                parts: vec![part("c", [0, 0, 0], [5, 4, 5])],
            },
        ]
    );
}

#[test]
fn a_zero_offset_is_a_bare_tilde() {
    assert_eq!(relative_coordinates([15, 0, -14]), "~15 ~ ~-14");
}

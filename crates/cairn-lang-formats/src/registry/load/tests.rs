use super::super::renames::Renamed;
use super::*;

fn write_pack(tmp: &Path, manifest_json: &str, data_versions_json: &str) {
    std::fs::create_dir_all(tmp).expect("mkdir");
    std::fs::write(tmp.join("pack.json"), manifest_json).expect("write manifest");
    std::fs::write(tmp.join("data_versions.json"), data_versions_json)
        .expect("write data_versions");
}

fn write_pack_with_materials(
    tmp: &Path,
    manifest_json: &str,
    data_versions_json: &str,
    materials_json: &str,
) {
    write_pack(tmp, manifest_json, data_versions_json);
    std::fs::write(tmp.join("materials.json"), materials_json).expect("write materials");
}

fn good_manifest() -> &'static str {
    r#"{
        "schema_version": 1,
        "edition": "java",
        "name": "test",
        "description": "test",
        "files": { "data_versions": "data_versions.json" }
    }"#
}

fn good_data_versions() -> &'static str {
    r#"{
        "schema_version": 1,
        "latest": "1.21.4",
        "versions": [
            { "mc_version": "1.20.4", "data_version": 3700 },
            { "mc_version": "1.21.4", "data_version": 4189 }
        ]
    }"#
}

/// Writes a pack with every component but `aliases`.
fn write_full_pack(
    tmp: &Path,
    manifest_json: &str,
    data_versions_json: &str,
    materials_json: &str,
    blocks_json: &str,
) {
    write_pack_with_materials(tmp, manifest_json, data_versions_json, materials_json);
    std::fs::write(tmp.join("blocks.json"), blocks_json).expect("write blocks");
}

fn manifest_with_blocks() -> &'static str {
    r#"{
        "schema_version": 1,
        "edition": "java",
        "name": "test",
        "description": "test",
        "files": {
            "data_versions": "data_versions.json",
            "materials": "materials.json",
            "blocks": "blocks.json"
        }
    }"#
}

/// One id list per version `good_data_versions` declares.
fn good_blocks() -> &'static str {
    r#"{
        "schema_version": 1,
        "namespace": "minecraft",
        "base": { "mc_version": "1.20.4", "blocks": ["oak_planks", "stone"] },
        "diffs": [
            { "mc_version": "1.21.4", "inherits": "1.20.4", "added": ["pale_oak_planks"] }
        ]
    }"#
}

/// Writes a pack with every component, `aliases` included.
fn write_pack_with_aliases(
    tmp: &Path,
    data_versions_json: &str,
    blocks_json: &str,
    aliases_json: &str,
) {
    write_full_pack(
        tmp,
        manifest_with_aliases(),
        data_versions_json,
        &one_material(r#"{ "token": "a.b", "block": "oak_planks" }"#),
        blocks_json,
    );
    std::fs::write(tmp.join("aliases.json"), aliases_json).expect("write aliases");
}

fn manifest_with_aliases() -> &'static str {
    r#"{
        "schema_version": 1,
        "edition": "java",
        "name": "test",
        "description": "test",
        "files": {
            "data_versions": "data_versions.json",
            "materials": "materials.json",
            "blocks": "blocks.json",
            "aliases": "aliases.json"
        }
    }"#
}

/// One group: the id `1.21.4` adds, beside a spelling no version of this pack declares.
fn good_aliases() -> &'static str {
    r#"{
        "schema_version": 1,
        "namespace": "minecraft",
        "groups": [{ "spellings": ["pale_oak_planks", "paleoak_planks"] }]
    }"#
}

fn one_material(body: &str) -> String {
    format!(r#"{{ "schema_version": 1, "namespace": "minecraft", "entries": [{body}] }}"#)
}

fn pack_dir() -> tempfile::TempDir {
    tempfile::tempdir().expect("create a temp dir")
}

#[test]
fn a_pack_without_a_blocks_component_loads_and_refutes_no_id() {
    let pack = load_from_dir_or_die("no-blocks", |dir| {
        write_pack_with_materials(
            dir,
            good_manifest(),
            good_data_versions(),
            &one_material(r#"{ "token": "a.b", "block": "oak_planks" }"#),
        );
    });
    assert!(pack.blocks().is_empty());
    let view = pack.view(Some("1.20.4"));
    assert!(view.block_ids().is_none());
    assert_eq!(
        view.written_id(&BlockState::bare("minecraft:stone")),
        Some("minecraft:stone".to_owned())
    );
}

#[test]
fn a_blocks_component_folds_one_table_per_version() {
    let pack = load_from_dir_or_die("folded", |dir| {
        write_full_pack(
            dir,
            manifest_with_blocks(),
            good_data_versions(),
            &one_material(r#"{ "token": "a.b", "block": "oak_planks" }"#),
            good_blocks(),
        );
    });
    assert_eq!(
        pack.blocks().versions().collect::<Vec<_>>(),
        ["1.20.4", "1.21.4"]
    );
    let old = pack.view(Some("1.20.4"));
    let new = pack.view(Some("1.21.4"));
    let old_ids = old.block_ids().expect("1.20.4 table");
    let new_ids = new.block_ids().expect("1.21.4 table");
    assert!(!old_ids.contains("minecraft:pale_oak_planks"));
    assert!(new_ids.contains("minecraft:pale_oak_planks"));
    assert_eq!(new_ids.label(), "java 1.21.4");
}

#[test]
fn a_view_with_no_version_pinned_carries_no_id_table() {
    let pack = load_from_dir_or_die("unpinned", |dir| {
        write_full_pack(
            dir,
            manifest_with_blocks(),
            good_data_versions(),
            &one_material(r#"{ "token": "a.b", "block": "oak_planks" }"#),
            good_blocks(),
        );
    });
    let view = pack.view(None);
    assert!(view.block_ids().is_none());
    assert!(TargetRegistry::lookup(&view, "a.b").is_some());
}

#[test]
fn a_supported_version_with_no_id_table_is_refused() {
    let err = load_from_dir_err("missing-version", |dir| {
        write_full_pack(
            dir,
            manifest_with_blocks(),
            good_data_versions(),
            &one_material(r#"{ "token": "a.b", "block": "oak_planks" }"#),
            r#"{
                "schema_version": 1,
                "namespace": "minecraft",
                "base": { "mc_version": "1.20.4", "blocks": ["oak_planks"] }
            }"#,
        );
    });
    let RegistryError::BlocksVersionMismatch { missing, extra } = err else {
        panic!("expected BlocksVersionMismatch, got {err:?}");
    };
    assert_eq!(missing, "1.21.4");
    assert_eq!(extra, "");
}

#[test]
fn an_id_table_for_an_unsupported_version_is_refused() {
    let err = load_from_dir_err("extra-version", |dir| {
        write_full_pack(
            dir,
            manifest_with_blocks(),
            good_data_versions(),
            &one_material(r#"{ "token": "a.b", "block": "oak_planks" }"#),
            r#"{
                "schema_version": 1,
                "namespace": "minecraft",
                "base": { "mc_version": "1.20.4", "blocks": ["oak_planks"] },
                "diffs": [
                    { "mc_version": "1.21.4", "inherits": "1.20.4", "added": ["stone"] },
                    { "mc_version": "1.99", "inherits": "1.21.4", "added": ["dirt"] }
                ]
            }"#,
        );
    });
    let RegistryError::BlocksVersionMismatch { missing, extra } = err else {
        panic!("expected BlocksVersionMismatch, got {err:?}");
    };
    assert_eq!(missing, "");
    assert_eq!(extra, "1.99");
}

#[test]
fn a_malformed_blocks_table_is_refused_with_its_own_error() {
    let err = load_from_dir_err("bad-fold", |dir| {
        write_full_pack(
            dir,
            manifest_with_blocks(),
            good_data_versions(),
            &one_material(r#"{ "token": "a.b", "block": "oak_planks" }"#),
            r#"{
                "schema_version": 1,
                "namespace": "minecraft",
                "base": { "mc_version": "1.20.4", "blocks": ["oak_planks"] },
                "diffs": [
                    { "mc_version": "1.21.4", "inherits": "1.20.4", "removed": ["granite"] }
                ]
            }"#,
        );
    });
    assert!(
        matches!(
            err,
            RegistryError::Blocks {
                source: super::super::blocks::BlocksError::RemovedNotInParent { .. }
            }
        ),
        "expected the fold error to surface intact, got {err:?}",
    );
}

#[test]
fn a_material_override_for_an_unsupported_version_is_refused() {
    let err = load_from_dir_err("bad-override", |dir| {
        write_full_pack(
            dir,
            manifest_with_blocks(),
            good_data_versions(),
            &one_material(
                r#"{ "token": "a.b", "block": "oak_planks",
                     "overrides": [{ "mc_version": "1.21.5", "block": "stone" }] }"#,
            ),
            good_blocks(),
        );
    });
    let RegistryError::MaterialOverrideUnknownVersion { token, mc_version } = err else {
        panic!("expected MaterialOverrideUnknownVersion, got {err:?}");
    };
    assert_eq!(token, "a.b");
    assert_eq!(mc_version, "1.21.5");
}

#[test]
fn a_material_override_changes_the_id_for_that_version_only() {
    let pack = load_from_dir_or_die("override", |dir| {
        write_full_pack(
            dir,
            manifest_with_blocks(),
            good_data_versions(),
            &one_material(
                r#"{ "token": "a.b", "block": "oak_planks",
                     "overrides": [{ "mc_version": "1.20.4", "block": "stone" }] }"#,
            ),
            good_blocks(),
        );
    });
    assert_eq!(
        TargetRegistry::lookup(&pack.view(Some("1.20.4")), "a.b").map(|s| s.id),
        Some("minecraft:stone".to_owned()),
    );
    assert_eq!(
        TargetRegistry::lookup(&pack.view(Some("1.21.4")), "a.b").map(|s| s.id),
        Some("minecraft:oak_planks".to_owned()),
    );
}

#[test]
fn a_pack_without_an_aliases_component_loads_and_names_no_rename() {
    let pack = load_from_dir_or_die("no-aliases", |dir| {
        write_full_pack(
            dir,
            manifest_with_blocks(),
            good_data_versions(),
            &one_material(r#"{ "token": "a.b", "block": "oak_planks" }"#),
            good_blocks(),
        );
    });
    assert!(pack.aliases().is_empty());
    assert_eq!(
        pack.view(Some("1.21.4"))
            .aliases_for("minecraft:paleoak_planks"),
        [] as [String; 0]
    );
}

#[test]
fn an_alias_answers_with_the_spellings_the_pinned_version_declares() {
    let pack = load_from_dir_or_die("aliases", |dir| {
        write_pack_with_aliases(dir, good_data_versions(), good_blocks(), good_aliases());
    });
    assert_eq!(pack.aliases().len(), 1);
    // `pale_oak_planks` arrives in `1.21.4`.
    assert_eq!(
        pack.view(Some("1.21.4"))
            .aliases_for("minecraft:paleoak_planks"),
        ["minecraft:pale_oak_planks".to_owned()],
    );
    assert!(
        pack.view(Some("1.20.4"))
            .aliases_for("minecraft:paleoak_planks")
            .is_empty(),
        "1.20.4 has neither spelling, so the group has nothing to offer it",
    );
}

#[test]
fn a_view_with_no_version_pinned_names_no_rename() {
    let pack = load_from_dir_or_die("aliases-unpinned", |dir| {
        write_pack_with_aliases(dir, good_data_versions(), good_blocks(), good_aliases());
    });
    assert_eq!(
        pack.view(None).aliases_for("minecraft:paleoak_planks"),
        [] as [String; 0]
    );
}

#[test]
fn an_alias_group_no_version_declares_is_refused() {
    let err = load_from_dir_err("aliases-dead", |dir| {
        write_pack_with_aliases(
            dir,
            good_data_versions(),
            good_blocks(),
            r#"{
                "schema_version": 1,
                "namespace": "minecraft",
                "groups": [{ "spellings": ["standing_sign", "oak_sign"] }]
            }"#,
        );
    });
    let RegistryError::AliasGroupUnanswerable { spellings } = err else {
        panic!("expected AliasGroupUnanswerable, got {err:?}");
    };
    assert_eq!(spellings, "minecraft:standing_sign, minecraft:oak_sign");
}

#[test]
fn a_malformed_alias_catalog_is_refused_with_its_own_error() {
    let err = load_from_dir_err("aliases-bad", |dir| {
        write_pack_with_aliases(
            dir,
            good_data_versions(),
            good_blocks(),
            r#"{
                "schema_version": 1,
                "namespace": "minecraft",
                "groups": [{ "spellings": ["pale_oak_planks"] }]
            }"#,
        );
    });
    assert!(
        matches!(
            err,
            RegistryError::Aliases {
                source: super::super::aliases::AliasError::GroupTooSmall { .. }
            }
        ),
        "expected the catalog error to surface intact, got {err:?}",
    );
}

#[test]
fn the_aliases_bytes_reach_the_pack_hash() {
    let one = load_from_dir_or_die("alias-hash-one", |dir| {
        write_pack_with_aliases(dir, good_data_versions(), good_blocks(), good_aliases());
    });
    let other = load_from_dir_or_die("alias-hash-other", |dir| {
        write_pack_with_aliases(
            dir,
            good_data_versions(),
            good_blocks(),
            r#"{
                "schema_version": 1,
                "namespace": "minecraft",
                "groups": [{ "spellings": ["pale_oak_planks", "paleoak_plank"] }]
            }"#,
        );
    });
    assert_ne!(one.bytes_hash(), other.bytes_hash());
}

#[test]
fn the_blocks_bytes_reach_the_pack_hash() {
    let materials = one_material(r#"{ "token": "a.b", "block": "oak_planks" }"#);
    let one = load_from_dir_or_die("hash-one", |dir| {
        write_full_pack(
            dir,
            manifest_with_blocks(),
            good_data_versions(),
            &materials,
            good_blocks(),
        );
    });
    let other = load_from_dir_or_die("hash-other", |dir| {
        write_full_pack(
            dir,
            manifest_with_blocks(),
            good_data_versions(),
            &materials,
            r#"{
                "schema_version": 1,
                "namespace": "minecraft",
                "base": { "mc_version": "1.20.4", "blocks": ["oak_planks", "dirt"] },
                "diffs": [
                    { "mc_version": "1.21.4", "inherits": "1.20.4", "added": ["stone"] }
                ]
            }"#,
        );
    });
    assert_ne!(one.bytes_hash(), other.bytes_hash());
}

fn load_from_dir_or_die(label: &str, write: impl FnOnce(&Path)) -> RegistryPack {
    let dir = pack_dir();
    write(dir.path());
    load_from_dir(dir.path()).unwrap_or_else(|err| panic!("load {label}: {err}"))
}

fn load_from_dir_err(label: &str, write: impl FnOnce(&Path)) -> RegistryError {
    let dir = pack_dir();
    write(dir.path());
    match load_from_dir(dir.path()) {
        Ok(_) => panic!("load {label} was expected to be refused"),
        Err(err) => err,
    }
}

/// The files of a pack that loads, with a row of each kind its catalogs hold.
const EVERY_CATALOG: [(&str, &str); 5] = [
    (
        "pack.json",
        r#"{
            "schema_version": 1,
            "edition": "java",
            "name": "test",
            "description": "test",
            "extracted": { "blocks": "a server jar" },
            "files": {
                "data_versions": "data_versions.json",
                "materials": "materials.json",
                "aliases": "aliases.json",
                "absent": "absent.json"
            }
        }"#,
    ),
    (
        "data_versions.json",
        r#"{
            "schema_version": 1,
            "latest": "1.21.4",
            "versions": [{ "mc_version": "1.21.4", "data_version": 4189, "targetable": true }]
        }"#,
    ),
    (
        "materials.json",
        r#"{
            "schema_version": 1,
            "namespace": "minecraft",
            "entries": [{
                "token": "a.b",
                "block": "oak_planks",
                "overrides": [{ "mc_version": "1.21.4", "block": "stone" }]
            }]
        }"#,
    ),
    (
        "aliases.json",
        r#"{
            "schema_version": 1,
            "namespace": "minecraft",
            "groups": [{ "spellings": ["chain", "iron_chain"] }]
        }"#,
    ),
    (
        "absent.json",
        r#"{
            "schema_version": 2,
            "namespace": "minecraft",
            "entries": [{ "ids": ["frame"], "reason": "Java hangs an entity" }],
            "entities": [{ "ids": ["npc"], "reason": "Java has none" }]
        }"#,
    ),
];

/// What loading [`EVERY_CATALOG`] answers with `from` written as `to` in `file`.
fn every_catalog_with(file: &str, from: &str, to: &str) -> Result<RegistryPack, RegistryError> {
    let dir = pack_dir();
    for (name, body) in EVERY_CATALOG {
        let body = if name == file {
            assert!(body.contains(from), "{name} holds {from}");
            body.replacen(from, to, 1)
        } else {
            body.to_owned()
        };
        std::fs::write(dir.path().join(name), body).expect("write a pack file");
    }
    load_from_dir(dir.path())
}

#[test]
fn a_key_no_schema_declares_is_refused_in_every_file_of_a_pack() {
    every_catalog_with("pack.json", "", "").expect("the pack loads as written");
    for (file, component, key, typo) in [
        ("pack.json", None, "extracted", "extractd"),
        ("pack.json", None, "aliases", "alias"),
        (
            "data_versions.json",
            Some("data_versions"),
            "latest",
            "newest",
        ),
        (
            "data_versions.json",
            Some("data_versions"),
            "targetable",
            "targetabel",
        ),
        (
            "materials.json",
            Some("materials"),
            "namespace",
            "namespcae",
        ),
        ("materials.json", Some("materials"), "overrides", "overides"),
        ("materials.json", Some("materials"), "mc_version", "version"),
        ("aliases.json", Some("aliases"), "groups", "group"),
        ("aliases.json", Some("aliases"), "spellings", "spelling"),
        ("absent.json", Some("absent"), "entities", "entites"),
        ("absent.json", Some("absent"), "reason", "why"),
    ] {
        let from = format!("\"{key}\":");
        let to = format!("\"{typo}\":");
        let err = every_catalog_with(file, &from, &to).expect_err("the key is refused");
        let source = match (err, component) {
            (RegistryError::Manifest { source }, None) => source,
            (RegistryError::File { file, source }, Some(component)) if file == component => source,
            (other, _) => panic!("{file} {typo}: {other}"),
        };
        let refusal = source.to_string();
        assert!(
            refusal.starts_with(&format!("unknown field `{typo}`, expected ")),
            "{file}: {refusal}",
        );
    }
}

#[test]
fn a_file_of_a_newer_schema_is_refused_for_its_schema_ahead_of_a_key_it_adds() {
    for (file, component, read, newer, supported) in [
        ("pack.json", "manifest", 1, 2, SUPPORTED_MANIFEST_SCHEMA),
        (
            "data_versions.json",
            "data_versions",
            1,
            4,
            SUPPORTED_DATA_VERSIONS_SCHEMA,
        ),
        (
            "materials.json",
            "materials",
            1,
            2,
            SUPPORTED_MATERIALS_SCHEMA,
        ),
        ("aliases.json", "aliases", 1, 2, SUPPORTED_ALIASES_SCHEMA),
        ("absent.json", "absent", 2, 3, SUPPORTED_ABSENT_SCHEMA),
    ] {
        let err = every_catalog_with(
            file,
            &format!("\"schema_version\": {read}"),
            &format!("\"schema_version\": {newer}, \"added\": []"),
        )
        .expect_err("the schema is refused");
        assert_eq!(
            err.to_string(),
            format!(
                "unsupported registry pack {component} schema_version {newer}; this Cairn \
                 supports up to {supported}"
            ),
        );
    }
}

#[test]
fn a_component_file_outside_the_pack_is_refused_by_the_key_that_names_it() {
    let elsewhere = pack_dir();
    let outside = elsewhere.path().join("aliases.json");
    std::fs::write(
        &outside,
        r#"{ "schema_version": 1, "namespace": "a", "groups": [] }"#,
    )
    .expect("write a file outside the pack");
    let absolute = outside
        .to_str()
        .expect("a UTF-8 temp dir")
        .replace('\\', "/");
    for path in [
        absolute.as_str(),
        "../aliases.json",
        "sub/../../aliases.json",
    ] {
        let err = every_catalog_with("pack.json", "\"aliases.json\"", &format!("{path:?}"))
            .expect_err("the path is refused");
        assert_eq!(
            err.to_string(),
            format!(
                "registry pack manifest: `files.aliases` = `{path}` is outside the pack \
                 directory; name a file inside it, such as `aliases.json`"
            ),
        );
    }
    every_catalog_with("pack.json", "\"aliases.json\"", "\"./aliases.json\"")
        .expect("a path inside the pack loads");
}

#[cfg(unix)]
#[test]
fn a_component_file_linked_from_outside_the_pack_is_refused() {
    use std::os::unix::fs::symlink;

    let (pack, elsewhere) = (pack_dir(), pack_dir());
    let outside = elsewhere.path().join("aliases.json");
    std::fs::write(&outside, good_aliases()).expect("write a file outside the pack");
    symlink(&outside, pack.path().join("linked.json")).expect("link the file");
    symlink(elsewhere.path(), pack.path().join("sub")).expect("link its folder");
    std::fs::write(pack.path().join("own.json"), good_aliases())
        .expect("write a file inside the pack");
    symlink("own.json", pack.path().join("own-link.json")).expect("link inside the pack");
    write_pack_with_aliases(
        pack.path(),
        good_data_versions(),
        good_blocks(),
        good_aliases(),
    );
    let load = |path: &str| {
        let manifest = manifest_with_aliases().replace("\"aliases.json\"", &format!("{path:?}"));
        std::fs::write(pack.path().join("pack.json"), manifest).expect("write the manifest");
        load_from_dir(pack.path())
    };

    for path in ["linked.json", "sub/aliases.json"] {
        assert_eq!(
            load(path).expect_err("the link is refused").to_string(),
            format!(
                "registry pack manifest: `files.aliases` = `{path}` is a link out of the pack \
                 directory; put the file itself inside it"
            ),
        );
    }
    load("own-link.json").expect("a link inside the pack loads");
}

#[test]
fn the_builtin_java_pack_loads() {
    let pack = load_builtin_pack(Edition::Java).expect("builtin pack");
    assert_eq!(pack.manifest().edition, Edition::Java);
    assert_eq!(pack.manifest().name, "cairn-builtin-java");
    assert_eq!(pack.source(), &PackSource::Builtin);
    assert!(
        !pack.data_versions().versions.is_empty(),
        "the pack names no DataVersion"
    );
}

#[test]
fn builtin_pack_includes_materials_catalog() {
    let pack = load_builtin_pack(Edition::Java).expect("builtin pack");
    assert!(
        !pack.materials().is_empty(),
        "built-in pack ships a non-empty materials catalog",
    );
    assert_eq!(
        pack.materials().lookup_id("floor.wood.broadleaf"),
        Some("minecraft:oak_planks"),
    );
    assert_eq!(
        pack.materials().lookup_id("wall.stone.cobble"),
        Some("minecraft:cobblestone"),
    );
    assert_eq!(
        pack.materials().lookup_id("wood.dark"),
        Some("minecraft:dark_oak_planks"),
    );
    assert_eq!(
        pack.materials().lookup_id("roof.dark_wood"),
        Some("minecraft:dark_oak_stairs"),
    );
}

#[test]
fn pack_without_materials_component_loads_with_empty_index() {
    let dir = pack_dir();
    let tmp = dir.path();
    // `good_manifest()` omits the `materials` key.
    write_pack(tmp, good_manifest(), good_data_versions());
    let pack = load_from_dir(tmp).expect("load");
    assert!(pack.materials().is_empty());
}

#[test]
fn pack_with_materials_component_lifts_tokens() {
    let dir = pack_dir();
    let tmp = dir.path();
    let manifest = r#"{
        "schema_version": 1,
        "edition": "java",
        "name": "test",
        "description": "test",
        "files": {
            "data_versions": "data_versions.json",
            "materials": "materials.json"
        }
    }"#;
    let materials = r#"{
        "schema_version": 1,
        "namespace": "minecraft",
        "entries": [
            { "token": "wall.stone.cobble", "block": "cobblestone" }
        ]
    }"#;
    write_pack_with_materials(tmp, manifest, good_data_versions(), materials);
    let pack = load_from_dir(tmp).expect("load");
    assert_eq!(
        pack.materials().lookup_id("wall.stone.cobble"),
        Some("minecraft:cobblestone"),
    );
}

#[test]
fn pack_with_duplicate_materials_token_is_error() {
    let dir = pack_dir();
    let tmp = dir.path();
    let manifest = r#"{
        "schema_version": 1,
        "edition": "java",
        "name": "test",
        "description": "test",
        "files": {
            "data_versions": "data_versions.json",
            "materials": "materials.json"
        }
    }"#;
    let materials = r#"{
        "schema_version": 1,
        "namespace": "minecraft",
        "entries": [
            { "token": "x.y", "block": "stone" },
            { "token": "x.y", "block": "dirt" }
        ]
    }"#;
    write_pack_with_materials(tmp, manifest, good_data_versions(), materials);
    let err = load_from_dir(tmp).expect_err("duplicate token");
    assert!(matches!(
        err,
        RegistryError::Materials {
            source: MaterialsError::DuplicateMaterialEntry { ref token },
        } if token == "x.y"
    ));
}

#[test]
fn targetable_rows_are_the_buildable_ones_in_data_version_order() {
    let java: Vec<&str> = builtin_pack(Edition::Java)
        .targetable()
        .into_iter()
        .map(|e| e.mc_version.as_str())
        .collect();
    assert_eq!(java, ["1.20.4", "1.21", "1.21.4", "26.3", "26.4.1"]);
    let bedrock: Vec<&str> = builtin_pack(Edition::Bedrock)
        .targetable()
        .into_iter()
        .map(|e| e.mc_version.as_str())
        .collect();
    assert_eq!(
        bedrock,
        ["1.21.0", "1.21.40", "1.21.60", "1.26.60", "1.26.70"]
    );
}

#[test]
fn version_order_carries_every_row_including_the_untargetable_ones() {
    for pack in [builtin_pack(Edition::Java), builtin_pack(Edition::Bedrock)] {
        let order = pack.version_order();
        assert_eq!(order.rows().count(), pack.data_versions().versions.len());
        assert!(pack.data_versions().versions.iter().any(|e| !e.targetable));
        for entry in &pack.data_versions().versions {
            assert_eq!(
                order.key_of(&entry.mc_version),
                Some(i64::from(entry.data_version)),
                "{}",
                entry.mc_version,
            );
        }
    }
}

#[test]
fn builtin_pack_resolves_known_targets() {
    let pack = load_builtin_pack(Edition::Java).expect("builtin pack");
    let t = pack.resolve_java_target("1.20.4").expect("1.20.4");
    assert_eq!(t.mc_version, "1.20.4");
    assert_eq!(t.data_version, 3700);
    let t = pack.resolve_java_target("1.21").expect("1.21");
    assert_eq!(t.data_version, 3953);
    let t = pack.resolve_java_target("1.21.4").expect("1.21.4");
    assert_eq!(t.data_version, 4189);
}

#[test]
fn builtin_pack_resolves_latest_alias() {
    let pack = load_builtin_pack(Edition::Java).expect("builtin pack");
    let latest = pack.resolve_java_target("latest").expect("latest");
    assert_eq!(latest.mc_version, pack.data_versions().latest);
}

#[test]
fn builtin_pack_rejects_unknown_target() {
    let pack = load_builtin_pack(Edition::Java).expect("builtin pack");
    let err = pack
        .resolve_java_target("0.0.0")
        .expect_err("unknown target");
    assert_eq!(err.requested, "0.0.0");
    assert!(err.supported.contains("1.20.4"));
    assert!(err.supported.contains("latest"));
    assert!(err.suggestion.is_none());
}

#[test]
fn builtin_pack_suggests_near_target() {
    let pack = load_builtin_pack(Edition::Java).expect("builtin pack");
    let err = pack
        .resolve_java_target("1.21.5")
        .expect_err("unknown target");
    assert_eq!(err.suggestion.as_deref(), Some("1.21.4"));
}

/// Java spells the release `1.21` and Bedrock `1.21.0`.
#[test]
fn either_spelling_of_a_version_names_its_row() {
    let java = load_builtin_pack(Edition::Java).expect("java pack");
    let named = java
        .resolve_java_target("1.21")
        .expect("the row's own label");
    let padded = java
        .resolve_java_target("1.21.0")
        .expect("the padded spelling");
    assert_eq!(padded, named);
    assert_eq!(padded.mc_version, "1.21");

    let bedrock = load_builtin_pack(Edition::Bedrock).expect("bedrock pack");
    let named = bedrock
        .resolve_bedrock_target("1.21.0")
        .expect("the row's own label");
    let trimmed = bedrock
        .resolve_bedrock_target("1.21")
        .expect("the trimmed spelling");
    assert_eq!(trimmed, named);
    assert_eq!(trimmed.mc_version, "1.21.0");
}

#[test]
fn a_leading_zero_in_a_target_is_padding() {
    let java = load_builtin_pack(Edition::Java).expect("java pack");
    let padded = java.resolve_java_target("1.021").expect("1.021 is 1.21");
    assert_eq!(padded, java.resolve_java_target("1.21").expect("1.21"));
    assert_eq!(padded.mc_version, "1.21");
}

#[test]
fn a_nonzero_trailing_component_names_a_different_version() {
    let bedrock = load_builtin_pack(Edition::Bedrock).expect("bedrock pack");
    bedrock
        .resolve_bedrock_target("1.21.4")
        .expect_err("1.21.4 is not 1.21.40");
    let java = load_builtin_pack(Edition::Java).expect("java pack");
    java.resolve_java_target("1.21.40")
        .expect_err("1.21.40 is not 1.21.4");
    java.resolve_java_target("1.2")
        .expect_err("1.2 is neither 1.20.4 nor 1.21");
}

#[test]
fn an_ordering_only_row_is_not_a_target_in_any_spelling() {
    let java = load_builtin_pack(Edition::Java).expect("java pack");
    let bedrock = load_builtin_pack(Edition::Bedrock).expect("bedrock pack");
    for (pack, label) in [(&java, "1.21.1"), (&bedrock, "1.21.20")] {
        assert!(
            pack.data_versions()
                .versions
                .iter()
                .any(|e| e.mc_version == label && !e.targetable),
            "`{label}` must be an ordering-only row",
        );
    }
    for spelling in ["1.21.1", "1.21.1.0"] {
        let err = java
            .resolve_java_target(spelling)
            .expect_err("an ordering-only java row");
        assert_eq!(err.requested, spelling);
    }
    for spelling in ["1.21.20", "1.21.20.0"] {
        let err = bedrock
            .resolve_bedrock_target(spelling)
            .expect_err("an ordering-only bedrock row");
        assert_eq!(err.requested, spelling);
    }
}

#[test]
fn a_pre_release_or_an_empty_component_is_not_the_release() {
    let java = load_builtin_pack(Edition::Java).expect("java pack");
    java.resolve_java_target("1.21.0-rc1")
        .expect_err("a pre-release of 1.21");
    java.resolve_java_target("1.21.")
        .expect_err("an empty trailing component");
}

#[test]
fn pack_hash_is_deterministic() {
    let a = load_builtin_pack(Edition::Java).expect("a");
    let b = load_builtin_pack(Edition::Java).expect("b");
    assert_eq!(a.bytes_hash(), b.bytes_hash());
}

#[test]
fn the_builtin_bedrock_pack_loads_with_every_java_token() {
    let pack = load_builtin_pack(Edition::Bedrock).expect("builtin pack");
    assert_eq!(pack.manifest().edition, Edition::Bedrock);
    assert_eq!(pack.manifest().name, "cairn-builtin-bedrock");
    assert_eq!(pack.source(), &PackSource::Builtin);
    assert!(
        !pack.data_versions().versions.is_empty(),
        "the pack names no DataVersion"
    );
    // Bedrock must resolve every token Java does.
    let java = load_builtin_pack(Edition::Java).expect("java pack");
    for token in java.materials().tokens() {
        assert!(
            pack.materials().lookup_id(token).is_some(),
            "bedrock pack is missing token `{token}`",
        );
    }
}

#[test]
fn builtin_bedrock_resolves_known_targets_and_latest() {
    let version = |major: i32, minor: i32, patch: i32, revision: i32| {
        (major << 24) | (minor << 16) | (patch << 8) | revision
    };
    let pack = load_builtin_pack(Edition::Bedrock).expect("builtin pack");
    // The block-state version each release's palette carries, whose revision is not the client
    // build's, and which 1.26.60 and 1.26.70 share with 1.21.60.
    let expected = [
        ("1.21.0", version(1, 21, 0, 3)),
        ("1.21.40", version(1, 21, 40, 1)),
        ("1.21.60", version(1, 21, 60, 33)),
        ("1.26.60", version(1, 21, 60, 33)),
        ("1.26.70", version(1, 21, 60, 33)),
    ];
    let targetable: Vec<&str> = pack
        .data_versions()
        .versions
        .iter()
        .filter(|row| row.targetable)
        .map(|row| row.mc_version.as_str())
        .collect();
    assert_eq!(targetable, expected.map(|(mc_version, _)| mc_version));
    // This pack keys every row by its own release number, though the schema does not require it.
    for row in &pack.data_versions().versions {
        let parts: Vec<i32> = row
            .mc_version
            .split('.')
            .map(|part| part.parse().expect("a numeric Bedrock label"))
            .collect();
        assert_eq!(
            row.data_version,
            version(parts[0], parts[1], parts[2], 0),
            "{}",
            row.mc_version
        );
    }
    for (mc_version, block_version) in expected {
        let t = pack.resolve_bedrock_target(mc_version).expect(mc_version);
        assert_eq!(t.mc_version, mc_version);
        assert_eq!(t.block_version, block_version, "{mc_version}");
    }
    let latest = pack.resolve_bedrock_target("latest").expect("latest");
    assert_eq!(latest.mc_version, "1.26.70");
    assert_eq!(latest.order_key, version(1, 26, 70, 0));
}

#[test]
fn builtin_bedrock_unknown_target_names_bedrock_edition() {
    let pack = load_builtin_pack(Edition::Bedrock).expect("builtin pack");
    let err = pack
        .resolve_bedrock_target("1.21.61")
        .expect_err("unknown target");
    assert_eq!(err.edition, Edition::Bedrock);
    assert_eq!(err.suggestion.as_deref(), Some("1.21.60"));
    assert!(err.supported.contains("1.21.60"));
    assert!(
        err.to_string().starts_with("unsupported bedrock target"),
        "error must name the bedrock vocabulary, got: {err}",
    );
}

#[test]
fn bedrock_pack_hash_snapshot() {
    let pack = load_builtin_pack(Edition::Bedrock).expect("builtin pack");
    insta::assert_snapshot!("builtin_bedrock_pack_hash", pack.bytes_hash().as_str());
}

#[test]
fn load_from_dir_reports_missing_manifest() {
    let dir = pack_dir();
    let err = load_from_dir(dir.path()).expect_err("missing manifest");
    assert!(matches!(err, RegistryError::Io { .. }));
}

#[test]
fn load_from_dir_reads_a_complete_pack() {
    let dir = pack_dir();
    let tmp = dir.path();
    write_pack(tmp, good_manifest(), good_data_versions());
    let pack = load_from_dir(tmp).expect("load");
    assert_eq!(pack.source(), &PackSource::Path(tmp.to_path_buf()));
    let t = pack.resolve_java_target("1.21.4").expect("resolve");
    assert_eq!(t.data_version, 4189);
}

#[test]
fn data_versions_rows_out_of_order_are_refused() {
    let keys_descend = r#"{
        "schema_version": 1,
        "latest": "1.21.4",
        "versions": [
            { "mc_version": "1.21.4", "data_version": 4189 },
            { "mc_version": "1.20.4", "data_version": 3700 }
        ]
    }"#;
    let err = load_from_dir_err("order-keys", |dir| {
        write_pack(dir, good_manifest(), keys_descend);
    });
    let RegistryError::VersionOrderBroken { reason } = &err else {
        panic!("expected VersionOrderBroken, got {err}");
    };
    assert_eq!(
        reason,
        "`1.20.4` has data_version 3700 but follows `1.21.4` with 4189; keys must ascend and be unique"
    );
    let keys_equal = r#"{
        "schema_version": 1,
        "latest": "1.21.4",
        "versions": [
            { "mc_version": "1.20.4", "data_version": 3700 },
            { "mc_version": "1.21.4", "data_version": 3700 }
        ]
    }"#;
    let err = load_from_dir_err("order-keys-equal", |dir| {
        write_pack(dir, good_manifest(), keys_equal);
    });
    let RegistryError::VersionOrderBroken { reason } = &err else {
        panic!("expected VersionOrderBroken, got {err}");
    };
    assert_eq!(
        reason,
        "`1.21.4` has data_version 3700 but follows `1.20.4` with 3700; keys must ascend and be unique"
    );
    let labels_descend = r#"{
        "schema_version": 1,
        "latest": "1.21.4",
        "versions": [
            { "mc_version": "1.21.4", "data_version": 3700 },
            { "mc_version": "1.20.4", "data_version": 4189 }
        ]
    }"#;
    let err = load_from_dir_err("order-labels", |dir| {
        write_pack(dir, good_manifest(), labels_descend);
    });
    let RegistryError::VersionOrderBroken { reason } = &err else {
        panic!("expected VersionOrderBroken, got {err}");
    };
    assert_eq!(
        reason,
        "`1.20.4` does not sort above `1.21.4` by label, but its data_version is higher; placing a floor outside the table reads the labels"
    );
    // Two spellings of one version, with distinct keys so the label check is what refuses.
    let labels_equal = r#"{
        "schema_version": 1,
        "latest": "1.21",
        "versions": [
            { "mc_version": "1.21", "data_version": 3953 },
            { "mc_version": "1.21.0", "data_version": 3954 }
        ]
    }"#;
    let err = load_from_dir_err("order-labels-equal", |dir| {
        write_pack(dir, good_manifest(), labels_equal);
    });
    let RegistryError::VersionOrderBroken { reason } = &err else {
        panic!("expected VersionOrderBroken, got {err}");
    };
    assert_eq!(
        reason,
        "`1.21.0` does not sort above `1.21` by label, but its data_version is higher; placing a floor outside the table reads the labels"
    );
}

#[test]
fn unsupported_manifest_schema_version_is_error() {
    let dir = pack_dir();
    let tmp = dir.path();
    let bad = r#"{
        "schema_version": 999,
        "edition": "java",
        "name": "x",
        "description": "x",
        "files": { "data_versions": "data_versions.json" }
    }"#;
    write_pack(tmp, bad, good_data_versions());
    let err = load_from_dir(tmp).expect_err("bad schema");
    assert!(matches!(
        err,
        RegistryError::UnsupportedSchemaVersion {
            kind: "manifest",
            got: 999,
            ..
        }
    ));
}

#[test]
fn unsupported_data_versions_schema_is_error() {
    let dir = pack_dir();
    let tmp = dir.path();
    let bad = r#"{
        "schema_version": 999,
        "latest": "1.21.4",
        "versions": [ { "mc_version": "1.21.4", "data_version": 4189 } ]
    }"#;
    write_pack(tmp, good_manifest(), bad);
    let err = load_from_dir(tmp).expect_err("bad schema");
    assert!(matches!(
        err,
        RegistryError::UnsupportedSchemaVersion {
            kind: "data_versions",
            got: 999,
            ..
        }
    ));
}

#[test]
fn empty_version_table_is_error() {
    let dir = pack_dir();
    let tmp = dir.path();
    let empty = r#"{ "schema_version": 1, "latest": "1.21.4", "versions": [] }"#;
    write_pack(tmp, good_manifest(), empty);
    let err = load_from_dir(tmp).expect_err("empty");
    assert!(matches!(err, RegistryError::EmptyVersionTable));
}

#[test]
fn a_version_label_outside_printable_ascii_is_refused_naming_its_row() {
    for (escape, row, found) in [
        (r"\u202e", r"1.21.4\u{202e}", "U+202E"),
        (r"\t", r"1.21.4\t", "U+0009"),
        (r"\u0000", r"1.21.4\0", "U+0000"),
        (r"\u001b", r"1.21.4\u{1b}", "U+001B"),
        (r"\u007f", r"1.21.4\u{7f}", "U+007F"),
        (r"\u00a0", r"1.21.4\u{a0}", "U+00A0"),
        ("\u{ff11}", "1.21.4\u{ff11}", "`\u{ff11}` (U+FF11)"),
    ] {
        let table = format!(
            r#"{{
                "schema_version": 1,
                "latest": "1.20.4",
                "versions": [
                    {{ "mc_version": "1.20.4", "data_version": 3700 }},
                    {{ "mc_version": "1.21.4{escape}", "data_version": 4189 }}
                ]
            }}"#
        );
        let err = load_from_dir_err("label", |dir| write_pack(dir, good_manifest(), &table));
        assert_eq!(
            err.to_string(),
            format!(
                "registry pack `data_versions` row `{row}` holds {found}, which is not printable \
                 ASCII; spell it as a version, as in `1.21.4`, which a lock can record"
            ),
            "{escape}",
        );
    }
}

/// Loading a Java pack whose table is `label`, at `data_version`, after 1.20.4.
fn with_row(label: &str, data_version: i32) -> Result<RegistryPack, RegistryError> {
    let dir = pack_dir();
    let table = format!(
        r#"{{
            "schema_version": 1,
            "latest": "1.20.4",
            "versions": [
                {{ "mc_version": "1.20.4", "data_version": 1 }},
                {{ "mc_version": "{label}", "data_version": {data_version} }}
            ]
        }}"#
    );
    write_pack(dir.path(), good_manifest(), &table);
    load_from_dir(dir.path())
}

#[test]
fn a_version_label_a_floor_cannot_name_is_refused_naming_its_row() {
    let shape = "A version is dot-separated components of letters and digits, each beginning with \
                 a digit, as in `1.21.4`, `1.21.4-rc1`, or `24w14a`";
    for (label, found) in [
        (
            "latest",
            format!("has the component `latest`, which does not begin with a digit. {shape}"),
        ),
        (
            "27,1",
            format!(
                "has the component `27,1`, which holds `,`, not an ASCII letter or digit. {shape}"
            ),
        ),
        (
            "1.22 ",
            format!(
                "has the component `22 `, which holds ` `, not an ASCII letter or digit. {shape}"
            ),
        ),
        (
            "1..22",
            "has an empty component; a version is dot-separated components that each begin with \
             a digit, as in `1.21.4`"
                .to_owned(),
        ),
        (
            "1.22-",
            "ends in `-` with no pre-release tag after it, as in `1.21.4-rc1`".to_owned(),
        ),
    ] {
        let err = with_row(label, 4000).expect_err("the label is refused");
        assert_eq!(
            err.to_string(),
            format!("registry pack `data_versions` row `{label}`: version `{label}` {found}"),
        );
    }
    for label in ["26.3", "1.21.5-pre1", "26.3-rc-1", "24w14a"] {
        let pack = with_row(label, 4000).expect("a version label loads");
        assert_eq!(pack.targetable_versions(), ["1.20.4", label]);
    }
}

#[test]
fn a_version_number_below_one_is_refused_naming_its_row() {
    for value in [0, -1] {
        assert_eq!(
            with_row("1.21.4", value)
                .expect_err("the number is refused")
                .to_string(),
            format!(
                "registry pack `data_versions` row `1.21.4` has data_version {value}; every \
                 release's is above 0"
            ),
        );
    }
    let table = r#"{
        "schema_version": 3,
        "latest": "1.21.60",
        "versions": [
            { "mc_version": "1.21.60", "data_version": 18168832, "block_version": -1 }
        ]
    }"#;
    let bedrock = good_manifest().replace("\"java\"", "\"bedrock\"");
    assert_eq!(
        bedrock_dir(|dir| write_pack(dir, &bedrock, table))
            .expect_err("the number is refused")
            .to_string(),
        "registry pack `data_versions` row `1.21.60` has block_version -1; every release's is \
         above 0",
    );
}

#[test]
fn latest_not_in_table_is_error() {
    for (latest, shown) in [("9.9.9", "9.9.9"), (r"1.21.4\u202e", r"1.21.4\u{202e}")] {
        let table = format!(
            r#"{{
                "schema_version": 1,
                "latest": "{latest}",
                "versions": [ {{ "mc_version": "1.21.4", "data_version": 4189 }} ]
            }}"#
        );
        let err = load_from_dir_err("latest", |dir| write_pack(dir, good_manifest(), &table));
        assert_eq!(
            err.to_string(),
            format!("registry pack `data_versions.latest` = `{shown}` is not a targetable version"),
            "{latest}",
        );
    }
}

#[test]
fn bedrock_manifest_into_java_loader_is_edition_mismatch() {
    let dir = pack_dir();
    let tmp = dir.path();
    let bedrock = r#"{
        "schema_version": 1,
        "edition": "bedrock",
        "name": "x",
        "description": "x",
        "files": { "data_versions": "data_versions.json" }
    }"#;
    write_pack(tmp, bedrock, good_data_versions());
    let err = load_from_dir(tmp).expect_err("mismatch");
    assert!(matches!(
        err,
        RegistryError::EditionMismatch {
            expected: Edition::Java,
            got: Edition::Bedrock,
        }
    ));
}

#[test]
fn malformed_manifest_json_is_error() {
    let dir = pack_dir();
    let tmp = dir.path();
    write_pack(tmp, "{ not json", good_data_versions());
    let err = load_from_dir(tmp).expect_err("bad json");
    assert!(matches!(err, RegistryError::Manifest { .. }));
}

#[test]
fn pack_hash_snapshot() {
    let pack = load_builtin_pack(Edition::Java).expect("builtin pack");
    insta::assert_snapshot!("builtin_java_pack_hash", pack.bytes_hash().as_str());
}

fn bedrock_pack(data_versions: &'static str) -> Result<RegistryPack, RegistryError> {
    let files = BuiltinFiles {
        manifest: r#"{
            "schema_version": 1,
            "edition": "bedrock",
            "name": "test",
            "description": "test",
            "files": { "data_versions": "data_versions.json" }
        }"#,
        data_versions,
        materials: "",
        blocks: "",
        aliases: "",
        absent: "",
        meanings: "",
        connections: "",
        conductors: "",
        paintings: "",
        states: None,
        sensitivity: None,
        defaults: None,
        renames: None,
    };
    load_pack(&files, Edition::Bedrock)
}

#[test]
fn two_bedrock_releases_sharing_a_block_version_keep_their_own_keys() {
    let pack = bedrock_pack(
        r#"{
        "schema_version": 3,
        "latest": "1.26.60",
        "versions": [
            { "mc_version": "1.21.60", "data_version": 18168832, "block_version": 18168865 },
            { "mc_version": "1.26.60", "data_version": 18496512, "block_version": 18168865 }
        ]
    }"#,
    )
    .expect("pack");
    let old = pack.resolve_bedrock_target("1.21.60").expect("1.21.60");
    let new = pack.resolve_bedrock_target("1.26.60").expect("1.26.60");
    assert_eq!(old.block_version, new.block_version);
    assert_eq!((old.order_key, new.order_key), (18_168_832, 18_496_512));
}

#[test]
fn a_targetable_bedrock_row_without_a_block_version_is_refused() {
    let err = bedrock_pack(
        r#"{
        "schema_version": 3,
        "latest": "1.21.60",
        "versions": [
            { "mc_version": "1.21.50", "data_version": 18166272, "targetable": false },
            { "mc_version": "1.21.60", "data_version": 18168832 }
        ]
    }"#,
    )
    .expect_err("no block_version");
    assert_eq!(
        err.to_string(),
        "registry pack `data_versions` row `1.21.60` is a targetable Bedrock row and needs the \
         `block_version` its structures write",
    );
}

#[test]
fn a_bedrock_row_no_target_names_takes_no_block_version() {
    let err = bedrock_pack(
        r#"{
        "schema_version": 3,
        "latest": "1.21.60",
        "versions": [
            { "mc_version": "1.21.50", "data_version": 18166272, "block_version": 18166273,
              "targetable": false },
            { "mc_version": "1.21.60", "data_version": 18168832, "block_version": 18168865 }
        ]
    }"#,
    )
    .expect_err("block_version on a row no target names");
    assert_eq!(
        err.to_string(),
        "registry pack `data_versions` row `1.21.50` gives a `block_version`, which only a \
         targetable Bedrock row writes",
    );
}

#[test]
fn a_java_row_with_a_block_version_is_refused() {
    let dir = pack_dir();
    write_pack(
        dir.path(),
        good_manifest(),
        r#"{
        "schema_version": 3,
        "latest": "1.21.4",
        "versions": [
            { "mc_version": "1.21.4", "data_version": 4189, "block_version": 4189 }
        ]
    }"#,
    );
    let err = load_from_dir(dir.path()).expect_err("block_version on Java");
    assert_eq!(
        err.to_string(),
        "registry pack `data_versions` row `1.21.4` gives a `block_version`, which only a \
         targetable Bedrock row writes",
    );
}

#[test]
fn block_tables_resolved_newest_first_are_refused() {
    let dir = pack_dir();
    write_full_pack(
        dir.path(),
        manifest_with_blocks(),
        good_data_versions(),
        r#"{ "schema_version": 1, "namespace": "minecraft", "entries": [] }"#,
        r#"{
        "schema_version": 1,
        "namespace": "minecraft",
        "base": { "mc_version": "1.21.4", "blocks": ["oak_planks", "pale_oak_planks"] },
        "diffs": [
            { "mc_version": "1.20.4", "inherits": "1.21.4", "removed": ["pale_oak_planks"] }
        ]
    }"#,
    );
    let err = load_from_dir(dir.path()).expect_err("newest first");
    assert_eq!(
        err.to_string(),
        "registry pack `blocks` resolves `1.20.4` after `1.21.4`, which `data_versions` orders \
         after it; list the tables oldest first",
    );
}

/// A Bedrock manifest naming the data versions, materials and blocks, then `files`.
fn bedrock_manifest(files: &str) -> String {
    format!(
        r#"{{
        "schema_version": 1,
        "edition": "bedrock",
        "name": "test",
        "description": "test",
        "files": {{
            "data_versions": "data_versions.json",
            "materials": "materials.json",
            "blocks": "blocks.json"{files}
        }}
    }}"#
    )
}

/// A pack whose `blocks` declares an `oak_log` with a pillar axis at both versions.
fn write_pack_with_states(tmp: &Path, files: &str, states_json: &str, sensitivity_json: &str) {
    write_full_pack(
        tmp,
        &bedrock_manifest(files),
        r#"{
        "schema_version": 3,
        "latest": "1.21.60",
        "versions": [
            { "mc_version": "1.21.50", "data_version": 18166272, "block_version": 18166272 },
            { "mc_version": "1.21.60", "data_version": 18168832, "block_version": 18168832 }
        ]
    }"#,
        &one_material(r#"{ "token": "a.b", "block": "oak_log" }"#),
        r#"{
        "schema_version": 2,
        "namespace": "minecraft",
        "base": { "mc_version": "1.21.50", "blocks": {
            "oak_log": { "pillar_axis": ["x", "y", "z"] }, "oak_planks": {}
        } },
        "diffs": [{ "mc_version": "1.21.60", "inherits": "1.21.50" }]
    }"#,
    );
    std::fs::write(tmp.join("states.json"), states_json).expect("write states");
    std::fs::write(tmp.join("sensitivity.json"), sensitivity_json).expect("write sensitivity");
}

const BOTH_STATE_FILES: &str = r#", "states": "states.json", "sensitivity": "sensitivity.json""#;

fn log_states(mc_versions: &str) -> String {
    format!(
        r#"{{
        "schema_version": 1,
        "namespace": "minecraft",
        "families": [{{
            "mc_versions": {mc_versions}, "ids": ["oak_log"],
            "java": {{ "axis": ["x", "y", "z"] }}, "defaults": {{ "axis": "y" }},
            "states": {{ "pillar_axis": {{ "reads": ["axis"], "map": {{ "x": "x", "y": "y", "z": "z" }} }} }}
        }}]
    }}"#
    )
}

const NO_SENSITIVITY: &str =
    r#"{ "schema_version": 1, "namespace": "minecraft", "dropped_states": {} }"#;

/// The Bedrock pack `write` lays out in a fresh directory.
fn bedrock_dir(write: impl FnOnce(&Path)) -> Result<RegistryPack, RegistryError> {
    let dir = pack_dir();
    write(dir.path());
    load_pack(&PackDir(dir.path()), Edition::Bedrock)
}

fn log(pairs: &[(&str, &str)]) -> BlockState {
    BlockState {
        id: "minecraft:oak_log".to_owned(),
        properties: pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect(),
    }
}

#[test]
fn a_pinned_view_refuses_only_the_states_its_map_has_no_form_for() {
    let pack = bedrock_dir(|dir| {
        write_pack_with_states(
            dir,
            BOTH_STATE_FILES,
            &log_states(r#"["1.21.50", "1.21.60"]"#),
            NO_SENSITIVITY,
        );
    })
    .expect("pack");
    assert_eq!(
        pack.states()
            .expect("a state map")
            .versions()
            .collect::<Vec<_>>(),
        ["1.21.50", "1.21.60"]
    );
    let pinned = pack.view(Some("1.21.60"));
    assert_eq!(pinned.unmapped_state(&log(&[("axis", "x")])), None);
    assert_eq!(pinned.unmapped_state(&log(&[("axis", "w")])), None);
    let planks = BlockState {
        id: "minecraft:oak_planks".to_owned(),
        properties: [("axis".to_owned(), "x".to_owned())].into_iter().collect(),
    };
    assert_eq!(
        pinned.unmapped_state(&planks),
        Some(UnmappedState {
            registry: "bedrock 1.21.60".to_owned(),
            reason: "no Java block maps onto `minecraft:oak_planks` there, so the canonical \
                     vocabulary names none of its states"
                .to_owned(),
            mapped_at: Vec::new(),
        }),
    );
    assert_eq!(pack.view(None).unmapped_state(&planks), None);
}

#[test]
fn a_pinned_view_names_the_other_versions_whose_map_has_the_state() {
    let states = r#"{
        "schema_version": 1,
        "namespace": "minecraft",
        "refused": { "1.21.60": ["oak_planks"] },
        "families": [
            {
                "mc_versions": ["1.21.50"], "ids": ["oak_planks"],
                "java": {}, "defaults": {}, "states": {}
            },
            {
                "mc_versions": ["1.21.50"], "ids": ["oak_log"],
                "java": { "axis": ["x", "y", "z"] }, "defaults": { "axis": "y" },
                "states": { "pillar_axis":
                    { "reads": ["axis"], "map": { "x": "x", "y": "y", "z": "z" } } }
            },
            {
                "mc_versions": ["1.21.60"], "ids": ["oak_log"],
                "java": { "axis": ["y"] }, "defaults": { "axis": "y" },
                "states": { "pillar_axis": { "value": "y" } }
            }
        ]
    }"#;
    let pack = bedrock_dir(|dir| {
        write_pack_with_states(dir, BOTH_STATE_FILES, states, NO_SENSITIVITY);
    })
    .expect("pack");
    let at_1_21_60 = pack.view(Some("1.21.60"));
    assert_eq!(
        at_1_21_60.unmapped_state(&BlockState::bare("minecraft:oak_planks")),
        Some(UnmappedState {
            registry: "bedrock 1.21.60".to_owned(),
            reason: "its palette does not declare the states GeyserMC maps \
                     `minecraft:oak_planks` to, so the pack carries no form for them"
                .to_owned(),
            mapped_at: vec!["1.21.50".to_owned()],
        }),
    );
    // Outside the block's states at 1.21.60, so `E_STATE_DOMAIN`'s to answer.
    let sideways = log(&[("axis", "x")]);
    assert_eq!(at_1_21_60.unmapped_state(&sideways), None);
    assert_eq!(
        at_1_21_60.state_domain(&sideways),
        StateDomain::Checked(vec![OutOfDomain {
            key: "axis".to_owned(),
            value: "x".to_owned(),
            fault: DomainFault::ValueOutside {
                values: vec!["y".to_owned()],
            },
            valid_at: vec!["1.21.50".to_owned()],
        }]),
    );
    assert_eq!(pack.view(Some("1.21.50")).unmapped_state(&sideways), None);
}

#[test]
fn a_state_map_belongs_to_a_bedrock_pack_with_block_tables() {
    let java = pack_dir();
    write_pack_with_states(
        java.path(),
        BOTH_STATE_FILES,
        &log_states(r#"["1.21.50", "1.21.60"]"#),
        NO_SENSITIVITY,
    );
    let manifest = java.path().join("pack.json");
    let text = std::fs::read_to_string(&manifest).expect("read manifest");
    std::fs::write(&manifest, text.replace(r#""bedrock""#, r#""java""#)).expect("write manifest");
    let err = load_pack(&PackDir(java.path()), Edition::Java).expect_err("a Java state map");
    assert!(matches!(err, RegistryError::StatesOnJava), "{err}");

    let err = bedrock_dir(|dir| {
        write_pack_with_states(
            dir,
            "",
            &log_states(r#"["1.21.50", "1.21.60"]"#),
            NO_SENSITIVITY,
        );
    })
    .expect_err("block tables without a state map");
    assert!(matches!(err, RegistryError::StatesMissing), "{err}");
}

#[test]
fn an_untargetable_version_is_never_offered_for_an_id_it_declares() {
    let pack = load_from_dir_or_die("untargetable-id", |dir| {
        write_full_pack(
            dir,
            manifest_with_blocks(),
            r#"{
            "schema_version": 2,
            "latest": "1.21.4",
            "versions": [
                { "mc_version": "1.20.4", "data_version": 3700 },
                { "mc_version": "1.21.1", "data_version": 3955, "targetable": false },
                { "mc_version": "1.21.4", "data_version": 4189 }
            ]
        }"#,
            &one_material(r#"{ "token": "a.b", "block": "oak_planks" }"#),
            r#"{
            "schema_version": 1,
            "namespace": "minecraft",
            "base": { "mc_version": "1.20.4", "blocks": ["gone_block", "oak_planks"] },
            "diffs": [
                {
                    "mc_version": "1.21.1",
                    "inherits": "1.20.4",
                    "added": ["odd_block"],
                    "removed": ["gone_block"]
                },
                { "mc_version": "1.21.4", "inherits": "1.21.1", "removed": ["odd_block"] }
            ]
        }"#,
        );
    });
    let pinned = pack.view(Some("1.21.4"));
    assert_eq!(
        pinned.declared_elsewhere("minecraft:gone_block"),
        DeclaredElsewhere::new(Edition::Java, Some("1.20.4".to_owned()), None),
    );
    assert_eq!(pinned.declared_elsewhere("minecraft:odd_block"), None);
    assert_eq!(
        pack.view(None).declared_elsewhere("minecraft:gone_block"),
        None
    );
}

#[test]
fn a_bedrock_version_whose_map_refuses_an_id_its_palette_lists_does_not_write_it() {
    let pack = bedrock_dir(|dir| {
        write_full_pack(
            dir,
            &bedrock_manifest(BOTH_STATE_FILES),
            r#"{
            "schema_version": 3,
            "latest": "1.21.60",
            "versions": [
                { "mc_version": "1.21.40", "data_version": 18163712, "block_version": 18163712 },
                { "mc_version": "1.21.50", "data_version": 18166272, "block_version": 18166272 },
                { "mc_version": "1.21.60", "data_version": 18168832, "block_version": 18168832 }
            ]
        }"#,
            &one_material(r#"{ "token": "a.b", "block": "oak_planks" }"#),
            r#"{
            "schema_version": 2,
            "namespace": "minecraft",
            "base": { "mc_version": "1.21.40", "blocks": { "oak_planks": {}, "x_block": {} } },
            "diffs": [
                {
                    "mc_version": "1.21.50", "inherits": "1.21.40",
                    "added": { "w_block": {}, "y_block": {}, "z_block": {} }
                },
                {
                    "mc_version": "1.21.60", "inherits": "1.21.50",
                    "removed": ["w_block", "x_block"]
                }
            ]
        }"#,
        );
        let states = r#"{
            "schema_version": 1,
            "namespace": "minecraft",
            "refused": { "1.21.50": ["w_block", "x_block", "y_block"] },
            "families": [
                {
                    "mc_versions": ["1.21.40"], "ids": ["x_block"],
                    "java": {}, "defaults": {}, "states": {}
                },
                {
                    "mc_versions": ["1.21.60"], "ids": ["y_block"],
                    "java": {}, "defaults": {}, "states": {}
                }
            ]
        }"#;
        std::fs::write(dir.join("states.json"), states).expect("write states");
        std::fs::write(dir.join("sensitivity.json"), NO_SENSITIVITY).expect("write sensitivity");
    })
    .expect("pack");
    let oldest = pack.view(Some("1.21.40"));
    let newest = pack.view(Some("1.21.60"));
    let bedrock = |before: &[&str], after: &[&str]| {
        let owned = |versions: &[&str]| versions.iter().map(|v| (*v).to_owned()).collect();
        DeclaredElsewhere::among(Edition::Bedrock, owned(before), owned(after))
    };
    assert_eq!(
        newest.declared_elsewhere("minecraft:x_block"),
        bedrock(&["1.21.40"], &[]),
    );
    assert_eq!(
        oldest.declared_elsewhere("minecraft:y_block"),
        bedrock(&[], &["1.21.60"]),
    );
    assert_eq!(
        oldest.declared_elsewhere("minecraft:z_block"),
        bedrock(&[], &["1.21.50", "1.21.60"]),
    );
    assert_eq!(oldest.declared_elsewhere("minecraft:w_block"), None);
}

#[test]
fn a_pair_only_an_untargetable_version_takes_names_no_version() {
    let pack = load_from_dir_or_die("untargetable-pair", |dir| {
        write_full_pack(
            dir,
            manifest_with_blocks(),
            r#"{
            "schema_version": 2,
            "latest": "1.21.4",
            "versions": [
                { "mc_version": "1.21.1", "data_version": 3955, "targetable": false },
                { "mc_version": "1.21.4", "data_version": 4189 }
            ]
        }"#,
            &one_material(r#"{ "token": "a.b", "block": "oak_log" }"#),
            r#"{
            "schema_version": 2,
            "namespace": "minecraft",
            "base": { "mc_version": "1.21.1", "blocks": {
                "oak_log": { "axis": ["x", "y", "z", "w"] }
            } },
            "diffs": [{
                "mc_version": "1.21.4",
                "inherits": "1.21.1",
                "changed": { "oak_log": { "axis": ["x", "y", "z"] } }
            }]
        }"#,
        );
    });
    let sideways = BlockState {
        id: "minecraft:oak_log".to_owned(),
        properties: [("axis".to_owned(), "w".to_owned())].into_iter().collect(),
    };
    assert_eq!(
        pack.view(Some("1.21.4")).state_domain(&sideways),
        StateDomain::Checked(vec![OutOfDomain {
            key: "axis".to_owned(),
            value: "w".to_owned(),
            fault: DomainFault::ValueOutside {
                values: vec!["x".to_owned(), "y".to_owned(), "z".to_owned()],
            },
            valid_at: Vec::new(),
        }]),
    );
}

#[test]
fn a_bedrock_pack_without_block_tables_leaves_a_state_unrecorded() {
    let pack = bedrock_dir(|dir| {
        write_pack_with_states(
            dir,
            "",
            &log_states(r#"["1.21.50", "1.21.60"]"#),
            NO_SENSITIVITY,
        );
        let manifest = dir.join("pack.json");
        let mut parsed: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&manifest).expect("read manifest"))
                .expect("the manifest parses");
        parsed["files"]
            .as_object_mut()
            .expect("a files object")
            .remove("blocks");
        std::fs::write(&manifest, parsed.to_string()).expect("write manifest");
    })
    .expect("a pack of materials alone");
    assert_eq!(
        pack.view(Some("1.21.60"))
            .state_domain(&log(&[("axis", "q")])),
        StateDomain::Unrecorded
    );
}

#[test]
fn a_state_map_needs_both_of_its_components() {
    for (files, present, missing) in [
        (r#", "states": "states.json""#, "states", "sensitivity"),
        (
            r#", "sensitivity": "sensitivity.json""#,
            "sensitivity",
            "states",
        ),
    ] {
        let err = bedrock_dir(|dir| {
            write_pack_with_states(
                dir,
                files,
                &log_states(r#"["1.21.50", "1.21.60"]"#),
                NO_SENSITIVITY,
            );
        })
        .expect_err("one component alone");
        assert!(
            matches!(
                err,
                RegistryError::States {
                    source: StatesError::Unpaired { present: p, missing: m }
                } if p == present && m == missing
            ),
            "{present} alone: {err}",
        );
    }
}

#[test]
fn a_state_map_missing_a_targetable_version_is_refused() {
    let err = bedrock_dir(|dir| {
        write_pack_with_states(
            dir,
            BOTH_STATE_FILES,
            &log_states(r#"["1.21.60"]"#),
            NO_SENSITIVITY,
        );
    })
    .expect_err("a version unmapped");
    assert!(
        matches!(err, RegistryError::StatesMissVersion { ref missing } if missing == "1.21.50"),
        "{err}",
    );
}

#[test]
fn a_state_map_the_binary_does_not_embed_is_refused() {
    let files = BuiltinFiles {
        manifest: r#"{
            "schema_version": 1,
            "edition": "bedrock",
            "name": "test",
            "description": "test",
            "files": {
                "data_versions": "data_versions.json",
                "states": "states.json",
                "sensitivity": "sensitivity.json"
            }
        }"#,
        data_versions: r#"{
            "schema_version": 3,
            "latest": "1.21.60",
            "versions": [{ "mc_version": "1.21.60", "data_version": 18168832, "block_version": 18168832 }]
        }"#,
        materials: "",
        blocks: "",
        aliases: "",
        absent: "",
        meanings: "",
        connections: "",
        conductors: "",
        paintings: "",
        states: None,
        sensitivity: Some(NO_SENSITIVITY),
        defaults: None,
        renames: None,
    };
    let err = load_pack(&files, Edition::Bedrock).expect_err("states not embedded");
    assert!(
        matches!(err, RegistryError::NotEmbedded { file: "states" }),
        "{err}",
    );
}

#[test]
fn the_state_map_is_part_of_the_pack_hash() {
    let hash = |reason: &str| {
        let sensitivity = format!(
            r#"{{ "schema_version": 1, "namespace": "minecraft", "dropped_states": {{
                "shape": [{{ "kind": "missing_state", "reason": "{reason}" }}] }} }}"#
        );
        bedrock_dir(|dir| {
            write_pack_with_states(
                dir,
                BOTH_STATE_FILES,
                &log_states(r#"["1.21.50", "1.21.60"]"#),
                &sensitivity,
            );
        })
        .expect("pack")
        .bytes_hash()
        .clone()
    };
    assert_ne!(hash("one wording"), hash("another wording"));
}

#[test]
fn the_builtin_bedrock_pack_maps_every_targetable_version() {
    let pack = builtin_pack(Edition::Bedrock);
    let targetable: Vec<&str> = pack
        .data_versions
        .versions
        .iter()
        .filter(|e| e.targetable)
        .map(|e| e.mc_version.as_str())
        .collect();
    assert_eq!(
        pack.states()
            .expect("a state map")
            .versions()
            .collect::<Vec<_>>(),
        targetable
    );
    assert!(builtin_pack(Edition::Java).states().is_none());
}

#[test]
fn a_block_table_without_states_leaves_a_declared_blocks_state_unrecorded() {
    let pack = load_from_dir_or_die("ids-only", |dir| {
        write_full_pack(
            dir,
            manifest_with_blocks(),
            good_data_versions(),
            &one_material(r#"{ "token": "a.b", "block": "oak_planks" }"#),
            good_blocks(),
        );
    });
    let pinned = pack.view(Some("1.21.4"));
    let planks = BlockState {
        id: "minecraft:oak_planks".to_owned(),
        properties: [("axis".to_owned(), "x".to_owned())].into_iter().collect(),
    };
    assert_eq!(pinned.state_domain(&planks), StateDomain::Unrecorded);
    let undeclared = BlockState {
        id: "minecraft:dirt".to_owned(),
        ..planks
    };
    assert_eq!(
        pinned.state_domain(&undeclared),
        StateDomain::AnsweredElsewhere
    );
}

/// A Bedrock pack whose state map writes `stone_bricks` as `stonebrick[stone_brick_type=default]`
/// and each of `mossy` as `stonebrick[stone_brick_type=mossy]`.
fn stonebrick_pack(mossy: &[&str]) -> RegistryPack {
    let family = |java: &str, kind: &str| {
        format!(
            r#"{{
            "mc_versions": ["1.21.50", "1.21.60"], "ids": ["stonebrick={java}"],
            "java": {{}}, "defaults": {{}},
            "states": {{ "stone_brick_type": {{ "value": "{kind}" }} }}
        }}"#
        )
    };
    let families: Vec<String> = std::iter::once(family("stone_bricks", "default"))
        .chain(mossy.iter().map(|java| family(java, "mossy")))
        .collect();
    bedrock_dir(|dir| {
        write_full_pack(
            dir,
            &bedrock_manifest(BOTH_STATE_FILES),
            r#"{
            "schema_version": 3,
            "latest": "1.21.60",
            "versions": [
                { "mc_version": "1.21.50", "data_version": 18166272, "block_version": 18166272 },
                { "mc_version": "1.21.60", "data_version": 18168832, "block_version": 18168832 }
            ]
        }"#,
            &one_material(r#"{ "token": "a.b", "block": "stone_bricks" }"#),
            r#"{
            "schema_version": 2,
            "namespace": "minecraft",
            "base": { "mc_version": "1.21.50", "blocks": {
                "stonebrick": { "stone_brick_type": ["default", "mossy"] }
            } },
            "diffs": [{ "mc_version": "1.21.60", "inherits": "1.21.50" }]
        }"#,
        );
        let states = format!(
            r#"{{ "schema_version": 1, "namespace": "minecraft", "families": [{}] }}"#,
            families.join(",")
        );
        std::fs::write(dir.join("states.json"), states).expect("write states");
        std::fs::write(dir.join("sensitivity.json"), NO_SENSITIVITY).expect("write sensitivity");
    })
    .expect("pack")
}

#[test]
fn a_native_state_picks_only_the_blocks_whose_canonical_token_the_version_writes() {
    let mossy = BlockState {
        id: "minecraft:stonebrick".to_owned(),
        properties: [("stone_brick_type".to_owned(), "mossy".to_owned())]
            .into_iter()
            .collect(),
    };
    let native_at = |pack: &RegistryPack, version: Option<&str>| {
        let StateDomain::Checked(faults) = pack.view(Some("1.21.60")).state_domain(&mossy) else {
            panic!("`stonebrick` is checked at 1.21.60");
        };
        pack.view(version).native_state(&mossy, &faults)
    };
    let native = |pack: &RegistryPack| native_at(pack, Some("1.21.60"));
    let answer = |pair: NativePair, blocks: &[&str]| NativeState {
        pairs: vec![("stone_brick_type".to_owned(), pair)],
        blocks: blocks.iter().map(|block| (*block).to_owned()).collect(),
    };
    assert_eq!(
        native(&stonebrick_pack(&["mossy_stone_bricks"])),
        Some(answer(NativePair::Picks, &["minecraft:mossy_stone_bricks"])),
    );
    assert_eq!(
        native(&stonebrick_pack(&["mossy_stone_bricks", "moss_bricks"])),
        Some(answer(NativePair::Unpicked, &[])),
        "two Java blocks written as one form are each written as the other",
    );
    assert_eq!(
        native_at(&stonebrick_pack(&["mossy_stone_bricks"]), None),
        None,
        "with no version pinned no block table gives `stonebrick` a state",
    );
}

/// A Java pack at `good_data_versions` whose `oak_slab` takes `type`, with `connections` as its
/// connection tables.
fn connections_pack(connections: &str) -> Result<RegistryPack, RegistryError> {
    let dir = pack_dir();
    write_full_pack(
        dir.path(),
        r#"{
            "schema_version": 1,
            "edition": "java",
            "name": "test",
            "description": "test",
            "files": {
                "data_versions": "data_versions.json",
                "materials": "materials.json",
                "blocks": "blocks.json",
                "connections": "connections.json"
            }
        }"#,
        good_data_versions(),
        &one_material(r#"{ "token": "a.b", "block": "oak_slab" }"#),
        r#"{
            "schema_version": 2,
            "namespace": "minecraft",
            "base": { "mc_version": "1.20.4", "blocks": {
                "oak_slab": { "type": ["top", "bottom", "double"] }
            } },
            "diffs": [{
                "mc_version": "1.21.4", "inherits": "1.20.4", "added": { "stone": {} }
            }]
        }"#,
    );
    std::fs::write(dir.path().join("connections.json"), connections).expect("write connections");
    load_from_dir(dir.path())
}

/// A `connections.json` holding `rows`.
fn connections(rows: &str) -> String {
    format!(r#"{{ "schema_version": 1, "namespace": "minecraft", "rows": [{rows}] }}"#)
}

#[test]
fn a_connections_table_for_each_targetable_version_and_no_other_is_required() {
    let err = connections_pack(&connections(
        r#"{ "mc_versions": ["1.20.4", "9.9"], "ids": ["oak_slab"] }"#,
    ))
    .expect_err("one table missing and one extra");
    assert!(
        matches!(&err, RegistryError::ConnectionsVersionMismatch { missing, extra }
            if missing == "1.21.4" && extra == "9.9"),
        "{err}",
    );
}

#[test]
fn a_java_table_naming_a_block_or_a_state_its_version_lacks_is_refused() {
    let unknown = connections_pack(&connections(
        r#"{ "mc_versions": ["1.20.4", "1.21.4"], "ids": ["stone"], "sturdy": ["down"] }"#,
    ))
    .expect_err("1.20.4 declares no stone");
    assert!(
        matches!(&unknown, RegistryError::ConnectionsUnknownBlock { mc_version, id }
            if mc_version == "1.20.4" && id == "minecraft:stone"),
        "{unknown}",
    );
    for (row, state) in [
        (
            r#""defaults": { "type": "sideways" }, "sturdy": { "reads": ["type"], "map": { "sideways": ["down"] } }"#,
            "type=sideways",
        ),
        (
            r#""defaults": { "shape": "top" }, "covers": { "reads": ["shape"], "map": { "top": [] } }"#,
            "shape=top",
        ),
    ] {
        let err = connections_pack(&connections(&format!(
            r#"{{ "mc_versions": ["1.20.4", "1.21.4"], "ids": ["oak_slab"], {row} }}"#
        )))
        .expect_err("a state the slab does not take");
        assert!(
            matches!(&err, RegistryError::ConnectionsUnknownState { mc_version, id, state: named }
                if mc_version == "1.20.4" && id == "minecraft:oak_slab" && named == state),
            "{err}",
        );
    }
}

#[test]
fn an_unpinned_view_reads_a_block_as_the_versions_declaring_it_agree_and_as_nothing_otherwise() {
    let pack = connections_pack(&connections(
        r#"{ "mc_versions": ["1.20.4"], "ids": ["oak_slab"], "sturdy": ["down"] },
           { "mc_versions": ["1.21.4"], "ids": ["oak_slab"], "sturdy": ["up"] },
           { "mc_versions": ["1.21.4"], "ids": ["stone"], "never_joined_by_face": true }"#,
    ))
    .expect("loads");
    let state = |id: &str| BlockState {
        id: format!("minecraft:{id}"),
        properties: IndexMap::new(),
    };
    assert_eq!(
        pack.view(None).joins(&state("oak_slab")),
        Some(Joins::default())
    );
    assert_eq!(
        pack.view(Some("1.21.4")).joins(&state("oak_slab")),
        Some(Joins {
            sturdy: cairn_lang_core::block_array::Faces::NONE
                .with(cairn_lang_core::block_array::Face::Up),
            ..Joins::default()
        }),
    );
    assert_eq!(
        pack.view(None).joins(&state("stone")),
        Some(Joins {
            never_joined_by_face: true,
            ..Joins::default()
        }),
    );
}

/// A Java pack at `good_data_versions` whose `oak_slab` takes `type` and whose `stone` is
/// declared from 1.21.4, with `conductors` as its conductor tables.
fn conductors_pack(conductors: &str) -> Result<RegistryPack, RegistryError> {
    let dir = pack_dir();
    write_full_pack(
        dir.path(),
        r#"{
            "schema_version": 1,
            "edition": "java",
            "name": "test",
            "description": "test",
            "files": {
                "data_versions": "data_versions.json",
                "materials": "materials.json",
                "blocks": "blocks.json",
                "conductors": "conductors.json"
            }
        }"#,
        good_data_versions(),
        &one_material(r#"{ "token": "a.b", "block": "oak_slab" }"#),
        r#"{
            "schema_version": 2,
            "namespace": "minecraft",
            "base": { "mc_version": "1.20.4", "blocks": {
                "oak_slab": { "type": ["top", "bottom", "double"] }
            } },
            "diffs": [{
                "mc_version": "1.21.4", "inherits": "1.20.4", "added": { "stone": {} }
            }]
        }"#,
    );
    std::fs::write(dir.path().join("conductors.json"), conductors).expect("write conductors");
    load_from_dir(dir.path())
}

/// The slab row of a `conductors.json` at `versions`, conducting only as a double slab.
fn conducting_slab(versions: &str) -> String {
    format!(
        r#"{{ "mc_versions": {versions}, "ids": ["oak_slab"], "defaults": {{ "type": "bottom" }},
              "conducts": {{ "reads": ["type"], "map": {{ "bottom": false, "double": true, "top": false }} }} }}"#
    )
}

fn slab(kind: Option<&str>) -> BlockState {
    BlockState {
        id: "minecraft:oak_slab".to_owned(),
        properties: kind
            .map(|kind| ("type".to_owned(), kind.to_owned()))
            .into_iter()
            .collect(),
    }
}

#[test]
fn a_conductors_table_for_each_targetable_version_and_no_other_is_required() {
    let err = conductors_pack(&connections(&conducting_slab(r#"["1.20.4", "9.9"]"#)))
        .expect_err("one table missing and one extra");
    assert!(
        matches!(&err, RegistryError::ConductorsVersionMismatch { missing, extra }
            if missing == "1.21.4" && extra == "9.9"),
        "{err}",
    );
}

#[test]
fn a_java_conductors_table_naming_a_block_or_a_state_its_version_lacks_is_refused() {
    let unknown = conductors_pack(&connections(
        r#"{ "mc_versions": ["1.20.4", "1.21.4"], "ids": ["stone"] }"#,
    ))
    .expect_err("1.20.4 declares no stone");
    assert_eq!(
        unknown.to_string(),
        "registry pack `conductors` describes `minecraft:stone`, which `blocks` does not declare \
         at `1.20.4`",
    );
    let state = conductors_pack(&connections(
        r#"{ "mc_versions": ["1.20.4", "1.21.4"], "ids": ["oak_slab"], "defaults": { "type": "sideways" },
             "conducts": { "reads": ["type"], "map": { "sideways": true } } }"#,
    ))
    .expect_err("a state the slab does not take");
    assert_eq!(
        state.to_string(),
        "registry pack `conductors` names `type=sideways` of `minecraft:oak_slab`, which `blocks` \
         does not give it at `1.20.4`",
    );
}

#[test]
fn a_pinned_view_reads_whether_a_state_conducts_from_its_version_s_table() {
    let pack = conductors_pack(&connections(&format!(
        r#"{}, {{ "mc_versions": ["1.21.4"], "ids": ["stone"] }}"#,
        conducting_slab(r#"["1.20.4", "1.21.4"]"#),
    )))
    .expect("loads");
    let view = pack.view(Some("1.21.4"));
    let stone = BlockState::bare("minecraft:stone");
    assert_eq!(
        [
            view.conducts(&stone),
            view.conducts(&slab(None)),
            view.conducts(&slab(Some("top"))),
            view.conducts(&slab(Some("double"))),
            view.conducts(&BlockState::bare("minecraft:glass")),
            pack.view(Some("1.20.4")).conducts(&stone),
        ],
        [Some(true), Some(false), Some(false), Some(true), None, None],
    );
}

#[test]
fn an_unpinned_view_reads_conduction_as_the_versions_declaring_the_block_agree() {
    let pack = conductors_pack(&connections(&format!(
        r#"{}, {{ "mc_versions": ["1.20.4"], "ids": ["oak_slab"] }},
           {{ "mc_versions": ["1.21.4"], "ids": ["stone"] }}"#,
        conducting_slab(r#"["1.21.4"]"#),
    )))
    .expect("loads");
    let view = pack.view(None);
    assert_eq!(
        [
            view.conducts(&BlockState::bare("minecraft:stone")),
            view.conducts(&slab(Some("double"))),
            view.conducts(&slab(Some("bottom"))),
            view.conducts(&BlockState::bare("minecraft:glass")),
        ],
        [Some(true), Some(true), None, None],
    );
}

#[test]
fn an_unpinned_view_reads_a_block_some_version_leaves_unsettled_as_unsettled() {
    let pack = conductors_pack(&connections(
        r#"{ "mc_versions": ["1.20.4"], "ids": ["oak_slab"], "unsettled": true },
           { "mc_versions": ["1.21.4"], "ids": ["stone"] }"#,
    ))
    .expect("loads");
    assert_eq!(
        [
            pack.view(Some("1.20.4")).conducts(&slab(Some("double"))),
            pack.view(Some("1.21.4")).conducts(&slab(Some("double"))),
            pack.view(None).conducts(&slab(Some("double"))),
            pack.view(None)
                .conducts(&BlockState::bare("minecraft:stone")),
        ],
        [None, Some(false), None, Some(true)],
    );
}

#[test]
fn a_pack_without_conductor_tables_cannot_say_whether_a_block_conducts() {
    let pack = connections_pack(&connections(
        r#"{ "mc_versions": ["1.20.4", "1.21.4"], "ids": ["oak_slab"] }"#,
    ))
    .expect("loads");
    assert!(pack.conductors().is_empty());
    assert_eq!(pack.view(Some("1.21.4")).conducts(&slab(None)), None);
}

#[test]
fn a_bedrock_conductors_table_naming_a_block_its_state_map_lacks_is_refused() {
    let files = BuiltinFiles {
        conductors: r#"{ "schema_version": 1, "namespace": "minecraft", "rows": [
            { "mc_versions": ["1.21.0", "1.21.40", "1.21.60", "1.26.60", "1.26.70"],
              "ids": ["stone", "not_a_block"] }
        ] }"#,
        ..BUILTIN_BEDROCK
    };
    let err = load_pack(&files, Edition::Bedrock).expect_err("no map knows the block");
    assert_eq!(
        err.to_string(),
        "registry pack `conductors` describes `minecraft:not_a_block`, which `states` does not \
         declare at `1.21.0`",
    );
}

#[test]
fn a_conductors_lookup_that_maps_no_key_for_a_state_its_block_takes_is_refused() {
    let err = conductors_pack(&connections(
        r#"{ "mc_versions": ["1.20.4", "1.21.4"], "ids": ["oak_slab"], "defaults": { "type": "bottom" },
             "conducts": { "reads": ["type"], "map": { "bottom": false, "double": true } } }"#,
    ))
    .expect_err("the lookup leaves out the top slab");
    assert_eq!(
        err.to_string(),
        "registry pack `conductors` maps no `type=top` of `minecraft:oak_slab`, which `blocks` gives \
         it at `1.20.4`; a lookup maps every state of the properties it reads",
    );
}

#[test]
fn the_conductors_bytes_reach_the_pack_hash() {
    let hash = |ids: &str| {
        conductors_pack(&connections(&format!(
            r#"{{ "mc_versions": ["1.20.4", "1.21.4"], "ids": {ids} }}"#
        )))
        .expect("loads")
        .bytes_hash()
        .clone()
    };
    assert_ne!(hash(r#"["oak_slab"]"#), hash(r#"["minecraft:oak_slab"]"#));
}

#[test]
fn a_java_pack_without_block_tables_says_only_what_a_conductors_row_says() {
    let dir = pack_dir();
    write_pack_with_materials(
        dir.path(),
        r#"{
            "schema_version": 1,
            "edition": "java",
            "name": "test",
            "description": "test",
            "files": {
                "data_versions": "data_versions.json",
                "materials": "materials.json",
                "conductors": "conductors.json"
            }
        }"#,
        good_data_versions(),
        &one_material(r#"{ "token": "a.b", "block": "stone" }"#),
    );
    std::fs::write(
        dir.path().join("conductors.json"),
        connections(r#"{ "mc_versions": ["1.20.4", "1.21.4"], "ids": ["stone"] }"#),
    )
    .expect("write conductors");
    let pack = load_from_dir(dir.path()).expect("loads");
    let view = pack.view(Some("1.21.4"));
    assert_eq!(
        [
            view.conducts(&BlockState::bare("minecraft:stone")),
            view.conducts(&BlockState::bare("minecraft:glass")),
            pack.view(None)
                .conducts(&BlockState::bare("minecraft:glass")),
        ],
        [Some(true), None, None],
    );
}

/// A Java pack at `good_data_versions` whose `oak_slab` takes `type` and `waterlogged`, whose
/// `stone` takes no property, and whose `lever` is declared from 1.21.4, with `defaults` as its
/// default states.
fn defaults_pack(defaults: &str) -> Result<RegistryPack, RegistryError> {
    defaults_pack_with(good_data_versions(), defaults, &[])
}

/// The block tables of [`defaults_pack`].
const SLAB_BLOCKS: &str = r#"{
    "schema_version": 2,
    "namespace": "minecraft",
    "base": { "mc_version": "1.20.4", "blocks": {
        "oak_slab": { "type": ["top", "bottom", "double"], "waterlogged": ["true", "false"] },
        "stone": {}
    } },
    "diffs": [{
        "mc_version": "1.21.4", "inherits": "1.20.4",
        "added": { "lever": { "powered": ["true", "false"] } }
    }]
}"#;

/// [`defaults_pack`] at `data_versions`, with each of `tables` a further component's name and
/// text.
fn defaults_pack_with(
    data_versions: &str,
    defaults: &str,
    tables: &[(&str, &str)],
) -> Result<RegistryPack, RegistryError> {
    defaults_pack_of(data_versions, SLAB_BLOCKS, defaults, tables)
}

/// [`defaults_pack_with`] on `blocks` as the block tables.
fn defaults_pack_of(
    data_versions: &str,
    blocks: &str,
    defaults: &str,
    tables: &[(&str, &str)],
) -> Result<RegistryPack, RegistryError> {
    let dir = pack_dir();
    let names: String = tables
        .iter()
        .flat_map(|(name, _)| [", \"", name, "\": \"", name, ".json\""])
        .collect();
    write_full_pack(
        dir.path(),
        &format!(
            r#"{{
            "schema_version": 1,
            "edition": "java",
            "name": "test",
            "description": "test",
            "files": {{
                "data_versions": "data_versions.json",
                "materials": "materials.json",
                "blocks": "blocks.json",
                "defaults": "defaults.json"{names}
            }}
        }}"#
        ),
        data_versions,
        &one_material(r#"{ "token": "a.b", "block": "oak_slab" }"#),
        blocks,
    );
    std::fs::write(dir.path().join("defaults.json"), defaults).expect("write defaults");
    for (name, text) in tables {
        std::fs::write(dir.path().join(format!("{name}.json")), text).expect("write a table");
    }
    load_from_dir(dir.path())
}

/// The slab row of a `defaults.json` at both versions, then `rows`.
fn slab_defaults(rows: &str) -> String {
    connections(&format!(
        r#"{{ "mc_versions": ["1.20.4", "1.21.4"], "ids": ["oak_slab"],
              "defaults": {{ "type": "bottom", "waterlogged": "false" }} }}{rows}"#
    ))
}

/// The lever row of a `defaults.json` at 1.21.4.
const LEVER_DEFAULT: &str =
    r#", { "mc_versions": ["1.21.4"], "ids": ["lever"], "defaults": { "powered": "false" } }"#;

#[test]
fn a_pinned_view_reads_a_block_s_default_state_from_its_version_s_table() {
    let pack = defaults_pack(&slab_defaults(LEVER_DEFAULT)).expect("loads");
    let state = |pairs: &[(&str, &str)]| -> IndexMap<String, String> {
        pairs
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect()
    };
    let view = pack.view(Some("1.21.4"));
    assert_eq!(
        [
            view.default_state("minecraft:oak_slab"),
            view.default_state("minecraft:lever"),
            view.default_state("minecraft:stone"),
            pack.view(Some("1.20.4")).default_state("minecraft:lever"),
            pack.view(None).default_state("minecraft:oak_slab"),
        ],
        [
            Some(&state(&[("type", "bottom"), ("waterlogged", "false")])),
            Some(&state(&[("powered", "false")])),
            None,
            None,
            None,
        ],
    );
}

#[test]
fn a_block_is_built_waterlogged_by_default_where_its_version_s_default_state_says_so() {
    let pack = defaults_pack(&connections(&format!(
        r#"{{ "mc_versions": ["1.20.4"], "ids": ["oak_slab"],
              "defaults": {{ "type": "bottom", "waterlogged": "true" }} }},
           {{ "mc_versions": ["1.21.4"], "ids": ["oak_slab"],
              "defaults": {{ "type": "bottom", "waterlogged": "false" }} }}{LEVER_DEFAULT}"#
    )))
    .expect("loads");
    let mut written_wet = slab(None);
    written_wet
        .properties
        .insert("waterlogged".to_owned(), "true".to_owned());
    let wet = |version, state: &BlockState| pack.view(version).waterlogged_by_default(state);
    assert_eq!(
        [
            wet(Some("1.20.4"), &slab(None)),
            wet(Some("1.21.4"), &slab(None)),
            wet(None, &slab(None)),
            wet(Some("1.20.4"), &written_wet),
            wet(None, &BlockState::bare("minecraft:lever")),
            wet(Some("1.21.4"), &BlockState::bare("minecraft:stone")),
        ],
        [
            Some(true),
            Some(false),
            None,
            Some(false),
            Some(false),
            None
        ],
    );
}

#[test]
fn a_moved_default_is_the_oldest_target_s_and_never_waterlogged() {
    let moved = |oldest: &str, newest: &str| {
        let pack = defaults_pack(&connections(&format!(
            r#"{{ "mc_versions": ["1.20.4"], "ids": ["oak_slab"],
                  "defaults": {{ "type": "{oldest}", "waterlogged": "true" }} }},
               {{ "mc_versions": ["1.21.4"], "ids": ["oak_slab"],
                  "defaults": {{ "type": "{newest}", "waterlogged": "false" }} }}{LEVER_DEFAULT}"#
        )))
        .expect("loads");
        [Some("1.20.4"), Some("1.21.4"), None]
            .map(|version| pack.view(version).moved_defaults(&slab(None)))
    };
    let top = vec![("type".to_owned(), "top".to_owned())];
    assert_eq!(moved("top", "bottom"), [top.clone(), top.clone(), top]);
    assert_eq!(moved("top", "top"), [vec![], vec![], vec![]]);
}

#[test]
fn a_moved_default_a_later_target_does_not_take_is_not_written() {
    let pack = defaults_pack_of(
        good_data_versions(),
        r#"{
            "schema_version": 2,
            "namespace": "minecraft",
            "base": { "mc_version": "1.20.4", "blocks": {
                "oak_slab": { "type": ["top", "double"], "lit": ["true", "false"] }
            } },
            "diffs": [{
                "mc_version": "1.21.4", "inherits": "1.20.4",
                "changed": { "oak_slab": { "type": ["bottom", "double"], "lit": ["true", "false"] } }
            }]
        }"#,
        &connections(
            r#"{ "mc_versions": ["1.20.4"], "ids": ["oak_slab"],
                 "defaults": { "type": "top", "lit": "true" } },
               { "mc_versions": ["1.21.4"], "ids": ["oak_slab"],
                 "defaults": { "type": "bottom", "lit": "false" } }"#,
        ),
        &[],
    )
    .expect("loads");
    assert_eq!(
        pack.view(None).moved_defaults(&slab(None)),
        [("lit".to_owned(), "true".to_owned())],
    );
}

#[test]
fn a_moved_default_of_a_property_an_older_target_s_block_lacks_is_not_written() {
    let pack = defaults_pack_of(
        r#"{
            "schema_version": 1,
            "latest": "1.21.4",
            "versions": [
                { "mc_version": "1.20.4", "data_version": 3700 },
                { "mc_version": "1.21", "data_version": 3953 },
                { "mc_version": "1.21.4", "data_version": 4189 }
            ]
        }"#,
        r#"{
            "schema_version": 2,
            "namespace": "minecraft",
            "base": { "mc_version": "1.20.4", "blocks": {
                "oak_slab": {},
                "lever": { "powered": ["true", "false"] }
            } },
            "diffs": [
                { "mc_version": "1.21", "inherits": "1.20.4",
                  "changed": { "oak_slab": { "type": ["top", "bottom"] } } },
                { "mc_version": "1.21.4", "inherits": "1.21" }
            ]
        }"#,
        &connections(
            r#"{ "mc_versions": ["1.20.4", "1.21", "1.21.4"], "ids": ["lever"],
                 "defaults": { "powered": "false" } },
               { "mc_versions": ["1.21"], "ids": ["oak_slab"], "defaults": { "type": "top" } },
               { "mc_versions": ["1.21.4"], "ids": ["oak_slab"],
                 "defaults": { "type": "bottom" } }"#,
        ),
        &[],
    )
    .expect("loads");
    for version in [Some("1.20.4"), Some("1.21"), Some("1.21.4"), None] {
        assert_eq!(
            pack.view(version).moved_defaults(&slab(None)),
            [],
            "{version:?}",
        );
    }
}

#[test]
fn a_defaults_table_for_each_targetable_version_and_no_other_is_required() {
    let err = defaults_pack(&connections(
        r#"{ "mc_versions": ["1.20.4", "9.9"], "ids": ["oak_slab"],
             "defaults": { "type": "bottom", "waterlogged": "false" } }"#,
    ))
    .expect_err("one table missing and one extra");
    assert_eq!(
        err.to_string(),
        "registry pack `defaults` and `data_versions` disagree: no table for [1.21.4], and a table \
         for unsupported [9.9]",
    );
}

#[test]
fn a_defaults_table_missing_a_version_or_describing_an_unsupported_one_alone_is_refused() {
    let refusals: Vec<String> = [r#"["1.20.4"]"#, r#"["1.20.4", "1.21.4", "9.9"]"#]
        .into_iter()
        .map(|versions| {
            defaults_pack(&connections(&format!(
                r#"{{ "mc_versions": {versions}, "ids": ["oak_slab"],
                      "defaults": {{ "type": "bottom", "waterlogged": "false" }} }}"#
            )))
            .expect_err("the tables and `data_versions` disagree")
            .to_string()
        })
        .collect();
    assert_eq!(
        refusals,
        [
            "registry pack `defaults` and `data_versions` disagree: no table for [1.21.4], and a \
             table for unsupported []",
            "registry pack `defaults` and `data_versions` disagree: no table for [], and a table \
             for unsupported [9.9]",
        ],
    );
}

#[test]
fn a_defaults_table_for_a_version_without_a_block_table_is_refused() {
    let data_versions = r#"{
        "schema_version": 2,
        "latest": "1.21.4",
        "versions": [
            { "mc_version": "1.20.4", "data_version": 3700 },
            { "mc_version": "1.21.1", "data_version": 3955, "targetable": false },
            { "mc_version": "1.21.4", "data_version": 4189 }
        ]
    }"#;
    let defaults = connections(&format!(
        r#"{{ "mc_versions": ["1.20.4", "1.21.1", "1.21.4"], "ids": ["oak_slab"],
              "defaults": {{ "type": "bottom", "waterlogged": "false" }} }}{LEVER_DEFAULT}"#
    ));
    let err = defaults_pack_with(data_versions, &defaults, &[])
        .expect_err("`blocks` has no table at 1.21.1");
    assert_eq!(
        err.to_string(),
        "registry pack `defaults` gives `minecraft:oak_slab` a default state, but `blocks` does \
         not declare it at `1.21.1`",
    );
}

#[test]
fn a_java_pack_without_block_tables_loads_its_default_states_unchecked() {
    let dir = pack_dir();
    write_pack_with_materials(
        dir.path(),
        r#"{
            "schema_version": 1,
            "edition": "java",
            "name": "test",
            "description": "test",
            "files": {
                "data_versions": "data_versions.json",
                "materials": "materials.json",
                "defaults": "defaults.json"
            }
        }"#,
        good_data_versions(),
        &one_material(r#"{ "token": "a.b", "block": "stone" }"#),
    );
    std::fs::write(
        dir.path().join("defaults.json"),
        connections(
            r#"{ "mc_versions": ["1.20.4", "1.21.4"], "ids": ["stone"],
                 "defaults": { "axis": "y" } }"#,
        ),
    )
    .expect("write defaults");
    let pack = load_from_dir(dir.path()).expect("loads");
    let axis: IndexMap<String, String> = [("axis".to_owned(), "y".to_owned())].into();
    assert_eq!(
        [
            pack.view(Some("1.21.4")).default_state("minecraft:stone"),
            pack.view(Some("1.21.4")).default_state("minecraft:glass"),
        ],
        [Some(&axis), None],
    );
}

#[test]
fn a_connection_or_conductor_row_default_unlike_the_block_s_default_state_is_refused() {
    let defaults = slab_defaults(LEVER_DEFAULT);
    let load = |component: &str, default: &str| {
        let rule = if component == "connections" {
            r#""sturdy": { "reads": ["type"],
                           "map": { "bottom": ["down"], "top": ["up"], "double": [] } }"#
        } else {
            r#""conducts": { "reads": ["type"],
                             "map": { "bottom": false, "double": true, "top": false } }"#
        };
        let table = connections(&format!(
            r#"{{ "mc_versions": ["1.20.4", "1.21.4"], "ids": ["oak_slab"],
                  "defaults": {{ "type": "{default}" }}, {rule} }}"#
        ));
        defaults_pack_with(good_data_versions(), &defaults, &[(component, &table)])
            .map(|_| ())
            .map_err(|err| err.to_string())
    };
    assert_eq!(
        [
            load("connections", "bottom"),
            load("conductors", "bottom"),
            load("connections", "top"),
            load("conductors", "double"),
        ],
        [
            Ok(()),
            Ok(()),
            Err(
                "registry pack `connections` gives `minecraft:oak_slab` the default `type=top` at \
                 `1.20.4`, but `defaults` gives it `type=bottom`"
                    .to_owned()
            ),
            Err(
                "registry pack `conductors` gives `minecraft:oak_slab` the default `type=double` \
                 at `1.20.4`, but `defaults` gives it `type=bottom`"
                    .to_owned()
            ),
        ],
    );
}

#[test]
fn a_default_state_naming_a_block_property_or_value_its_version_lacks_is_refused() {
    let refusals: Vec<String> = [
        r#", { "mc_versions": ["1.20.4", "1.21.4"], "ids": ["lever"], "defaults": { "powered": "false" } }"#,
        r#", { "mc_versions": ["1.20.4", "1.21.4"], "ids": ["stone"], "defaults": { "axis": "y" } }"#,
        r#", { "mc_versions": ["1.21.4"], "ids": ["lever"], "defaults": { "powered": "maybe" } }"#,
        r#", { "mc_versions": ["1.21.4"], "ids": ["lever"], "defaults": { "powered": "false", "face": "wall" } }"#,
    ]
    .into_iter()
    .map(|rows| {
        defaults_pack(&slab_defaults(rows))
            .expect_err("a default the block table does not give")
            .to_string()
    })
    .collect();
    assert_eq!(
        refusals,
        [
            "registry pack `defaults` gives `minecraft:lever` a default state, but `blocks` does \
             not declare it at `1.20.4`",
            "registry pack `defaults` gives `minecraft:stone` the default `axis=y`, which `blocks` \
             does not give it at `1.20.4`",
            "registry pack `defaults` gives `minecraft:lever` the default `powered=maybe`, which \
             `blocks` does not give it at `1.21.4`",
            "registry pack `defaults` gives `minecraft:lever` the default `face=wall`, which \
             `blocks` does not give it at `1.21.4`",
        ],
    );
}

#[test]
fn a_default_state_that_leaves_out_a_property_or_a_block_that_takes_one_is_refused() {
    let property = defaults_pack(&connections(&format!(
        r#"{{ "mc_versions": ["1.20.4", "1.21.4"], "ids": ["oak_slab"],
              "defaults": {{ "type": "bottom" }} }}{LEVER_DEFAULT}"#
    )))
    .expect_err("the slab's default leaves out `waterlogged`");
    let block = defaults_pack(&slab_defaults("")).expect_err("the lever has no default state");
    assert_eq!(
        [property.to_string(), block.to_string()],
        [
            "registry pack `defaults` gives `minecraft:oak_slab` no default `waterlogged` at \
             `1.20.4`, though `blocks` gives it that property there; a default state holds every \
             property of its block",
            "registry pack `defaults` gives `minecraft:lever` no default state at `1.21.4`, though \
             `blocks` gives it properties there; every block that takes a property has one",
        ],
    );
}

#[test]
fn the_defaults_bytes_reach_the_pack_hash() {
    let hash = |rows: &str| {
        defaults_pack(&slab_defaults(rows))
            .expect("loads")
            .bytes_hash()
            .clone()
    };
    assert_ne!(
        hash(LEVER_DEFAULT),
        hash(&LEVER_DEFAULT.replace("\"lever\"", "\"minecraft:lever\""))
    );
}

#[test]
fn a_bedrock_pack_naming_default_states_is_refused() {
    let err = bedrock_dir(|dir| {
        write_pack_with_states(
            dir,
            &format!(r#"{BOTH_STATE_FILES}, "defaults": "defaults.json""#),
            &log_states(r#"["1.21.50", "1.21.60"]"#),
            NO_SENSITIVITY,
        );
    })
    .expect_err("a Bedrock pack's defaults are its state maps'");
    assert_eq!(
        err.to_string(),
        "registry pack names `defaults` for bedrock, whose state maps give each block's default \
         state; only a java pack names one",
    );
}

#[test]
fn a_defaults_file_the_binary_does_not_embed_is_refused() {
    let files = BuiltinFiles {
        defaults: None,
        renames: None,
        ..BUILTIN_JAVA
    };
    let err = load_pack(&files, Edition::Java).expect_err("defaults not embedded");
    assert!(
        matches!(err, RegistryError::NotEmbedded { file: "defaults" }),
        "{err}"
    );
}

/// The conductor rows of a Bedrock pack at `1.21.50` and `1.21.60`.
fn bedrock_conductors(rows: &str) -> String {
    connections(&rows.replace("VERSIONS", r#"["1.21.50", "1.21.60"]"#))
}

#[test]
fn a_bedrock_pack_without_conductor_tables_cannot_say_whether_a_block_conducts() {
    let pack = bedrock_dir(|dir| {
        write_pack_with_states(
            dir,
            BOTH_STATE_FILES,
            &log_states(r#"["1.21.50", "1.21.60"]"#),
            NO_SENSITIVITY,
        );
    })
    .expect("pack");
    let view = pack.view(Some("1.21.60"));
    assert_eq!(
        [
            view.conducts(&log(&[])),
            view.conducts(&BlockState::bare("minecraft:oak_planks")),
        ],
        [None, None],
    );
}

#[test]
fn a_bedrock_block_no_canonical_block_is_written_as_is_not_said_to_conduct_or_not() {
    let pack = bedrock_dir(|dir| {
        write_pack_with_states(
            dir,
            &format!(r#"{BOTH_STATE_FILES}, "conductors": "conductors.json""#),
            &log_states(r#"["1.21.50", "1.21.60"]"#),
            NO_SENSITIVITY,
        );
        std::fs::write(
            dir.join("conductors.json"),
            bedrock_conductors(r#"{ "mc_versions": VERSIONS, "ids": ["oak_log"] }"#),
        )
        .expect("write conductors");
    })
    .expect("pack");
    let view = pack.view(Some("1.21.60"));
    assert_eq!(
        [
            view.conducts(&log(&[("axis", "x")])),
            view.conducts(&BlockState::bare("minecraft:oak_planks")),
            view.conducts(&BlockState::bare("minecraft:not_a_block")),
            pack.view(None)
                .conducts(&BlockState::bare("minecraft:oak_planks")),
        ],
        [Some(true), None, None, None],
    );
}

#[test]
fn a_bedrock_pack_without_a_state_map_cannot_say_whether_a_block_conducts() {
    let pack = bedrock_dir(|dir| {
        write_pack(
            dir,
            r#"{
                "schema_version": 1,
                "edition": "bedrock",
                "name": "test",
                "description": "test",
                "files": { "data_versions": "data_versions.json", "conductors": "conductors.json" }
            }"#,
            r#"{
                "schema_version": 3,
                "latest": "1.21.60",
                "versions": [
                    { "mc_version": "1.21.50", "data_version": 18166272, "block_version": 18166272 },
                    { "mc_version": "1.21.60", "data_version": 18168832, "block_version": 18168832 }
                ]
            }"#,
        );
        std::fs::write(
            dir.join("conductors.json"),
            bedrock_conductors(r#"{ "mc_versions": VERSIONS, "ids": ["stone"] }"#),
        )
        .expect("write conductors");
    })
    .expect("a canonical id no table can check is no fault");
    assert_eq!(
        pack.view(Some("1.21.60"))
            .conducts(&BlockState::bare("minecraft:stone")),
        None,
    );
}

/// Writes [`write_pack_with_aliases`]'s pack with an `absent` component holding `absent_json`.
fn write_pack_with_absent(tmp: &Path, absent_json: &str) {
    write_pack_with_aliases(tmp, good_data_versions(), good_blocks(), good_aliases());
    std::fs::write(
        tmp.join("pack.json"),
        r#"{
            "schema_version": 1,
            "edition": "java",
            "name": "test",
            "description": "test",
            "files": {
                "data_versions": "data_versions.json",
                "materials": "materials.json",
                "blocks": "blocks.json",
                "aliases": "aliases.json",
                "absent": "absent.json"
            }
        }"#,
    )
    .expect("write manifest");
    std::fs::write(tmp.join("absent.json"), absent_json).expect("write absent");
}

/// An `absent` catalog of one entry listing `ids`, a JSON array body.
fn one_absence(ids: &str) -> String {
    format!(
        r#"{{ "schema_version": 1, "namespace": "minecraft",
              "entries": [{{ "ids": [{ids}], "reason": "it is Bedrock's" }}] }}"#
    )
}

#[test]
fn an_absent_block_is_answered_with_the_edition_that_has_it_and_why() {
    let pack = load_from_dir_or_die("absent", |dir| {
        write_pack_with_absent(dir, &one_absence(r#""border_block""#));
    });
    let view = pack.view(Some("1.21.4"));
    assert_eq!(
        [
            view.absent_concept("minecraft:border_block"),
            view.absent_concept("minecraft:stone"),
        ],
        [
            Some(AbsentConcept {
                declared_by: Edition::Bedrock,
                reason: "it is Bedrock's".to_owned(),
            }),
            None,
        ],
    );
}

#[test]
fn an_absent_block_the_edition_declares_under_any_spelling_is_refused() {
    let cases = [
        (r#""pale_oak_planks""#, "minecraft:pale_oak_planks"),
        (r#""paleoak_planks""#, "minecraft:paleoak_planks"),
    ];
    for (ids, id) in cases {
        let err = load_from_dir_err("absent-declared", |dir| {
            write_pack_with_absent(dir, &one_absence(ids));
        });
        assert_eq!(
            err.to_string(),
            format!(
                "registry pack `absent` lists `{id}`, but `blocks` declares \
                 `minecraft:pale_oak_planks` at `1.21.4`"
            ),
        );
    }
}

#[test]
fn a_malformed_absent_catalog_is_refused_with_its_own_error() {
    let err = load_from_dir_err("absent-bad", |dir| {
        write_pack_with_absent(
            dir,
            r#"{ "schema_version": 1, "namespace": "minecraft", "entries": [] }"#,
        );
    });
    assert!(
        matches!(
            err,
            RegistryError::Absent {
                source: AbsentError::NoEntries
            }
        ),
        "expected the catalog error to surface intact, got {err:?}",
    );
}

#[test]
fn the_absent_bytes_reach_the_pack_hash() {
    let one = load_from_dir_or_die("absent-hash-one", |dir| {
        write_pack_with_absent(dir, &one_absence(r#""border_block""#));
    });
    let other = load_from_dir_or_die("absent-hash-other", |dir| {
        write_pack_with_absent(dir, &one_absence(r#""allow""#));
    });
    assert_ne!(one.bytes_hash(), other.bytes_hash());
}

#[test]
fn every_builtin_absence_is_a_block_the_other_builtin_pack_declares() {
    for edition in [Edition::Java, Edition::Bedrock] {
        let absent = load_builtin_pack(edition).expect("builtin pack");
        let other = load_builtin_pack(edition.other()).expect("builtin pack");
        let undeclared: Vec<&str> = absent
            .absent()
            .ids()
            .filter(|id| other.blocks().declared_by_some_version(id) != Some(true))
            .collect();
        assert!(!absent.absent().is_empty(), "{edition} lists no absence");
        assert_eq!(undeclared, [] as [&str; 0], "{edition}'s absences");
    }
}

#[test]
fn every_builtin_absence_lists_each_spelling_the_other_pack_declares_for_its_block() {
    for edition in [Edition::Java, Edition::Bedrock] {
        let pack = load_builtin_pack(edition).expect("builtin pack");
        let other = load_builtin_pack(edition.other()).expect("builtin pack");
        let listed = |id: &str| pack.absent().reason_for(id).is_some();
        let missing: Vec<&str> = other
            .aliases()
            .groups()
            .filter(|group| group.iter().any(|id| listed(id)))
            .flatten()
            .map(String::as_str)
            .filter(|id| other.blocks().declared_by_some_version(id) == Some(true) && !listed(id))
            .collect();
        assert_eq!(missing, [] as [&str; 0], "{edition}'s absences");
    }
}

#[test]
fn two_reads_agree_on_what_they_share_and_on_nothing_else() {
    use cairn_lang_core::block_array::{Covers, Face, Faces, JoinKind};
    let sides = Faces::NONE.with(Face::North).with(Face::South);
    let read = |covers: Covers| Joins {
        sturdy: sides,
        covers,
        raises_post: true,
        dust: sides,
        ..Joins::default()
    };
    let post = Covers::default()
        .with("post")
        .expect("`post` is a part of a wall");
    assert_eq!(
        agreed(read(post), read(Covers::default())),
        Some(read(Covers::default())),
    );
    assert_eq!(agreed(read(post), read(post)), Some(read(post)));
    let pane = Joins {
        kind: Some(JoinKind::Pane),
        ..Joins::default()
    };
    assert_eq!(agreed(pane, Joins::default()), None);
}

/// Writes a pack whose `meanings` component is `meanings_json`, over `blocks_json`.
fn write_pack_with_meanings(tmp: &Path, blocks_json: &str, meanings_json: &str) {
    write_full_pack(
        tmp,
        r#"{
            "schema_version": 1,
            "edition": "java",
            "name": "test",
            "description": "test",
            "files": {
                "data_versions": "data_versions.json",
                "materials": "materials.json",
                "blocks": "blocks.json",
                "meanings": "meanings.json"
            }
        }"#,
        good_data_versions(),
        &one_material(r#"{ "token": "a.b", "block": "oak_planks" }"#),
        blocks_json,
    );
    std::fs::write(tmp.join("meanings.json"), meanings_json).expect("write meanings");
}

/// `stone` split by `kind` into `oak_planks` and `second`.
fn meanings_naming(second: &str) -> String {
    format!(
        r#"{{
            "schema_version": 1,
            "namespace": "minecraft",
            "tokens": [{{
                "token": "stone",
                "meaning": "kind",
                "blocks": {{ "plank": "oak_planks", "pale": "{second}" }}
            }}]
        }}"#
    )
}

#[test]
fn a_meaning_token_picks_its_block_and_drops_itself() {
    let pack = load_from_dir_or_die("meanings", |dir| {
        write_pack_with_meanings(dir, good_blocks(), &meanings_naming("pale_oak_planks"));
    });
    let mut asked = BlockState::bare("minecraft:stone");
    asked
        .properties
        .insert("kind".to_owned(), "pale".to_owned());
    assert_eq!(
        pack.view(None).meant(&asked),
        Some(BlockState::bare("minecraft:pale_oak_planks"))
    );
}

#[test]
fn a_meaning_row_naming_a_block_no_version_writes_is_refused() {
    let err = load_from_dir_err("meanings-unwritten", |dir| {
        write_pack_with_meanings(dir, good_blocks(), &meanings_naming("paleoak_planks"));
    });
    let RegistryError::MeaningUnwritten { token, block } = err else {
        panic!("expected MeaningUnwritten, got {err:?}");
    };
    assert_eq!(
        (token.as_str(), block.as_str()),
        ("minecraft:stone", "minecraft:paleoak_planks")
    );
}

#[test]
fn a_meaning_token_its_block_has_as_a_state_is_refused() {
    let err = load_from_dir_err("meanings-state", |dir| {
        write_pack_with_meanings(
            dir,
            r#"{
                "schema_version": 2,
                "namespace": "minecraft",
                "base": { "mc_version": "1.20.4", "blocks": { "oak_planks": {}, "stone": {} } },
                "diffs": [{
                    "mc_version": "1.21.4", "inherits": "1.20.4",
                    "added": { "pale_oak_planks": {} },
                    "changed": { "stone": { "kind": ["plank", "pale"] } }
                }]
            }"#,
            &meanings_naming("pale_oak_planks"),
        );
    });
    let RegistryError::MeaningIsAState {
        token,
        meaning,
        mc_version,
    } = err
    else {
        panic!("expected MeaningIsAState, got {err:?}");
    };
    assert_eq!(
        (token.as_str(), meaning.as_str(), mc_version.as_str()),
        ("minecraft:stone", "kind", "1.21.4")
    );
}

#[test]
fn the_meanings_bytes_reach_the_pack_hash() {
    let one = load_from_dir_or_die("meanings-hash-one", |dir| {
        write_pack_with_meanings(dir, good_blocks(), &meanings_naming("pale_oak_planks"));
    });
    let other = load_from_dir_or_die("meanings-hash-other", |dir| {
        write_pack_with_meanings(dir, good_blocks(), &meanings_naming("stone"));
    });
    assert_ne!(one.bytes_hash(), other.bytes_hash());
}

#[test]
fn a_meaning_row_whose_token_no_version_writes_is_refused() {
    let typo =
        meanings_naming("pale_oak_planks").replace(r#""token": "stone""#, r#""token": "stoen""#);
    let err = load_from_dir_err("meanings-token", |dir| {
        write_pack_with_meanings(dir, good_blocks(), &typo);
    });
    let RegistryError::MeaningTokenUnwritten { token } = err else {
        panic!("expected MeaningTokenUnwritten, got {err:?}");
    };
    assert_eq!(token, "minecraft:stoen");
}

#[test]
fn a_pack_without_block_tables_takes_its_meaning_rows_unchecked() {
    let pack = load_from_dir_or_die("meanings-no-blocks", |dir| {
        write_pack_with_materials(
            dir,
            r#"{
                "schema_version": 1,
                "edition": "java",
                "name": "test",
                "description": "test",
                "files": {
                    "data_versions": "data_versions.json",
                    "materials": "materials.json",
                    "meanings": "meanings.json"
                }
            }"#,
            good_data_versions(),
            &one_material(r#"{ "token": "a.b", "block": "oak_planks" }"#),
        );
        std::fs::write(dir.join("meanings.json"), meanings_naming("paleoak_planks"))
            .expect("write meanings");
    });
    let mut asked = BlockState::bare("minecraft:stone");
    asked
        .properties
        .insert("kind".to_owned(), "pale".to_owned());
    assert_eq!(
        pack.view(None).meant(&asked),
        Some(BlockState::bare("minecraft:paleoak_planks"))
    );
}

/// Bedrock's stairs take `facing` through its state map, which holds Bedrock's canonical states.
#[test]
fn a_meaning_token_the_state_map_gives_its_block_is_refused() {
    let files = BuiltinFiles {
        meanings: r#"{
            "schema_version": 1,
            "namespace": "minecraft",
            "tokens": [{ "token": "oak_stairs", "meaning": "facing", "blocks": { "north": "oak_planks" } }]
        }"#,
        ..BUILTIN_BEDROCK
    };
    let err = load_pack(&files, Edition::Bedrock).expect_err("the row hides a state");
    let RegistryError::MeaningIsAState {
        token,
        meaning,
        mc_version,
    } = err
    else {
        panic!("expected MeaningIsAState, got {err:?}");
    };
    assert_eq!(
        (token.as_str(), meaning.as_str(), mc_version.as_str()),
        ("minecraft:oak_stairs", "facing", "1.21.0")
    );
}

/// Bedrock writes `wall_torch` under `torch`, whose own block takes no `facing`, as on Java.
#[test]
fn a_meaning_token_only_another_block_under_its_bedrock_id_has_is_taken() {
    let files = BuiltinFiles {
        meanings: r#"{
            "schema_version": 1,
            "namespace": "minecraft",
            "tokens": [{ "token": "torch", "meaning": "facing", "blocks": { "north": "oak_planks" } }]
        }"#,
        ..BUILTIN_BEDROCK
    };
    let pack = load_pack(&files, Edition::Bedrock).expect("no block of the token's takes `facing`");
    let view = pack.view(Some(pack.data_versions().latest.as_str()));
    let mut asked = BlockState::bare("minecraft:torch");
    asked
        .properties
        .insert("facing".to_owned(), "north".to_owned());
    assert_eq!(
        view.token_state_domain(&asked),
        StateDomain::Checked(Vec::new())
    );
    assert_eq!(
        view.meant(&asked),
        Some(BlockState::bare("minecraft:oak_planks"))
    );
}

/// A Bedrock pack whose state map holds `oak_log` and whose one material is `material`.
fn bedrock_material(material: &str) -> Result<RegistryPack, RegistryError> {
    bedrock_dir(|dir| {
        write_pack_with_states(
            dir,
            BOTH_STATE_FILES,
            &log_states(r#"["1.21.50", "1.21.60"]"#),
            NO_SENSITIVITY,
        );
        std::fs::write(dir.join("materials.json"), one_material(material))
            .expect("write materials");
    })
}

#[test]
fn a_bedrock_canonical_its_state_map_maps_onto_the_block_loads() {
    let pack =
        bedrock_material(r#"{ "token": "a.b", "block": "oak_log", "canonical": "oak_log" }"#)
            .expect("pack");
    assert_eq!(
        pack.materials().canonical_id("a.b"),
        Some("minecraft:oak_log")
    );
}

#[test]
fn a_bedrock_canonical_its_state_map_does_not_map_onto_the_block_is_refused() {
    let err = bedrock_material(r#"{ "token": "a.b", "block": "oak_log", "canonical": "oak_lgo" }"#)
        .expect_err("a canonical no map reaches");
    assert_eq!(
        err.to_string(),
        "registry pack materials token `a.b` names `canonical` `minecraft:oak_lgo`, which `states` \
         does not map onto `minecraft:oak_log` at `1.21.50`",
    );
    let RegistryError::CanonicalUnmapped {
        token,
        canonical,
        block,
        mc_version,
    } = &err
    else {
        panic!("expected CanonicalUnmapped, got {err:?}");
    };
    assert_eq!(
        [token, canonical, block, mc_version].map(String::as_str),
        ["a.b", "minecraft:oak_lgo", "minecraft:oak_log", "1.21.50"],
    );
}

#[test]
fn a_bedrock_canonical_without_a_state_map_is_refused() {
    let err = bedrock_dir(|dir| {
        write_pack_with_materials(
            dir,
            r#"{
                "schema_version": 1,
                "edition": "bedrock",
                "name": "test",
                "description": "test",
                "files": { "data_versions": "data_versions.json", "materials": "materials.json" }
            }"#,
            r#"{
                "schema_version": 3,
                "latest": "1.21.60",
                "versions": [
                    { "mc_version": "1.21.60", "data_version": 18168832, "block_version": 18168832 }
                ]
            }"#,
            &one_material(r#"{ "token": "a.b", "block": "bed", "canonical": "red_bed" }"#),
        );
    })
    .expect_err("a canonical with nothing to check it against");
    let RegistryError::CanonicalWithoutStates { token } = err else {
        panic!("expected CanonicalWithoutStates, got {err:?}");
    };
    assert_eq!(token, "a.b");
}

#[test]
fn a_java_material_naming_a_canonical_is_refused() {
    let err = load_from_dir_err("java-canonical", |dir| {
        write_full_pack(
            dir,
            manifest_with_blocks(),
            good_data_versions(),
            &one_material(
                r#"{ "token": "a.b", "block": "oak_planks", "canonical": "oak_planks" }"#,
            ),
            good_blocks(),
        );
    });
    let RegistryError::CanonicalOnJava { token } = err else {
        panic!("expected CanonicalOnJava, got {err:?}");
    };
    assert_eq!(token, "a.b");
}

/// A `renames.json` whose row `mc_version` first saves `oak_slab` for `wooden_slab`.
fn slab_renames(mc_version: &str) -> String {
    format!(
        r#"{{ "schema_version": 1, "namespace": "minecraft", "since": 1519, "rows": [
            {{ "mc_version": "{mc_version}", "data_version": 3800, "ids": ["wooden_slab"],
               "becomes": "oak_slab" }}
        ] }}"#
    )
}

/// [`defaults_pack`] with `renames` as its `renames` component.
fn renames_pack(renames: &str) -> Result<RegistryPack, RegistryError> {
    defaults_pack_with(
        good_data_versions(),
        &slab_defaults(LEVER_DEFAULT),
        &[("renames", renames)],
    )
}

#[test]
fn a_pack_s_renames_are_read_against_its_releases_and_reach_its_hash() {
    let pack = renames_pack(&slab_renames("1.21.4")).expect("loads");
    let renamed = pack
        .renames()
        .renamed(&BlockState::bare("minecraft:wooden_slab"), 3700, 4189);
    assert_eq!(
        renamed,
        [Renamed {
            mc_version: "1.21.4",
            state: BlockState::bare("minecraft:oak_slab"),
        }]
    );
    let without = defaults_pack(&slab_defaults(LEVER_DEFAULT)).expect("loads");
    assert_ne!(pack.bytes_hash(), without.bytes_hash());

    let err = renames_pack(&slab_renames("1.20.4")).expect_err("a release before the row's");
    assert!(
        matches!(
            err,
            RegistryError::Renames {
                source: RenamesError::Misplaced { index: 0, .. }
            }
        ),
        "{err}"
    );
}

#[test]
fn a_bedrock_pack_naming_renames_is_refused() {
    let err = bedrock_dir(|dir| {
        write_pack_with_states(
            dir,
            &format!(r#"{BOTH_STATE_FILES}, "renames": "renames.json""#),
            &log_states(r#"["1.21.50", "1.21.60"]"#),
            NO_SENSITIVITY,
        );
    })
    .expect_err("a Bedrock file carries no DataVersion");
    assert!(matches!(err, RegistryError::RenamesOnBedrock), "{err}");
}

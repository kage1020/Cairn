//! A lockfile is a reproducibility claim: deterministic hashes, a YAML round trip of one shape,
//! and a reader that refuses any document it cannot vouch for.

use cairn_lang_core::block_array::{BlockArray, BlockState, Dims, Palette, PaletteIndex};
use cairn_lang_core::block_array::{BlockArrayIr, lower_to_block_array};
use std::path::{Path, PathBuf};

use cairn_lang_core::lock::{
    HashHex, HashParseError, LOCK_SCHEMA_VERSION, LockError, LockInputs, LockPlacement,
    LockReading, LockTarget, LockWalkway, Lockfile, LockfileRead, MemberSensitivity,
    UnreadableKind, hash_resolved_ir, hash_source,
};
use cairn_lang_core::{
    CAIRN_VERSION, Edition, IdError, PlaceId, PortId, SiteName, WalkwayEndpoint, lower, parse,
    resolve,
};
use indexmap::IndexMap;

fn unit_ir(palette: Palette) -> BlockArrayIr {
    let dims = Dims { x: 1, y: 1, z: 1 };
    let mut structures: IndexMap<String, BlockArray> = IndexMap::new();
    structures.insert(
        "struct::unit".to_owned(),
        BlockArray {
            dims,
            palette,
            voxels: vec![PaletteIndex::AIR],
            block_entities: vec![],
            entities: vec![],
            source_scope: "struct::unit".to_owned(),
            at_origin: (0, 0, 0),
            derived: Vec::new(),
        },
    );
    BlockArrayIr {
        structures,
        placements: IndexMap::new(),
        walkways: IndexMap::new(),
        members: IndexMap::new(),
        diagnostics: vec![],
    }
}

#[test]
fn hash_source_empty_input_matches_known_sha256() {
    let h = hash_source("");
    assert_eq!(
        h.as_str(),
        "sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
}

#[test]
fn hash_source_is_deterministic() {
    let a = hash_source("cottage example body\n");
    let b = hash_source("cottage example body\n");
    assert_eq!(a, b);
    let c = hash_source("cottage example body");
    assert_ne!(a, c, "trailing newline changes the hash");
}

#[test]
fn hash_resolved_ir_is_deterministic() {
    let ir = unit_ir(Palette::new_with_air());
    let h1 = hash_resolved_ir(&ir).expect("hash");
    let h2 = hash_resolved_ir(&ir).expect("hash");
    assert_eq!(h1, h2);
}

#[test]
fn hash_resolved_ir_reflects_palette_order() {
    let mut p1 = Palette::new_with_air();
    p1.intern(BlockState::bare("minecraft:cobblestone"));
    p1.intern(BlockState::bare("minecraft:oak_planks"));

    let mut p2 = Palette::new_with_air();
    p2.intern(BlockState::bare("minecraft:oak_planks"));
    p2.intern(BlockState::bare("minecraft:cobblestone"));

    let h1 = hash_resolved_ir(&unit_ir(p1)).expect("hash");
    let h2 = hash_resolved_ir(&unit_ir(p2)).expect("hash");
    assert_ne!(h1, h2);
}

#[test]
fn hash_resolved_ir_reflects_member_addresses() {
    let src = "theme t:\n  slot wall -> @cobblestone\n\n\
               struct s size=3x3\n  walls mat_slot=wall height=1\n";
    let module = parse(src).expect("parses");
    let intent = lower(&module);
    let mut ir = lower_to_block_array(&intent, &resolve(&intent, None), None);
    let addressed = hash_resolved_ir(&ir).expect("hash");
    let member = &mut ir.members["struct::s"][0];
    assert_eq!(
        member.address.as_ref().map(ToString::to_string).as_deref(),
        Some("walls[0]"),
    );
    member.address = None;
    assert_ne!(hash_resolved_ir(&ir).expect("hash"), addressed);
}

fn sample_lockfile() -> Lockfile {
    Lockfile {
        lock_schema_version: LOCK_SCHEMA_VERSION,
        source_hash: HashHex::from_bytes(b"cottage"),
        cairn_version: "2026.09".to_owned(),
        target: LockTarget {
            edition: Edition::Java,
            mc_version: "1.21.4".to_owned(),
            data_version: 4189,
        },
        inputs: LockInputs::zero(),
        resolved_ir_hash: HashHex::from_bytes(b"ir"),
        verified: true,
        member_version_sensitivity: vec![MemberSensitivity {
            id: "yard_water".to_owned(),
            reason: "cauldron split at 1.17".to_owned(),
        }],
        placements: vec![],
        walkways: vec![],
    }
}

#[test]
fn lockfile_roundtrips_through_yaml() {
    let lf = sample_lockfile();
    let body = serde_norway::to_string(&lf).expect("encode");
    let parsed: Lockfile = serde_norway::from_str(&body).expect("decode");
    assert_eq!(lf, parsed);
}

fn sample_lockfile_with_walkways() -> Lockfile {
    Lockfile {
        lock_schema_version: LOCK_SCHEMA_VERSION,
        walkways: vec![LockWalkway {
            site: SiteName::new("hamlet").expect("site"),
            from: WalkwayEndpoint {
                place: PlaceId::new("home1").expect("place"),
                port: PortId::new("entry").expect("port"),
            },
            to: WalkwayEndpoint {
                place: PlaceId::new("home2").expect("place"),
                port: PortId::new("entry").expect("port"),
            },
            path_material: "minecraft:gravel".to_owned(),
            origin: [5, 0, 8],
            dims: [16, 1, 1],
        }],
        ..sample_lockfile()
    }
}

#[test]
fn lockfile_with_walkways_roundtrips_through_yaml() {
    // `sample_lockfile()` leaves `walkways` empty, so its round trip never writes the section.
    let lf = sample_lockfile_with_walkways();
    let body = serde_norway::to_string(&lf).expect("encode");
    let parsed: Lockfile = serde_norway::from_str(&body).expect("decode");
    assert_eq!(lf, parsed);
    assert_eq!(parsed.walkways.len(), 1);
    let w = &parsed.walkways[0];
    assert_eq!(w.from.place.as_str(), "home1");
    assert_eq!(w.from.port.as_str(), "entry");
    assert_eq!(w.to.place.as_str(), "home2");
    assert_eq!(w.to.port.as_str(), "entry");
}

#[test]
fn lockfile_walkways_yaml_snapshot() {
    let body = serde_norway::to_string(&sample_lockfile_with_walkways()).expect("encode");
    insta::assert_snapshot!(body);
}

#[test]
fn lockfile_yaml_rejects_a_dotted_string_walkway_endpoint() {
    let body = format!(
        concat!(
            "source_hash: {zero}\ncairn_version: '2026.09'\n",
            "target:\n  edition: java\n  mc_version: '1.21.4'\n  data_version: 4189\n",
            "inputs:\n  registry_pack_hash: {zero}\n  constraint_catalog_hash: {zero}\n",
            "resolved_ir_hash: {zero}\nverified: true\nmember_version_sensitivity: []\n",
            "walkways:\n",
            "  - site: hamlet\n",
            "    from: home1.entry\n",
            "    to: home2.entry\n",
            "    path_material: 'minecraft:gravel'\n",
            "    origin: [5, 0, 8]\n",
            "    dims: [16, 1, 1]\n",
        ),
        zero = HashHex::ZERO_STR,
    );
    let err =
        serde_norway::from_str::<Lockfile>(&body).expect_err("legacy string walkway endpoint");
    let msg = err.to_string();
    assert!(
        msg.starts_with(
            "walkways[0].from: invalid type: string \"home1.entry\", expected a mapping with \
             `place` and `port`"
        ),
        "expected the field, the string and the shape it should have been, got: {msg}",
    );
}

#[test]
fn hash_parse_rejects_missing_prefix() {
    let err = HashHex::parse("deadbeef").expect_err("missing prefix");
    assert_eq!(err, HashParseError::MissingPrefix);
}

#[test]
fn hash_parse_rejects_wrong_length() {
    let err = HashHex::parse("sha256:dead").expect_err("short body");
    assert!(matches!(err, HashParseError::WrongLength { got: 4 }));
}

#[test]
fn hash_parse_rejects_non_hex_char() {
    let mut body = "0".repeat(64);
    body.replace_range(3..4, "z");
    let err = HashHex::parse(&format!("sha256:{body}")).expect_err("non hex");
    assert_eq!(
        err,
        HashParseError::NotLowerHexDigit {
            index: 3,
            found: 'z'
        },
    );
}

#[test]
fn hash_parse_rejects_upper_case_hex() {
    let mut body = "a".repeat(64);
    body.replace_range(5..6, "A");
    let err = HashHex::parse(&format!("sha256:{body}")).expect_err("upper case");
    assert_eq!(
        err,
        HashParseError::NotLowerHexDigit {
            index: 5,
            found: 'A'
        },
    );
    assert_eq!(
        err.to_string(),
        "hash hex body has `A` at index 5, which is not a lower-case hex digit",
    );
}

#[test]
fn a_hash_character_outside_ascii_is_quoted_escaped() {
    let body = format!("000\u{202e}{}", "0".repeat(58));
    let err = HashHex::parse(&format!("sha256:{body}")).expect_err("bidirectional control");
    assert_eq!(
        err.to_string(),
        r"hash hex body has `\u{202e}` at index 3, which is not a lower-case hex digit",
    );
}

#[test]
fn lockfile_yaml_with_bad_edition_is_rejected() {
    let body = format!(
        "source_hash: {zero}\ncairn_version: '2026.09'\ntarget:\n  edition: jav\n  mc_version: '1.21.4'\n  data_version: 4189\ninputs:\n  registry_pack_hash: {zero}\n  constraint_catalog_hash: {zero}\nresolved_ir_hash: {zero}\nverified: true\nmember_version_sensitivity: []\n",
        zero = HashHex::ZERO_STR,
    );
    let err = serde_norway::from_str::<Lockfile>(&body).expect_err("typo edition");
    assert_eq!(
        err.to_string(),
        "target.edition: unknown variant `jav`, expected `java` or `bedrock` at line 4 column 12",
    );
}

#[test]
fn lockfile_yaml_with_bad_hash_is_rejected() {
    let body = format!(
        "source_hash: not-a-hash\ncairn_version: '2026.09'\ntarget:\n  edition: java\n  mc_version: '1.21.4'\n  data_version: 4189\ninputs:\n  registry_pack_hash: {zero}\n  constraint_catalog_hash: {zero}\nresolved_ir_hash: {zero}\nverified: true\nmember_version_sensitivity: []\n",
        zero = HashHex::ZERO_STR,
    );
    let err = serde_norway::from_str::<Lockfile>(&body).expect_err("bad hash");
    assert_eq!(
        err.to_string(),
        "source_hash: hash is missing the `sha256:` prefix at line 1 column 14",
    );
}

#[test]
fn the_schema_version_is_the_first_thing_a_reader_sees() {
    let body = sample_lockfile().to_yaml().expect("encode");
    assert!(
        body.starts_with(&format!("lock_schema_version: {LOCK_SCHEMA_VERSION}\n")),
        "lockfile does not open with the schema version: {body:?}",
    );
}

#[test]
fn a_document_without_the_field_is_the_version_that_had_none() {
    let mut lf = sample_lockfile();
    lf.lock_schema_version = LOCK_SCHEMA_VERSION;
    let with_field = lf.to_yaml().expect("encode");
    let mut without_field = String::new();
    for line in with_field
        .lines()
        .filter(|line| !line.starts_with("lock_schema_version:"))
    {
        without_field.push_str(line);
        without_field.push('\n');
    }
    let parsed = Lockfile::from_yaml(&without_field).expect("decode a pre-version document");
    assert_eq!(parsed.lock_schema_version, LOCK_SCHEMA_VERSION);
    assert_eq!(parsed, lf);
}

#[test]
fn a_schema_from_the_future_is_refused_by_name() {
    let body = sample_lockfile().to_yaml().expect("encode").replace(
        &format!("lock_schema_version: {LOCK_SCHEMA_VERSION}"),
        "lock_schema_version: 99",
    );
    let err = Lockfile::from_yaml(&body).expect_err("a newer schema");
    assert!(
        matches!(
            err,
            LockError::UnsupportedSchemaVersion { found: 99, supported } if supported == LOCK_SCHEMA_VERSION
        ),
        "unexpected error: {err}",
    );
    let message = err.to_string();
    assert!(
        message.contains("99") && message.contains(&LOCK_SCHEMA_VERSION.to_string()),
        "the message should name both versions: {message}",
    );
}

/// A lockfile with every container populated, so a test can tamper with each one.
fn lockfile_with_every_container() -> Lockfile {
    Lockfile {
        placements: vec![LockPlacement {
            site: SiteName::new("hamlet").expect("site"),
            id: PlaceId::new("home1").expect("place"),
            def: "cottage".to_owned(),
            theme: "medieval".to_owned(),
            origin: [0, 0, 0],
            dims: [9, 5, 7],
        }],
        ..sample_lockfile_with_walkways()
    }
}

/// `body` with `attacker_controlled: yes` in the mapping at `path`; a numeric step indexes a
/// sequence.
fn tamper_at(body: &str, path: &[&str]) -> String {
    let mut doc: serde_norway::Value = serde_norway::from_str(body).expect("fixture parses");
    let mut cursor = &mut doc;
    for step in path {
        cursor = match step.parse::<usize>() {
            Ok(index) => cursor
                .as_sequence_mut()
                .and_then(|seq| seq.get_mut(index))
                .unwrap_or_else(|| panic!("no sequence entry at {step}")),
            Err(_) => cursor
                .as_mapping_mut()
                .and_then(|map| map.get_mut(step))
                .unwrap_or_else(|| panic!("no mapping key {step}")),
        };
    }
    let mapping = cursor.as_mapping_mut().expect("target is a mapping");
    mapping.insert(
        serde_norway::Value::String("attacker_controlled".to_owned()),
        serde_norway::Value::String("yes".to_owned()),
    );
    serde_norway::to_string(&doc).expect("re-encode")
}

#[test]
fn a_key_the_schema_does_not_declare_is_refused_wherever_it_sits() {
    // serde does not cascade `deny_unknown_fields`, so every container is listed here.
    let base = lockfile_with_every_container()
        .to_yaml()
        .expect("encode fixture");
    Lockfile::from_yaml(&base).expect("the untampered document still reads");

    let containers: &[(&str, &[&str])] = &[
        ("Lockfile", &[]),
        ("LockTarget", &["target"]),
        ("LockInputs", &["inputs"]),
        ("MemberSensitivity", &["member_version_sensitivity", "0"]),
        ("LockPlacement", &["placements", "0"]),
        ("LockWalkway", &["walkways", "0"]),
        ("WalkwayEndpoint", &["walkways", "0", "from"]),
    ];
    for (label, path) in containers {
        let body = tamper_at(&base, path);
        assert_ne!(
            body, base,
            "{label}: the fixture did not tamper with anything"
        );
        let Err(err) = Lockfile::from_yaml(&body) else {
            panic!("an unknown key inside {label} was accepted");
        };
        let message = err.to_string();
        assert!(
            message.contains("attacker_controlled"),
            "{label}: the error should name the key it refused: {message}",
        );
    }
}

#[test]
fn a_newer_schema_is_recognised_even_when_it_brings_new_keys() {
    let base = sample_lockfile().to_yaml().expect("encode");
    let body = base.replace(
        &format!("lock_schema_version: {LOCK_SCHEMA_VERSION}"),
        "lock_schema_version: 99\nfuture_only_key: 7",
    );
    assert_ne!(body, base, "the fixture did not change anything");
    let err = Lockfile::from_yaml(&body).expect_err("a newer schema");
    assert!(
        matches!(err, LockError::UnsupportedSchemaVersion { found: 99, .. }),
        "a newer schema must be reported as newer, not as malformed: {err}",
    );
}

#[test]
fn an_encoded_lockfile_ends_with_a_newline() {
    // `member_version_sensitivity` is written last, so both its empty and full shapes are tried.
    let mut without = sample_lockfile();
    without.member_version_sensitivity.clear();
    for (label, lf) in [
        ("empty trailing sequence", without),
        ("populated trailing sequence", sample_lockfile()),
    ] {
        let body = lf.to_yaml().expect("encode");
        assert!(
            body.ends_with('\n'),
            "{label} does not end with a newline: {body:?}"
        );
        assert!(
            !body.ends_with("\n\n"),
            "{label} gained a blank line: {body:?}",
        );
    }
}

#[test]
fn sample_lockfile_yaml_snapshot() {
    let body = serde_norway::to_string(&sample_lockfile()).expect("encode");
    insta::assert_snapshot!(body);
}

const SOURCE: &str = "struct hut size=3x3\n";

/// An empty directory of the test's own under the integration tests' scratch space.
fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("lock-reading")
        .join(name);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("clear scratch dir");
    }
    std::fs::create_dir_all(&dir).expect("create scratch dir");
    dir
}

/// [`lockfile_with_every_container`] written for [`SOURCE`].
fn lock_for_source() -> Lockfile {
    Lockfile {
        source_hash: hash_source(SOURCE),
        ..lockfile_with_every_container()
    }
}

/// `lock` as the YAML a compile writes.
fn body(lock: &Lockfile) -> String {
    lock.to_yaml().expect("encode")
}

fn read_as(source_unchanged: bool, refused_identifier: Option<IdError>) -> LockReading {
    LockReading::Read {
        target: sample_lockfile().target,
        verified: true,
        source_unchanged,
        cairn_version: "2026.09".to_owned(),
        refused_identifier,
    }
}

/// The refusal of the `site: a/b` [`with_refused_site`] writes.
fn refused_site() -> IdError {
    IdError::ForbiddenChar {
        ident: "a/b".to_owned(),
        ch: '/',
    }
}

/// `body` with each `site` one the identifier rule refuses.
fn with_refused_site(body: &str) -> String {
    let refused = body.replace("site: hamlet", "site: a/b");
    assert_ne!(refused, body, "premise: the lock records `site: hamlet`");
    refused
}

/// `body` with the line `field: value` written in place of the one it records for `field`.
fn with_field(body: &str, field: &str, value: &str) -> String {
    let prefix = format!("{field}: ");
    let mut found = false;
    let lines: Vec<String> = body
        .lines()
        .map(|line| match line.strip_prefix(prefix.as_str()) {
            Some(_) => {
                found = true;
                format!("{prefix}{value}")
            }
            None => line.to_owned(),
        })
        .collect();
    assert!(found, "premise: the lock records `{field}`");
    lines.join("\n") + "\n"
}

fn invalid(error: &str) -> LockReading {
    LockReading::Unreadable {
        kind: UnreadableKind::Invalid,
        error: error.to_owned(),
    }
}

#[test]
fn a_lock_reports_its_target_and_whether_the_source_still_hashes_to_it() {
    let body = body(&lock_for_source());
    assert_eq!(LockReading::from_body(&body, SOURCE), read_as(true, None));
    let edited = format!("{SOURCE}  floor mat_slot=a\n");
    assert_eq!(LockReading::from_body(&body, &edited), read_as(false, None));
}

#[test]
fn a_lock_file_reads_as_its_text_does() {
    let path = scratch("file").join("s.crn.lock");
    std::fs::write(&path, body(&lock_for_source())).expect("write lock");
    assert_eq!(LockReading::of(&path, SOURCE), read_as(true, None));
}

#[test]
fn a_lock_recording_verified_false_reads_as_not_verified() {
    let lock = Lockfile {
        verified: false,
        ..lock_for_source()
    };
    assert_eq!(
        LockReading::from_body(&body(&lock), SOURCE),
        LockReading::Read {
            target: sample_lockfile().target,
            verified: false,
            source_unchanged: true,
            cairn_version: "2026.09".to_owned(),
            refused_identifier: None,
        },
    );
}

#[test]
fn a_lock_this_build_writes_reads_back() {
    let lock = Lockfile {
        cairn_version: CAIRN_VERSION.to_owned(),
        ..lock_for_source()
    };
    assert_eq!(
        LockReading::from_body(&body(&lock), SOURCE),
        LockReading::Read {
            target: sample_lockfile().target,
            verified: true,
            source_unchanged: true,
            cairn_version: CAIRN_VERSION.to_owned(),
            refused_identifier: None,
        },
    );
}

#[test]
fn no_file_at_the_path_reads_as_missing() {
    let path = scratch("missing").join("s.crn.lock");
    assert_eq!(LockReading::of(&path, SOURCE), LockReading::Missing);
}

#[test]
fn an_empty_path_names_no_file_and_reads_as_missing() {
    assert_eq!(LockReading::of(Path::new(""), SOURCE), LockReading::Missing);
    assert!(
        matches!(LockfileRead::from_path(Path::new("")), Ok(None)),
        "a compile reading it finds no lock either",
    );
}

#[test]
fn a_path_through_a_directory_that_is_not_there_reads_as_missing() {
    let dir = scratch("no-directory");
    assert_eq!(
        LockReading::of(&dir.join("absent").join("s.crn.lock"), SOURCE),
        LockReading::Missing,
    );
    let file = dir.join("s.crn");
    std::fs::write(&file, SOURCE).expect("write source");
    assert_eq!(
        LockReading::of(&file.join("s.crn.lock"), SOURCE),
        LockReading::Missing,
        "a file where the path needs a directory",
    );
}

#[test]
fn a_newer_schema_reads_as_newer_whatever_else_it_holds() {
    let body = body(&lock_for_source()).replace(
        &format!("lock_schema_version: {LOCK_SCHEMA_VERSION}"),
        "lock_schema_version: 99\nfuture_only_key: 7",
    );
    assert_eq!(
        LockReading::from_body(&body, SOURCE),
        LockReading::NewerSchema {
            lock_schema_version: 99,
            supported: LOCK_SCHEMA_VERSION,
        },
    );
}

#[test]
fn a_document_the_schema_refuses_reads_as_unreadable_with_the_cause() {
    let body = tamper_at(&body(&lock_for_source()), &["target"]);
    assert_eq!(
        LockReading::from_body(&body, SOURCE),
        invalid(
            "lockfile YAML: target: unknown field `attacker_controlled`, expected one of \
             `edition`, `mc_version`, `data_version` at line 8 column 3"
        ),
    );
}

/// `body` with the node at `path` replaced by the string `x`, and the line and column of that `x`
/// when it is not the whole document; a numeric step indexes a sequence.
fn string_at(body: &str, path: &[&str]) -> (String, Option<(usize, usize)>) {
    let mut doc: serde_norway::Value = serde_norway::from_str(body).expect("fixture parses");
    let mut cursor = &mut doc;
    for step in path {
        cursor = match step.parse::<usize>() {
            Ok(index) => cursor
                .as_sequence_mut()
                .and_then(|seq| seq.get_mut(index))
                .unwrap_or_else(|| panic!("no sequence entry at {step}")),
            Err(_) => cursor
                .as_mapping_mut()
                .and_then(|map| map.get_mut(step))
                .unwrap_or_else(|| panic!("no mapping key {step}")),
        };
    }
    *cursor = serde_norway::Value::String("x".to_owned());
    let text = serde_norway::to_string(&doc).expect("re-encode");
    let at: Vec<(usize, usize)> = text
        .lines()
        .enumerate()
        .filter(|(_, line)| line.ends_with(": x") || line.trim_start() == "- x")
        .map(|(row, line)| (row + 1, line.len()))
        .collect();
    let at = match (path, at.as_slice()) {
        ([], []) => None,
        ([_, ..], [at]) => Some(*at),
        _ => panic!("premise: the fixture holds no other `x`, found {at:?} in {text}"),
    };
    (text, at)
}

#[test]
fn a_string_where_a_mapping_goes_is_refused_naming_the_keys_it_should_have() {
    let body = body(&lock_for_source());
    for (path, field, expected) in [
        (&[][..], "", "a lockfile document"),
        (
            &["target"],
            "target: ",
            "a mapping with `edition`, `mc_version` and `data_version`",
        ),
        (
            &["inputs"],
            "inputs: ",
            "a mapping with `registry_pack_hash` and `constraint_catalog_hash`",
        ),
        (
            &["member_version_sensitivity", "0"],
            "member_version_sensitivity[0]: ",
            "a mapping with `id` and `reason`",
        ),
        (
            &["placements", "0"],
            "placements[0]: ",
            "a mapping with `site`, `id`, `def`, `theme`, `origin` and `dims`",
        ),
        (
            &["walkways", "0"],
            "walkways[0]: ",
            "a mapping with `site`, `from`, `to`, `path_material`, `origin` and `dims`",
        ),
        (
            &["walkways", "0", "from"],
            "walkways[0].from: ",
            "a mapping with `place` and `port`",
        ),
    ] {
        let (doc, at) = string_at(&body, path);
        let at = at
            .map(|(line, column)| format!(" at line {line} column {column}"))
            .unwrap_or_default();
        let refusal = format!("{field}invalid type: string \"x\", expected {expected}{at}");
        // Each reader keeps its own copy of the words: `from_body` reports the probe's,
        // `from_yaml` the version probe's for a document that is no mapping, and `from_str` the
        // strict schema's.
        assert_eq!(
            LockReading::from_body(&doc, SOURCE),
            invalid(&format!("lockfile YAML: {refusal}")),
            "{path:?}",
        );
        assert_eq!(
            Lockfile::from_yaml(&doc).expect_err("refused").to_string(),
            format!("lockfile YAML: {refusal}"),
            "{path:?}",
        );
        assert_eq!(
            serde_norway::from_str::<Lockfile>(&doc)
                .expect_err("refused")
                .to_string(),
            refusal,
            "{path:?}",
        );
    }
}

#[test]
fn a_schema_version_of_0_names_no_revision_and_is_refused() {
    let body = with_field(&body(&lock_for_source()), "lock_schema_version", "0");
    assert_refused_at(
        &body,
        "lock_schema_version",
        (1, 22),
        "invalid value: integer `0`, expected a whole `lock_schema_version` from 1 to 4294967295",
    );
    assert_eq!(
        serde_norway::from_str::<Lockfile>(&body)
            .expect_err("the schema refuses 0 without the gate")
            .to_string(),
        "lock_schema_version: invalid value: integer `0`, expected a whole `lock_schema_version` \
         from 1 to 4294967295 at line 1 column 22",
    );
}

#[test]
fn a_cairn_version_that_is_no_release_is_refused() {
    let body = with_field(
        &body(&lock_for_source()),
        "cairn_version",
        r#""x\nsemantic-sensitive:      fake""#,
    );
    assert_eq!(
        LockReading::from_body(&body, SOURCE),
        invalid(
            "lockfile YAML: cairn_version: invalid value: string \"x\\nsemantic-sensitive:      \
             fake\", expected a `cairn_version` naming a Cairn release, `YYYY.M` or \
             `YYYY.M.PATCH` at line 3 column 16"
        ),
    );
    for (escape, quoted) in [
        ("2026.11.0-dev", "2026.11.0-dev"),
        ("2026.13.0", "2026.13.0"),
        ("v2026.11.0", "v2026.11.0"),
        ("", ""),
        (r"2026.1 ", "2026.1 "),
        (r"2026.1\n", r"2026.1\n"),
        (r"2026.1\n\n", r"2026.1\n\n"),
        (r"2026.1\r", r"2026.1\r"),
        (r"2026.1\N", r"2026.1\u{85}"),
        (r"2026.1\L", r"2026.1\u{2028}"),
    ] {
        let body = with_field(&body, "cairn_version", &format!("\"{escape}\""));
        assert_eq!(
            LockReading::from_body(&body, SOURCE),
            invalid(&format!(
                "lockfile YAML: cairn_version: invalid value: string \"{quoted}\", expected a \
                 `cairn_version` naming a Cairn release, `YYYY.M` or `YYYY.M.PATCH` at line 3 \
                 column 16"
            )),
            "{escape}",
        );
    }
}

/// The lock for [`SOURCE`] with its `mc_version` written as the YAML double-quoted `label`.
fn with_mc_version(label: &str) -> String {
    let lock = body(&lock_for_source());
    let body = lock.replace("mc_version: 1.21.4", &format!("mc_version: \"{label}\""));
    assert_ne!(body, lock, "premise: the lock records `mc_version: 1.21.4`");
    body
}

/// The reading of a lock whose `mc_version`, quoted as the message quotes it, is refused.
fn refused_mc_version(quoted: &str) -> LockReading {
    invalid(&format!(
        "lockfile YAML: target.mc_version: invalid value: string \"{quoted}\", expected an \
         `mc_version` of printable ASCII characters, such as `1.21.4` at line 6 column 15"
    ))
}

#[test]
fn an_mc_version_that_breaks_or_controls_its_line_is_refused() {
    assert_eq!(
        LockReading::from_body(&with_mc_version(r"1.21.4\nfake: row"), SOURCE),
        refused_mc_version(r"1.21.4\nfake: row"),
    );
    for (escape, quoted) in [
        (r"\r", r"\r"),
        (r"\t", r"\t"),
        (r"\e", r"\u{1b}"),
        (r"\x7f", r"\u{7f}"),
        (r"\N", r"\u{85}"),
        (r"\L", r"\u{2028}"),
        (r"\P", r"\u{2029}"),
    ] {
        assert_eq!(
            LockReading::from_body(&with_mc_version(&format!("1.21.4{escape}")), SOURCE),
            refused_mc_version(&format!("1.21.4{quoted}")),
            "{escape}",
        );
    }
}

#[test]
fn an_empty_mc_version_is_refused() {
    assert_eq!(
        LockReading::from_body(&with_mc_version(""), SOURCE),
        refused_mc_version(""),
    );
}

#[test]
fn an_mc_version_of_printable_ascii_from_the_space_to_the_tilde_is_read() {
    assert_eq!(
        LockReading::from_body(&with_mc_version(" 1.21.5-pre1~"), SOURCE),
        LockReading::Read {
            target: LockTarget {
                mc_version: " 1.21.5-pre1~".to_owned(),
                ..sample_lockfile().target
            },
            verified: true,
            source_unchanged: true,
            cairn_version: "2026.09".to_owned(),
            refused_identifier: None,
        },
    );
}

#[test]
fn an_mc_version_outside_printable_ascii_is_refused() {
    // A bidirectional control reorders the row a terminal shows, and the others hide what the
    // label really spells.
    for (escape, quoted) in [
        (
            r"\u202E)deifirev ton(\u202C",
            r"\u{202e})deifirev ton(\u{202c}",
        ),
        (r"\u2066", r"\u{2066}"),
        (r"\u200B", r"\u{200b}"),
        (r"\uFEFF", r"\u{feff}"),
        (r"\u00A0", r"\u{a0}"),
        ("\u{ff11}", "\u{ff11}"),
    ] {
        assert_eq!(
            LockReading::from_body(&with_mc_version(&format!("1.21.4{escape}")), SOURCE),
            refused_mc_version(&format!("1.21.4{quoted}")),
            "{escape}",
        );
    }
}

#[test]
fn a_hash_in_upper_case_is_refused_though_it_names_the_same_digest() {
    let lock = body(&lock_for_source());
    let digest = hash_source(SOURCE);
    let upper = format!(
        "sha256:{}",
        digest.as_str().trim_start_matches("sha256:").to_uppercase()
    );
    let (index, found) = upper
        .trim_start_matches("sha256:")
        .char_indices()
        .find(|(_, c)| c.is_ascii_alphabetic())
        .expect("premise: the digest has a letter");
    assert_eq!(
        LockReading::from_body(&lock.replace(digest.as_str(), &upper), SOURCE),
        invalid(&format!(
            "lockfile YAML: source_hash: hash hex body has `{found}` at index {index}, which is \
             not a lower-case hex digit at line 2 column 14"
        )),
    );
}

/// `body` with the one place it holds `from` written as `to`.
fn with_text(body: &str, from: &str, to: &str) -> String {
    assert_eq!(
        body.matches(from).count(),
        1,
        "premise: the lock holds {from:?} once"
    );
    body.replace(from, to)
}

/// Asserts that the reading `cairn info` reports and the strict schema both refuse `body` for
/// `refusal` of its value at `field`, which starts at `line` and `column`.
fn assert_refused_at(body: &str, field: &str, (line, column): (usize, usize), refusal: &str) {
    let error = format!("lockfile YAML: {field}: {refusal} at line {line} column {column}");
    assert_eq!(
        LockReading::from_body(body, SOURCE),
        invalid(&error),
        "reading"
    );
    assert_eq!(
        Lockfile::from_yaml(body).expect_err("refused").to_string(),
        error,
        "schema",
    );
}

#[test]
fn a_refused_hash_is_named_by_its_field_and_position() {
    let lock = body(&lock_for_source());
    let digits = format!("5z{}", "0".repeat(62));
    for (key, field, at) in [
        ("source_hash", "source_hash", (2, 14)),
        ("  registry_pack_hash", "inputs.registry_pack_hash", (9, 23)),
        (
            "  constraint_catalog_hash",
            "inputs.constraint_catalog_hash",
            (10, 28),
        ),
        ("resolved_ir_hash", "resolved_ir_hash", (11, 19)),
    ] {
        for (value, refusal) in [
            (
                format!("sha256:{digits}"),
                "hash hex body has `z` at index 1, which is not a lower-case hex digit",
            ),
            (digits.clone(), "hash is missing the `sha256:` prefix"),
            (
                "5".to_owned(),
                "invalid type: integer `5`, expected a hash, `sha256:` and 64 lower-case hex digits",
            ),
            (
                "[]".to_owned(),
                "invalid type: sequence, expected a hash, `sha256:` and 64 lower-case hex digits",
            ),
        ] {
            assert_refused_at(&with_field(&lock, key, &value), field, at, refusal);
        }
    }
}

#[test]
fn a_number_the_lock_cannot_hold_is_refused_saying_what_the_field_holds() {
    let lock = body(&lock_for_source());
    let schema = "a whole `lock_schema_version` from 1 to 4294967295";
    let data_version = "a whole `data_version` from -2147483648 to 2147483647";
    for (key, field, at, value, refusal) in [
        (
            "lock_schema_version",
            "lock_schema_version",
            (1, 22),
            "\"1\"",
            format!("invalid type: string \"1\", expected {schema}"),
        ),
        (
            "lock_schema_version",
            "lock_schema_version",
            (1, 22),
            "-1",
            format!("invalid value: integer `-1`, expected {schema}"),
        ),
        (
            "lock_schema_version",
            "lock_schema_version",
            (1, 22),
            "4294967296",
            format!("invalid value: integer `4294967296`, expected {schema}"),
        ),
        (
            "lock_schema_version",
            "lock_schema_version",
            (1, 22),
            "1.0",
            format!("invalid type: floating point `1.0`, expected {schema}"),
        ),
        (
            "lock_schema_version",
            "lock_schema_version",
            (1, 22),
            "~",
            format!("invalid type: null, expected {schema}"),
        ),
        (
            "  data_version",
            "target.data_version",
            (7, 17),
            "\"4189\"",
            format!("invalid type: string \"4189\", expected {data_version}"),
        ),
        (
            "  data_version",
            "target.data_version",
            (7, 17),
            "2147483648",
            format!("invalid value: integer `2147483648`, expected {data_version}"),
        ),
        (
            "  data_version",
            "target.data_version",
            (7, 17),
            "-2147483649",
            format!("invalid value: integer `-2147483649`, expected {data_version}"),
        ),
        (
            "  data_version",
            "target.data_version",
            (7, 17),
            "100000000000000000000",
            format!("invalid value: integer `100000000000000000000`, expected {data_version}"),
        ),
    ] {
        assert_refused_at(&with_field(&lock, key, value), field, at, &refusal);
    }
}

#[test]
fn an_origin_or_dims_that_is_not_three_whole_numbers_is_refused_at_its_value() {
    let lock = body(&lock_for_source());
    let coordinate = "a whole number from -2147483648 to 2147483647";
    let extent = "a whole number from 0 to 4294967295";
    let placement_origin = "  origin:\n  - 0\n  - 0\n  - 0\n";
    let placement_dims = "  dims:\n  - 9\n  - 5\n  - 7\n";
    for (from, to, field, at, refusal) in [
        (
            placement_origin,
            "  origin:\n  - 0\n  - x\n  - 0\n",
            "placements[0].origin[1]",
            (23, 5),
            format!("invalid type: string \"x\", expected {coordinate}"),
        ),
        (
            placement_origin,
            "  origin:\n  - 0\n  - 2147483648\n  - 0\n",
            "placements[0].origin[1]",
            (23, 5),
            format!("invalid value: integer `2147483648`, expected {coordinate}"),
        ),
        (
            placement_dims,
            "  dims:\n  - 9\n  - -5\n  - 7\n",
            "placements[0].dims[1]",
            (27, 5),
            format!("invalid value: integer `-5`, expected {extent}"),
        ),
        (
            placement_dims,
            "  dims: [9, 5]\n",
            "placements[0].dims",
            (25, 9),
            "invalid length 2, expected `dims` of three whole numbers".to_owned(),
        ),
        (
            placement_dims,
            "  dims: [9, 5, 7, 1]\n",
            "placements[0].dims",
            (25, 9),
            "invalid length 4, expected `dims` of three whole numbers".to_owned(),
        ),
        (
            "  origin:\n  - 5\n  - 0\n  - 8\n",
            "  origin: x\n",
            "walkways[0].origin",
            (38, 11),
            "invalid type: string \"x\", expected an `origin` of three whole numbers".to_owned(),
        ),
        (
            "  dims:\n  - 16\n  - 1\n  - 1\n",
            "  dims: ~\n",
            "walkways[0].dims",
            (42, 9),
            "invalid type: null, expected `dims` of three whole numbers".to_owned(),
        ),
    ] {
        assert_refused_at(&with_text(&lock, from, to), field, at, &refusal);
    }
}

#[test]
fn an_edition_that_is_no_name_is_refused_naming_both_editions() {
    let lock = body(&lock_for_source());
    for (value, refusal) in [
        ("jav", "unknown variant `jav`, expected `java` or `bedrock`"),
        (
            "[java]",
            "invalid type: sequence, expected `java` or `bedrock`",
        ),
        (
            "{java: 1}",
            "invalid type: map, expected `java` or `bedrock`",
        ),
        ("~", "invalid type: null, expected `java` or `bedrock`"),
    ] {
        assert_refused_at(
            &with_field(&lock, "  edition", value),
            "target.edition",
            (5, 12),
            refusal,
        );
    }
}

#[test]
fn a_tag_decides_what_kind_of_value_a_number_field_holds() {
    let lock = body(&lock_for_source());
    let schema = "a whole `lock_schema_version` from 1 to 4294967295";
    let data_version = "a whole `data_version` from -2147483648 to 2147483647";
    for (key, field, at, value, refusal) in [
        (
            "lock_schema_version",
            "lock_schema_version",
            (1, 22),
            "!!str 1",
            format!("invalid type: string \"1\", expected {schema}"),
        ),
        (
            "lock_schema_version",
            "lock_schema_version",
            (1, 22),
            "!!str 5",
            format!("invalid type: string \"5\", expected {schema}"),
        ),
        (
            "lock_schema_version",
            "lock_schema_version",
            (1, 22),
            "!foo 1",
            format!("invalid type: value tagged `!foo`, expected {schema}"),
        ),
        (
            "  data_version",
            "target.data_version",
            (7, 17),
            "!!float 4189",
            format!("invalid type: floating point `4189.0`, expected {data_version}"),
        ),
        (
            "  data_version",
            "target.data_version",
            (7, 17),
            "!foo 4189",
            format!("invalid type: value tagged `!foo`, expected {data_version}"),
        ),
    ] {
        assert_refused_at(&with_field(&lock, key, value), field, at, &refusal);
    }
    assert_refused_at(
        &with_text(
            &lock,
            "  origin:\n  - 5\n  - 0\n  - 8\n",
            "  origin: !foo [5, 0, 8]\n",
        ),
        "walkways[0].origin",
        (38, 11),
        "invalid type: value tagged `!foo`, expected an `origin` of three whole numbers",
    );
    assert_eq!(
        LockReading::from_body(&with_field(&lock, "  data_version", "!!int '4189'"), SOURCE),
        read_as(true, None),
    );
    assert_eq!(
        LockReading::from_body(
            &with_field(&lock, "lock_schema_version", "!!int \"5\""),
            SOURCE
        ),
        LockReading::NewerSchema {
            lock_schema_version: 5,
            supported: LOCK_SCHEMA_VERSION,
        },
    );
}

#[test]
fn a_number_at_either_end_of_its_range_is_read_as_written() {
    let lock = body(&lock_for_source());
    for (data_version, origin, dims) in [
        (i32::MAX, [i32::MIN, i32::MAX, 0], [0, u32::MAX, 0]),
        (i32::MIN, [i32::MAX, 0, i32::MIN], [u32::MAX, 0, 0]),
    ] {
        let written = with_field(&lock, "  data_version", &data_version.to_string());
        let written = with_text(
            &written,
            "  origin:\n  - 0\n  - 0\n  - 0\n",
            &format!("  origin: {origin:?}\n"),
        );
        let written = with_text(
            &written,
            "  dims:\n  - 9\n  - 5\n  - 7\n",
            &format!("  dims: {dims:?}\n"),
        );
        let read = Lockfile::from_yaml(&written).expect("both ends are in range");
        assert_eq!(read.target.data_version, data_version);
        assert_eq!(
            (read.placements[0].origin, read.placements[0].dims),
            (origin, dims)
        );
    }
    let negative_zero = with_text(
        &lock,
        "  dims:\n  - 9\n  - 5\n  - 7\n",
        "  dims: [-0, 5, 7]\n",
    );
    assert_eq!(
        Lockfile::from_yaml(&negative_zero)
            .expect("-0 is the whole number 0")
            .placements[0]
            .dims,
        [0, 5, 7],
    );
    assert_eq!(
        LockReading::from_body(
            &with_field(&lock, "lock_schema_version", &u32::MAX.to_string()),
            SOURCE
        ),
        LockReading::NewerSchema {
            lock_schema_version: u32::MAX,
            supported: LOCK_SCHEMA_VERSION,
        },
    );
}

/// `body` with `value` in place of the one that follows `before`, up to the end of its line, and
/// the line and column where it starts.
fn with_value_after(body: &str, before: &str, value: &str) -> (String, (usize, usize)) {
    assert_eq!(
        body.matches(before).count(),
        1,
        "premise: the lock holds {before:?} once"
    );
    let start = body.find(before).expect("checked above") + before.len();
    let end = start + body[start..].find('\n').expect("a line ends");
    let line = body[..start].matches('\n').count() + 1;
    let column = start - body[..start].rfind('\n').map_or(0, |at| at + 1) + 1;
    (
        format!("{}{value}{}", &body[..start], &body[end..]),
        (line, column),
    )
}

const HASH: &str = "a hash, `sha256:` and 64 lower-case hex digits";
const NAME: &str = "a name of ASCII letters, digits and `_`, other than `true` and `false`";

/// Each field that records a scalar other than a number: its path, what comes before its value in
/// [`lock_for_source`], and what a refusal says it holds.
const UNNUMBERED_FIELDS: [(&str, &str, &str); 20] = [
    ("source_hash", "\nsource_hash: ", HASH),
    (
        "cairn_version",
        "\ncairn_version: ",
        "a `cairn_version` naming a Cairn release, `YYYY.M` or `YYYY.M.PATCH`",
    ),
    ("target.edition", "\n  edition: ", "`java` or `bedrock`"),
    (
        "target.mc_version",
        "\n  mc_version: ",
        "an `mc_version` of printable ASCII characters, such as `1.21.4`",
    ),
    (
        "inputs.registry_pack_hash",
        "\n  registry_pack_hash: ",
        HASH,
    ),
    (
        "inputs.constraint_catalog_hash",
        "\n  constraint_catalog_hash: ",
        HASH,
    ),
    ("resolved_ir_hash", "\nresolved_ir_hash: ", HASH),
    ("member_version_sensitivity[0].id", "\n- id: ", "text"),
    (
        "member_version_sensitivity[0].reason",
        "\n  reason: ",
        "text",
    ),
    (
        "placements[0].site",
        "\nplacements:\n- site: ",
        "an identifier",
    ),
    ("placements[0].id", "\n  id: ", "an identifier"),
    ("placements[0].def", "\n  def: ", NAME),
    ("placements[0].theme", "\n  theme: ", NAME),
    ("walkways[0].site", "\nwalkways:\n- site: ", "an identifier"),
    (
        "walkways[0].from.place",
        "\n  from:\n    place: ",
        "an identifier",
    ),
    (
        "walkways[0].from.port",
        "place: home1\n    port: ",
        "an identifier",
    ),
    (
        "walkways[0].to.place",
        "\n  to:\n    place: ",
        "an identifier",
    ),
    (
        "walkways[0].to.port",
        "place: home2\n    port: ",
        "an identifier",
    ),
    (
        "walkways[0].path_material",
        "\n  path_material: ",
        "a block id, `namespace:path`, such as `minecraft:gravel`",
    ),
    ("verified", "\nverified: ", "`true` or `false`"),
];

#[test]
fn a_scalar_under_a_tag_of_the_documents_own_is_refused_saying_what_its_field_holds() {
    let lock = body(&lock_for_source());
    for (field, before, held) in UNNUMBERED_FIELDS {
        for (value, shown) in [
            ("!foo true", "!foo"),
            ("!bedrock", "!bedrock"),
            ("!<!foo> true", "!foo"),
            ("!<foo> java", "!<foo>"),
            ("!<foo> true", "!<foo>"),
        ] {
            let (tagged, at) = with_value_after(&lock, before, value);
            assert_refused_at(
                &tagged,
                field,
                at,
                &format!("invalid type: value tagged `{shown}`, expected {held}"),
            );
        }
    }
}

#[test]
fn a_text_field_holding_a_number_is_refused_tagged_or_not() {
    let lock = body(&lock_for_source());
    for (field, before, held) in UNNUMBERED_FIELDS {
        if held == HASH || matches!(field, "verified" | "target.edition") {
            continue;
        }
        for value in ["26.3", "5", "-5", "!!int 5", "!!float '26.3'"] {
            let (numbered, at) = with_value_after(&lock, before, value);
            assert_refused_at(
                &numbered,
                field,
                at,
                &format!("invalid type: number, not quoted text, expected {held}"),
            );
        }
    }
}

#[test]
fn a_text_field_reads_what_the_str_tag_or_quotes_make_text() {
    let lock = body(&lock_for_source());
    let written = with_field(&lock, "cairn_version", "!!str 2026.10");
    let written = with_field(&written, "  mc_version", "!!str 26.3");
    let written = with_field(&written, "  def", "\"null\"");
    let read = Lockfile::from_yaml(&written).expect("each is text");
    assert_eq!(
        (
            read.cairn_version.as_str(),
            read.target.mc_version.as_str(),
            read.placements[0].def.as_str(),
        ),
        ("2026.10", "26.3", "null"),
    );
}

#[test]
fn a_verified_that_is_no_boolean_is_refused() {
    let lock = body(&lock_for_source());
    for (value, refusal) in [
        (
            "\"true\"",
            "invalid type: string \"true\", expected `true` or `false`",
        ),
        (
            "!!str false",
            "invalid type: string \"false\", expected `true` or `false`",
        ),
        ("~", "invalid type: null, expected `true` or `false`"),
        ("1", "invalid type: integer `1`, expected `true` or `false`"),
    ] {
        assert_refused_at(
            &with_field(&lock, "verified", value),
            "verified",
            (12, 11),
            refusal,
        );
    }
}

#[test]
fn a_mapping_or_list_under_a_tag_of_the_documents_own_is_refused() {
    let lock = body(&lock_for_source());
    for tag in ["!foo", "!<foo>"] {
        let refusal = format!(
            "invalid type: value tagged `{tag}`, expected a value under no tag of the document's \
             own"
        );
        for (field, before) in [
            ("target", "\ntarget:"),
            ("inputs", "\ninputs:"),
            (
                "member_version_sensitivity",
                "\nmember_version_sensitivity:",
            ),
            ("placements", "\nplacements:"),
            ("walkways", "\nwalkways:"),
            ("walkways[0].from", "\n  from:"),
            ("walkways[0].to", "\n  to:"),
        ] {
            let (tagged, (line, column)) = with_value_after(&lock, before, &format!(" {tag}"));
            assert_refused_at(&tagged, field, (line, column + 1), &refusal);
        }
        let whole = format!("lockfile YAML: {refusal} at line 1 column 5");
        assert_eq!(
            LockReading::from_body(&format!("--- {tag}\n{lock}"), SOURCE),
            invalid(&whole),
        );
    }
}

#[test]
fn a_tag_directive_does_not_hide_a_tag_of_the_documents_own() {
    let lock = body(&lock_for_source());
    for (directive, tag) in [
        ("%TAG ! tag:example.com,2026:", "!foo"),
        ("%TAG  !e!\ttag:example.com,2026:", "!e!foo"),
        ("%TAG !! tag:example.com,2026:", "!!foo"),
    ] {
        for (field, before, value, held) in [
            (
                "target.edition",
                "\n  edition: ",
                " java",
                "`java` or `bedrock`",
            ),
            (
                "target",
                "\ntarget: ",
                "",
                "a value under no tag of the document's own",
            ),
        ] {
            let spaced = lock.replace("\ntarget:\n", "\ntarget: \n");
            let (tagged, (line, column)) =
                with_value_after(&spaced, before, &format!("{tag}{value}"));
            assert_refused_at(
                &format!("{directive}\n---\n{tagged}"),
                field,
                (line + 2, column),
                &format!(
                    "invalid type: value tagged `!<tag:example.com,2026:foo>`, expected {held}"
                ),
            );
        }
    }
}

#[test]
fn yamls_own_tags_are_read_however_they_are_written_and_text_may_look_like_a_tag() {
    let lock = body(&lock_for_source());
    let reason = "a !<b> and a %TAG ! c: d";
    let written = with_field(&lock, "  mc_version", "!<tag:yaml.org,2002:str> 26.3");
    let written = with_field(&written, "  data_version", "!y!int '4189'");
    let written = with_field(&written, "  reason", &format!("'{reason}'"));
    let read = Lockfile::from_yaml(&format!("%TAG !y! tag:yaml.org,2002:\n---\n{written}"))
        .expect("no tag is the document's own");
    assert_eq!(
        (
            read.target.mc_version.as_str(),
            read.target.data_version,
            read.member_version_sensitivity[0].reason.as_str(),
        ),
        ("26.3", 4189, reason),
    );
}

#[test]
fn a_path_that_cannot_be_read_as_a_file_reads_as_unreadable() {
    let dir = scratch("directory");
    assert_eq!(
        LockReading::of(&dir, SOURCE),
        LockReading::Unreadable {
            kind: UnreadableKind::Io,
            error: "lockfile I/O: a directory, not a file".to_owned(),
        },
    );
    let path = dir.join("s.crn.lock");
    std::fs::write(&path, b"verified: \xff\n").expect("write lock");
    assert_eq!(
        LockReading::of(&path, SOURCE),
        LockReading::Unreadable {
            kind: UnreadableKind::Io,
            error: "lockfile I/O: stream did not contain valid UTF-8".to_owned(),
        },
    );
}

#[test]
fn a_lock_refused_only_for_an_identifier_still_reports_its_target() {
    let body = with_refused_site(&body(&lock_for_source()));
    assert_eq!(
        LockReading::from_body(&body, SOURCE),
        read_as(true, Some(refused_site()))
    );
    assert_eq!(
        LockReading::from_body(&body, ""),
        read_as(false, Some(refused_site()))
    );
}

#[test]
fn an_identifier_holding_a_format_character_is_refused_and_quoted_escaped() {
    for (id, ch, message) in [
        (
            "ev\u{202e}il",
            '\u{202e}',
            "identifier `ev\\u{202e}il` contains forbidden character `\\u{202e}`",
        ),
        (
            "ev\u{200b}il",
            '\u{200b}',
            "identifier `ev\\u{200b}il` contains forbidden character `\\u{200b}`",
        ),
    ] {
        let body = body(&lock_for_source()).replace("site: hamlet", &format!("site: {id}"));
        let reading = LockReading::from_body(&body, SOURCE);
        let refused = IdError::ForbiddenChar {
            ident: id.to_owned(),
            ch,
        };
        assert_eq!(reading, read_as(true, Some(refused)));
        let carried = serde_json::to_value(&reading).expect("serialise");
        assert_eq!(carried["refused_identifier"], message);
    }
}

#[test]
fn a_def_or_theme_no_source_can_spell_is_refused_as_an_identifier() {
    let lock = body(&lock_for_source());
    for field in ["  def", "  theme"] {
        for (written, name, ch) in [
            (r#""d\u200b""#, "d\u{200b}", '\u{200b}'),
            (r#""d\nX""#, "d\nX", '\n'),
            (r#""t\u202e""#, "t\u{202e}", '\u{202e}'),
            ("a-b", "a-b", '-'),
            ("小屋", "小屋", '小'),
            ("5th", "5th", '5'),
        ] {
            let refused = IdError::ForbiddenChar {
                ident: name.to_owned(),
                ch,
            };
            assert_eq!(
                LockReading::from_body(&with_field(&lock, field, written), SOURCE),
                read_as(true, Some(refused)),
                "{field}: {written}",
            );
        }
        for name in ["true", "false"] {
            let refused = IdError::Boolean {
                ident: name.to_owned(),
            };
            assert_eq!(
                LockReading::from_body(&with_field(&lock, field, &format!("'{name}'")), SOURCE),
                read_as(true, Some(refused)),
                "{field}: {name}",
            );
        }
        assert_eq!(
            LockReading::from_body(&with_field(&lock, field, "''"), SOURCE),
            read_as(true, Some(IdError::Empty)),
            "{field}",
        );
    }
}

#[test]
fn a_path_material_that_is_no_block_id_is_refused() {
    let lock = body(&lock_for_source());
    for (written, quoted) in [
        (r#""x\u202e\n""#, r"x\u{202e}\n"),
        ("gravel", "gravel"),
        ("'minecraft:'", "minecraft:"),
        ("minecraft:gravel[axis=x]", "minecraft:gravel[axis=x]"),
        ("''", ""),
    ] {
        let refused = with_field(&lock, "  path_material", written);
        assert_eq!(
            LockReading::from_body(&refused, SOURCE),
            invalid(&format!(
                "lockfile YAML: walkways[0].path_material: invalid value: string \"{quoted}\", \
                 expected a block id, `namespace:path`, such as `minecraft:gravel` at line 37 \
                 column 18"
            )),
            "{written}",
        );
    }
}

#[test]
fn a_key_or_variant_the_schema_refuses_is_quoted_with_its_line_breaks_escaped() {
    let lock = body(&lock_for_source());
    let variant = with_field(
        &lock,
        "  edition",
        r#""java\nW_PREVIOUSLY_VERIFIED_TARGET: forged""#,
    );
    let key = format!("{lock}\"x\\nW_FORGED: row\\u202e\": 1\n");
    let [
        LockReading::Unreadable { error: variant, .. },
        LockReading::Unreadable { error: key, .. },
    ] = [&variant, &key].map(|body| LockReading::from_body(body, SOURCE))
    else {
        panic!("both documents are refused");
    };
    assert_eq!(
        [variant.as_str(), key.as_str()],
        [
            r"lockfile YAML: target.edition: unknown variant `java\nW_PREVIOUSLY_VERIFIED_TARGET: forged`, expected `java` or `bedrock` at line 5 column 12",
            r"lockfile YAML: unknown field `x\nW_FORGED: row\u{202e}`, expected one of `lock_schema_version`, `source_hash`, `cairn_version`, `target`, `inputs`, `resolved_ir_hash`, `verified`, `member_version_sensitivity`, `placements`, `walkways` at line 46 column 1",
        ],
    );
}

#[test]
fn a_lock_refused_only_for_an_identifier_reports_the_verified_it_records() {
    let lock = Lockfile {
        verified: false,
        ..lock_for_source()
    };
    assert_eq!(
        LockReading::from_body(&with_refused_site(&body(&lock)), SOURCE),
        LockReading::Read {
            target: sample_lockfile().target,
            verified: false,
            source_unchanged: true,
            cairn_version: "2026.09".to_owned(),
            refused_identifier: Some(refused_site()),
        },
    );
}

#[test]
fn what_else_is_wrong_with_a_lock_is_named_before_its_refused_identifier() {
    let mut doc: serde_norway::Value =
        serde_norway::from_str(&with_refused_site(&body(&lock_for_source()))).expect("parses");
    doc.as_mapping_mut()
        .expect("a mapping")
        .remove("target")
        .expect("premise: the lock records `target`");
    let body = serde_norway::to_string(&doc).expect("encode");
    assert_eq!(
        LockReading::from_body(&body, SOURCE),
        invalid("lockfile YAML: missing field `target`"),
    );
}

#[test]
fn a_reading_serialises_with_its_status_as_a_tag() {
    let json = |reading: &LockReading| serde_json::to_value(reading).expect("serialise");
    assert_eq!(
        json(&read_as(false, Some(refused_site()))),
        serde_json::json!({
            "status": "read",
            "target": { "edition": "java", "mc_version": "1.21.4", "data_version": 4189 },
            "verified": true,
            "source_unchanged": false,
            "cairn_version": "2026.09",
            "refused_identifier": "identifier `a/b` contains forbidden character `/`",
        }),
    );
    assert_eq!(
        json(&read_as(true, None)),
        serde_json::json!({
            "status": "read",
            "target": { "edition": "java", "mc_version": "1.21.4", "data_version": 4189 },
            "verified": true,
            "source_unchanged": true,
            "cairn_version": "2026.09",
        }),
    );
    assert_eq!(
        json(&LockReading::Missing),
        serde_json::json!({ "status": "missing" })
    );
    assert_eq!(
        json(&LockReading::NewerSchema {
            lock_schema_version: 2,
            supported: 1,
        }),
        serde_json::json!({ "status": "newer_schema", "lock_schema_version": 2, "supported": 1 }),
    );
    assert_eq!(
        json(&LockReading::Unreadable {
            kind: UnreadableKind::Io,
            error: "lockfile I/O: denied".to_owned(),
        }),
        serde_json::json!({ "status": "unreadable", "kind": "io", "error": "lockfile I/O: denied" }),
    );
    assert_eq!(
        json(&invalid("lockfile YAML: missing field `target`")),
        serde_json::json!({
            "status": "unreadable",
            "kind": "invalid",
            "error": "lockfile YAML: missing field `target`",
        }),
    );
}

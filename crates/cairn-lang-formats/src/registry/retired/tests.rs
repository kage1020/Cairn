use super::*;
use crate::registry::{builtin_pack, load_builtin_retired, parse_retired};

/// A table of `rows`, comma-joined, over the family `dye`, checked against the built-in packs.
fn parsed(rows: &str) -> Result<RetiredIndex, RetiredError> {
    parse_retired(
        &format!(
            r#"{{"schema_version": 1, "namespace": "minecraft",
                "families": {{"dye": ["white", "red"]}}, "retired": [{rows}]}}"#
        ),
        builtin_pack(Edition::Java),
        builtin_pack(Edition::Bedrock),
    )
}

#[test]
fn a_family_in_braces_stands_for_each_of_its_members_in_order() {
    let index = parsed(r#"{"id": "wool", "spellings": ["{dye}_wool", "short_grass", "tnt"]}"#)
        .expect("the table loads");
    assert_eq!(
        index.spellings_of("minecraft:wool").map(<[String]>::to_vec),
        Some(vec![
            "minecraft:white_wool".to_owned(),
            "minecraft:red_wool".to_owned(),
            "minecraft:short_grass".to_owned(),
            "minecraft:tnt".to_owned(),
        ]),
    );
    assert_eq!(index.spellings_of("minecraft:red_wool"), None);
}

#[test]
fn a_malformed_row_is_refused() {
    let id = || "minecraft:wool".to_owned();
    for (rows, fault) in [
        (
            r#"{"id": "wool", "spellings": ["{wood}_wool"]}"#,
            RetiredError::UnknownFamily {
                family: "wood".to_owned(),
            },
        ),
        (
            r#"{"id": "stone", "spellings": ["tnt"]}"#,
            RetiredError::Declared {
                id: "minecraft:stone".to_owned(),
                edition: Edition::Java,
                version: "1.20.4".to_owned(),
            },
        ),
        (
            r#"{"id": "standing_sign", "spellings": ["oak_sign"]}"#,
            RetiredError::Declared {
                id: "minecraft:standing_sign".to_owned(),
                edition: Edition::Bedrock,
                version: "1.21.0".to_owned(),
            },
        ),
        (
            r#"{"id": "wool", "spellings": ["{dye}_wol"]}"#,
            RetiredError::UndeclaredSpelling {
                id: id(),
                spelling: "minecraft:white_wol".to_owned(),
            },
        ),
        (
            r#"{"id": "wool", "spellings": []}"#,
            RetiredError::NoSpelling { id: id() },
        ),
        (
            r#"{"id": "wool", "spellings": ["tnt"]}, {"id": "minecraft:wool", "spellings": ["tnt"]}"#,
            RetiredError::DuplicateId { id: id() },
        ),
    ] {
        assert_eq!(parsed(rows).map(|_| ()), Err(fault), "{rows}");
    }
}

#[test]
fn a_newer_schema_is_refused_and_so_is_text_that_does_not_parse() {
    let parse = |text: &str| {
        parse_retired(
            text,
            builtin_pack(Edition::Java),
            builtin_pack(Edition::Bedrock),
        )
        .map(|_| ())
    };
    assert_eq!(
        parse(r#"{"schema_version": 2, "namespace": "minecraft", "retired": []}"#),
        Err(RetiredError::UnsupportedSchemaVersion {
            got: 2,
            supported: 1
        }),
    );
    assert_eq!(
        parse(r#"{"schema_version": 1, "retired": []}"#),
        Err(RetiredError::Parse {
            message: "missing field `namespace` at line 1 column 36".to_owned(),
        }),
    );
}

/// A refused id a pack's alias table also answers would have two answers, one of them unread.
#[test]
fn the_built_in_table_loads_and_shares_no_id_with_an_alias_group() {
    let index = load_builtin_retired().expect("the built-in table loads");
    let shared: Vec<&str> = index
        .ids()
        .filter(|id| {
            [Edition::Java, Edition::Bedrock]
                .iter()
                .any(|&edition| !builtin_pack(edition).aliases().spellings_of(id).is_empty())
        })
        .collect();
    assert_eq!(shared, [""; 0]);
}

//! `E_OUTPUT_NAME_COLLISION`: two scopes of one build that would write one file are reported as a
//! pair by `cairn check`, without a `--target`.

use cairn_lang_core::{
    DiagnosticCode, PlaceId, PortId, Severity, SiteName, WalkwayEndpoint, WalkwayScopeKey,
    walkway_artifact_stem,
};

use crate::common::{PRELUDE, codes, lowered, notes, of_code, one_of_code, slice};

#[test]
fn a_struct_and_a_place_of_one_name_collide() {
    let source = format!(
        "{PRELUDE}struct hut size=3x3\n  floor mat_slot=floor\n\n\
         site s:\n  place id=hut use=hut theme=plain at=origin\n"
    );
    let found = one_of_code(&source, DiagnosticCode::OutputNameCollision);
    assert_eq!(found.severity(), Severity::Error);
    assert_eq!(
        slice(&source, &found),
        "place id=hut use=hut theme=plain at=origin",
        "places are compared after structs, so the finding anchors on the place",
    );
    assert_eq!(
        found.primary,
        "`place id=hut` in site `s` would be written to the same file as `struct hut`",
    );
    let first = found.notes[0].span.clone().expect("the first note points");
    assert!(
        source[first].starts_with("struct hut"),
        "the first note points at the struct",
    );
    assert!(
        notes(&found)[1].contains("both would be written to `hut`"),
        "{:?}",
        notes(&found),
    );
}

/// A placement's file name leaves its site out.
#[test]
fn one_place_id_in_two_sites_collides() {
    let source = format!(
        "{PRELUDE}site a:\n  place id=home use=hut theme=plain at=origin\n\n\
         site b:\n  place id=home use=hut theme=plain at=origin\n"
    );
    let found = one_of_code(&source, DiagnosticCode::OutputNameCollision);
    assert_eq!(
        found.primary,
        "`place id=home` in site `b` would be written to the same file as `place id=home` in \
         site `a`",
    );
}

/// Some hosts fold case, and the verdict must not depend on the host.
#[test]
fn names_that_differ_only_in_case_collide() {
    let source = format!(
        "{PRELUDE}struct Hut size=3x3\n  floor mat_slot=floor\n\n\
         struct hut size=3x3\n  floor mat_slot=floor\n"
    );
    let found = one_of_code(&source, DiagnosticCode::OutputNameCollision);
    assert_eq!(
        found.primary,
        "`struct hut` would be written to the same file as `struct Hut`",
    );
    assert!(
        notes(&found)[1].contains("`Hut` and `hut` differ only in case"),
        "{:?}",
        notes(&found),
    );
}

/// A site placing `first` and then `second`, each quoted.
fn placed_pair(first: &str, second: &str) -> String {
    format!(
        "{PRELUDE}site s:\n  place id=\"{first}\" use=hut theme=plain at=origin\n  \
         place id=\"{second}\" use=hut theme=plain east_of=\"{first}\" gap=2\n"
    )
}

/// macOS files the two Unicode spellings of one name, as `é` or as `e` and an accent, as one.
#[test]
fn two_unicode_spellings_of_one_name_collide() {
    let source = placed_pair("caf\u{e9}", "cafe\u{301}");
    let found = one_of_code(&source, DiagnosticCode::OutputNameCollision);
    assert_eq!(
        found.primary,
        "`place id=cafe\u{301}` in site `s` would be written to the same file as `place \
         id=caf\u{e9}` in site `s`",
    );
    assert_eq!(
        notes(&found),
        [
            "`place id=caf\u{e9}` in site `s` is declared here",
            "`caf\u{e9}` and `cafe\u{301}` are one name in two Unicode spellings, `caf\\u{e9}` \
             and `cafe\\u{301}`, which makes them one file on the file systems macOS uses by \
             default; rename one, or spell both alike",
        ],
    );
}

/// Unicode case folding joins `σ` and `ς`, `É` and `e` with an accent, and `ß` and `ss`, which
/// NTFS keeps apart, so the note names no host.
#[test]
fn names_one_under_unicode_case_folding_collide_with_their_code_points_shown() {
    for (first, second, spelled) in [
        ("\u{3c3}x", "\u{3c2}x", "`\\u{3c3}x` and `\\u{3c2}x`"),
        (
            "CAF\u{c9}",
            "cafe\u{301}",
            "`CAF\\u{c9}` and `cafe\\u{301}`",
        ),
        ("stra\u{df}e", "strasse", "`stra\\u{df}e` and `strasse`"),
    ] {
        let found = one_of_code(
            &placed_pair(first, second),
            DiagnosticCode::OutputNameCollision,
        );
        assert_eq!(
            notes(&found),
            [
                format!("`place id={first}` in site `s` is declared here"),
                format!(
                    "`{first}` and `{second}`, {spelled}, are one name once Unicode case folding \
                     and normalization are applied, which a file system that ignores case may \
                     take for one file; rename one so they differ by more"
                ),
            ],
            "{first:?} and {second:?}",
        );
    }
}

#[test]
fn a_name_and_its_accented_spelling_are_two_files() {
    let source = format!(
        "{PRELUDE}site s:\n  place id=cafe use=hut theme=plain at=origin\n  \
         place id=\"caf\u{e9}\" use=hut theme=plain east_of=cafe gap=2\n"
    );
    assert_eq!(of_code(&source, DiagnosticCode::OutputNameCollision), []);
}

/// A walkway's name joins place and port with `_`, and ids may carry `_`.
#[test]
fn two_walkways_whose_names_flatten_alike_collide() {
    let source = "theme plain:\n  slot floor -> @oak_planks\n  slot wall -> @cobblestone\n\n\
         def one size=3x3:\n  floor id=floor mat_slot=floor\n  \
         walls id=walls class=outer mat_slot=wall height=3\n  door id=entry side=front at=center\n\n\
         def two size=3x3:\n  floor id=floor mat_slot=floor\n  \
         walls id=walls class=outer mat_slot=wall height=3\n  door id=y_entry side=front at=center\n\n\
         site s:\n  place id=x_y use=one theme=plain at=origin\n  \
         place id=x use=two theme=plain east_of=x_y gap=10\n  \
         place id=z use=one theme=plain east_of=x gap=10\n\n  \
         connect x_y.entry to z.entry path=@gravel\n  \
         connect x.y_entry to z.entry path=@gravel\n";
    let site = SiteName::new("s").expect("a site name");
    let end = |place: &str, port: &str| WalkwayEndpoint {
        place: PlaceId::new(place).expect("a place id"),
        port: PortId::new(port).expect("a port id"),
    };
    assert_eq!(
        walkway_artifact_stem(&site, &end("x_y", "entry"), &end("z", "entry")),
        walkway_artifact_stem(&site, &end("x", "y_entry"), &end("z", "entry")),
        "the fixture's two walkways must share a name for this test to mean anything",
    );
    let found = one_of_code(source, DiagnosticCode::OutputNameCollision);
    assert_eq!(
        slice(source, &found),
        "connect x.y_entry to z.entry path=@gravel"
    );
    assert_eq!(
        found.primary,
        "the walkway `x.y_entry ↔ z.entry` in site `s` would be written to the same file as the \
         walkway `x_y.entry ↔ z.entry` in site `s`",
    );
}

#[test]
fn a_scope_declared_twice_is_left_to_the_duplicate_codes() {
    let structs = format!(
        "{PRELUDE}struct hut size=3x3\n  floor mat_slot=floor\n\n\
         struct hut size=3x3\n  floor mat_slot=floor\n"
    );
    assert!(codes(&structs).contains(&"E_DUPLICATE_ITEM"));
    assert_eq!(of_code(&structs, DiagnosticCode::OutputNameCollision), []);

    let places = format!(
        "{PRELUDE}site s:\n  place id=home use=hut theme=plain at=origin\n  \
         place id=home use=hut theme=plain at=origin\n"
    );
    assert!(codes(&places).contains(&"E_DUPLICATE_PLACE_ID"));
    assert_eq!(of_code(&places, DiagnosticCode::OutputNameCollision), []);
}

#[test]
fn names_that_write_no_file_do_not_collide() {
    let def_and_struct = format!(
        "{PRELUDE}struct hut size=3x3\n  floor mat_slot=floor\n\n\
         site s:\n  place id=home use=hut theme=plain at=origin\n"
    );
    assert_eq!(
        of_code(&def_and_struct, DiagnosticCode::OutputNameCollision),
        []
    );

    let refused_place = format!(
        "{PRELUDE}struct home size=3x3\n  floor mat_slot=floor\n\n\
         site s:\n  place id=home use=nowhere theme=plain at=origin\n"
    );
    assert!(codes(&refused_place).contains(&"E_UNRESOLVED_PLACE_REF"));
    assert_eq!(
        of_code(&refused_place, DiagnosticCode::OutputNameCollision),
        []
    );
}

#[test]
fn the_finding_anchors_by_kind_not_by_source_order() {
    let source = format!(
        "{PRELUDE}site s:\n  place id=hut use=hut theme=plain at=origin\n\n\
         struct hut size=3x3\n  floor mat_slot=floor\n"
    );
    let found = one_of_code(&source, DiagnosticCode::OutputNameCollision);
    assert_eq!(
        slice(&source, &found),
        "place id=hut use=hut theme=plain at=origin"
    );
    let first = found.notes[0].span.clone().expect("the first note points");
    assert!(
        first.start > found.span.start && source[first].starts_with("struct hut"),
        "the note points forward, at the struct",
    );
}

#[test]
fn a_scope_declared_twice_beside_a_third_is_reported_once() {
    let structs = format!(
        "{PRELUDE}struct Hut size=3x3\n  floor mat_slot=floor\n\n\
         struct hut size=3x3\n  floor mat_slot=floor\n\n\
         struct hut size=3x3\n  floor mat_slot=floor\n"
    );
    let struct_then_places = format!(
        "{PRELUDE}struct hut size=3x3\n  floor mat_slot=floor\n\n\
         site s:\n  place id=hut use=hut theme=plain at=origin\n  \
         place id=hut use=hut theme=plain at=origin\n"
    );
    let two_sites = format!(
        "{PRELUDE}site a:\n  place id=home use=hut theme=plain at=origin\n\n\
         site b:\n  place id=home use=hut theme=plain at=origin\n  \
         place id=home use=hut theme=plain at=origin\n"
    );
    let shapes = [
        (&structs, "E_DUPLICATE_ITEM"),
        (&struct_then_places, "E_DUPLICATE_PLACE_ID"),
        (&two_sites, "E_DUPLICATE_PLACE_ID"),
    ];
    for (source, duplicate) in shapes {
        assert!(codes(source).contains(&duplicate), "{source}");
    }
    let counts: Vec<usize> = shapes
        .iter()
        .map(|(source, _)| of_code(source, DiagnosticCode::OutputNameCollision).len())
        .collect();
    assert_eq!(counts, [1, 1, 1], "one finding per shape");
}

/// Lowering drops the reversed row as `W_DUPLICATE_WALKWAY`, so its name is never written.
#[test]
fn a_reversed_duplicate_connect_is_one_walkway() {
    let source = format!(
        "{PRELUDE}struct s_walkway_b_entry__a_entry size=3x3\n  floor mat_slot=floor\n\n\
         site s:\n  place id=a use=hut theme=plain at=origin\n  \
         place id=b use=hut theme=plain east_of=a gap=4\n  \
         connect a.entry to b.entry path=@gravel\n  \
         connect b.entry to a.entry path=@gravel\n"
    );
    assert_eq!(of_code(&source, DiagnosticCode::OutputNameCollision), []);
    let ir = lowered(&source);
    let written: Vec<&str> = ir.structures.keys().map(String::as_str).collect();
    assert_eq!(
        written,
        [
            "struct::s_walkway_b_entry__a_entry",
            "site::s::a",
            "site::s::b",
            "walkway::s::a.entry__b.entry",
        ],
        "lowering writes one walkway, named after the first row",
    );
    let stems: Vec<String> = ir.structures.keys().map(|k| ir.artifact_stem(k)).collect();
    assert_eq!(
        stems,
        [
            "s_walkway_b_entry__a_entry",
            "a",
            "b",
            "s_walkway_a_entry__b_entry",
        ],
    );
}

#[test]
fn a_place_of_a_sizeless_def_does_not_collide() {
    let source = format!(
        "{PRELUDE}def bare:\n  floor mat_slot=floor\n\n\
         struct hut size=3x3\n  floor mat_slot=floor\n\n\
         site s:\n  place id=hut use=bare theme=plain at=origin\n"
    );
    assert_eq!(of_code(&source, DiagnosticCode::OutputNameCollision), []);
    let ir = lowered(&source);
    let written: Vec<&str> = ir.structures.keys().map(String::as_str).collect();
    assert_eq!(written, ["struct::hut"]);
}

#[test]
fn a_sizeless_struct_does_not_collide() {
    let source = format!(
        "{PRELUDE}struct hut\n  floor mat_slot=floor\n\n\
         site s:\n  place id=hut use=hut theme=plain at=origin\n"
    );
    assert_eq!(of_code(&source, DiagnosticCode::OutputNameCollision), []);
    let ir = lowered(&source);
    let written: Vec<&str> = ir.structures.keys().map(String::as_str).collect();
    assert_eq!(written, ["site::s::hut"]);
}

#[test]
fn a_walkway_to_a_dropped_placement_does_not_collide() {
    let source = format!(
        "{PRELUDE}def bare:\n  floor mat_slot=floor\n  door id=entry side=front at=center\n\n\
         struct s_walkway_a_entry__b_entry size=3x3\n  floor mat_slot=floor\n\n\
         site s:\n  place id=b use=hut theme=plain at=origin\n  \
         place id=a use=bare theme=plain east_of=b gap=4\n  \
         connect a.entry to b.entry path=@gravel\n"
    );
    assert_eq!(of_code(&source, DiagnosticCode::OutputNameCollision), []);
    let ir = lowered(&source);
    let written: Vec<&str> = ir.structures.keys().map(String::as_str).collect();
    assert_eq!(
        written,
        ["struct::s_walkway_a_entry__b_entry", "site::s::b"]
    );
}

/// Lowering builds the same key and lays nothing, as the structures assertion holds it to.
#[test]
fn a_walkway_whose_key_is_refused_writes_no_file() {
    let source = format!(
        "{PRELUDE}site s:\n  place id=a__b use=hut theme=plain at=origin\n  \
         place id=b_ use=hut theme=plain east_of=a__b gap=4\n  \
         connect a__b.entry to b_.entry path=@gravel\n"
    );
    let site = SiteName::new("s").expect("a site name");
    let end = |place: &str| WalkwayEndpoint {
        place: PlaceId::new(place).expect("a place id"),
        port: PortId::new("entry").expect("a port id"),
    };
    assert!(
        WalkwayScopeKey::from_parts(&site, &end("a__b"), &end("b_")).is_err(),
        "the row's key must be refused for this test to mean anything",
    );
    assert_eq!(of_code(&source, DiagnosticCode::OutputNameCollision), []);
    let ir = lowered(&source);
    let written: Vec<&str> = ir.structures.keys().map(String::as_str).collect();
    assert_eq!(written, ["site::s::a__b", "site::s::b_"]);
    assert!(
        ir.diagnostics
            .iter()
            .any(|d| d.code == DiagnosticCode::InvalidWalkwayIdent),
        "{:#?}",
        ir.diagnostics,
    );
}

/// The placements still meet, one `id=` in two sites, and those are the only findings.
#[test]
fn walkways_in_two_sites_do_not_collide() {
    let site = |name: &str| {
        format!(
            "site {name}:\n  place id=a use=hut theme=plain at=origin\n  \
             place id=b use=hut theme=plain east_of=a gap=4\n  \
             connect a.entry to b.entry path=@gravel\n\n"
        )
    };
    let source = format!("{PRELUDE}{}{}", site("x"), site("y"));
    let found = of_code(&source, DiagnosticCode::OutputNameCollision);
    let anchored: Vec<&str> = found.iter().map(|d| slice(&source, d)).collect();
    assert_eq!(
        anchored,
        [
            "place id=a use=hut theme=plain at=origin",
            "place id=b use=hut theme=plain east_of=a gap=4",
        ],
        "only the placements collide, not the walkways",
    );
}

#[test]
fn a_struct_or_a_place_spelled_like_a_walkway_collides_with_it() {
    let sites = "site s:\n  place id=a use=hut theme=plain at=origin\n  \
                 place id=b use=hut theme=plain east_of=a gap=4\n  \
                 connect a.entry to b.entry path=@gravel\n";
    let with_struct = format!(
        "{PRELUDE}struct s_walkway_a_entry__b_entry size=3x3\n  floor mat_slot=floor\n\n{sites}"
    );
    let found = one_of_code(&with_struct, DiagnosticCode::OutputNameCollision);
    assert_eq!(
        found.primary,
        "the walkway `a.entry ↔ b.entry` in site `s` would be written to the same file as \
         `struct s_walkway_a_entry__b_entry`",
    );

    let with_place = format!(
        "{PRELUDE}{sites}  place id=s_walkway_a_entry__b_entry use=hut theme=plain north_of=a \
         gap=4\n"
    );
    let found = one_of_code(&with_place, DiagnosticCode::OutputNameCollision);
    assert_eq!(
        found.primary,
        "the walkway `a.entry ↔ b.entry` in site `s` would be written to the same file as \
         `place id=s_walkway_a_entry__b_entry` in site `s`",
    );
}

//! `E_OUTPUT_NAME_TOO_LONG`: a name a build would write as a file, too long for one once the
//! extension and scratch suffix follow it, is refused by `cairn check`, without a `--target`.

use cairn_lang_core::{DiagnosticCode, Severity};

use crate::common::{PRELUDE, diagnose, notes, of_code, one_of_code, positioned, slice};

/// The note of a finding whose fix is to shorten `what`.
fn note(what: &str) -> String {
    format!(
        "a file name holds at most 255 bytes, and a build writes the name with an extension and \
         then the `.tmp` or `.bak` of the scratch file it goes through, up to 16 bytes in \
         `.mcstructure.tmp`; shorten {what} to 239 bytes or fewer"
    )
}

/// What a finding on `label` says.
fn primary(label: &str, len: usize) -> String {
    format!(
        "{label} would be written under a name {len} bytes long in UTF-8, past the 239 a build \
         can write"
    )
}

fn struct_named(name: &str) -> String {
    format!("{PRELUDE}struct {name} size=3x3\n  floor mat_slot=floor\n")
}

#[test]
fn a_struct_name_past_239_bytes_is_refused() {
    assert_eq!(
        of_code(
            &struct_named(&"a".repeat(239)),
            DiagnosticCode::OutputNameTooLong
        ),
        []
    );
    let name = "a".repeat(240);
    let source = struct_named(&name);

    let found = one_of_code(&source, DiagnosticCode::OutputNameTooLong);

    assert_eq!(found.severity(), Severity::Error);
    assert_eq!(
        slice(&source, &found),
        format!("struct {name} size=3x3\n  floor mat_slot=floor")
    );
    assert_eq!(found.primary, primary(&format!("`struct {name}`"), 240));
    assert_eq!(notes(&found), [note("the struct's name")]);
}

/// `é` takes two bytes, so 120 of them pass the limit.
#[test]
fn a_place_id_is_measured_in_bytes_not_characters() {
    let placed =
        |id: &str| format!("{PRELUDE}site s:\n  place id=\"{id}\" use=hut theme=plain at=origin\n");
    let fits = format!("{}a", "\u{e9}".repeat(119));
    assert_eq!(
        of_code(&placed(&fits), DiagnosticCode::OutputNameTooLong),
        []
    );
    let id = "\u{e9}".repeat(120);
    let source = placed(&id);

    let found = one_of_code(&source, DiagnosticCode::OutputNameTooLong);

    assert_eq!(
        slice(&source, &found),
        format!("place id=\"{id}\" use=hut theme=plain at=origin")
    );
    assert_eq!(
        found.primary,
        primary(&format!("`place id={id}` in site `s`"), 240)
    );
    assert_eq!(notes(&found), [note("the `id=`")]);
}

/// A walkway's name joins its site, places and ports, so short parts can make a long name.
#[test]
fn a_walkway_whose_joined_name_passes_239_bytes_is_refused() {
    let walked = |site: &str| {
        format!(
            "{PRELUDE}site {site}:\n  place id=a use=hut theme=plain at=origin\n  \
             place id=b use=hut theme=plain east_of=a gap=10\n\n  \
             connect a.entry to b.entry path=@gravel\n"
        )
    };
    // `_walkway_a_entry__b_entry` adds 25 bytes to the site's name.
    assert_eq!(
        of_code(&walked(&"w".repeat(214)), DiagnosticCode::OutputNameTooLong),
        []
    );
    let site = "w".repeat(215);
    let source = walked(&site);

    let found = one_of_code(&source, DiagnosticCode::OutputNameTooLong);

    assert_eq!(
        slice(&source, &found),
        "connect a.entry to b.entry path=@gravel"
    );
    assert_eq!(
        found.primary,
        primary(
            &format!("the walkway `a.entry ↔ b.entry` in site `{site}`"),
            240
        )
    );
    assert_eq!(
        notes(&found),
        [note(
            "the site's name, the place ids or the port ids the walkway's name joins"
        )]
    );
}

/// `--structure-format litematic` writes a site as one file under its name, and `check` does not
/// know which format a build will write.
#[test]
fn a_site_name_past_239_bytes_is_refused_whatever_the_format() {
    let site_named =
        |name: &str| format!("{PRELUDE}site {name}:\n  place id=a use=hut theme=plain at=origin\n");
    assert_eq!(
        of_code(
            &site_named(&"s".repeat(239)),
            DiagnosticCode::OutputNameTooLong
        ),
        []
    );
    let name = "s".repeat(240);
    let source = site_named(&name);

    let found = one_of_code(&source, DiagnosticCode::OutputNameTooLong);

    assert_eq!(
        slice(&source, &found),
        format!("site {name}:\n  place id=a use=hut theme=plain at=origin")
    );
    assert_eq!(
        found.primary,
        primary(
            &format!("`site {name}` under `--structure-format litematic`"),
            240
        )
    );
    assert_eq!(notes(&found), [note("the site's name")]);
}

#[test]
fn a_site_declared_twice_is_refused_once_beside_the_duplicate() {
    let name = "s".repeat(240);
    let site = format!("site {name}:\n  place id=a use=hut theme=plain at=origin\n");
    let source = format!("{PRELUDE}{site}\n{site}");

    let found = diagnose(&source);

    assert_eq!(
        positioned(&source, &found),
        [
            ("E_OUTPUT_NAME_TOO_LONG", "10:1".to_owned()),
            ("E_DUPLICATE_ITEM", "13:6".to_owned()),
        ]
    );
}

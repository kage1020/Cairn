//! The shell words `cairn install` offers a world as, and the folders a failed write leaves.

use super::*;

#[test]
fn a_word_no_shell_reads_is_given_bare() {
    for windows in [false, true] {
        for text in ["saves/New_World-2.1", "saves/ワールド"] {
            assert_eq!(shell_word(text, windows).as_deref(), Some(text), "{text}");
        }
    }
    assert_eq!(
        shell_word(r"C:\saves\World", true).as_deref(),
        Some(r"C:\saves\World"),
    );
}

#[test]
fn a_word_a_posix_shell_would_read_is_single_quoted() {
    for (text, word) in [
        ("saves/New World", "'saves/New World'"),
        ("saves/My $HOME World", "'saves/My $HOME World'"),
        ("saves/a `b", "'saves/a `b'"),
        (r"saves/a\b", r"'saves/a\b'"),
        ("saves/it's", r"'saves/it'\''s'"),
        ("saves/50%", "'saves/50%'"),
        ("saves/\u{201c}a\u{201d}", "'saves/\u{201c}a\u{201d}'"),
        ("~/saves", "'~/saves'"),
        (r"C:\saves", r"'C:\saves'"),
        ("", "''"),
    ] {
        assert_eq!(shell_word(text, false).as_deref(), Some(word), "{text}");
    }
}

#[test]
fn a_word_powershell_and_cmd_both_read_back_is_double_quoted() {
    for (text, word) in [
        (r"saves\New World", r#""saves\New World""#),
        (r"saves\it's", r#""saves\it's""#),
        ("saves\\it\u{2019}s", "\"saves\\it\u{2019}s\""),
        (r"saves\a&b", r#""saves\a&b""#),
        (r"saves\a^b", r#""saves\a^b""#),
        ("", r#""""#),
    ] {
        assert_eq!(shell_word(text, true).as_deref(), Some(word), "{text}");
    }
}

#[test]
fn a_word_powershell_or_cmd_reads_inside_double_quotes_is_offered_as_no_argument() {
    for text in [
        r"saves\My $HOME World",
        r"saves\a `b",
        r"saves\%APPDATA%",
        r"saves\50%",
        "saves\\\u{201c}a\u{201d}",
        "saves\\a\u{201e}b",
    ] {
        assert_eq!(shell_word(text, true), None, "{text}");
    }
}

#[test]
fn a_failed_write_removes_the_folders_it_made() {
    let dir = tempfile::tempdir().expect("tempdir");
    let world = dir.path().join("world");
    fs::create_dir(&world).expect("mkdir");
    fs::write(dir.path().join("file"), b"").expect("write");
    let namespace = Namespace::new(DEFAULT_NAMESPACE).expect("valid");
    let plan = |name: &str, target: PathBuf| Planned {
        id: StructureId::new(&namespace, name).expect("valid"),
        bytes: b"structure".to_vec(),
        target,
        replacing: false,
    };
    let made = world.join("generated").join("minecraft").join("structures");
    let planned = [
        plan("a", made.join("a.nbt")),
        plan("b", dir.path().join("file").join("b.nbt")),
    ];
    assert_eq!(write(&planned, &world), ExitCode::from(REFUSED));
    assert_eq!(
        fs::read_dir(&world).expect("read").count(),
        0,
        "{:?}",
        fs::read_dir(&world).expect("read").collect::<Vec<_>>()
    );
}

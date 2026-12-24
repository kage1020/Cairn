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
fn a_path_cairn_would_read_as_a_flag_is_named_from_the_folder_it_is_in() {
    let from_here = |rest: &str| format!(".{MAIN_SEPARATOR}{rest}");
    let quoted = |word: String| {
        if cfg!(windows) {
            format!("\"{word}\"")
        } else {
            format!("'{word}'")
        }
    };
    for (path, argument) in [
        ("-castle", from_here("-castle")),
        ("-", from_here("-")),
        ("-my castle", quoted(from_here("-my castle"))),
        ("saves/-castle", "saves/-castle".to_owned()),
    ] {
        assert_eq!(shell_argument(Path::new(path)), Some(argument), "{path}");
    }
}

#[cfg(unix)]
#[test]
fn a_path_that_is_no_text_is_offered_as_no_argument() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt as _;

    assert_eq!(shell_argument(Path::new(OsStr::from_bytes(b"a\xff"))), None);
}

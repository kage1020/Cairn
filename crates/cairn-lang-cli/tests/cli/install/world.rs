//! The world `--world` names: found by its `level.dat`, read for its version, and refused when it
//! is no Java world.

use std::fs;

use crate::common::cairn_in;
use crate::install::{Saves, bedrock_level_dat, java_level_dat};

/// The note and fix of a `level.dat` that does not decode.
const RESTORE: &str = "  note: a Java world's `level.dat` is gzip NBT, and the save before the \
     last is kept beside it as `level.dat_old`\n  fix: restore `level.dat` from `level.dat_old`, \
     then install again\n";

/// The `--world` argument offered for `saves/New World`, quoted for this platform's shells.
const NEW_WORLD_ARGUMENT: &str = if cfg!(windows) {
    r#"--world "saves\New World""#
} else {
    "--world 'saves/New World'"
};

#[test]
fn a_folder_of_worlds_names_the_ones_inside_it() {
    let saves = Saves::new();
    let structure = saves.compiled("java", "1.20.4");
    saves.java_world("New World", 3700, "1.20.4");
    saves.java_world("Second", 3700, "1.20.4");
    let run = saves.install(&[&structure, "--world", "saves"]);
    assert_eq!(run.code, Some(2));
    assert_eq!(run.stdout, "");
    assert_eq!(
        run.stderr,
        format!(
            "error[E_WORLD_UNREADABLE]: `saves` holds no `level.dat`, so it is no world's \
             folder\n  note: it holds the worlds `New World`, `Second`\n  fix: name the world's \
             own folder, as `{NEW_WORLD_ARGUMENT}`\n",
        )
    );
}

#[test]
fn a_folder_holding_a_world_whose_name_holds_a_backtick_names_it_in_double_quotes() {
    let saves = Saves::new();
    let structure = saves.compiled("java", "1.20.4");
    saves.java_world("a `b", 3700, "1.20.4");
    let run = saves.install(&[&structure, "--world", "saves"]);
    assert_eq!(run.code, Some(2));
    assert_eq!(run.stdout, "");
    let fix = if cfg!(windows) {
        r#"name the world's own folder, "saves\a `b", with `--world`"#
    } else {
        r#"name the world's own folder, as "--world 'saves/a `b'""#
    };
    assert_eq!(
        run.stderr,
        format!(
            "error[E_WORLD_UNREADABLE]: `saves` holds no `level.dat`, so it is no world's \
             folder\n  note: it holds the worlds \"a `b\"\n  fix: {fix}\n",
        )
    );
}

#[test]
fn a_misspelled_world_is_matched_to_the_one_beside_it() {
    let saves = Saves::new();
    let structure = saves.compiled("java", "1.20.4");
    saves.java_world("New World", 3700, "1.20.4");
    let run = saves.install(&[&structure, "--world", "saves/New Wrld"]);
    assert_eq!(run.code, Some(2));
    assert_eq!(run.stdout, "");
    assert_eq!(
        run.stderr,
        format!(
            "error[E_WORLD_UNREADABLE]: `saves/New Wrld` holds no `level.dat`, so it is no \
             world's folder\n  note: did you mean `{NEW_WORLD_ARGUMENT}`?\n  fix: name the folder \
             that holds the world's `level.dat`\n",
        )
    );
}

#[test]
fn a_world_beside_whose_name_a_shell_expands_is_offered_only_as_an_argument_that_keeps_it() {
    let saves = Saves::new();
    let structure = saves.compiled("java", "1.20.4");
    saves.java_world("My $HOME World", 3700, "1.20.4");
    let run = saves.install(&[&structure, "--world", "saves/My $HOME Wrld"]);
    assert_eq!(run.code, Some(2));
    assert_eq!(run.stdout, "");
    let offered = if cfg!(windows) {
        r"saves\My $HOME World"
    } else {
        "--world 'saves/My $HOME World'"
    };
    assert_eq!(
        run.stderr,
        format!(
            "error[E_WORLD_UNREADABLE]: `saves/My $HOME Wrld` holds no `level.dat`, so it is no \
             world's folder\n  note: did you mean `{offered}`?\n  fix: name the folder that \
             holds the world's `level.dat`\n",
        )
    );
}

#[test]
fn a_world_path_holding_a_backtick_is_suggested_without_a_backtick_span() {
    let saves = Saves::new();
    let structure = saves.compiled("java", "1.20.4");
    saves.java_world("a `b", 3700, "1.20.4");
    let run = saves.install(&[&structure, "--world", "saves/a `c"]);
    assert_eq!(run.code, Some(2));
    assert_eq!(run.stdout, "");
    let offered = if cfg!(windows) {
        r"saves\a `b"
    } else {
        "--world 'saves/a `b'"
    };
    assert_eq!(
        run.stderr,
        format!(
            "error[E_WORLD_UNREADABLE]: \"saves/a `c\" holds no `level.dat`, so it is no world's \
             folder\n  note: did you mean \"{offered}\"?\n  fix: name the folder that holds the \
             world's `level.dat`\n",
        )
    );
}

#[cfg(unix)]
#[test]
fn a_level_dat_that_cannot_be_read_is_refused_with_the_fix_to_make_it_readable() {
    let saves = Saves::new();
    let structure = saves.compiled("java", "1.20.4");
    let world = saves.path().join("saves/World");
    fs::create_dir_all(&world).expect("mkdir");
    // A link to itself, which not even a privileged user reads.
    std::os::unix::fs::symlink("level.dat", world.join("level.dat")).expect("link");
    let reason = fs::read(world.join("level.dat")).expect_err("the link reaches no file");
    let run = saves.install(&[&structure, "--world", "saves/World"]);
    assert_eq!(
        (run.code, run.stdout.as_str(), run.stderr),
        (
            Some(1),
            "",
            format!(
                "error[E_WORLD_UNREADABLE]: `saves/World` has a `level.dat` that cannot be read: \
                 {reason}\n  fix: make `saves/World/level.dat` readable, then install again\n"
            )
        ),
    );
}

#[test]
fn a_folder_at_level_dat_is_no_worlds() {
    let saves = Saves::new();
    let structure = saves.compiled("java", "1.20.4");
    fs::create_dir_all(saves.path().join("saves/World/level.dat")).expect("mkdir");
    let run = saves.install(&[&structure, "--world", "saves/World"]);
    assert_eq!(
        (run.code, run.stdout.as_str(), run.stderr.as_str()),
        (
            Some(1),
            "",
            "error[E_WORLD_UNREADABLE]: `saves/World` has a folder at `level.dat`, where a world \
             keeps a file\n  fix: name the folder of a world a Java release saved\n"
        ),
    );
}

#[test]
fn a_world_named_by_its_level_dat_is_offered_by_its_folder() {
    let saves = Saves::new();
    let structure = saves.compiled("java", "1.20.4");
    let world = saves.java_world("New World", 3700, "1.20.4");
    let refused = |named: &str, offered: &str| {
        format!(
            "error[E_WORLD_UNREADABLE]: `{named}` is a file, not a world's folder\n  fix: name \
             the world's own folder, as `{offered}`\n"
        )
    };

    let named = format!("{world}/level.dat");
    let run = saves.install(&[&structure, "--world", &named]);
    let offered = if cfg!(windows) {
        r#"--world "saves/New World""#
    } else {
        "--world 'saves/New World'"
    };
    assert_eq!(
        (run.code, run.stdout.as_str(), run.stderr),
        (Some(2), "", refused(&named, offered)),
    );

    let structure = format!("../../{structure}");
    let run = cairn_in(
        &saves.path().join(&world),
        &["install", &structure, "--world", "level.dat"],
    );
    assert_eq!(
        (run.code, run.stdout.as_str(), run.stderr),
        (Some(2), "", refused("level.dat", "--world .")),
    );
}

#[test]
fn a_folder_with_no_world_near_it_is_reported_before_any_structure_file() {
    let saves = Saves::new();
    let run = saves.install(&["missing.nbt", "--world", "nowhere"]);
    assert_eq!(run.code, Some(2));
    assert_eq!(run.stdout, "");
    assert_eq!(
        run.stderr,
        "error[E_WORLD_UNREADABLE]: `nowhere` holds no `level.dat`, so it is no world's folder\n  \
         note: a world's folder, inside the game's `saves` folder, holds its `level.dat`\n  fix: \
         name the folder that holds the world's `level.dat`\n"
    );
}

#[test]
fn a_level_dat_that_is_not_gzip() {
    let saves = Saves::new();
    let structure = saves.compiled("java", "1.20.4");
    let world = saves.world_with("Broken", b"not a level.dat");
    let run = saves.install(&[&structure, "--world", &world]);
    assert_eq!(run.code, Some(1));
    assert_eq!(run.stdout, "");
    assert_eq!(
        run.stderr,
        [
            "error[E_WORLD_UNREADABLE]: `saves/Broken` has a `level.dat` that is not \
             gzip-compressed\n",
            RESTORE,
        ]
        .concat()
    );
}

#[test]
fn a_level_dat_whose_gzip_checksum_does_not_match() {
    let saves = Saves::new();
    let structure = saves.compiled("java", "1.20.4");
    let mut bytes = java_level_dat(Some(3700), Some("1.20.4"));
    let crc_at = bytes.len() - 8;
    bytes[crc_at] ^= 1;
    let world = saves.world_with("Corrupted", &bytes);
    let run = saves.install(&[&structure, "--world", &world]);
    assert_eq!(run.code, Some(1));
    assert_eq!(run.stdout, "");
    assert_eq!(
        run.stderr,
        [
            "error[E_WORLD_UNREADABLE]: `saves/Corrupted` has a `level.dat` that does not decode \
             as NBT: nbt I/O: corrupt gzip stream does not have a matching checksum\n",
            RESTORE,
        ]
        .concat()
    );
    assert!(!saves.path().join(&world).join("generated").exists());
}

#[test]
fn a_level_dat_that_records_no_data_version() {
    let saves = Saves::new();
    let structure = saves.compiled("java", "1.20.4");
    let world = saves.world_with("Before 1.9", &java_level_dat(None, None));
    let run = saves.install(&[&structure, "--world", &world]);
    assert_eq!(run.code, Some(1));
    assert_eq!(run.stdout, "");
    assert_eq!(
        run.stderr,
        "error[E_WORLD_UNREADABLE]: `saves/Before 1.9` has a `level.dat` with no integer \
         `Data.DataVersion`\n  note: a world last saved before 1.9 records none\n  fix: open the \
         world in a current release and save it, then install again\n"
    );
}

#[test]
fn a_bedrock_world_is_refused() {
    let saves = Saves::new();
    let structure = saves.compiled("bedrock", "1.21.60");
    let world = saves.world_with("Bedrock", &bedrock_level_dat());
    let run = saves.install(&[&structure, "--world", &world]);
    assert_eq!(run.code, Some(1));
    assert_eq!(run.stdout, "");
    assert_eq!(
        run.stderr,
        "error[E_INSTALL_EDITION_UNSUPPORTED]: `saves/Bedrock` is a Bedrock world, last opened \
         with 1.21.60\n  note: `cairn install` installs into Java worlds; a Bedrock world keeps \
         the structures it saves in its database, and loads none from files in its folder\n  \
         fix: compile with `--edition bedrock`, and load the `.mcstructure` with a structure \
         block or from a behavior pack; `cairn docs worlds` says how\n"
    );
    assert!(!saves.path().join(&world).join("generated").exists());
}

#[cfg(target_os = "linux")]
#[test]
fn a_world_whose_name_is_not_utf_8_is_offered_as_its_folder_not_as_an_argument() {
    use std::os::unix::ffi::OsStrExt as _;

    let saves = Saves::new();
    let structure = saves.compiled("java", "1.20.4");
    let world = saves
        .path()
        .join("saves")
        .join(std::ffi::OsStr::from_bytes(b"caf\xe9 world"));
    fs::create_dir_all(&world).expect("mkdir");
    fs::write(
        world.join("level.dat"),
        java_level_dat(Some(3700), Some("1.20.4")),
    )
    .expect("write level.dat");

    for (named, offer) in [
        (
            "saves",
            "  note: it holds the worlds `caf\u{fffd} world`\n  fix: name the world's own folder, \
             `saves/caf\u{fffd} world`, with `--world`\n",
        ),
        (
            "saves/cafe world",
            "  note: did you mean `saves/caf\u{fffd} world`?\n  fix: name the folder that holds the \
             world's `level.dat`\n",
        ),
    ] {
        let run = saves.install(&[&structure, "--world", named]);
        assert_eq!(
            (run.code, run.stdout.as_str(), run.stderr),
            (
                Some(2),
                "",
                format!(
                    "error[E_WORLD_UNREADABLE]: `{named}` holds no `level.dat`, so it is no \
                     world's folder\n{offer}"
                )
            ),
        );
    }
}

#[cfg(unix)]
#[test]
fn a_world_folder_name_that_breaks_the_line_is_escaped_with_a_rename_for_its_fix() {
    let saves = Saves::new();
    let structure = saves.compiled("java", "1.20.4");
    saves.java_world("a\nerror[E_FAKE]: forged", 3700, "1.20.4");
    let rename = "  fix: rename `saves/a\\nerror[E_FAKE]: forged`, whose path holds a character \
                  written here as its escape, then name the world's folder with `--world`\n";

    let run = saves.install(&[&structure, "--world", "saves"]);
    assert_eq!(
        (run.code, run.stdout.as_str(), run.stderr),
        (
            Some(2),
            "",
            format!(
                "error[E_WORLD_UNREADABLE]: `saves` holds no `level.dat`, so it is no world's \
                 folder\n  note: it holds the worlds `a\\nerror[E_FAKE]: forged`\n{rename}"
            )
        ),
    );

    let run = saves.install(&[&structure, "--world", "saves/a\nerror[E_FAKE]: forge"]);
    assert_eq!(
        (run.code, run.stdout.as_str(), run.stderr),
        (
            Some(2),
            "",
            format!(
                "error[E_WORLD_UNREADABLE]: `saves/a\\nerror[E_FAKE]: forge` holds no \
                 `level.dat`, so it is no world's folder\n  note: did you mean \
                 `saves/a\\nerror[E_FAKE]: forged`?\n{rename}"
            )
        ),
    );
}

#[cfg(unix)]
#[test]
fn a_backslash_in_a_world_folder_name_is_doubled_apart_from_an_escape() {
    let saves = Saves::new();
    let structure = saves.compiled("java", "1.20.4");
    saves.java_world("a\nb", 3700, "1.20.4");
    saves.java_world(r"a\nb", 3700, "1.20.4");
    let run = saves.install(&[&structure, "--world", "saves"]);
    assert_eq!(
        run.stderr.lines().nth(1),
        Some(r"  note: it holds the worlds `a\nb`, `a\\nb`")
    );
}

#[cfg(unix)]
#[test]
fn an_install_into_a_world_whose_name_breaks_the_line_reports_on_one_line() {
    use std::fs;

    let saves = Saves::new();
    let structure = saves.compiled("java", "1.20.4");
    let world = saves.java_world("a\nb", 3700, "1.20.4");
    let target = r"saves/a\nb/generated/minecraft/structures/cottage.nbt";

    let run = saves.install(&[&structure, "--world", &world, "--dry-run"]);
    assert_eq!(
        (run.code, run.stdout),
        (
            Some(0),
            format!("would install minecraft:cottage at {target}\n")
        )
    );

    let run = saves.install(&[&structure, "--world", &world]);
    assert_eq!(
        (run.code, run.stdout),
        (
            Some(0),
            format!("installed minecraft:cottage at {target}\n")
        )
    );

    let generated = saves.path().join(&world).join("generated");
    fs::remove_dir_all(&generated).expect("remove the folder");
    fs::write(&generated, "").expect("write a file in its place");
    let run = saves.install(&[&structure, "--world", &world]);
    assert_eq!(
        (run.code, run.stderr),
        (
            Some(1),
            format!(
                "error[E_WORLD_UNWRITABLE]: `1.20.4/cottage.nbt` would install as \
                 `minecraft:cottage`, at `{target}`, and `saves/a\\nb/generated` is a file, not \
                 the folder that path goes through\n  fix: move that file aside, or install under \
                 another id\n"
            )
        )
    );
}

#[test]
fn a_world_whose_name_holds_a_space_other_than_the_common_one_is_offered_as_an_argument() {
    let saves = Saves::new();
    let structure = saves.compiled("java", "1.20.4");
    saves.java_world("\u{308f}\u{3000}\u{30fc}", 3700, "1.20.4");
    let world = if cfg!(windows) {
        "\"saves\\\u{308f}\u{3000}\u{30fc}\""
    } else {
        "'saves/\u{308f}\u{3000}\u{30fc}'"
    };
    let run = saves.install(&[&structure, "--world", "saves"]);
    assert_eq!(
        run.stderr.lines().last(),
        Some(format!("  fix: name the world's own folder, as `--world {world}`").as_str())
    );
}

#[test]
fn a_world_whose_name_starts_with_a_dash_is_offered_as_an_argument_cairn_reads_as_a_path() {
    let saves = Saves::new();
    let structure = format!("../{}", saves.compiled("java", "1.20.4"));
    saves.java_world("-castle", 3700, "1.20.4");
    let dir = saves.path().join("saves");
    let offered = if cfg!(windows) {
        r".\-castle"
    } else {
        "./-castle"
    };

    let run = cairn_in(&dir, &["install", &structure, "--world=-castel"]);

    assert_eq!(
        (run.code, run.stdout.as_str(), run.stderr),
        (
            Some(2),
            "",
            format!(
                "error[E_WORLD_UNREADABLE]: `-castel` holds no `level.dat`, so it is no world's \
                 folder\n  note: did you mean `--world {offered}`?\n  fix: name the folder that \
                 holds the world's `level.dat`\n"
            )
        ),
    );
    let run = cairn_in(
        &dir,
        &["install", &structure, "--world", offered, "--dry-run"],
    );
    assert_eq!((run.code, run.stderr.as_str()), (Some(0), ""));
}

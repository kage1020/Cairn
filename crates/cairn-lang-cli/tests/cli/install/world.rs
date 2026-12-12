//! The world `--world` names: found by its `level.dat`, read for its version, and refused when it
//! is no Java world.

use std::path::Path;

use crate::install::{Saves, bedrock_level_dat, java_level_dat};

/// `path` as the `--world` argument a note quotes it as on this platform, for a path holding a
/// character a shell reads.
fn quoted_world(path: &Path) -> String {
    let shown = path.display();
    if cfg!(windows) {
        format!("\"{shown}\"")
    } else {
        format!("'{shown}'")
    }
}

/// The note and fix of a `level.dat` that does not decode.
const RESTORE: &str = "  note: a Java world's `level.dat` is gzip NBT, and the save before the \
     last is kept beside it as `level.dat_old`\n  fix: restore `level.dat` from `level.dat_old`, \
     then install again\n";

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
             own folder, as `--world {}`\n",
            quoted_world(&Path::new("saves").join("New World")),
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
             world's folder\n  note: did you mean `--world {}`?\n  fix: name the folder that \
             holds the world's `level.dat`\n",
            quoted_world(&Path::new("saves").join("New World")),
        )
    );
}

#[test]
fn a_world_beside_is_suggested_as_the_argument_a_shell_reads_back_as_its_folder() {
    let saves = Saves::new();
    let structure = saves.compiled("java", "1.20.4");
    saves.java_world("My $HOME World", 3700, "1.20.4");
    let run = saves.install(&[&structure, "--world", "saves/My $HOME Wrld"]);
    assert_eq!(run.code, Some(2));
    assert_eq!(
        run.stderr,
        format!(
            "error[E_WORLD_UNREADABLE]: `saves/My $HOME Wrld` holds no `level.dat`, so it is no \
             world's folder\n  note: did you mean `--world {}`?\n  fix: name the folder that \
             holds the world's `level.dat`\n",
            quoted_world(&Path::new("saves").join("My $HOME World")),
        )
    );
}

#[test]
fn a_world_path_holding_a_backtick_is_quoted_so_no_quote_ends_early() {
    let saves = Saves::new();
    let structure = saves.compiled("java", "1.20.4");
    saves.java_world("a `b", 3700, "1.20.4");
    let run = saves.install(&[&structure, "--world", "saves/a `c"]);
    assert_eq!(run.code, Some(2));
    let argument = format!("--world {}", quoted_world(&Path::new("saves").join("a `b")));
    // On Windows the argument holds both quotes, so the note gives it bare.
    let suggestion = if cfg!(windows) {
        argument
    } else {
        format!("\"{argument}\"")
    };
    assert_eq!(
        run.stderr,
        format!(
            "error[E_WORLD_UNREADABLE]: \"saves/a `c\" holds no `level.dat`, so it is no world's \
             folder\n  note: did you mean {suggestion}?\n  fix: name the folder that holds the \
             world's `level.dat`\n",
        )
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
         fix: compile with `--edition bedrock` and put the `.mcstructure` in a behavior pack's \
         `structures` folder, which `/structure load` reads\n"
    );
    assert!(!saves.path().join(&world).join("generated").exists());
}

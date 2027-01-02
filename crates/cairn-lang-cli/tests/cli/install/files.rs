//! The structure files a run installs: the file already at an id's path, the world that cannot
//! take one, and the run that writes all of them or none.

use std::fs;
use std::path::Path;

use crate::common::compile_in;
use crate::install::{Saves, structure_at};

/// The note and fix of a file that is no Java structure.
const NOT_A_STRUCTURE: &str = "  note: a Java structure file is gzip NBT whose root holds `size`, \
     `blocks`, a `palette` or `palettes` list and an integer `DataVersion`, as `cairn compile \
     --edition java` writes it by default\n  fix: name a `.nbt` structure file `cairn compile \
     --edition java` wrote\n";

/// A world at 1.20.4 and the cottage built for it.
fn world_and_cottage() -> (Saves, String, String) {
    let saves = Saves::new();
    let structure = saves.compiled("java", "1.20.4");
    let world = saves.java_world("New World", 3700, "1.20.4");
    (saves, structure, world)
}

#[test]
fn a_structure_file_that_is_not_there() {
    let (saves, _, world) = world_and_cottage();
    let run = saves.install(&["missing.nbt", "--world", &world]);
    assert_eq!(run.code, Some(2));
    assert_eq!(run.stdout, "");
    let not_found = std::io::Error::from(std::io::ErrorKind::NotFound);
    let reason = fs::read(saves.path().join("missing.nbt")).map_or_else(|err| err, |_| not_found);
    assert_eq!(
        run.stderr,
        format!(
            "error[E_STRUCTURE_UNREADABLE]: `missing.nbt` cannot be read: {reason}\n  fix: name \
             a `.nbt` structure file `cairn compile --edition java` wrote\n"
        )
    );
}

#[test]
fn a_structure_file_under_a_file_is_not_there() {
    let (saves, _, world) = world_and_cottage();
    let run = saves.install(&["cottage.crn/x.nbt", "--world", &world]);
    let reason = fs::read(saves.path().join("cottage.crn/x.nbt"))
        .expect_err("a path through a file cannot be located");
    assert_eq!(
        (run.code, run.stdout.as_str(), run.stderr.as_str()),
        (
            Some(2),
            "",
            format!(
                "error[E_STRUCTURE_UNREADABLE]: `cottage.crn/x.nbt` cannot be read: {reason}\n  \
                 fix: name a `.nbt` structure file `cairn compile --edition java` wrote\n"
            )
            .as_str()
        )
    );
}

#[test]
fn a_structure_file_named_with_a_separator_at_its_end_is_not_there() {
    let (saves, structure, world) = world_and_cottage();
    let named = format!("{structure}/");
    let run = saves.install(&[&named, "--world", &world]);
    let reason = fs::read(saves.path().join(&named))
        .expect_err("a path asking for a directory where a file is cannot be located");
    assert_eq!(
        (run.code, run.stdout.as_str(), run.stderr.as_str()),
        (
            Some(2),
            "",
            format!(
                "error[E_STRUCTURE_UNREADABLE]: `{named}` cannot be read: {reason}\n  fix: name \
                 it `{structure}`: a path ending in a separator asks for a directory\n"
            )
            .as_str()
        )
    );
}

#[test]
fn a_file_that_is_no_structure() {
    let (saves, _, world) = world_and_cottage();
    let run = saves.install(&["cottage.crn", "--world", &world]);
    assert_eq!(run.code, Some(1));
    assert_eq!(run.stdout, "");
    assert_eq!(
        run.stderr,
        [
            "error[E_STRUCTURE_UNREADABLE]: `cottage.crn` is not gzip-compressed\n",
            NOT_A_STRUCTURE
        ]
        .concat()
    );
    assert!(!saves.path().join(&world).join("generated").exists());
}

#[test]
fn a_schematic_is_refused_with_the_compile_that_writes_a_structure_file() {
    let (saves, _, world) = world_and_cottage();
    for (format, named) in [("litematic", "Litematica"), ("schem", "Sponge")] {
        let compiled = compile_in(
            saves.path(),
            "cottage.crn",
            &["--target", "1.20.4", "--structure-format", format],
        );
        assert_eq!(compiled.code, Some(0), "{}", compiled.stderr);
        let file = format!("cottage.{format}");
        let run = saves.install(&[&file, "--world", &world]);
        assert_eq!(
            (run.code, run.stdout.as_str(), run.stderr),
            (
                Some(1),
                "",
                format!(
                    "error[E_STRUCTURE_UNREADABLE]: `{file}` is a {named} `.{format}` schematic, \
                     which the game does not load\n  fix: compile its source with `--edition \
                     java --target 1.20.4 --structure-format nbt` and install the `.nbt` it \
                     writes; `cairn import` writes a source for a schematic without one\n"
                )
            ),
        );
    }
}

#[test]
fn a_schematic_for_a_world_older_than_every_target_is_refused_with_no_target_named() {
    let (saves, _, _) = world_and_cottage();
    let world = saves.java_world("Older", 3337, "1.19.4");
    let compiled = compile_in(
        saves.path(),
        "cottage.crn",
        &["--target", "1.20.4", "--structure-format", "litematic"],
    );
    assert_eq!(compiled.code, Some(0), "{}", compiled.stderr);
    let run = saves.install(&["cottage.litematic", "--world", &world]);
    assert_eq!(
        run.stderr.lines().last(),
        Some(
            "  fix: compile its source with `--edition java --structure-format nbt` and install \
             the `.nbt` it writes; `cairn import` writes a source for a schematic without one"
        )
    );
}

#[test]
fn a_bedrock_mcstructure_is_refused() {
    let (saves, _, world) = world_and_cottage();
    let structure = saves.compiled("bedrock", "1.21.60");
    let run = saves.install(&[&structure, "--world", &world]);
    assert_eq!(run.code, Some(1));
    assert_eq!(run.stdout, "");
    assert_eq!(
        run.stderr,
        "error[E_INSTALL_EDITION_UNSUPPORTED]: `1.21.60/cottage.mcstructure` is a Bedrock \
         `.mcstructure`, and `cairn install` installs Java structure files\n  note: a Bedrock \
         world takes it from a structure block's Import button or a behavior pack; `cairn docs \
         worlds` says how\n  fix: for this Java world, compile its source with `--edition java \
         --target 1.20.4` and install the `.nbt` it writes\n"
    );
    assert!(!saves.path().join(&world).join("generated").exists());
}

#[test]
fn a_structure_already_there_is_kept_unless_replace_is_given() {
    let (saves, structure, world) = world_and_cottage();
    let installed = structure_at(&world, "structures", "minecraft", &["cottage.nbt"]);
    fs::create_dir_all(saves.path().join(installed.parent().expect("folder"))).expect("mkdir");
    fs::write(saves.path().join(&installed), b"saved by a structure block").expect("write");
    let run = saves.install(&[&structure, "--world", &world]);
    assert_eq!(run.code, Some(1));
    assert_eq!(run.stdout, "");
    assert_eq!(
        run.stderr,
        format!(
            "error[E_STRUCTURE_EXISTS]: `1.20.4/cottage.nbt` would install as \
             `minecraft:cottage`, and the world already has a structure file at `{}`\n  fix: \
             pass `--replace` to overwrite it, or `--name` to install under another name\n",
            installed.display(),
        )
    );
    assert_eq!(
        saves.read(&installed).as_deref(),
        Some(&b"saved by a structure block"[..])
    );
    let run = saves.install(&[&structure, "--world", &world, "--replace"]);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    assert_eq!(
        run.stdout,
        format!(
            "installed minecraft:cottage at {}, replacing the file there\n",
            installed.display()
        )
    );
    assert_eq!(saves.read(&installed), saves.read(Path::new(&structure)));
}

#[test]
fn a_folder_where_the_file_goes_is_refused_even_with_replace() {
    let (saves, structure, world) = world_and_cottage();
    let installed = structure_at(&world, "structures", "minecraft", &["cottage.nbt"]);
    fs::create_dir_all(saves.path().join(&installed)).expect("mkdir");
    let run = saves.install(&[&structure, "--world", &world, "--replace"]);
    assert_eq!(run.code, Some(1));
    assert_eq!(run.stdout, "");
    assert_eq!(
        run.stderr,
        format!(
            "error[E_STRUCTURE_EXISTS]: `1.20.4/cottage.nbt` would install as \
             `minecraft:cottage`, at `{}`, which is a folder\n  fix: move that folder aside, or \
             install under another id\n",
            installed.display(),
        )
    );
    let left = fs::read_dir(saves.path().join(&installed)).expect("folder");
    assert_eq!(left.count(), 0);
}

#[test]
fn a_file_the_install_would_write_through_is_kept_and_refused() {
    let (saves, structure, world) = world_and_cottage();
    let installed = structure_at(&world, "structures", "minecraft", &["cottage.nbt"]);
    fs::create_dir_all(saves.path().join(installed.parent().expect("folder"))).expect("mkdir");
    for (scratch, replacing) in [("cottage.nbt.bak", true), ("cottage.nbt.tmp", false)] {
        let at = installed.with_file_name(scratch);
        fs::write(saves.path().join(&at), b"the player's own").expect("write");
        let mut args = vec![structure.as_str(), "--world", &world];
        if replacing {
            fs::write(saves.path().join(&installed), b"saved by a structure block").expect("write");
            args.push("--replace");
        }
        let run = saves.install(&args);
        assert_eq!(run.code, Some(1), "{scratch}");
        assert_eq!(run.stdout, "", "{scratch}");
        assert_eq!(
            run.stderr,
            format!(
                "error[E_STRUCTURE_EXISTS]: `1.20.4/cottage.nbt` would install as \
                 `minecraft:cottage`, and the world has a file at `{}`, which the install writes \
                 through\n  note: the file is written beside its path with `.tmp` added, and one \
                 it replaces is moved aside with `.bak` added\n  fix: move that file aside, or \
                 install under another id\n",
                at.display(),
            ),
            "{scratch}"
        );
        assert_eq!(saves.read(&at).as_deref(), Some(&b"the player's own"[..]));
        fs::remove_file(saves.path().join(&at)).expect("rm");
        let _ = fs::remove_file(saves.path().join(&installed));
    }
}

#[test]
fn a_file_where_a_folder_goes_is_refused_by_a_dry_run_too() {
    let (saves, structure, world) = world_and_cottage();
    let generated = Path::new(&world).join("generated");
    fs::write(saves.path().join(&generated), b"").expect("write");
    for dry_run in [true, false] {
        let mut args = vec![structure.as_str(), "--world", &world];
        args.extend(dry_run.then_some("--dry-run"));
        let run = saves.install(&args);
        assert_eq!(run.code, Some(1), "{dry_run}");
        assert_eq!(run.stdout, "", "{dry_run}");
        assert_eq!(
            run.stderr,
            format!(
                "error[E_WORLD_UNWRITABLE]: `1.20.4/cottage.nbt` would install as \
                 `minecraft:cottage`, at `{}`, and `{}` is a file, not the folder that path goes \
                 through\n  fix: move that file aside, or install under another id\n",
                structure_at(&world, "structures", "minecraft", &["cottage.nbt"]).display(),
                generated.display(),
            ),
            "{dry_run}"
        );
    }
}

#[cfg(unix)]
#[test]
fn a_link_to_nothing_where_a_folder_goes_is_refused_by_a_dry_run_too() {
    let (saves, structure, world) = world_and_cottage();
    let generated = Path::new(&world).join("generated");
    std::os::unix::fs::symlink("nowhere", saves.path().join(&generated)).expect("symlink");
    for dry_run in [true, false] {
        let mut args = vec![structure.as_str(), "--world", &world];
        args.extend(dry_run.then_some("--dry-run"));
        let run = saves.install(&args);
        assert_eq!(
            (run.code, run.stdout.as_str(), run.stderr),
            (
                Some(1),
                "",
                format!(
                    "error[E_WORLD_UNWRITABLE]: `1.20.4/cottage.nbt` would install as \
                     `minecraft:cottage`, at `{}`, and `{}` is a file, not the folder that path \
                     goes through\n  fix: move that file aside, or install under another id\n",
                    structure_at(&world, "structures", "minecraft", &["cottage.nbt"]).display(),
                    generated.display(),
                )
            ),
            "{dry_run}"
        );
    }
}

/// Assert that installing `structure` into `world`, dry or not, is refused because the world
/// does not let the install make `entry`, the first entry on the cottage's way, with `reason`,
/// and that the refusal's fix is `fix`.
#[cfg(unix)]
fn assert_refused_by_a_dry_run_too(
    saves: &Saves,
    [structure, world]: [&str; 2],
    entry: &Path,
    reason: &std::io::Error,
    fix: &str,
) {
    for dry_run in [true, false] {
        let mut args = vec![structure, "--world", world];
        args.extend(dry_run.then_some("--dry-run"));
        let run = saves.install(&args);
        assert_eq!((run.code, run.stdout.as_str()), (Some(1), ""), "{dry_run}");
        assert_eq!(
            run.stderr,
            format!(
                "error[E_WORLD_UNWRITABLE]: `1.20.4/cottage.nbt` would install as \
                 `minecraft:cottage`, at `{}`, and `{}`, the first entry the install makes, \
                 cannot be made: {reason}\n  fix: {fix}\n",
                structure_at(world, "structures", "minecraft", &["cottage.nbt"]).display(),
                entry.display(),
            ),
            "{dry_run}"
        );
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_folder_the_world_will_not_make_is_refused_by_a_dry_run_too() {
    // `/proc` takes no new entry, from root either.
    let (saves, structure, world) = world_and_cottage();
    let generated = Path::new(&world).join("generated");
    std::os::unix::fs::symlink("/proc", saves.path().join(&generated)).expect("symlink");
    let entry = generated.join("minecraft");
    let reason = fs::create_dir(saves.path().join(&entry)).expect_err("refused");
    let fix = format!(
        "make `{}` writable, with room for the files, then install again",
        generated.display()
    );
    assert_refused_by_a_dry_run_too(&saves, [&structure, &world], &entry, &reason, &fix);
}

// Root may write into a folder whose mode refuses it, and Linux runs are covered through `/proc`.
#[cfg(target_os = "macos")]
#[test]
fn a_folder_its_mode_will_not_let_take_an_entry_is_refused_by_a_dry_run_too() {
    use std::os::unix::fs::PermissionsExt as _;

    let (saves, structure, world) = world_and_cottage();
    let generated = Path::new(&world).join("generated");
    fs::create_dir(saves.path().join(&generated)).expect("mkdir");
    let read_only = fs::Permissions::from_mode(0o555);
    fs::set_permissions(saves.path().join(&generated), read_only).expect("chmod");
    let entry = generated.join("minecraft");
    let reason = fs::create_dir(saves.path().join(&entry)).expect_err("refused");
    let fix = format!(
        "make `{}` writable, then install again",
        generated.display()
    );
    assert_refused_by_a_dry_run_too(&saves, [&structure, &world], &entry, &reason, &fix);
}

#[cfg(target_os = "linux")]
#[test]
fn a_folder_that_will_not_take_the_file_is_refused_by_a_dry_run_too() {
    let (saves, structure, world) = world_and_cottage();
    let target = structure_at(&world, "structures", "minecraft", &["cottage.nbt"]);
    let folder = target.parent().expect("in a folder");
    fs::create_dir_all(saves.path().join(folder.parent().expect("namespace"))).expect("mkdir");
    std::os::unix::fs::symlink("/proc", saves.path().join(folder)).expect("symlink");
    let entry = folder.join("cottage.nbt.tmp");
    let reason = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(saves.path().join(&entry))
        .expect_err("refused");
    let fix = format!(
        "make `{}` writable, with room for the files, then install again",
        folder.display()
    );
    assert_refused_by_a_dry_run_too(&saves, [&structure, &world], &entry, &reason, &fix);
}

#[cfg(unix)]
#[test]
fn a_name_the_file_system_will_not_take_is_refused_by_the_write_and_rolled_back() {
    // Each name passes the checks, which make only the missing `generated` folder, and is
    // refused as the write makes the entry the name is too long for.
    let (saves, structure, world) = world_and_cottage();
    // 255 bytes is the longest name the file systems Cairn is tested on take.
    let long = "a".repeat(252);
    let longer = "a".repeat(256);
    let scratch = tempfile::TempDir::new().expect("scratch");
    let nested = format!("{longer}/x");
    for (name, refusal) in [
        (long.as_str(), {
            let target = structure_at(&world, "structures", "minecraft", &[&format!("{long}.nbt")]);
            let reason = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(scratch.path().join(format!("{long}.nbt.tmp")))
                .expect_err("too long");
            format!(
                "creating scratch file `{}.tmp` for structure file `{}`: {reason}",
                target.display(),
                target.display(),
            )
        }),
        (nested.as_str(), {
            let folder = structure_at(&world, "structures", "minecraft", &[&longer]);
            let reason = fs::create_dir(scratch.path().join(&longer)).expect_err("too long");
            format!("creating `{}`: {reason}", folder.display())
        }),
    ] {
        let run = saves.install(&[&structure, "--world", &world, "--name", name]);
        assert_eq!(
            (run.code, run.stdout.as_str(), run.stderr),
            (
                Some(1),
                "",
                format!(
                    "error[E_WORLD_UNWRITABLE]: {refusal}\n  fix: install under a shorter id, \
                     since the file system refuses a name this long\n"
                )
            ),
            "{name}"
        );
        assert!(
            !saves.path().join(&world).join("generated").exists(),
            "the folders made for the write are taken back: {name}"
        );
    }
}

#[test]
fn a_dry_run_into_a_folder_that_is_there_leaves_it_as_it_was() {
    let (saves, structure, world) = world_and_cottage();
    let target = structure_at(&world, "structures", "minecraft", &["cottage.nbt"]);
    let folder = saves.path().join(target.parent().expect("in a folder"));
    fs::create_dir_all(&folder).expect("mkdir");
    let run = saves.install(&[&structure, "--world", &world, "--dry-run"]);
    assert_eq!(
        (run.code, run.stderr.as_str(), run.stdout),
        (
            Some(0),
            "",
            format!("would install minecraft:cottage at {}\n", target.display())
        ),
    );
    let left: Vec<String> = fs::read_dir(&folder)
        .expect("read folder")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(
        left,
        Vec::<String>::new(),
        "the dry run left an entry behind"
    );
}

#[test]
fn a_dry_run_says_where_each_file_would_go_and_writes_nothing() {
    let (saves, structure, world) = world_and_cottage();
    let run = saves.install(&[&structure, "--world", &world, "--dry-run"]);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    assert_eq!(run.stderr, "");
    assert_eq!(
        run.stdout,
        format!(
            "would install minecraft:cottage at {}\n",
            structure_at(&world, "structures", "minecraft", &["cottage.nbt"]).display()
        )
    );
    assert!(!saves.path().join(&world).join("generated").exists());
}

#[test]
fn several_files_install_together_or_not_at_all() {
    let (saves, structure, world) = world_and_cottage();
    for copy in ["a.nbt", "b.nbt"] {
        fs::copy(saves.path().join(&structure), saves.path().join(copy)).expect("copy");
    }
    let run = saves.install(&["a.nbt", "cottage.crn", "b.nbt", "--world", &world]);
    assert_eq!(run.code, Some(1));
    assert_eq!(run.stdout, "");
    assert_eq!(
        run.stderr,
        [
            "error[E_STRUCTURE_UNREADABLE]: `cottage.crn` is not gzip-compressed\n",
            NOT_A_STRUCTURE
        ]
        .concat()
    );
    assert!(!saves.path().join(&world).join("generated").exists());
    let run = saves.install(&[
        "a.nbt",
        "b.nbt",
        "--world",
        &world,
        "--namespace",
        "village",
    ]);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    assert_eq!(
        run.stdout,
        format!(
            "installed village:a at {}\ninstalled village:b at {}\n",
            structure_at(&world, "structures", "village", &["a.nbt"]).display(),
            structure_at(&world, "structures", "village", &["b.nbt"]).display(),
        )
    );
}

#[test]
fn every_refusal_of_a_run_is_reported_and_the_worst_sets_the_code() {
    let (saves, structure, world) = world_and_cottage();
    fs::copy(
        saves.path().join("cottage.crn"),
        saves.path().join("junk.nbt"),
    )
    .expect("copy");
    let not_found = std::io::Error::from(std::io::ErrorKind::NotFound);
    let reason = fs::read(saves.path().join("missing.nbt")).map_or_else(|err| err, |_| not_found);
    let missing = format!(
        "error[E_STRUCTURE_UNREADABLE]: `missing.nbt` cannot be read: {reason}\n  fix: name a \
         `.nbt` structure file `cairn compile --edition java` wrote\n"
    );
    let junk = format!(
        "error[E_STRUCTURE_UNREADABLE]: `junk.nbt` is not gzip-compressed\n{NOT_A_STRUCTURE}"
    );
    for files in [["missing.nbt", "junk.nbt"], ["junk.nbt", "missing.nbt"]] {
        let reports = files.map(|file| if file == "junk.nbt" { &junk } else { &missing });
        let run = saves.install(&[files[0], files[1], "--world", &world]);
        assert_eq!(run.code, Some(2), "{files:?}");
        assert_eq!(run.stdout, "", "{files:?}");
        assert_eq!(
            run.stderr,
            [reports[0].as_str(), reports[1]].concat(),
            "{files:?}"
        );
    }
    let newer = saves.java_world("Newer", 3953, "1.21");
    fs::copy(
        saves.path().join(&structure),
        saves.path().join("Cottage.nbt"),
    )
    .expect("copy");
    let run = saves.install(&["Cottage.nbt", "--world", &newer]);
    assert_eq!(run.code, Some(1));
    assert_eq!(run.stdout, "");
    assert_eq!(
        run.stderr,
        "error[E_INVALID_STRUCTURE_ID]: `Cottage.nbt` would install as `minecraft:Cottage`, which \
         the game does not load: the name `Cottage` holds `C`\n  note: a name holds only `a`-`z`, \
         `0`-`9`, `_`, `-` and `.`, and `/` between its folders\n  fix: --name \
         cottage\nerror[E_CROSS_VERSION_UPGRADE]: `Cottage.nbt` is built for DataVersion 3700 \
         (1.20.4), older than the world's 3953 (`1.21`)\n  note: it keeps DataVersion 3700, so the \
         game upgrades it through DataFixerUpper as it loads, which can lose items, signs, \
         paintings and block entities\n  fix: recompile its source for the world, with \
         `--edition java --target 1.21`, or install this file as it is with \
         `--allow-cross-version`\n"
    );
    assert!(!saves.path().join(&newer).join("generated").exists());
}

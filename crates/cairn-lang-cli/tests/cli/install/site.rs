//! The function `--lock` installs to place a site, and the locks and files it cannot be written
//! from.

use std::fs;
use std::path::{Path, PathBuf};

use crate::common::{Run, cairn_in, write_source};
use crate::install::Saves;

/// Two huts and the walkway between their doors.
const PAIR: &str = "theme t:\n  slot floor -> @oak_planks\n  slot wall -> @cobblestone\n\n\
     def hut size=5x5:\n  floor mat_slot=floor\n  walls mat_slot=wall height=3\n  \
     door id=entry side=front at=center\n\n\
     site pair:\n  place id=near use=hut theme=t at=origin\n  \
     place id=far use=hut theme=t east_of=near gap=4\n  \
     connect near.entry to far.entry path=@gravel\n";

const WALKWAY: &str = "pair_walkway_near_entry__far_entry";

/// `source` compiled as `town.crn` into `out`, and the 1.21.4 world `saves/W`.
fn compiled(source: &str) -> Saves {
    let saves = Saves::new();
    write_source(saves.path(), "town.crn", source);
    let run = compile(&saves);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    saves.java_world("W", 4189, "1.21.4");
    saves
}

fn compile(saves: &Saves) -> Run {
    let args = [
        "compile",
        "town.crn",
        "--edition",
        "java",
        "--target",
        "1.21.4",
        "--out",
        "out",
    ];
    cairn_in(saves.path(), &args)
}

/// An install of `names` from `out` into `saves/W` with the town's lock.
fn install(saves: &Saves, names: &[&str], flags: &[&str]) -> Run {
    let files: Vec<String> = names.iter().map(|name| format!("out/{name}.nbt")).collect();
    let mut args: Vec<&str> = files.iter().map(String::as_str).collect();
    args.extend(["--world", "saves/W", "--lock", "town.crn.lock"]);
    args.extend(flags);
    saves.install(&args)
}

/// The value of `--world`, whose `/` a message keeps on Windows too.
fn world() -> &'static Path {
    Path::new("saves/W")
}

fn data_pack() -> PathBuf {
    world().join("datapacks").join("cairn")
}

fn function(namespace: &str) -> PathBuf {
    data_pack()
        .join("data")
        .join(namespace)
        .join("function")
        .join("pair.mcfunction")
}

#[test]
fn a_lock_installs_the_function_that_places_its_site() {
    let saves = compiled(PAIR);
    let run = install(&saves, &[WALKWAY, "far", "near"], &["--namespace", "town"]);
    assert_eq!((run.code, run.stderr.as_str()), (Some(0), ""));
    let structures = world().join("generated").join("town").join("structures");
    assert_eq!(
        run.stdout,
        format!(
            "installed town:{WALKWAY} at {}\n\
             installed town:far at {}\n\
             installed town:near at {}\n\
             installed data pack cairn at {}\n\
             installed function town:pair at {}\n\
             run `/reload` in the game, then `/function town:pair` where the site is to stand\n",
            structures.join(format!("{WALKWAY}.nbt")).display(),
            structures.join("far.nbt").display(),
            structures.join("near.nbt").display(),
            data_pack().join("pack.mcmeta").display(),
            function("town").display(),
        )
    );
    let text = saves.read(&function("town")).expect("written");
    assert_eq!(
        String::from_utf8(text).expect("UTF-8"),
        format!(
            "# Places the site `pair` from where the function is run.\n\
             place template town:near ~ ~ ~\n\
             place template town:far ~9 ~ ~\n\
             place template town:{WALKWAY} ~2 ~ ~5\n"
        )
    );
}

#[test]
fn a_dry_run_names_the_function_and_writes_nothing() {
    let saves = compiled(PAIR);
    let run = install(&saves, &["near", "far", WALKWAY], &["--dry-run"]);
    assert_eq!((run.code, run.stderr.as_str()), (Some(0), ""));
    assert_eq!(
        run.stdout.lines().skip(3).collect::<Vec<_>>(),
        [
            format!(
                "would install data pack cairn at {}",
                data_pack().join("pack.mcmeta").display()
            ),
            format!(
                "would install function minecraft:pair at {}",
                function("minecraft").display()
            ),
        ]
    );
    assert!(!saves.path().join("saves/W/datapacks").exists());
}

#[test]
fn a_data_pack_already_there_keeps_its_pack_mcmeta() {
    let saves = compiled(PAIR);
    let meta = data_pack().join("pack.mcmeta");
    fs::create_dir_all(saves.path().join(data_pack())).expect("mkdir");
    fs::write(saves.path().join(&meta), "{}").expect("write");
    let run = install(&saves, &["near", "far", WALKWAY], &[]);
    assert_eq!((run.code, run.stderr.as_str()), (Some(0), ""));
    assert_eq!(saves.read(&meta).as_deref(), Some(&b"{}"[..]));
    assert!(saves.read(&function("minecraft")).is_some());
}

#[test]
fn a_function_already_there_is_kept_unless_replaced() {
    let saves = compiled(PAIR);
    let at = function("minecraft");
    fs::create_dir_all(saves.path().join(&at).parent().expect("a folder")).expect("mkdir");
    fs::write(saves.path().join(&at), "say hi\n").expect("write");
    let names = ["near", "far", WALKWAY];
    let run = install(&saves, &names, &[]);
    assert_eq!((run.code, run.stdout.as_str()), (Some(1), ""));
    assert_eq!(
        run.stderr,
        format!(
            "error[E_STRUCTURE_EXISTS]: the site `pair` would install as the function \
             `minecraft:pair`, and the world already has a function at `{}`\n  fix: pass \
             `--replace` to overwrite it, or `--namespace` to install under another namespace\n",
            at.display()
        )
    );
    let replaced = install(&saves, &names, &["--replace"]);
    assert_eq!((replaced.code, replaced.stderr.as_str()), (Some(0), ""));
    assert!(
        saves
            .read(&at)
            .expect("written")
            .starts_with(b"# Places the site `pair`")
    );
}

#[test]
fn a_site_given_without_all_its_files_is_refused() {
    let saves = compiled(PAIR);
    let run = install(&saves, &["near"], &[]);
    assert_eq!((run.code, run.stdout.as_str()), (Some(1), ""));
    assert_eq!(
        run.stderr,
        format!(
            "error[E_SITE_FILE_MISMATCH]: `town.crn.lock` lays the site `pair` out from 3 \
             structure files, and the run is given no `far.nbt`, `{WALKWAY}.nbt`\n  fix: name \
             every `.nbt` the compile wrote for the site\n"
        )
    );
    assert!(!saves.path().join("saves/W/generated").exists());
}

#[test]
fn a_file_of_another_size_than_the_lock_records_is_refused() {
    let saves = compiled(PAIR);
    let near = saves.path().join("out/near.nbt");
    let earlier = fs::read(&near).expect("read");
    write_source(
        saves.path(),
        "town.crn",
        &PAIR.replace("height=3", "height=4"),
    );
    assert_eq!(compile(&saves).code, Some(0));
    fs::write(near, earlier).expect("write");
    let run = install(&saves, &["near", "far", WALKWAY], &[]);
    assert_eq!((run.code, run.stdout.as_str()), (Some(1), ""));
    assert_eq!(
        run.stderr,
        "error[E_SITE_FILE_MISMATCH]: `out/near.nbt` is 5x4x5 blocks, and `town.crn.lock` lays \
         the site out for one of 5x5x5 blocks\n  fix: compile the source again, which writes the \
         lockfile and the structure files together, and install those\n"
    );
}

#[test]
fn a_site_whose_name_the_game_loads_no_function_by_is_refused() {
    let saves = compiled(&PAIR.replace("site pair:", "site Pair:"));
    let run = install(
        &saves,
        &["near", "far", "Pair_walkway_near_entry__far_entry"],
        &[],
    );
    assert_eq!((run.code, run.stdout.as_str()), (Some(1), ""));
    let site = "error[E_INVALID_STRUCTURE_ID]: the site `Pair` would install as the function \
         `minecraft:Pair`, which the game does not load: the name `Pair` holds `P`\n  note: a \
         name holds only `a`-`z`, `0`-`9`, `_`, `-` and `.`, and `/` between its folders\n  fix: \
         rename the site to `pair` in the source, and compile it again\n";
    assert!(run.stderr.ends_with(site), "{}", run.stderr);
}

#[test]
fn a_lock_with_no_site_is_a_misuse() {
    let saves = compiled(
        "theme t:\n  slot floor -> @stone\n\nstruct near size=3x3\n  floor mat_slot=floor\n",
    );
    let run = install(&saves, &["near"], &[]);
    assert_eq!(
        (run.code, run.stdout.as_str(), run.stderr.as_str()),
        (
            Some(2),
            "",
            "error: `--lock` places a `site`, and `town.crn.lock` records none\n  fix: leave \
             `--lock` out, and place each structure by its own id\n"
        )
    );
}

#[test]
fn a_lock_that_cannot_be_read_is_refused() {
    let saves = compiled(PAIR);
    let lock = saves.path().join("town.crn.lock");
    let refusal = |why: &str| {
        format!(
            "error[E_LOCK_UNREADABLE]: `town.crn.lock` {why}\n  fix: compile the source again \
             with this `cairn`, and name the lockfile it writes with the structure files\n"
        )
    };
    let names = ["near", "far", WALKWAY];

    let body = fs::read_to_string(&lock).expect("read");
    fs::write(
        &lock,
        body.replace("lock_schema_version: 1", "lock_schema_version: 99"),
    )
    .expect("write");
    let newer = install(&saves, &names, &[]);
    assert_eq!(
        (newer.code, newer.stderr),
        (
            Some(1),
            refusal("is of schema version 99, which a newer Cairn writes, and this build reads 1")
        )
    );

    fs::write(&lock, "verified: [").expect("write");
    let malformed = install(&saves, &names, &[]);
    assert_eq!(malformed.code, Some(1));
    assert!(
        malformed.stderr.starts_with(
            "error[E_LOCK_UNREADABLE]: `town.crn.lock` is no lockfile: lockfile YAML:"
        ),
        "{}",
        malformed.stderr
    );

    fs::remove_file(&lock).expect("remove");
    let missing = install(&saves, &names, &[]);
    assert_eq!(
        (missing.code, missing.stderr),
        (Some(2), refusal("is not there"))
    );
}

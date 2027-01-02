//! `cairn import`: the `.crn` it writes from a structure file, what it warns of, and what it
//! refuses before writing anything.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(unix)]
use crate::common::cairn_in;
use crate::common::{
    Run, cargo_bin, compile, entries, example_in_tempdir, folds_case, with_data_version,
    with_overwritten, write_source,
};

/// The warning every import prints first.
const INTENT_LOSS: &str = "warning[W_SEMANTIC_LOSS]: an import recovers blocks and their \
                           regularity, not what the author meant: every member it writes is a \
                           raw block or fill, and none names a wall, a window or a material slot";

/// `cairn import` with `args`.
fn import(args: &[&Path]) -> Run {
    Run::from(
        Command::new(cargo_bin())
            .arg("import")
            .args(args)
            .output()
            .expect("run cairn"),
    )
}

/// `example` compiled for `edition` at `target` into `<tmp>/built`, and the artifact `name`.
fn built(example: &str, edition: &str, target: &str, name: &str) -> (tempfile::TempDir, PathBuf) {
    let (tmp, src) = example_in_tempdir(example);
    let artifact = compiled(&tmp, &src, edition, target, name);
    (tmp, artifact)
}

/// The artifact `name` of `src` compiled for `edition` at `target` into `<tmp>/built`.
fn compiled(
    tmp: &tempfile::TempDir,
    src: &Path,
    edition: &str,
    target: &str,
    name: &str,
) -> PathBuf {
    let out = tmp.path().join("built");
    let run = Run::from(compile(src, edition, target, &out, None));
    assert_eq!(run.code, Some(0), "stderr={}", run.stderr);
    out.join(name)
}

/// The note that closes a successful import.
fn stamped(edition: &str, target: &str, reason: &str, written: &Path) -> String {
    format!(
        "note: stamped {edition} {target}: {reason}; `cairn compile {} --edition {edition} \
         --target {target}` builds it",
        written.display()
    )
}

#[test]
fn an_import_that_loses_no_cell_compiles_back_to_the_very_file_it_came_from_on_each_edition() {
    for (edition, target, file, reason) in [
        (
            "java",
            "1.21.4",
            "cottage.nbt",
            "the shipped target the file was saved at",
        ),
        (
            "bedrock",
            "1.21.60",
            "cottage.mcstructure",
            "a shipped target that saves that block version",
        ),
    ] {
        let (tmp, src) = example_in_tempdir("cottage.crn");
        let source = fs::read_to_string(&src).expect("the example reads");
        // The ring an overhang adds is left as the world has it, which an import loses.
        fs::write(&src, source.replace(" overhang=1", "")).expect("write the variant");
        let artifact = compiled(&tmp, &src, edition, target, file);
        let run = import(&[&artifact]);
        let written = artifact.with_file_name("cottage.raw.crn");
        assert_eq!(run.code, Some(0), "stderr={}", run.stderr);
        assert_eq!(run.stdout, format!("wrote {}\n", written.display()));
        assert_eq!(
            run.stderr,
            format!(
                "{INTENT_LOSS}\n{}\n",
                stamped(edition, target, reason, &written)
            )
        );
        let back = tmp.path().join("back");
        let run = Run::from(compile(&written, edition, target, &back, None));
        assert_eq!(run.code, Some(0), "stderr={}", run.stderr);
        assert_eq!(
            fs::read(back.join(file)).expect("the rebuilt file reads"),
            fs::read(&artifact).expect("the imported file reads"),
            "{edition}"
        );
    }
}

#[test]
fn a_block_entity_no_raw_member_carries_is_warned_of_and_out_makes_its_directory() {
    let (tmp, artifact) = built("crossbar.crn", "java", "26.3", "crossbar.nbt");
    let written = tmp.path().join("lifted").join("raw").join("crossbar.crn");
    let run = import(&[&artifact, Path::new("--out"), &written]);
    assert_eq!(run.code, Some(0), "stderr={}", run.stderr);
    assert_eq!(run.stdout, format!("wrote {}\n", written.display()));
    assert_eq!(
        run.stderr,
        format!(
            "{INTENT_LOSS}\n\
             warning[W_SEMANTIC_LOSS]: `crossbar`: 1 block entity is not written, since an \
             import writes no block entity data, such as a chest's contents or a command \
             block's command: 1 `minecraft:comparator`\n\
             warning[W_SEMANTIC_LOSS]: `crossbar`: 47 cells hold a structure void, which a \
             placement leaves as the world has it, and the import writes air there, which a \
             placement clears\n\
             {}\n",
            stamped(
                "java",
                "26.3",
                "the shipped target the file was saved at",
                &written
            )
        )
    );
    let source = fs::read_to_string(&written).expect("the import is written");
    assert!(
        source.starts_with(
            "# imported from `crossbar.nbt`, a Java structure file saved at DataVersion 5023 \
             (26.3)\n"
        ),
        "{source}"
    );
}

#[test]
fn a_file_import_cannot_read_or_stamp_is_refused_with_nothing_written() {
    let (tmp, artifact) = built("cottage.crn", "java", "1.21.4", "cottage.nbt");
    let dir = tmp.path().join("built");
    let before = entries(&dir);
    let original = fs::read(&artifact).expect("the artifact reads");

    let source = tmp.path().join("cottage.crn");
    let legacy = dir.join("old.schematic");
    fs::write(&legacy, b"").expect("write the legacy file");
    let missing = dir.join("absent.nbt");
    let not_found = fs::File::open(&missing).expect_err("the file is absent");
    let truncated = dir.join("truncated.nbt");
    fs::write(&truncated, b"junk").expect("write the truncated file");
    let future = dir.join("future.nbt");
    fs::write(&future, with_data_version(&artifact, 9000)).expect("write the future file");
    let formats = "  note: name a `.nbt`, `.litematic`, `.schem` or `.mcstructure` file";

    let cases: [(Vec<&Path>, i32, String); 6] = [
        (
            vec![&source],
            2,
            format!(
                "error: `{}` is not a structure file `cairn import` reads\n{formats}\n",
                source.display()
            ),
        ),
        (
            vec![&legacy],
            2,
            format!(
                "error: `{}` is not a structure file `cairn import` reads\n  note: a \
                 `.schematic` stores the numeric block ids of the releases before 1.13, which \
                 this version does not read; save it as a `.schem` from WorldEdit 7 or later \
                 and name that\n{formats}\n",
                legacy.display()
            ),
        ),
        (
            vec![&missing],
            2,
            format!("error: cannot read `{}`: {not_found}\n", missing.display()),
        ),
        (
            vec![&artifact, Path::new("--out"), &artifact],
            2,
            format!(
                "error: `--out {}` names the file being imported\n  note: give `--out` a `.crn` \
                 path, or leave it out to write `<stem>.raw.crn`\n",
                artifact.display()
            ),
        ),
        (
            vec![&truncated],
            1,
            format!(
                "error: cannot import `{}`: nbt I/O: unexpected end of file\n",
                truncated.display()
            ),
        ),
        (
            vec![&future],
            1,
            format!(
                "error: cannot import `{}`: the file was saved at DataVersion 9000, past every \
                 java target this build ships (the newest is 26.4.1), so no target can check its \
                 blocks. Fix: save it from 26.4.1 or older, or import it with a newer cairn\n",
                future.display()
            ),
        ),
    ];
    for (args, code, stderr) in cases {
        let run = import(&args);
        assert_eq!(
            (run.code, run.stdout.as_str(), run.stderr.as_str()),
            (Some(code), "", stderr.as_str()),
            "{args:?}"
        );
    }
    let mut after = before;
    after.extend(["future.nbt", "old.schematic", "truncated.nbt"].map(str::to_owned));
    after.sort();
    assert_eq!(entries(&dir), after);
    assert_eq!(fs::read(&artifact).expect("the artifact reads"), original);
}

#[test]
fn a_block_an_older_release_spelled_otherwise_is_noted_with_its_new_name() {
    let tmp = tempfile::tempdir().expect("a temp dir");
    let src = write_source(
        tmp.path(),
        "link.crn",
        "struct link size=2x1\n  raw_block mat=minecraft:chain[axis=y] at=0,0,0\n  \
         raw_block mat=minecraft:chain[axis=y] at=1,0,0\n",
    );
    let out = tmp.path().join("built");
    let run = Run::from(compile(&src, "java", "1.21.4", &out, None));
    assert_eq!(run.code, Some(0), "stderr={}", run.stderr);
    let artifact = out.join("link.nbt");
    fs::write(&artifact, with_data_version(&artifact, 4440)).expect("write the older structure");

    let run = import(&[&artifact]);
    let written = out.join("link.raw.crn");
    let reason = "the nearest shipped target after the version the file was saved at";
    assert_eq!(
        (run.code, run.stderr.as_str()),
        (
            Some(0),
            format!(
                "{INTENT_LOSS}\nnote: 2 cells of `minecraft:chain` are written \
                 `minecraft:iron_chain`, as java 1.21.9 renamed it\n{}\n",
                stamped("java", "26.3", reason, &written)
            )
            .as_str()
        )
    );
}

#[test]
fn a_block_no_raw_member_spells_is_refused_with_nothing_written() {
    let tmp = tempfile::tempdir().expect("a temp dir");
    let src = write_source(
        tmp.path(),
        "odd.crn",
        "@cairn 2026.11.0\nstruct odd size=1x1\n  raw_block mat=minecraft:stone at=0,0,0\n",
    );
    let out = tmp.path().join("built");
    let run = Run::from(compile(&src, "java", "1.21.4", &out, None));
    assert_eq!(run.code, Some(0), "stderr={}", run.stderr);
    let artifact = out.join("odd.nbt");
    let odd = with_overwritten(&artifact, b"\x04Name\x00\x0fminecraft:", b"2tone");
    fs::write(&artifact, odd).expect("write the edited structure");
    let before = entries(&out);

    let run = import(&[&artifact]);
    assert_eq!(
        (run.code, run.stdout.as_str(), run.stderr.as_str()),
        (
            Some(1),
            "",
            format!(
                "error: cannot import `{}`: `odd` holds `minecraft:2tone`, whose id no `mat=` can \
                 spell: a block is `namespace:path[property=value]`, each name ASCII letters, \
                 digits and `_` that does not start with a digit, and a value such a name or \
                 digits alone. Fix: replace the block in the structure with one the target \
                 declares, and save the file again\n",
                artifact.display()
            )
            .as_str()
        )
    );
    assert_eq!(entries(&out), before);
}

#[test]
fn a_structure_file_is_named_by_its_extension_in_any_case() {
    let (tmp, artifact) = built("cottage.crn", "java", "1.21.4", "cottage.nbt");
    let upper = tmp.path().join("COTTAGE.NBT");
    fs::copy(&artifact, &upper).expect("copy the artifact");
    let run = import(&[&upper]);
    let written = tmp.path().join("COTTAGE.raw.crn");
    assert_eq!(run.code, Some(0), "stderr={}", run.stderr);
    assert_eq!(run.stdout, format!("wrote {}\n", written.display()));
    let source = fs::read_to_string(&written).expect("the import is written");
    assert_eq!(
        source.lines().next(),
        Some(
            "# imported from `COTTAGE.NBT`, a Java structure file saved at DataVersion 4189 \
             (1.21.4)"
        )
    );
}

#[cfg(unix)]
#[test]
fn a_source_that_cannot_be_staged_leaves_no_directory_made_for_it() {
    let (tmp, artifact) = built("cottage.crn", "java", "1.21.4", "cottage.nbt");
    let before = entries(tmp.path());
    // A name a directory takes, whose scratch file's name, four bytes longer, is past the limit.
    let name = format!("{}.crn", "c".repeat(251));
    let written = tmp.path().join("lifted").join("raw").join(&name);

    let run = import(&[&artifact, Path::new("--out"), &written]);

    assert_eq!(entries(tmp.path()), before, "stderr={}", run.stderr);
    let scratch = written.with_file_name(format!("{name}.tmp"));
    let reason = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(tmp.path().join(format!("{name}.tmp")))
        .expect_err("the scratch file's name is too long");
    assert_eq!(
        (run.code, run.stdout.as_str(), run.stderr),
        (
            Some(1),
            "",
            format!(
                "error: creating scratch file `{}` for source `{}`: {reason}\n",
                scratch.display(),
                written.display(),
            )
        ),
    );
}

/// The note under an `--out` a link makes the file being imported, then `leave_out`.
fn linked_out_fix(leave_out: &str) -> String {
    format!("  note: a link makes them one file; give `--out` a `.crn` path elsewhere{leave_out}\n")
}

/// What leaving `--out` out writes, when nothing links it to the file.
const LEAVE_OUT: &str = ", or leave it out to write `<stem>.raw.crn`";

/// Import `artifact` with `args` after it, and assert it is refused with exit `code` and `stderr`,
/// writing nothing in its directory and leaving the file as it was.
fn assert_import_refused(artifact: &Path, args: &[&Path], code: i32, stderr: &str) {
    let dir = artifact.parent().expect("the artifact has a directory");
    let original = fs::read(artifact).expect("the artifact reads");
    let before = entries(dir);

    let run = import(&[[artifact].as_slice(), args].concat());

    assert_eq!(
        (run.code, run.stdout.as_str(), run.stderr.as_str()),
        (Some(code), "", stderr),
        "{args:?}",
    );
    assert_eq!(entries(dir), before, "{args:?}");
    assert_eq!(
        fs::read(artifact).expect("the artifact reads"),
        original,
        "{args:?}"
    );
}

#[test]
fn an_out_reaching_the_imported_file_by_another_name_is_refused() {
    let (_tmp, artifact) = built("cottage.crn", "java", "1.21.4", "cottage.nbt");
    let dir = artifact.parent().expect("built").to_path_buf();
    let twin = dir.join("twin.crn");
    fs::hard_link(&artifact, &twin).expect("hard-link the artifact");
    let names = |out: &Path| {
        format!(
            "error: `--out {}` names the file being imported\n",
            out.display()
        )
    };

    assert_import_refused(
        &artifact,
        &[Path::new("--out"), &twin],
        2,
        &format!("{}{}", names(&twin), linked_out_fix(LEAVE_OUT)),
    );
    let upper = dir.join("COTTAGE.NBT");
    if folds_case(&dir) {
        assert_import_refused(
            &artifact,
            &[Path::new("--out"), &upper],
            2,
            &format!(
                "{}  note: give `--out` a `.crn` path{LEAVE_OUT}\n",
                names(&upper)
            ),
        );
    }
}

#[test]
fn an_out_whose_scratch_file_reaches_the_imported_file_is_refused() {
    let (_tmp, artifact) = built("cottage.crn", "java", "1.21.4", "cottage.nbt");
    let dir = artifact.parent().expect("built").to_path_buf();
    for name in ["staged.crn.tmp", "backup.crn.bak"] {
        fs::hard_link(&artifact, dir.join(name)).expect("hard-link the artifact");
    }

    for (out, scratch) in [
        ("staged.crn", "staged.crn.tmp"),
        ("backup.crn", "backup.crn.bak"),
    ] {
        let (out, scratch) = (dir.join(out), dir.join(scratch));
        assert_import_refused(
            &artifact,
            &[Path::new("--out"), &out],
            2,
            &format!(
                "error: `--out {}` would put its scratch file `{}` over the file being \
                 imported\n{}",
                out.display(),
                scratch.display(),
                linked_out_fix(LEAVE_OUT),
            ),
        );
    }
}

#[test]
fn a_file_at_a_scratch_path_of_the_source_refuses_the_import_and_is_left_as_it_was() {
    let (_tmp, artifact) = built("cottage.crn", "java", "1.21.4", "cottage.nbt");
    let out = artifact.with_file_name("cottage.raw.crn");
    for suffix in [".tmp", ".bak"] {
        let scratch = artifact.with_file_name(format!("cottage.raw.crn{suffix}"));
        fs::write(&scratch, "my notes").expect("plant the file");
        assert_import_refused(
            &artifact,
            &[],
            1,
            &format!(
                "error: source `{}` is written through `{}`, which already exists\n  note: a \
                 file is written at its path with `.tmp` added and renamed into place, and one it \
                 replaces is moved aside to its path with `.bak` added, so the entry may be one \
                 an earlier run left behind\n  fix: move `{}` aside, then import again\n",
                out.display(),
                scratch.display(),
                scratch.display(),
            ),
        );
        assert_eq!(
            fs::read_to_string(&scratch).expect("the planted file reads"),
            "my notes"
        );
        fs::remove_file(&scratch).expect("clear the planted file");
    }
}

#[test]
fn a_default_out_linked_to_the_imported_file_is_refused_with_no_default_offered() {
    let (_tmp, artifact) = built("cottage.crn", "java", "1.21.4", "cottage.nbt");
    let out = artifact.with_file_name("cottage.raw.crn");
    let scratch = artifact.with_file_name("cottage.raw.crn.tmp");
    fs::hard_link(&artifact, &scratch).expect("hard-link the artifact");

    assert_import_refused(
        &artifact,
        &[],
        2,
        &format!(
            "error: source `{}` would put its scratch file `{}` over the file being imported\n{}",
            out.display(),
            scratch.display(),
            linked_out_fix(""),
        ),
    );
    assert_import_refused(
        &artifact,
        &[Path::new("--out"), &out],
        2,
        &format!(
            "error: `--out {}` would put its scratch file `{}` over the file being imported\n{}",
            out.display(),
            scratch.display(),
            linked_out_fix(""),
        ),
    );
}

#[cfg(unix)]
#[test]
fn an_out_the_file_system_cannot_answer_for_is_refused() {
    let (_tmp, artifact) = built("cottage.crn", "java", "1.21.4", "cottage.nbt");
    let out = artifact.with_file_name("raw.crn");
    let looped = artifact.with_file_name("raw.crn.tmp");
    std::os::unix::fs::symlink("raw.crn.tmp", &looped).expect("symlink to itself");
    let error = fs::metadata(&looped).expect_err("a loop reaches no file");

    assert_import_refused(
        &artifact,
        &[Path::new("--out"), &out],
        1,
        &format!(
            "error: cannot tell whether source `{}` would be written over `{}`, the file being \
             imported: `{}`: {error}\n  note: check that `{}` can be read, or give `--out` a \
             `.crn` path elsewhere\n",
            out.display(),
            artifact.display(),
            looped.display(),
            looped.display(),
        ),
    );
}

#[cfg(unix)]
#[test]
fn the_compile_an_import_names_runs_as_a_shell_reads_it() {
    let (_tmp, artifact) = built("cottage.crn", "java", "1.21.4", "cottage.nbt");
    let dir = artifact.parent().expect("a directory");
    let bin = cargo_bin();
    let bin = bin.parent().expect("a directory").display();
    for (stem, offered) in [
        ("my cottage", "`cairn compile 'my cottage.raw.crn' FLAGS`"),
        ("it's", r"`cairn compile 'it'\''s.raw.crn' FLAGS`"),
        ("-x", "`cairn compile ./-x.raw.crn FLAGS`"),
        ("a`b", r#""cairn compile 'a`b.raw.crn' FLAGS""#),
    ] {
        let file = format!("{stem}.nbt");
        fs::copy(&artifact, dir.join(&file)).expect("copy the artifact");

        let run = cairn_in(dir, &["import", "--", &file]);

        assert_eq!(run.code, Some(0), "{stem}: {}", run.stderr);
        let offered = offered.replace("FLAGS", "--edition java --target 1.21.4");
        assert_eq!(
            run.stderr.lines().last(),
            Some(
                format!(
                    "note: stamped java 1.21.4: the shipped target the file was saved at; \
                     {offered} builds it"
                )
                .as_str()
            ),
        );
        let command = &offered[1..offered.len() - 1];
        let compiled = Command::new("sh")
            .current_dir(dir)
            .args(["-c", &format!("PATH='{bin}'; {command}")])
            .output()
            .expect("run a shell");
        assert_eq!(compiled.status.code(), Some(0), "{stem}");
        assert!(dir.join(format!("{stem}.raw.crn.lock")).is_file(), "{stem}");
    }
}

/// Import `artifact` with `--out` naming `out` beside it, and assert the closing note names no path
/// and the source is there.
#[cfg(any(windows, target_os = "linux"))]
fn assert_compile_named_without_its_path(artifact: &Path, out: &std::ffi::OsStr) {
    let out = artifact.with_file_name(out);

    let run = import(&[artifact, Path::new("--out"), &out]);

    assert_eq!(run.code, Some(0), "{}", run.stderr);
    assert_eq!(
        run.stderr.lines().last(),
        Some(
            "note: stamped java 1.21.4: the shipped target the file was saved at; `cairn compile` \
             with `--edition java --target 1.21.4` builds it"
        ),
    );
    assert!(out.is_file(), "{}", out.display());
}

#[cfg(target_os = "linux")]
#[test]
fn a_source_whose_path_is_not_utf_8_is_left_out_of_the_compile_an_import_names() {
    use std::os::unix::ffi::OsStrExt as _;

    let (_tmp, artifact) = built("cottage.crn", "java", "1.21.4", "cottage.nbt");
    let out = std::ffi::OsStr::from_bytes(b"a\xff.crn");
    assert_compile_named_without_its_path(&artifact, out);
}

#[cfg(windows)]
#[test]
fn a_source_no_quoting_keeps_is_left_out_of_the_compile_an_import_names() {
    let (_tmp, artifact) = built("cottage.crn", "java", "1.21.4", "cottage.nbt");
    assert_compile_named_without_its_path(&artifact, "a$b.crn".as_ref());
}

/// [`built`]'s cottage copied beside itself under `stem`.
fn built_as(stem: &str) -> (tempfile::TempDir, PathBuf) {
    let (tmp, artifact) = built("cottage.crn", "java", "1.21.4", "cottage.nbt");
    let copy = artifact.with_file_name(format!("{stem}.nbt"));
    fs::copy(&artifact, &copy).expect("copy the artifact");
    (tmp, copy)
}

/// The closing note of an import whose source is `source`, where the file system does not take
/// `untaken`: `builds` after the reason for the stamp.
fn lock_too_long(source: &Path, builds: &str, untaken: &Path) -> String {
    format!(
        "note: stamped java 1.21.4: the shipped target the file was saved at; {builds}, since the \
         file system does not take `{}`, which `{}.lock` is written through",
        untaken.display(),
        source.display(),
    )
}

#[test]
fn a_source_whose_lock_name_is_too_long_is_offered_a_compile_with_a_lock_that_fits() {
    let stem = "b".repeat(240);
    let (_tmp, artifact) = built_as(&stem);
    let source = artifact.with_file_name(format!("{stem}.raw.crn"));
    let lock = artifact.with_file_name(format!("{}-6ac00777.lock", &stem[..64]));
    // The lock's own name fits, and its `.tmp` scratch path does not.
    let untaken = artifact.with_file_name(format!("{stem}.raw.crn.lock.tmp"));
    let command = format!(
        "cairn compile {} --edition java --target 1.21.4",
        source.display()
    );

    let run = import(&[&artifact]);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    let offered = format!("`{command} --lock {}` builds it", lock.display());
    assert_eq!(
        run.stderr.lines().last(),
        Some(lock_too_long(&source, &offered, &untaken).as_str()),
    );

    let out = artifact.with_file_name("out");
    let without = Run::from(compile(&source, "java", "1.21.4", &out, None));
    let error = fs::metadata(&untaken).expect_err("the name is too long");
    assert_eq!(
        (without.code, without.stderr),
        (
            Some(1),
            format!(
                "error: lockfile `{}.lock` cannot be written: the file system does not take `{}`: \
                 {error}\n  note: give `--lock` a `.lock` path it takes, such as a shorter one\n",
                source.display(),
                untaken.display(),
            )
        ),
    );
    let with = Run::from(compile(&source, "java", "1.21.4", &out, Some(&lock)));
    assert_eq!((with.code, with.stderr.as_str()), (Some(0), ""));

    fs::write(lock.with_extension("lock.tmp"), "my notes").expect("plant a scratch file");
    let run = import(&[&artifact]);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    let in_words = format!("`{command}` builds it once a `--lock` path is added");
    assert_eq!(
        run.stderr.lines().last(),
        Some(lock_too_long(&source, &in_words, &untaken).as_str()),
    );
}

#[test]
fn a_structure_file_whose_name_is_too_long_is_refused_for_its_own_path() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let file = tmp.path().join(format!("{}.nbt", "b".repeat(300)));
    let error = fs::metadata(&file).expect_err("the name is too long");

    let run = import(&[&file]);

    assert_eq!(
        (run.code, run.stdout.as_str(), run.stderr),
        (
            Some(1),
            "",
            format!("error: cannot read `{}`: {error}\n", file.display())
        ),
    );
}

#[test]
fn an_out_whose_name_is_too_long_is_to_be_given_a_shorter_one() {
    let stem = "b".repeat(244);
    let (_tmp, artifact) = built_as(&stem);
    let source = artifact.with_file_name(format!("{stem}.raw.crn"));
    let untaken = artifact.with_file_name(format!("{stem}.raw.crn.tmp"));
    let error = fs::metadata(&untaken).expect_err("the name is too long");

    assert_import_refused(
        &artifact,
        &[],
        1,
        &format!(
            "error: source `{}` cannot be written: the file system does not take `{}`: {error}\n  \
             note: give `--out` a `.crn` path it takes, such as a shorter one\n",
            source.display(),
            untaken.display(),
        ),
    );
}

#[test]
fn an_out_that_is_no_files_is_refused_naming_a_file_to_write() {
    let (_tmp, artifact) = built("cottage.crn", "java", "1.21.4", "cottage.nbt");
    let dir = artifact.parent().expect("a directory");
    let folder = dir.join("raw");
    fs::create_dir(&folder).expect("make directory");
    let file = dir.join("kept.crn");
    fs::write(&file, "mine").expect("write file");
    let notes = dir.join("notes.md");
    fs::write(&notes, "mine").expect("write file");
    let linked = dir.join("linked.crn");
    fs::hard_link(&artifact, &linked).expect("link the artifact");
    let separated = |path: &Path| path.join("");

    for (out, why, such) in [
        (
            folder.clone(),
            "is a directory",
            Some(folder.join("cottage.raw.crn")),
        ),
        (
            separated(&dir.join("missing")),
            "ends in a separator as a directory's path does",
            Some(dir.join("missing").join("cottage.raw.crn")),
        ),
        (
            separated(&file),
            "ends in a separator as a directory's path does",
            Some(file.clone()),
        ),
        (
            separated(&dir.join("new.crn")),
            "ends in a separator as a directory's path does",
            Some(dir.join("new.crn")),
        ),
        (
            separated(&notes),
            "ends in a separator as a directory's path does",
            None,
        ),
        (
            separated(&artifact),
            "ends in a separator as a directory's path does",
            None,
        ),
        (
            separated(&linked),
            "ends in a separator as a directory's path does",
            None,
        ),
        (
            dir.join("missing").join("absent").join(".."),
            "names no file",
            None,
        ),
    ] {
        let such = such.map_or_else(String::new, |path| {
            format!(", such as `{}`", path.display())
        });
        assert_import_refused(
            &artifact,
            &[Path::new("--out"), &out],
            1,
            &format!(
                "error: source `{}` {why}\n  note: give `--out` a `.crn` path{such}\n",
                out.display(),
            ),
        );
    }
    assert_eq!(fs::read_to_string(&file).expect("read file"), "mine");

    let default = artifact.with_file_name("cottage.raw.crn");
    fs::create_dir(&default).expect("make directory");
    assert_import_refused(
        &artifact,
        &[],
        1,
        &format!(
            "error: source `{0}` is a directory\n  note: move `{0}` aside, or give `--out` a \
             `.crn` path elsewhere\n",
            default.display(),
        ),
    );
}

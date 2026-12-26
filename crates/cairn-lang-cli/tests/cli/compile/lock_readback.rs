//! `cairn compile` reads back the lockfile it is about to replace, per `spec/versioning-editions`
//! "Provenance and lock".

use std::fs;
use std::path::{Path, PathBuf};

use tempfile::TempDir;

use crate::common::{Fixture, Run, compile, compile_as, example_in_tempdir};

fn warning_lines(stderr: &str) -> Vec<&str> {
    stderr
        .lines()
        .filter(|line| line.starts_with("W_") || line.starts_with("warning:"))
        .collect()
}

#[test]
fn a_recompile_for_another_version_prints_the_shape_the_spec_prints() {
    // The exact line `spec/versioning-editions` "Provenance and lock" shows.
    let (_tmp_src, src) = example_in_tempdir("cottage.crn");
    let out_dir = TempDir::new().expect("out");
    let lock = out_dir.path().join("cottage.lock");

    let first = Run::from(compile(
        &src,
        "bedrock",
        "1.21.60",
        out_dir.path(),
        Some(&lock),
    ));
    assert_eq!(first.code, Some(0), "stderr={}", first.stderr);
    assert!(
        warning_lines(&first.stderr).is_empty(),
        "the first compile has nothing to compare against: {:?}",
        warning_lines(&first.stderr),
    );

    let second = Run::from(compile(
        &src,
        "bedrock",
        "1.21.40",
        out_dir.path(),
        Some(&lock),
    ));
    assert_eq!(second.code, Some(0), "stderr={}", second.stderr);
    assert_eq!(
        warning_lines(&second.stderr),
        [
            "W_PREVIOUSLY_VERIFIED_TARGET: verified for 1.21.60/block version 18168865, now \
             1.21.40/18163713."
        ],
        "stderr does not carry the spec's line: {}",
        second.stderr,
    );
    assert!(
        !second.stdout.contains("W_PREVIOUSLY_VERIFIED_TARGET"),
        "the warning must not reach stdout: {}",
        second.stdout,
    );
}

#[test]
fn a_recompile_for_the_same_target_says_nothing() {
    let (_tmp_src, src) = example_in_tempdir("cottage.crn");
    let out_dir = TempDir::new().expect("out");
    let lock = out_dir.path().join("cottage.lock");

    compile(&src, "java", "1.21.4", out_dir.path(), Some(&lock));
    let again = Run::from(compile(&src, "java", "1.21.4", out_dir.path(), Some(&lock)));
    assert_eq!(again.code, Some(0), "stderr={}", again.stderr);
    assert!(
        warning_lines(&again.stderr).is_empty(),
        "an unchanged target should warn about nothing: {:?}",
        warning_lines(&again.stderr),
    );
}

#[test]
fn a_change_of_edition_names_both_editions() {
    // `1.21.4` and `1.21.60` are not comparable without their editions.
    let (_tmp_src, src) = example_in_tempdir("cottage.crn");
    let out_dir = TempDir::new().expect("out");
    let lock = out_dir.path().join("cottage.lock");

    compile(&src, "java", "1.21.4", out_dir.path(), Some(&lock));
    let switched = Run::from(compile(
        &src,
        "bedrock",
        "1.21.60",
        out_dir.path(),
        Some(&lock),
    ));
    assert_eq!(switched.code, Some(0), "stderr={}", switched.stderr);
    let line = switched
        .stderr
        .lines()
        .find(|l| l.starts_with("W_PREVIOUSLY_VERIFIED_TARGET:"))
        .unwrap_or_else(|| panic!("no warning in: {}", switched.stderr));
    assert!(
        line.contains("java 1.21.4") && line.contains("bedrock 1.21.60"),
        "the line should name both editions: {line}",
    );
}

#[test]
fn the_verified_side_names_the_field_the_recorded_edition_actually_has() {
    // Only the left half names the field, so the Bedrock lock has to be the recorded one.
    let (_tmp_src, src) = example_in_tempdir("cottage.crn");
    let out_dir = TempDir::new().expect("out");
    let lock = out_dir.path().join("cottage.lock");

    compile(&src, "bedrock", "1.21.60", out_dir.path(), Some(&lock));
    let switched = Run::from(compile(&src, "java", "1.21.4", out_dir.path(), Some(&lock)));
    let line = switched
        .stderr
        .lines()
        .find(|l| l.starts_with("W_PREVIOUSLY_VERIFIED_TARGET:"))
        .unwrap_or_else(|| panic!("no warning in: {}", switched.stderr));
    assert!(
        line.contains("verified for bedrock 1.21.60/block version 18168865,"),
        "the verified side should name Bedrock's own version field: {line}",
    );
    assert!(
        line.ends_with("now java 1.21.4/4189."),
        "the new side prints the integer bare: {line}",
    );
}

/// A store room whose cauldron, chest and barrel the catalog lists as moving at Java 1.17 and
/// 1.20.5.
const STORE: &str = "theme t:\n  slot wall -> @cobblestone\n\n\
                     struct s size=5x5\n  \
                     floor mat_slot=wall\n  \
                     walls mat_slot=wall height=3\n  \
                     raw_block id=pot mat=minecraft:cauldron at=1,1,1\n  \
                     raw_block id=box mat=minecraft:chest at=2,1,1\n  \
                     raw_block id=keg mat=minecraft:barrel at=3,1,1\n";

/// `source` compiled for `first`, an `(edition, version)`, its lock rewritten by `doctor`, then
/// compiled for `then`, with the lock's path.
fn recompile(
    source: &str,
    first: (&str, &str),
    doctor: impl FnOnce(&str) -> String,
    then: (&str, &str),
) -> (Run, PathBuf) {
    let fixture = Fixture::new(source);
    let lock = fixture.lock();
    let built = Run::from(compile_as(&fixture, first.0, first.1));
    assert_eq!(built.code, Some(0), "stderr={}", built.stderr);
    let written = fs::read_to_string(&lock).expect("read lock");
    fs::write(&lock, doctor(&written)).expect("write lock");
    (Run::from(compile_as(&fixture, then.0, then.1)), lock)
}

/// [`STORE`] compiled for Java `first`, its lock rewritten by `doctor`, then compiled for `then`.
fn recompile_store(first: &str, doctor: impl FnOnce(&str) -> String, then: &str) -> Run {
    recompile(STORE, ("java", first), doctor, ("java", then)).0
}

/// What [`STORE`] moves from Java 1.20.4 to 1.21.4.
const STORE_MOVES: &str = "W_SEMANTIC_SENSITIVITY: 2 members may resolve differently: box (item \
                           format at 1.20.5), keg (item format at 1.20.5)";

/// `doctor` for a lock rewritten to record that nothing verified its target.
fn unverified(written: &str) -> String {
    with_line(written, "verified: true\n", "verified: false\n")
}

#[test]
fn a_retarget_across_a_boundary_names_the_members_it_moves() {
    // 1.20.4 and 1.21.4 lie either side of 1.20.5 only, so the cauldron's 1.17 is not crossed.
    let second = recompile_store("1.20.4", str::to_owned, "1.21.4");
    assert_eq!(second.code, Some(0), "stderr={}", second.stderr);
    assert_eq!(
        warning_lines(&second.stderr),
        [PREVIOUS_TARGET, STORE_MOVES],
        "stderr: {}",
        second.stderr,
    );
    assert!(
        !second.stdout.contains("W_SEMANTIC_SENSITIVITY"),
        "the warning must not reach stdout: {}",
        second.stdout,
    );
}

#[test]
fn a_sensitive_member_is_named_by_its_id_escaped() {
    let source = STORE.replace("id=box", "id=\"b\u{1b}[2Jx\"");
    let (second, _) = recompile(
        &source,
        ("java", "1.20.4"),
        str::to_owned,
        ("java", "1.21.4"),
    );
    assert_eq!(second.code, Some(0), "stderr={}", second.stderr);
    assert_eq!(
        warning_lines(&second.stderr),
        [PREVIOUS_TARGET, &STORE_MOVES.replace("box", "b\\u{1b}[2Jx")],
    );
}

#[test]
fn a_retarget_on_one_side_of_every_boundary_names_no_member() {
    let second = recompile_store("1.21", str::to_owned, "26.3");
    assert_eq!(
        warning_lines(&second.stderr),
        ["W_PREVIOUSLY_VERIFIED_TARGET: verified for 1.21/DataVersion 3953, now 26.3/5023."],
        "stderr: {}",
        second.stderr,
    );
}

#[test]
fn a_lock_spelling_the_targets_version_another_way_records_no_other_target() {
    for label in ["1.21.0", "1.021"] {
        let relabelled = format!("  mc_version: '{label}'\n");
        let second = recompile_store(
            "1.21",
            |written| with_line(written, "  mc_version: '1.21'\n", &relabelled),
            "1.21",
        );
        assert_eq!(second.code, Some(0), "stderr={}", second.stderr);
        assert_eq!(second.stderr, "", "{label}");
    }
}

#[test]
fn a_lock_recording_another_data_version_for_the_targets_version_is_named() {
    let second = recompile_store(
        "1.21",
        |written| with_line(written, "  data_version: 3953\n", "  data_version: 3952\n"),
        "1.21",
    );
    assert_eq!(
        warning_lines(&second.stderr),
        ["W_PREVIOUSLY_VERIFIED_TARGET: verified for 1.21/DataVersion 3952, now 1.21/3953."],
        "stderr: {}",
        second.stderr,
    );
}

#[test]
fn two_versions_sharing_a_block_version_are_two_targets() {
    let (second, _) = recompile(
        STORE,
        ("bedrock", "1.26.60"),
        str::to_owned,
        ("bedrock", "1.21.60"),
    );
    assert_eq!(
        warning_lines(&second.stderr),
        [
            "W_PREVIOUSLY_VERIFIED_TARGET: verified for 1.26.60/block version 18168865, now \
             1.21.60/18168865."
        ],
        "stderr: {}",
        second.stderr,
    );
}

#[test]
fn a_verified_pre_release_stands_where_its_release_does() {
    for (release, recorded, then, warnings) in [
        (
            "1.21",
            "  mc_version: '1.21'\n",
            "1.21",
            &[
                "W_PREVIOUSLY_VERIFIED_TARGET: verified for 1.21-rc1/DataVersion 3953, now \
               1.21/3953.",
            ][..],
        ),
        (
            "1.20.4",
            "  mc_version: 1.20.4\n",
            "1.21.4",
            &[
                "W_PREVIOUSLY_VERIFIED_TARGET: verified for 1.20.4-rc1/DataVersion 3700, now \
                 1.21.4/4189.",
                STORE_MOVES,
            ][..],
        ),
    ] {
        let second = recompile_store(
            release,
            |written| with_line(written, recorded, &format!("  mc_version: {release}-rc1\n")),
            then,
        );
        assert_eq!(warning_lines(&second.stderr), warnings, "{release}");
    }
}

#[test]
fn a_verified_version_the_table_does_not_know_names_every_sensitive_member() {
    // Where the lock's version stood cannot be told, so every boundary may have been crossed.
    let second = recompile_store(
        "1.20.4",
        |written| with_line(written, "  mc_version: 1.20.4\n", "  mc_version: 1.12.2\n"),
        "1.21.4",
    );
    assert_eq!(
        warning_lines(&second.stderr),
        [
            "W_PREVIOUSLY_VERIFIED_TARGET: verified for 1.12.2/DataVersion 3700, now 1.21.4/4189.",
            "W_SEMANTIC_SENSITIVITY: 3 members may resolve differently: pot (cauldron split at \
             1.17), box (item format at 1.20.5), keg (item format at 1.20.5)",
        ],
        "stderr: {}",
        second.stderr,
    );
}

#[test]
fn a_lock_recording_verified_false_is_named_as_recorded_not_verified() {
    // Worded as the `verified target` row words it, since the lock names a target nothing
    // verified.
    let second = recompile_store("1.20.4", unverified, "1.21.4");
    assert_eq!(second.code, Some(0), "stderr={}", second.stderr);
    assert_eq!(
        warning_lines(&second.stderr),
        [PREVIOUS_UNVERIFIED_TARGET, STORE_MOVES],
    );
}

#[test]
fn a_lock_recording_verified_false_for_the_other_edition_names_both_editions() {
    let (second, _) = recompile(
        STORE,
        ("bedrock", "1.21.60"),
        unverified,
        ("java", "1.21.4"),
    );
    assert_eq!(second.code, Some(0), "stderr={}", second.stderr);
    assert_eq!(
        warning_lines(&second.stderr),
        [
            "W_PREVIOUSLY_VERIFIED_TARGET: recorded for bedrock 1.21.60/block version 18168865 \
             (not verified), now java 1.21.4/4189."
        ],
    );
}

#[test]
fn a_lock_recording_verified_false_for_the_same_target_says_nothing() {
    let second = recompile_store("1.21.4", unverified, "1.21.4");
    assert_eq!(second.code, Some(0), "stderr={}", second.stderr);
    assert_eq!(warning_lines(&second.stderr), Vec::<&str>::new());
}

#[test]
fn a_retarget_from_the_other_edition_names_no_sensitive_member() {
    // A Bedrock version says nothing about where a Java boundary lies.
    let fixture = Fixture::new(STORE);
    let built = Run::from(compile_as(&fixture, "bedrock", "1.21.60"));
    assert_eq!(built.code, Some(0), "stderr={}", built.stderr);
    let second = Run::from(compile_as(&fixture, "java", "1.21.4"));
    assert_eq!(second.code, Some(0), "stderr={}", second.stderr);
    assert_eq!(
        warning_lines(&second.stderr),
        [
            "W_PREVIOUSLY_VERIFIED_TARGET: verified for bedrock 1.21.60/block version 18168865, \
             now java 1.21.4/4189."
        ],
    );
}

/// A shed of two unnamed chests, placed once.
const YARD: &str = "theme t:\n  slot wall -> @cobblestone\n\n\
                    def shed size=5x5:\n  \
                    floor mat_slot=wall\n  \
                    walls mat_slot=wall height=3\n  \
                    raw_block mat=minecraft:chest at=1,1,1\n  \
                    raw_block mat=minecraft:chest at=3,1,1\n\n\
                    site yard:\n  \
                    place id=home use=shed theme=t at=origin\n";

/// What [`YARD`] moves from Java 1.20.4 to 1.21.4.
const YARD_MOVES: &str = "W_SEMANTIC_SENSITIVITY: 2 members may resolve differently: raw_block[0] \
                          (item format at 1.20.5), raw_block[1] (item format at 1.20.5)";

/// [`YARD`] built for Java 1.20.4 with its placement id rewritten to one this build refuses, its
/// lock further rewritten by `doctor`, then built for 1.21.4, with the warning on the refused id.
fn recompile_yard_refusing_its_id(doctor: impl FnOnce(&str) -> String) -> (Run, String) {
    let (second, lock) = recompile(
        YARD,
        ("java", "1.20.4"),
        |written| {
            assert!(
                written.contains(
                    "member_version_sensitivity:\n- id: raw_block[0]\n  reason: item format at \
                     1.20.5\n- id: raw_block[1]\n  reason: item format at 1.20.5\n"
                ),
                "each unnamed chest is recorded by its address: {written}",
            );
            doctor(&with_line(written, "  id: home\n", "  id: sub/home\n"))
        },
        ("java", "1.21.4"),
    );
    (second, refused_id_warning(&lock, "sub/home", "/"))
}

#[test]
fn a_lock_recording_a_refused_id_still_names_the_members_a_retarget_moves() {
    let (second, refused) = recompile_yard_refusing_its_id(str::to_owned);
    assert_eq!(second.code, Some(0), "stderr={}", second.stderr);
    assert_eq!(
        warning_lines(&second.stderr),
        [refused.as_str(), PREVIOUS_TARGET, YARD_MOVES],
    );
}

#[test]
fn a_lock_recording_a_refused_id_and_verified_false_is_named_as_recorded() {
    let (second, refused) = recompile_yard_refusing_its_id(unverified);
    assert_eq!(second.code, Some(0), "stderr={}", second.stderr);
    assert_eq!(
        warning_lines(&second.stderr),
        [refused.as_str(), PREVIOUS_UNVERIFIED_TARGET, YARD_MOVES],
    );
}

#[test]
fn the_members_the_lock_recorded_are_not_what_the_warning_reads() {
    // The cottage has no sensitive member, so a list doctored into its lock names nothing now.
    let (_tmp_src, src) = example_in_tempdir("cottage.crn");
    let out_dir = TempDir::new().expect("out");
    let lock = out_dir.path().join("cottage.lock");

    compile(&src, "java", "1.20.4", out_dir.path(), Some(&lock));
    let recorded = fs::read_to_string(&lock).expect("read lock");
    let doctored = with_line(
        &recorded,
        "member_version_sensitivity: []\n",
        "member_version_sensitivity:\n- id: yard_water\n  reason: cauldron split at 1.17\n",
    );
    fs::write(&lock, &doctored).expect("write lock");

    let second = Run::from(compile(&src, "java", "1.21.4", out_dir.path(), Some(&lock)));
    assert_eq!(
        warning_lines(&second.stderr),
        [PREVIOUS_TARGET],
        "stderr: {}",
        second.stderr,
    );
}

#[test]
fn nothing_is_said_about_sensitivity_when_no_member_is_sensitive() {
    let (_tmp_src, src) = example_in_tempdir("cottage.crn");
    let out_dir = TempDir::new().expect("out");
    let lock = out_dir.path().join("cottage.lock");

    compile(&src, "java", "1.20.4", out_dir.path(), Some(&lock));
    let second = Run::from(compile(&src, "java", "1.21.4", out_dir.path(), Some(&lock)));
    assert_eq!(
        warning_lines(&second.stderr),
        [PREVIOUS_TARGET],
        "stderr: {}",
        second.stderr,
    );
}

#[test]
fn a_lockfile_that_does_not_parse_is_reported_rather_than_discarded() {
    let (_tmp_src, src) = example_in_tempdir("cottage.crn");
    let out_dir = TempDir::new().expect("out");
    let lock = out_dir.path().join("cottage.lock");
    fs::write(&lock, "this: [is not, a lockfile\n").expect("write junk");

    let run = Run::from(compile(&src, "java", "1.21.4", out_dir.path(), Some(&lock)));
    assert_eq!(run.code, Some(0), "stderr={}", run.stderr);
    assert_eq!(
        warning_lines(&run.stderr),
        [format!(
            "warning: {}: the existing lockfile could not be read (lockfile YAML: unknown field \
             `this`, expected one of `lock_schema_version`, `source_hash`, `cairn_version`, \
             `target`, `inputs`, `resolved_ir_hash`, `verified`, `member_version_sensitivity`, \
             `placements`, `walkways`), so its target is not compared with this build's; \
             replacing it",
            lock.display(),
        )],
    );
    let replaced = fs::read_to_string(&lock).expect("read lock");
    assert!(
        replaced.starts_with("lock_schema_version:"),
        "the lockfile should still have been replaced: {replaced}",
    );
}

#[test]
fn a_lock_path_that_cannot_be_read_is_reported_without_a_promise_to_replace_it() {
    let (_tmp_src, src) = example_in_tempdir("cottage.crn");
    let out_dir = TempDir::new().expect("out");
    let lock = out_dir.path().join("cottage.lock");
    fs::create_dir(&lock).expect("a directory at the lock path");

    let run = Run::from(compile(&src, "java", "1.21.4", out_dir.path(), Some(&lock)));
    assert_eq!(run.code, Some(1), "stderr={}", run.stderr);
    let lines: Vec<&str> = run.stderr.lines().collect();
    let [warning, error] = lines.as_slice() else {
        panic!(
            "a warning and the write's error expected, got: {}",
            run.stderr
        );
    };
    assert_eq!(
        *warning,
        format!(
            "warning: {}: the existing lockfile could not be read (lockfile I/O: a directory, not \
             a file), so its target is not compared with this build's",
            lock.display(),
        ),
    );
    assert!(
        error.starts_with(&format!("error: writing lockfile `{}`: ", lock.display())),
        "the write fails with the platform's own words: {error}",
    );
}

#[test]
fn a_lockfile_from_a_newer_schema_is_reported_rather_than_read() {
    let (_tmp_src, src) = example_in_tempdir("cottage.crn");
    let out_dir = TempDir::new().expect("out");
    let lock = out_dir.path().join("cottage.lock");

    compile(&src, "java", "1.20.4", out_dir.path(), Some(&lock));
    let recorded = fs::read_to_string(&lock).expect("read lock");
    let doctored = recorded.replace("lock_schema_version: 1\n", "lock_schema_version: 99\n");
    assert_ne!(doctored, recorded, "the fixture did not change the version");
    fs::write(&lock, doctored).expect("write lock");

    let run = Run::from(compile(&src, "java", "1.21.4", out_dir.path(), Some(&lock)));
    assert_eq!(run.code, Some(0), "stderr={}", run.stderr);
    assert!(
        run.stderr
            .contains("the existing lockfile is schema version 99 and this build reads 1"),
        "stderr should name the schema it refused, in its own words: {}",
        run.stderr,
    );
    assert!(
        !run.stderr.contains("could not be read"),
        "a newer document is not a corrupt one: {}",
        run.stderr,
    );
    assert!(
        !run.stderr.contains("W_PREVIOUSLY_VERIFIED_TARGET"),
        "a document that was not read cannot be compared: {}",
        run.stderr,
    );
    let replaced = fs::read_to_string(&lock).expect("read lock");
    assert!(
        replaced.starts_with("lock_schema_version: 1\n"),
        "the lockfile should have been replaced with this build's schema: {replaced}",
    );
}

#[test]
fn the_default_lock_path_is_read_back_too() {
    let (_tmp_src, src) = example_in_tempdir("cottage.crn");
    let out_dir = TempDir::new().expect("out");

    let first = Run::from(compile(&src, "java", "1.20.4", out_dir.path(), None));
    assert_eq!(first.code, Some(0), "stderr={}", first.stderr);
    let default_lock = src.with_extension("crn.lock");
    assert!(
        default_lock.exists(),
        "expected the default lockfile at {}",
        default_lock.display(),
    );

    let second = Run::from(compile(&src, "java", "1.21.4", out_dir.path(), None));
    assert_eq!(
        warning_lines(&second.stderr),
        [PREVIOUS_TARGET],
        "the default path was not read back: {}",
        second.stderr,
    );
}

/// `village.crn` compiled for 1.20.4, its lock rewritten by `doctor`, then recompiled for 1.21.4.
fn recompile_village_over(doctor: impl FnOnce(&str) -> String) -> (Run, String) {
    let (_tmp_src, src) = example_in_tempdir("village.crn");
    let out_dir = TempDir::new().expect("out");
    let lock = out_dir.path().join("village.lock");
    let first = Run::from(compile(&src, "java", "1.20.4", out_dir.path(), Some(&lock)));
    assert_eq!(first.code, Some(0), "stderr={}", first.stderr);
    let written = fs::read_to_string(&lock).expect("read lock");
    let doctored = doctor(&written);
    assert_ne!(doctored, written, "the fixture changed nothing");
    fs::write(&lock, doctored).expect("write lock");
    let run = Run::from(compile(&src, "java", "1.21.4", out_dir.path(), Some(&lock)));
    let replaced = fs::read_to_string(&lock).expect("read lock");
    (run, replaced)
}

/// `written` with the first `recorded` line replaced by `refused`.
fn with_line(written: &str, recorded: &str, refused: &str) -> String {
    let doctored = written.replacen(recorded, refused, 1);
    assert_ne!(doctored, written, "`{recorded}` is not in the lock");
    doctored
}

const PREVIOUS_TARGET: &str =
    "W_PREVIOUSLY_VERIFIED_TARGET: verified for 1.20.4/DataVersion 3700, now 1.21.4/4189.";

/// [`PREVIOUS_TARGET`] for a lock that records `verified: false`.
const PREVIOUS_UNVERIFIED_TARGET: &str = "W_PREVIOUSLY_VERIFIED_TARGET: recorded for \
                                          1.20.4/DataVersion 3700 (not verified), now \
                                          1.21.4/4189.";

/// The warning on the lock at `lock`, refused only for `id`'s `ch`.
fn refused_id_warning(lock: &Path, id: &str, ch: &str) -> String {
    format!(
        "warning: {}: the existing lockfile records an identifier this build refuses (identifier \
         `{id}` contains forbidden character `{ch}`) but is otherwise valid, as one an earlier \
         Cairn wrote would be; it is being replaced",
        lock.display(),
    )
}

/// Assert a lock refused only for `id`'s `ch` was reported, still compared and replaced.
fn assert_refused_but_read(run: &Run, replaced: &str, id: &str, ch: &str) {
    assert_read_despite(
        run,
        replaced,
        id,
        &format!("identifier `{id}` contains forbidden character `{ch}`"),
    );
}

/// Assert a lock refused only for `id`, as `refusal` words it, was reported, compared and replaced.
fn assert_read_despite(run: &Run, replaced: &str, id: &str, refusal: &str) {
    assert_eq!(run.code, Some(0), "stderr={}", run.stderr);
    assert!(
        run.stderr.contains(&format!(
            "the existing lockfile records an identifier this build refuses ({refusal}) but is \
             otherwise valid"
        )),
        "stderr should name the refused id in its own words: {}",
        run.stderr,
    );
    assert!(
        !run.stderr.contains("could not be read"),
        "a lock with a refused id is not a corrupt one: {}",
        run.stderr,
    );
    assert!(
        run.stderr.contains(PREVIOUS_TARGET),
        "the recorded target should still be compared: {}",
        run.stderr,
    );
    assert!(
        !replaced.contains(id),
        "the lockfile should have been replaced: {replaced}",
    );
}

// An earlier Cairn's lock can record an id this build refuses; its target is still compared.

#[test]
fn a_lock_recording_a_placement_id_the_rule_refuses_is_still_read() {
    let id = "sub/home1";
    let (run, replaced) = recompile_village_over(|written| {
        with_line(written, "  id: home1\n", &format!("  id: {id}\n"))
    });
    assert_refused_but_read(&run, &replaced, id, "/");
}

#[test]
fn a_lock_recording_a_walkway_port_the_rule_refuses_is_still_read() {
    let id = "a*b";
    let (run, replaced) = recompile_village_over(|written| {
        with_line(written, "    port: entry\n", &format!("    port: {id}\n"))
    });
    assert_refused_but_read(&run, &replaced, id, "*");
}

#[test]
fn a_lock_recording_a_no_break_space_quotes_it_as_its_escape() {
    // It would print as a plain space, on an id that reads `a b`.
    let id = "a\u{a0}b";
    let (run, replaced) = recompile_village_over(|written| {
        with_line(written, "    port: entry\n", &format!("    port: {id}\n"))
    });
    assert_read_despite(
        &run,
        &replaced,
        id,
        "identifier `a\\u{a0}b` contains forbidden character `\\u{a0}`",
    );
}

#[test]
fn a_lock_recording_a_placement_id_windows_reserves_is_still_read() {
    let id = "CON";
    let (run, replaced) = recompile_village_over(|written| {
        with_line(written, "  id: home1\n", &format!("  id: {id}\n"))
    });
    assert_read_despite(
        &run,
        &replaced,
        id,
        "identifier `CON` is a device name Windows reserves",
    );
}

#[test]
fn a_lock_recording_a_walkway_place_windows_reserves_is_still_read() {
    let id = "lpt¹";
    let (run, replaced) = recompile_village_over(|written| {
        with_line(written, "    place: home1\n", &format!("    place: {id}\n"))
    });
    assert_read_despite(
        &run,
        &replaced,
        id,
        "identifier `lpt¹` is a device name Windows reserves",
    );
}

/// Assert a lock broken besides its refused id is reported unreadable, with `cause`, uncompared.
fn assert_unreadable_despite_refused_id(run: &Run, cause: &str) {
    assert_eq!(run.code, Some(0), "stderr={}", run.stderr);
    assert!(
        run.stderr
            .contains("the existing lockfile could not be read (lockfile YAML: ")
            && run.stderr.contains(cause),
        "stderr should report the lock unreadable because of {cause:?}: {}",
        run.stderr,
    );
    assert!(
        !run.stderr.contains("records an identifier"),
        "a broken lock is not one an earlier Cairn wrote: {}",
        run.stderr,
    );
    assert!(
        !run.stderr.contains("W_PREVIOUSLY_VERIFIED_TARGET"),
        "the target of an unreadable lock is not compared: {}",
        run.stderr,
    );
}

fn with_refused_id(written: &str) -> String {
    with_line(written, "  id: home1\n", "  id: sub/home1\n")
}

#[test]
fn a_lock_missing_a_required_field_is_unreadable_despite_a_refused_id() {
    let (run, _) = recompile_village_over(|written| {
        with_refused_id(&with_line(written, "member_version_sensitivity: []\n", ""))
    });
    assert_unreadable_despite_refused_id(&run, "missing field `member_version_sensitivity`");
}

#[test]
fn a_lock_with_a_malformed_hash_is_unreadable_despite_a_refused_id() {
    let (run, _) = recompile_village_over(|written| {
        let source_hash = written
            .lines()
            .find(|line| line.starts_with("source_hash: "))
            .expect("source_hash");
        with_refused_id(&with_line(
            written,
            source_hash,
            "source_hash: \"NOTAHASH:\"",
        ))
    });
    assert_unreadable_despite_refused_id(&run, "hash is missing the `sha256:` prefix");
}

#[test]
fn a_lock_whose_schema_version_does_not_parse_is_unreadable_despite_a_refused_id() {
    // An unparsed schema version vouches for nothing, so the target beside it is not printed.
    let (run, _) = recompile_village_over(|written| {
        let unversioned = with_line(
            written,
            "lock_schema_version: 1\n",
            "lock_schema_version: \"1\"\n",
        );
        let unknown_target = with_line(
            &unversioned,
            "data_version: 3700\n",
            "data_version: 31337\n",
        );
        with_refused_id(&unknown_target)
    });
    assert_unreadable_despite_refused_id(&run, "lock_schema_version: invalid type: string");
}

#[test]
fn a_lock_carrying_an_unknown_key_is_unreadable_despite_a_refused_id() {
    let (run, _) = recompile_village_over(|written| {
        with_refused_id(&with_line(
            written,
            "  def: cottage\n",
            "  def: cottage\n  tampered: true\n",
        ))
    });
    assert_unreadable_despite_refused_id(&run, "unknown field `tampered`");
}

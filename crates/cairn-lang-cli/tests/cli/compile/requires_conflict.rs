//! `cairn compile` against a floor above the last target that writes a block the build paints:
//! `E_REQUIRES_CONFLICT`, per `spec/versioning-editions` "A floor is weighed against the registry".

use crate::common::{Fixture, Run, STONEBRICK_UNDER_THREE_FLOORS, assert_stream, compile_as};

/// Paints `@stonebrick`, which Bedrock declares last at 1.21.0 and no later version writes.
const STONEBRICK: &str =
    "theme t:\n  slot wall -> @stonebrick\n\nstruct s size=2x2\n  floor mat_slot=wall\n";

fn compiled(source: &str, edition: &str, target: &str) -> (Fixture, Run) {
    let fixture = Fixture::new(source);
    let run = Run::from(compile_as(&fixture, edition, target));
    (fixture, run)
}

#[test]
fn a_floor_above_the_last_target_declaring_a_painted_id_is_refused_whatever_the_target() {
    let source = format!("@requires bedrock version>=1.21.40\n{STONEBRICK}");
    let (fixture, at_floor) = compiled(&source, "bedrock", "1.21.40");
    assert_eq!(at_floor.code, Some(1), "{}", at_floor.stderr);
    assert_stream(
        &at_floor.stderr,
        &[
            (3, 16, "error", "E_UNKNOWN_ID"),
            (1, 1, "error", "E_REQUIRES_CONFLICT"),
        ],
    );
    assert_eq!(fixture.artifacts(), Vec::<String>::new());

    let (fixture, below) = compiled(&source, "bedrock", "1.21.0");
    assert_eq!(below.code, Some(1), "{}", below.stderr);
    let path = fixture.source().display().to_string();
    assert_eq!(
        below.stderr,
        format!(
            "error[E_REQUIRES_CONFLICT]: {path}:1:1: this file requires bedrock version>=1.21.40, \
             but no bedrock target it admits writes `minecraft:stonebrick`, which this build \
             paints.\n  note: {path}:3:16: the last bedrock target that writes \
             `minecraft:stonebrick` is 1.21.0\n  fix: lower the `@requires` floor to 1.21.0 or \
             below, or replace `minecraft:stonebrick` with a block a bedrock target at or above \
             1.21.40 writes\n",
        ),
        "the conflict stops the build ahead of `E_VERSION_CAP`, whose fix it would contradict",
    );
    assert_eq!(fixture.artifacts(), Vec::<String>::new());
}

#[test]
fn an_unshipped_target_is_refused_after_the_conflict() {
    let source = format!("@requires bedrock version>=1.21.40\n{STONEBRICK}");
    let (fixture, run) = compiled(&source, "bedrock", "9.9");
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    let path = fixture.source().display().to_string();
    assert_eq!(
        run.stderr,
        format!(
            "error[E_REQUIRES_CONFLICT]: {path}:1:1: this file requires bedrock version>=1.21.40, \
             but no bedrock target it admits writes `minecraft:stonebrick`, which this build \
             paints.\n  note: {path}:3:16: the last bedrock target that writes \
             `minecraft:stonebrick` is 1.21.0\n  fix: lower the `@requires` floor to 1.21.0 or \
             below, or replace `minecraft:stonebrick` with a block a bedrock target at or above \
             1.21.40 writes\n\
             error: unsupported bedrock target `9.9`. supported targets: 1.21.0, 1.21.40, \
             1.21.60, 1.26.60, 1.26.70, latest\n",
        ),
    );
    assert_eq!(fixture.artifacts(), Vec::<String>::new());
}

#[test]
fn a_floor_a_part_declares_names_the_part_and_its_own_line() {
    let source = "theme t:\n  requires version>=1.21.40\n  slot wall -> @stonebrick\n\nstruct s \
                  size=2x2\n  floor mat_slot=wall\n";
    let (fixture, run) = compiled(source, "bedrock", "1.21.0");
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    let path = fixture.source().display().to_string();
    assert_eq!(
        run.stderr,
        format!(
            "error[E_REQUIRES_CONFLICT]: {path}:2:3: `theme t` requires version>=1.21.40, but no \
             bedrock target it admits writes `minecraft:stonebrick`, which this build \
             paints.\n  `theme t` declares it, and every scope that binds the theme inherits \
             it\n  note: {path}:3:16: the last bedrock target that writes `minecraft:stonebrick` \
             is 1.21.0\n  fix: lower the `requires` floor to 1.21.0 or below, or replace \
             `minecraft:stonebrick` with a block a bedrock target at or above 1.21.40 writes\n",
        ),
    );
}

#[test]
fn a_part_placed_twice_conflicts_once_and_names_its_block_once() {
    let source = "theme t:\n  slot floor -> @stonebrick\n\ndef cottage size=2x2:\n  requires \
                  bedrock version>=1.21.40\n  floor mat_slot=floor\n\nsite hamlet:\n  place id=a \
                  use=cottage theme=t at=origin\n  place id=b use=cottage theme=t east_of=a\n";
    let (fixture, run) = compiled(source, "bedrock", "1.21.0");
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    let path = fixture.source().display().to_string();
    assert_eq!(
        run.stderr,
        format!(
            "error[E_REQUIRES_CONFLICT]: {path}:5:3: `def cottage` requires bedrock \
             version>=1.21.40, but no bedrock target it admits writes `minecraft:stonebrick`, \
             which this build paints.\n  `def cottage` declares it, and every `place use=cottage` \
             inherits it\n  note: {path}:2:17: the last bedrock target that writes \
             `minecraft:stonebrick` is 1.21.0\n  fix: lower the `requires` floor to 1.21.0 or \
             below, or replace `minecraft:stonebrick` with a block a bedrock target at or above \
             1.21.40 writes\n",
        ),
        "one finding for the part, naming the id both placements paint once",
    );
}

#[test]
fn each_floor_above_the_range_is_one_finding_in_source_order() {
    let (fixture, run) = compiled(STONEBRICK_UNDER_THREE_FLOORS, "bedrock", "1.21.0");
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    let path = fixture.source().display().to_string();
    assert_eq!(
        run.stderr,
        format!(
            "error[E_REQUIRES_CONFLICT]: {path}:2:1: this file requires bedrock version>=1.21.40, \
             but no bedrock target it admits writes `minecraft:stonebrick`, which this build \
             paints.\n  note: {path}:5:16: the last bedrock target that writes \
             `minecraft:stonebrick` is 1.21.0\n  fix: lower the `@requires` floor to 1.21.0 or \
             below, or replace `minecraft:stonebrick` with a block a bedrock target at or above \
             1.21.40 writes\nerror[E_REQUIRES_CONFLICT]: {path}:8:3: `def cottage` requires \
             bedrock version>=1.21.40, but no bedrock target it admits writes \
             `minecraft:stonebrick`, which this build paints.\n  `def cottage` declares it, and \
             every `place use=cottage` inherits it\n  note: {path}:5:16: the last bedrock target \
             that writes `minecraft:stonebrick` is 1.21.0\n  fix: lower the `requires` floor to \
             1.21.0 or below, or replace `minecraft:stonebrick` with a block a bedrock target at \
             or above 1.21.40 writes\n",
        ),
        "the floor at 1.21.0 is no finding",
    );
}

#[test]
fn ids_last_declared_at_one_target_are_named_in_source_order() {
    let source = "@requires bedrock version>=1.21.40\n\ntheme t:\n  slot wall -> @monster_egg\n  \
                  slot floor -> @stonebrick\n\nstruct s size=3x3\n  floor mat_slot=floor\n  walls \
                  mat_slot=wall height=2\n";
    let (fixture, run) = compiled(source, "bedrock", "1.21.0");
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    let path = fixture.source().display().to_string();
    assert_eq!(
        run.stderr,
        format!(
            "error[E_REQUIRES_CONFLICT]: {path}:1:1: this file requires bedrock version>=1.21.40, \
             but no bedrock target it admits writes `minecraft:monster_egg`, which this build \
             paints.\n  note: {path}:4:16: the last bedrock target that writes \
             `minecraft:monster_egg` is 1.21.0\n  note: {path}:5:17: the last bedrock target that \
             writes `minecraft:stonebrick` is 1.21.0\n  fix: lower the `@requires` floor to 1.21.0 \
             or below, or replace `minecraft:monster_egg`, `minecraft:stonebrick` with blocks a \
             bedrock target at or above 1.21.40 writes\n",
        ),
    );
}

#[test]
fn a_floor_at_or_below_the_last_target_declaring_a_painted_id_is_no_conflict() {
    for floor in ["1.21.0", "1.20.80"] {
        let source = format!("@requires bedrock version>={floor}\n{STONEBRICK}");
        let (fixture, run) = compiled(&source, "bedrock", "1.21.0");
        assert_eq!(run.code, Some(0), "{floor}: {}", run.stderr);
        assert_eq!(run.stderr, "", "{floor}");
        assert_eq!(
            fixture.artifacts(),
            ["s.crn.lock", "s.mcstructure"],
            "{floor}"
        );
    }
}

#[test]
fn a_floor_no_carried_version_meets_is_left_to_e_version_cap() {
    let source = format!("@requires version>=26.3\n{STONEBRICK}");
    let (fixture, run) = compiled(&source, "bedrock", "1.21.0");
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    let path = fixture.source().display().to_string();
    assert_eq!(
        run.stderr,
        format!(
            "error[E_VERSION_CAP]: {path}:1:1: this file requires version>=26.3 (target \
             1.21.0).\n  supported bedrock targets: 1.21.0, 1.21.40, 1.21.60, 1.26.60, 1.26.70, latest; \
             none meets every floor this build is held to\n  fix: lower the `@requires` floor, or \
             build against java\n",
        ),
        "no bedrock target meets the floor, whatever the build paints",
    );
}

#[test]
fn an_unorderable_floor_is_left_to_its_own_code() {
    let source = format!("@requires version>=1.21.4\n{STONEBRICK}");
    let (_, run) = compiled(&source, "bedrock", "1.21.0");
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    assert_stream(&run.stderr, &[(1, 1, "error", "E_REQUIRES_UNORDERABLE")]);
}

#[test]
fn a_floor_below_the_first_target_declaring_a_painted_id_is_no_conflict() {
    let source = "@requires version>=1.20.4\n\ntheme t:\n  slot floor -> @pale_moss_block\n\n\
                  struct s size=2x2\n  floor mat_slot=floor\n";
    let (fixture, run) = compiled(source, "java", "1.21.4");
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    assert_stream(&run.stderr, &[]);
    assert_eq!(fixture.artifacts(), ["s.crn.lock", "s.nbt"]);
}

/// Java 26.3 spells `chain` `iron_chain`, so no Java target lacks the block.
#[test]
fn a_renamed_id_bounds_no_floor() {
    let source = "@requires java version>=26.3\n\ntheme t:\n  slot floor -> @chain\n\nstruct s \
                  size=2x2\n  floor mat_slot=floor\n";
    let (fixture, run) = compiled(source, "java", "26.3");
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    assert_stream(&run.stderr, &[]);
    assert_eq!(fixture.artifacts(), ["s.crn.lock", "s.nbt"]);
}

#[test]
fn a_floor_scoped_to_the_other_edition_weighs_nothing() {
    let source = format!("@requires java version>=26.3\n{STONEBRICK}");
    let (_, run) = compiled(&source, "bedrock", "1.21.40");
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    assert_stream(&run.stderr, &[(3, 16, "error", "E_UNKNOWN_ID")]);
}

#[test]
fn an_id_no_target_declares_bounds_no_floor() {
    let source = "@requires version>=1.21\n\ntheme t:\n  slot wall -> @no_such_block\n\nstruct s \
                  size=2x2\n  floor mat_slot=wall\n";
    let (_, run) = compiled(source, "java", "26.3");
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    assert_stream(&run.stderr, &[(4, 16, "error", "E_UNKNOWN_ID")]);
}

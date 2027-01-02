//! The commands a compiled `site` is built by, printed after the files it writes.

use crate::common::{Run, cairn_in, example_in_tempdir};

fn compile_village(flags: &[&str]) -> Run {
    let (dir, _) = example_in_tempdir("village.crn");
    let args = [&["compile", "village.crn", "--out", "out"], flags].concat();
    let run = cairn_in(dir.path(), &args);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    run
}

/// What `run` printed after the last `wrote` line.
fn after_the_files(run: &Run) -> Vec<&str> {
    run.stdout
        .lines()
        .skip_while(|line| line.starts_with("wrote "))
        .collect()
}

#[test]
fn a_java_site_ends_with_the_place_template_of_each_file() {
    let run = compile_village(&["--edition", "java", "--target", "1.21.4"]);
    assert_eq!(
        after_the_files(&run),
        [
            "to build the site `hamlet`, run these in order from one spot, once `cairn install` \
             has put its files in a world:",
            "  /place template minecraft:home1 ~ ~ ~",
            "  /place template minecraft:home2 ~15 ~ ~",
            "  /place template minecraft:home3 ~ ~ ~-14",
            "  /place template minecraft:hamlet_walkway_home1_entry__home2_entry ~5 ~ ~8",
            "  /place template minecraft:hamlet_walkway_home1_entry__home3_entry ~5 ~ ~-6",
            "or install them with `--lock village.crn.lock`, which writes one function that \
             runs them all",
        ]
    );
}

#[test]
fn a_bedrock_site_ends_with_the_structure_load_of_each_file() {
    let run = compile_village(&["--edition", "bedrock", "--target", "1.21.60"]);
    assert_eq!(
        after_the_files(&run),
        [
            "to build the site `hamlet`, run these in order from one spot, once its files are in \
             a behavior pack's `structures` folder:",
            "  /structure load \"mystructure:home1\" ~ ~ ~",
            "  /structure load \"mystructure:home2\" ~15 ~ ~",
            "  /structure load \"mystructure:home3\" ~ ~ ~-14",
            "  /structure load \"mystructure:hamlet_walkway_home1_entry__home2_entry\" ~5 ~ ~8",
            "  /structure load \"mystructure:hamlet_walkway_home1_entry__home3_entry\" ~5 ~ ~-6",
        ]
    );
}

#[test]
fn a_schematic_format_prints_no_game_command() {
    for format in ["litematic", "schem"] {
        let run = compile_village(&[
            "--edition",
            "java",
            "--target",
            "1.21.4",
            "--structure-format",
            format,
        ]);
        assert_eq!(after_the_files(&run), Vec::<&str>::new(), "{format}");
    }
}

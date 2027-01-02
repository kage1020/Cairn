//! A reader of the tutorial saves each listing under the name its commands read and runs them.

use std::fs;
use std::path::Path;

use cairn_lang_docs::page;
use tempfile::TempDir;

use crate::common::{Block, blocks, cairn_in};

fn names_a_source(arg: &str) -> bool {
    Path::new(arg).extension() == Some("crn".as_ref())
}

/// Save each listing of the page at `path` in `dir` under the name the command after it reads, run
/// every `cairn` command but `install`, which takes a world, and return the names.
fn follow(path: &str, dir: &Path) -> Vec<String> {
    let page = page(path).unwrap_or_else(|| panic!("this build embeds `{path}`"));
    let mut listing = None;
    let mut saved = Vec::new();
    for Block { language, text } in blocks(page.markdown()) {
        match language {
            "" => {
                assert!(listing.is_none(), "no command reads the listing:\n{text}");
                listing = Some(text);
            }
            "sh" => {
                let commands = text.lines().filter_map(|line| line.strip_prefix("cairn "));
                for command in commands.filter(|command| !command.starts_with("install ")) {
                    let argv: Vec<&str> = command.split_whitespace().collect();
                    if let Some(listing) = listing.take() {
                        let name = argv.iter().find(|arg| names_a_source(arg));
                        let name = name.expect("a command after a listing reads it");
                        fs::write(dir.join(name), listing).expect("write a listing");
                        saved.push((*name).to_owned());
                    }
                    let run = cairn_in(dir, &argv);
                    assert_eq!(run.code, Some(0), "`cairn {command}`:\n{}", run.stderr);
                    assert!(
                        !run.stderr.contains("warning[") && !run.stderr.contains("error["),
                        "`cairn {command}`:\n{}",
                        run.stderr,
                    );
                }
            }
            _ => {}
        }
    }
    assert_eq!(listing, None, "no command reads the last listing");
    saved
}

#[test]
fn every_listing_of_the_tutorial_builds_with_the_commands_under_it() {
    for path in ["tutorial", "ja/tutorial"] {
        let dir = TempDir::new().expect("create a temp dir");
        assert_eq!(
            follow(path, dir.path()),
            [
                "cottage.crn",
                "keep.crn",
                "bungalow.crn",
                "manor.crn",
                "gatehouse.crn",
                "village.crn",
            ],
            "{path}",
        );
        for written in ["cottage.nbt", "cottage.mcstructure", "village/home1.nbt"] {
            assert!(dir.path().join(written).is_file(), "{path}: {written}");
        }
    }
}

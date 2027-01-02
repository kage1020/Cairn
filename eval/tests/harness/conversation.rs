//! What the model is told, and how a program is read out of its reply.

use eval::conversation::{PREAMBLE, edit_task, extract_program, report, system, task};
use eval::spec::{SpecPages, UnknownPage};

use crate::common::target;

#[test]
fn the_task_names_the_target_and_carries_the_prompt_as_written() {
    assert_eq!(
        task("A shed with {program} in it.", &target()),
        "Write a Cairn program for the build below. It is compiled with `cairn compile --edition \
         java --target 1.21.4 main.crn`. Reply with the whole program in one fenced code block \
         marked `cairn`.\n\nA shed with {program} in it."
    );
}

#[test]
fn an_edit_task_quotes_the_program_it_changes() {
    assert_eq!(
        edit_task("struct a size=3x3\n", "Make it {prompt}.", &target()),
        "Here is a Cairn program, compiled with `cairn compile --edition java --target 1.21.4 \
         main.crn`:\n\n```cairn\nstruct a size=3x3\n```\n\nChange it as asked below and leave the \
         rest of the build as it is. Reply with the whole changed program in one fenced code block \
         marked `cairn`.\n\nMake it {prompt}."
    );
}

#[test]
fn a_report_quotes_what_cairn_printed_under_the_command_that_printed_it() {
    let printed = "main.crn:2:3: error[E_X]: wrong\n  note: fix it {command}\n";
    assert_eq!(
        report("check", printed, &target()),
        "`cairn check --edition java --target 1.21.4 main.crn` reports:\n\nmain.crn:2:3: \
         error[E_X]: wrong\n  note: fix it {command}\n\nFix the program and reply with the whole \
         corrected program in one fenced code block marked `cairn`."
    );
    assert_eq!(
        report("compile", printed, &target()),
        "`cairn compile --edition java --target 1.21.4 main.crn` reports:\n\nmain.crn:2:3: \
         error[E_X]: wrong\n  note: fix it {command}\n\nFix the program and reply with the whole \
         corrected program in one fenced code block marked `cairn`."
    );
}

#[test]
fn the_program_is_the_last_block_marked_cairn() {
    let unmarked_between = "First a sketch.\n\n```cairn\nstruct a size=3x3\n```\n\nNot this:\n\n\
                            ```text\nstruct b size=3x3\n```\n\nThe program:\n\n~~~~crn title\n\
                            struct c size=3x3\n```\n  floor mat_slot=f\n~~~~\n";
    let unmarked_after =
        "```cairn\nstruct a size=3x3\n```\n\nRun:\n\n```sh\ncairn compile main.crn\n```\n";
    let in_a_paragraph = "The program:\n```cairn\nstruct a size=3x3\n```\nDone.\n";
    assert_eq!(
        [unmarked_between, unmarked_after, in_a_paragraph].map(extract_program),
        [
            Some("struct c size=3x3\n```\n  floor mat_slot=f\n".to_owned()),
            Some("struct a size=3x3\n".to_owned()),
            Some("struct a size=3x3\n".to_owned()),
        ]
    );
}

#[test]
fn each_line_of_an_indented_block_loses_up_to_the_fences_indentation() {
    let shallower = "   ```crn\nstruct a size=3x3\n  floor mat_slot=f\n      walls\n   ```\n";
    assert_eq!(
        extract_program(shallower).as_deref(),
        Some("struct a size=3x3\nfloor mat_slot=f\n   walls\n")
    );
}

#[test]
fn a_block_fenced_inside_a_list_item_or_a_blockquote_is_the_program() {
    let item = "1. ```cairn\n   struct a size=3x3\n     floor mat_slot=f\n   ```\n";
    let quoted = "> ```crn\n> struct a size=3x3\n>   floor mat_slot=f\n> ```\n";
    let listed = "Here is the build:\n\n1. The hut:\n\n   ```cairn\n   @cairn 2026.06\n\n   \
                  struct hut size=5x5\n     walls mat_slot=wall height=3\n   ```\n";
    assert_eq!(
        [item, quoted, listed].map(extract_program),
        [
            Some("struct a size=3x3\n  floor mat_slot=f\n".to_owned()),
            Some("struct a size=3x3\n  floor mat_slot=f\n".to_owned()),
            Some(
                "@cairn 2026.06\n\nstruct hut size=5x5\n  walls mat_slot=wall height=3\n"
                    .to_owned()
            ),
        ]
    );
}

#[test]
fn a_fence_indented_four_spaces_or_by_a_tab_is_content() {
    let closing = "```cairn\nstruct a size=3x3\n    ```\n  floor mat_slot=f\n```\n";
    let tabbed_closing = "```cairn\nstruct a size=3x3\n\t```\n  floor mat_slot=f\n```\n";
    assert_eq!(
        [closing, tabbed_closing].map(extract_program),
        [
            Some("struct a size=3x3\n    ```\n  floor mat_slot=f\n".to_owned()),
            Some("struct a size=3x3\n\t```\n  floor mat_slot=f\n".to_owned()),
        ]
    );
    let opening = "    ```cairn\n    struct a size=3x3\n    ```\n";
    let tabbed = "\t```cairn\nstruct a size=3x3\n```\n";
    assert_eq!([opening, tabbed].map(extract_program), [None, None]);
}

#[test]
fn a_reply_with_no_closed_block_marked_cairn_has_no_program() {
    for reply in [
        "```\nstruct a size=3x3\n```\n",
        "```cairn\nstruct a size=3x3\n",
        "```cairn\n",
        "```cairn\nstruct a\n   ",
        "```cairn\n  ",
        "1. ```cairn\n   struct a size=3x3\n2. The rest.\n",
        "- ```cairn\n  struct a\n\n  ",
        "> ```cairn\n> struct a size=3x3\n\nThe rest.\n",
        "> ```cairn\n> struct a\n> ",
        "> ```cairn\n> struct a\n>",
        "No program.",
    ] {
        assert_eq!(extract_program(reply), None, "{reply:?}");
    }
}

#[test]
fn an_empty_block_its_fence_closes_is_an_empty_program() {
    assert_eq!(extract_program("```cairn\n```").as_deref(), Some(""));
}

#[test]
fn a_block_the_reply_stops_inside_leaves_the_closed_block_before_it_the_program() {
    let reply = "```cairn\nstruct a size=3x3\n```\n\n```cairn\nstruct b\n";
    assert_eq!(
        extract_program(reply).as_deref(),
        Some("struct a size=3x3\n")
    );
}

#[test]
fn a_reply_with_crlf_line_endings_reads_as_one_with_lf() {
    let closed = "```cairn\r\nstruct a\r\n```\r\n";
    let unclosed = "```cairn\r\nstruct a\r\n";
    assert_eq!(
        [closed, unclosed].map(extract_program),
        [Some("struct a\n".to_owned()), None]
    );
}

#[test]
fn the_system_prompt_carries_every_english_spec_page_and_no_other() {
    let pages = SpecPages::embedded();
    let spec =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../website/src/content/docs/spec");
    let files = std::fs::read_dir(spec)
        .expect("the spec directory reads")
        .filter(|entry| {
            entry
                .as_ref()
                .is_ok_and(|entry| entry.path().extension().is_some_and(|ext| ext == "md"))
        })
        .count();
    assert_eq!(pages.count(), files);
    assert_eq!(pages.text().matches("<page path=\"/spec/").count(), files);
    assert_eq!(pages.text().matches("<page path=\"/ja/").count(), 0);
    assert!(pages.text().starts_with("<page path=\"/spec/\">\n# "));
    assert_eq!(system(&pages), format!("{PREAMBLE}\n\n{}", pages.text()));
}

#[test]
fn the_pages_a_run_names_are_the_only_ones_in_its_system_prompt() {
    let pages = SpecPages::named(&["authoring"]).expect("this checkout embeds the page");
    let page = cairn_lang_docs::page("authoring").expect("this checkout embeds the page");
    assert_eq!(pages.count(), 1);
    assert_eq!(
        pages.text(),
        format!("<page path=\"/authoring/\">\n{}</page>\n", page.document())
    );
    assert_eq!(
        SpecPages::named(&["authoring", "house"]),
        Err(UnknownPage("house".to_owned()))
    );
}

//! `cargo eval` itself: what only the command line does.

use std::fs;
use std::process::{Command, Output};

use eval::compare::compare;
use eval::record::RunRecord;
use eval::spec::SpecPages;

use crate::common::{self, MODEL};

fn harness() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_eval"));
    command.env_remove("ANTHROPIC_API_KEY");
    command
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).expect("the harness prints UTF-8")
}

fn replayed(dir: &std::path::Path, flags: &[&str]) -> Output {
    let replay = dir.join("replay.toml");
    fs::write(&replay, common::replay_file()).expect("the replay is written");
    harness()
        .args([
            "run",
            "--model",
            MODEL,
            "--edition",
            "java",
            "--target",
            "1.21.4",
        ])
        .arg("--replay")
        .arg(&replay)
        .arg("--prompts")
        .arg(common::fixture("prompts"))
        .arg("--cairn")
        .arg(common::cairn())
        .arg("--out")
        .arg(dir.join("record.json"))
        .args(flags)
        .output()
        .expect("the harness runs")
}

fn written(dir: &std::path::Path) -> RunRecord {
    let record = fs::read_to_string(dir.join("record.json")).expect("the record is written");
    RunRecord::from_json(&record).expect("the record reads back")
}

#[test]
fn run_writes_the_record_and_reports_each_prompt_as_it_ends() {
    let dir = tempfile::tempdir().expect("a scratch directory");
    let output = replayed(dir.path(), &[]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    assert_eq!(
        text(&output.stderr),
        "hut: failed after 4 attempts\n\
         pavilion: converged on attempt 1\n\
         shed: converged on attempt 2\n\
         hut-roof: skipped: `hut` did not converge\n\
         shed-window: converged on attempt 1\n\
         zero-shot 1/3, converged 2/3, edits measured 1/2, 8 requests\n"
    );
    assert_eq!(text(&output.stdout), "");
    assert_eq!(written(dir.path()), common::replayed_run());
}

#[test]
fn run_gives_the_model_the_pages_it_names_in_place_of_the_spec() {
    let dir = tempfile::tempdir().expect("a scratch directory");
    let output = replayed(dir.path(), &["--page", "authoring", "--page", "spec/lint"]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    let pages = SpecPages::named(&["authoring", "spec/lint"]).expect("this checkout embeds both");
    assert_eq!(
        written(dir.path()),
        RunRecord {
            spec_pages: pages.hash(),
            ..common::replayed_run()
        }
    );
}

#[test]
fn run_refuses_a_page_this_checkout_does_not_embed() {
    let dir = tempfile::tempdir().expect("a scratch directory");
    let output = replayed(dir.path(), &["--page", "my-house"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        text(&output.stderr),
        "error: there is no page `my-house`; name one that `cairn docs` lists, such as \
         `authoring`\n"
    );
    assert!(!dir.path().join("record.json").exists());
}

#[test]
fn run_refuses_an_out_it_cannot_write_before_it_asks_anything() {
    let dir = tempfile::tempdir().expect("a scratch directory");
    let out = dir.path().join("missing").join("record.json");
    let output = harness()
        .args([
            "run",
            "--model",
            MODEL,
            "--edition",
            "java",
            "--target",
            "1.21.4",
            "--replay",
            "no-such-replay.toml",
        ])
        .arg("--out")
        .arg(&out)
        .output()
        .expect("the harness runs");
    assert_eq!(output.status.code(), Some(1));
    let stderr = text(&output.stderr);
    let expected = format!("error: cannot write the record to {}: ", out.display());
    assert!(
        stderr.starts_with(&expected)
            && stderr.ends_with("; name a file in a directory that exists and can be written\n"),
        "{stderr}"
    );
}

#[test]
fn a_run_that_stops_writes_what_ended_before_it_and_fails() {
    let dir = tempfile::tempdir().expect("a scratch directory");
    let file = common::replay_file();
    let start = file
        .find("[[conversation]]\nid = \"pavilion\"")
        .expect("pavilion is replayed");
    let end = start + file[start..].find("]\n\n").expect("its table ends") + 3;
    let replay = dir.path().join("replay.toml");
    fs::write(&replay, format!("{}{}", &file[..start], &file[end..]))
        .expect("the replay is written");
    let output = harness()
        .args([
            "run",
            "--model",
            MODEL,
            "--edition",
            "java",
            "--target",
            "1.21.4",
        ])
        .arg("--replay")
        .arg(&replay)
        .arg("--prompts")
        .arg(common::fixture("prompts"))
        .arg("--cairn")
        .arg(common::cairn())
        .arg("--out")
        .arg(dir.path().join("record.json"))
        .output()
        .expect("the harness runs");
    assert_eq!(
        (output.status.code(), text(&output.stderr)),
        (
            Some(1),
            "hut: failed after 4 attempts\n\
             zero-shot 0/1, converged 0/1, edits measured 0/0, 4 requests\n\
             error: the run stopped at prompt `pavilion`, attempt 1: the replay has no reply 1 for \
             conversation `pavilion`; the record holds the prompts that ended before it\n"
                .to_owned()
        )
    );
    let written = RunRecord::from_json(
        &fs::read_to_string(dir.path().join("record.json")).expect("the record is written"),
    )
    .expect("the record reads back");
    let kept: Vec<&str> = written
        .prompts
        .iter()
        .map(|prompt| prompt.id.as_str())
        .collect();
    assert_eq!(
        (kept, written.stopped.map(|stopped| stopped.prompt)),
        (vec!["hut"], Some("pavilion".to_owned()))
    );
}

#[test]
fn run_names_no_model_or_target_of_its_own() {
    let output = harness()
        .args(["run", "--replay", "replay.toml"])
        .output()
        .expect("the harness runs");
    assert_eq!(output.status.code(), Some(2));
    assert!(
        text(&output.stderr).starts_with(
            "error: the following required arguments were not provided:\n  --model <MODEL>\n  \
             --edition <EDITION>\n  --target <TARGET>\n"
        ),
        "{}",
        text(&output.stderr)
    );
}

#[test]
fn run_without_a_key_or_a_replay_asks_for_a_key_before_any_request() {
    let output = harness()
        .args([
            "run",
            "--model",
            MODEL,
            "--edition",
            "java",
            "--target",
            "1.21.4",
        ])
        .output()
        .expect("the harness runs");
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        text(&output.stderr),
        "error: ANTHROPIC_API_KEY is not set; set it to an Anthropic API key, or pass `--replay` \
         to answer from recorded replies\n"
    );
    assert_eq!(text(&output.stdout), "");
}

#[test]
fn compare_prints_what_the_library_compares() {
    let dir = tempfile::tempdir().expect("a scratch directory");
    let baseline = common::replayed_run();
    let mut proposal = baseline.clone();
    proposal.compiler_commit = Some("proposal".to_owned());
    for (name, record) in [("baseline.json", &baseline), ("proposal.json", &proposal)] {
        fs::write(
            dir.path().join(name),
            serde_json::to_string(record).expect("a record serializes"),
        )
        .expect("the record is written");
    }
    let output = harness()
        .arg("compare")
        .arg(dir.path().join("baseline.json"))
        .arg(dir.path().join("proposal.json"))
        .output()
        .expect("the harness runs");
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    assert_eq!(
        text(&output.stdout),
        compare(&baseline, &proposal)
            .expect("the runs asked the same thing")
            .to_string()
    );
}

#[test]
fn compare_refuses_runs_of_different_models() {
    let dir = tempfile::tempdir().expect("a scratch directory");
    let baseline = common::replayed_run();
    let mut proposal = baseline.clone();
    proposal.model = "other-placeholder".to_owned();
    for (name, record) in [("baseline.json", &baseline), ("proposal.json", &proposal)] {
        fs::write(
            dir.path().join(name),
            serde_json::to_string(record).expect("a record serializes"),
        )
        .expect("the record is written");
    }
    let output = harness()
        .arg("compare")
        .arg(dir.path().join("baseline.json"))
        .arg(dir.path().join("proposal.json"))
        .output()
        .expect("the harness runs");
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        text(&output.stderr),
        "error: the records differ in model, so the runs did not ask the same thing; run both \
         through the same backend, with the same prompt set, model, edition, target and \
         max_tokens\n"
    );
    assert_eq!(text(&output.stdout), "");
}

//! The command line a user meets. The version is checked against the one cargo derived, so a
//! `CAIRN_VERSION` that stops tracking the workspace shows up here.

use std::process::Command;

/// The version cargo derived for this crate from `[workspace.package]`.
const WORKSPACE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The exit code, stdout and stderr of `cairn-lsp` with `args`.
fn run(args: &[&str]) -> (Option<i32>, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_cairn-lsp"))
        .args(args)
        .output()
        .expect("spawn cairn-lsp");
    (
        output.status.code(),
        String::from_utf8(output.stdout).expect("stdout is utf-8"),
        String::from_utf8(output.stderr).expect("stderr is utf-8"),
    )
}

#[test]
fn a_version_flag_prints_the_workspace_version() {
    for flag in ["-V", "--version"] {
        let version = format!("cairn-lsp {WORKSPACE_VERSION}\n");
        assert_eq!(run(&[flag]), (Some(0), version, String::new()), "{flag}");
    }
}

#[test]
fn a_help_flag_prints_the_usage_and_every_option() {
    let help = "\
cairn-lsp — Cairn language server (Language Server Protocol over stdio)

USAGE:
    cairn-lsp [OPTIONS]

OPTIONS:
        --stdio      Speak LSP over stdin/stdout (same as no arguments)
    -V, --version    Print version and exit
    -h, --help       Print this help and exit

With no arguments the process speaks LSP over stdin/stdout. Editors spawn
this binary and communicate via Content-Length framed JSON-RPC.
";
    for flag in ["-h", "--help"] {
        assert_eq!(
            run(&[flag]),
            (Some(0), help.to_owned(), String::new()),
            "{flag}"
        );
    }
}

#[test]
fn an_unknown_flag_is_refused_with_the_flags_there_are() {
    let error = "error: unknown argument `--nope`. Valid: --stdio, -V/--version, -h/--help. Fix: \
                 run `cairn-lsp` with no arguments to start the LSP server.\n";
    assert_eq!(run(&["--nope"]), (Some(2), String::new(), error.to_owned()));
}

#[test]
fn an_argument_after_any_flag_is_refused_naming_both() {
    for flag in ["-V", "--version", "-h", "--help", "--stdio"] {
        let error = format!(
            "error: unexpected argument `garbage` after `{flag}`. Fix: `cairn-lsp {flag}` takes no \
             further arguments.\n"
        );
        assert_eq!(
            run(&[flag, "garbage"]),
            (Some(2), String::new(), error),
            "{flag}"
        );
    }
}

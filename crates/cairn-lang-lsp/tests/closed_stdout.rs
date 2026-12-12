//! A `cairn-lsp` whose stdout no one reads. It is a binary of its own: a test running beside it
//! that spawns a process can fork between this test's pipe and its spawn, and while that child
//! holds a copy of the read end, the server's write succeeds.

use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn a_writer_failure_before_shutdown_still_says_the_session_ended_without_it() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_cairn-lsp"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn cairn-lsp");
    // The server's first write, the `initialize` response, fails.
    drop(child.stdout.take());
    let mut stdin = child.stdin.take().expect("piped stdin");
    for message in [
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": { "capabilities": {} },
        }),
        serde_json::json!({ "jsonrpc": "2.0", "method": "initialized", "params": {} }),
    ] {
        let body = serde_json::to_string(&message).expect("serialise message");
        write!(stdin, "Content-Length: {}\r\n\r\n{}", body.len(), body)
            .expect("write to server stdin");
    }
    drop(stdin);
    let output = child.wait_with_output().expect("wait for server exit");
    assert_eq!(output.status.code(), Some(1), "the transport failed");
    let stderr = String::from_utf8(output.stderr).expect("utf-8 stderr");
    let logged: Vec<&str> = stderr.lines().collect();
    assert!(
        logged.len() == 1
            && logged[0].starts_with("error: ")
            && logged[0].ends_with("; the session ended without `shutdown`"),
        "the writer's error should be the one line, and say `shutdown` never came, got: {logged:?}",
    );
}

//! A session over stdio: how each way it ends exits and logs, the line each dropped notification
//! logs, and the diagnostics route and client commands `initialize` settles. What the dispatch loop
//! answers is tested beside `server.rs`.

use crate::common::{CLEAN, DUPLICATE, FLOOR, Server, TEST_URI, diagnostics_of, finding, label};

#[test]
fn initialize_advertises_sync_completion_hover_quick_fixes_and_pulled_diagnostics_and_shuts_down_clean()
 {
    let (server, response) = Server::start();
    assert_eq!(response.get("id"), Some(&serde_json::json!(1)));
    let capabilities = &response["result"]["capabilities"];
    let sync = &capabilities["textDocumentSync"];
    assert_eq!(sync["openClose"], serde_json::json!(true));
    assert_eq!(sync["change"], serde_json::json!(1), "change kind FULL");
    assert_eq!(
        capabilities["completionProvider"]["triggerCharacters"],
        serde_json::json!(["@", "=", "."]),
    );
    assert_eq!(
        capabilities["diagnosticProvider"]["identifier"],
        serde_json::json!("cairn"),
    );
    assert_eq!(capabilities["hoverProvider"], serde_json::json!(true));
    assert_eq!(
        capabilities["codeActionProvider"],
        serde_json::json!({ "codeActionKinds": ["quickfix"] }),
    );
    server.shutdown();
}

#[test]
fn a_client_that_declares_it_runs_set_target_is_offered_it() {
    for (commands, offered) in [
        (
            serde_json::json!(["cairn.setTarget"]),
            vec!["cairn.setTarget"],
        ),
        (serde_json::json!([]), vec![]),
    ] {
        let (mut server, _) = Server::start_declaring(&serde_json::json!({
            "experimental": { "commands": { "commands": commands } },
        }));
        server.send(&serde_json::json!({
            "jsonrpc": "2.0",
            "method": "workspace/didChangeConfiguration",
            "params": { "settings": { "cairn": { "edition": "java", "target": "1.21" } } },
        }));
        server.did_open(FLOOR, 1);
        let published = server.read_until_method("textDocument/publishDiagnostics");
        server.send(&serde_json::json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "textDocument/codeAction",
            "params": {
                "textDocument": { "uri": TEST_URI },
                "range": published["params"]["diagnostics"][0]["range"],
                "context": { "diagnostics": published["params"]["diagnostics"] },
            },
        }));
        let actions = server.read_response(2)["result"].take();
        let run: Vec<_> = actions
            .as_array()
            .expect("a list of actions")
            .iter()
            .filter_map(|action| action["command"]["command"].as_str())
            .collect();
        assert_eq!(run, offered, "{actions}");
        server.shutdown();
    }
}

#[test]
fn a_client_that_declares_pulled_diagnostics_is_answered_and_not_published_to() {
    let (mut server, _) = Server::start_declaring(&serde_json::json!({
        "textDocument": { "diagnostic": { "dynamicRegistration": false } },
    }));
    server.did_open(DUPLICATE, 1);
    server.send(&serde_json::json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": "textDocument/diagnostic",
        "params": { "textDocument": { "uri": TEST_URI } },
    }));
    // Another thread answers the pull, so `shutdown` waits until that answer is in.
    let mut sequence = vec![label(&server.read_message())];
    sequence.extend(server.end().iter().map(label));
    assert_eq!(sequence, ["answer to 2", "answer to 99"]);
}

#[test]
fn exit_without_shutdown_exits_nonzero() {
    let (mut server, _) = Server::start();
    server.send(&serde_json::json!({
        "jsonrpc": "2.0",
        "method": "exit",
    }));
    let status = server.child.wait().expect("wait for server exit");
    assert_eq!(
        status.code(),
        Some(1),
        "exit before shutdown should exit non-zero",
    );
}

#[test]
fn malformed_notifications_are_logged_and_skipped() {
    let (mut server, _) = Server::start();
    server.send(&serde_json::json!({
        "jsonrpc": "2.0",
        "method": "textDocument/didOpen",
        "params": { "textDocument": { "uri": TEST_URI } },
    }));
    server.send(&serde_json::json!({
        "jsonrpc": "2.0",
        "method": "textDocument/didChange",
        "params": {
            "textDocument": { "uri": TEST_URI, "version": 2 },
            "contentChanges": [],
        },
    }));
    assert_eq!(
        [server.read_stderr_line(), server.read_stderr_line()],
        [
            "cairn-lsp: ignoring malformed `textDocument/didOpen` notification: missing field \
             `languageId`",
            "cairn-lsp: ignoring `textDocument/didChange` notification with empty contentChanges",
        ]
    );
    server.did_open(CLEAN, 3);
    let message = server.read_until_method("textDocument/publishDiagnostics");
    assert_eq!(diagnostics_of(&message).len(), 0);
    server.shutdown();
}

#[test]
fn a_change_to_a_closed_document_is_logged_with_its_uri() {
    let (mut server, _) = Server::start();
    server.did_open(DUPLICATE, 1);
    server.read_until_method("textDocument/publishDiagnostics");
    server.send(&serde_json::json!({
        "jsonrpc": "2.0",
        "method": "textDocument/didClose",
        "params": { "textDocument": { "uri": TEST_URI } },
    }));
    server.read_until_method("textDocument/publishDiagnostics");
    server.send(&serde_json::json!({
        "jsonrpc": "2.0",
        "method": "textDocument/didChange",
        "params": {
            "textDocument": { "uri": TEST_URI, "version": 2 },
            "contentChanges": [{ "text": DUPLICATE }],
        },
    }));
    assert_eq!(
        server.read_stderr_line(),
        format!(
            "cairn-lsp: ignoring `textDocument/didChange` for {TEST_URI}: the document is not open"
        )
    );
    server.shutdown();
}

#[test]
fn closing_stdin_without_exit_says_the_session_ended_abnormally() {
    let (mut server, _) = Server::start();
    server.did_open(CLEAN, 1);
    server.read_until_method("textDocument/publishDiagnostics");
    drop(server.stdin);
    let status = server.child.wait().expect("wait for server exit");
    assert_eq!(
        status.code(),
        Some(0),
        "there is nobody to report an error to"
    );
    let logged: Vec<String> = server.stderr.iter().collect();
    assert_eq!(
        logged,
        ["cairn-lsp: client closed stdin without `shutdown`; the session ended abnormally"]
    );
}

#[test]
fn closing_stdin_after_shutdown_is_not_abnormal() {
    let (mut server, _) = Server::start();
    server.did_open(CLEAN, 1);
    server.read_until_method("textDocument/publishDiagnostics");
    server.request_shutdown();
    drop(server.stdin);
    let status = server.child.wait().expect("wait for server exit");
    assert_eq!(status.code(), Some(0));
    let logged: Vec<String> = server.stderr.iter().collect();
    assert!(
        logged.is_empty(),
        "the client said `shutdown`, so the teardown was orderly, got: {logged:?}",
    );
}

#[test]
fn a_clean_session_says_nothing_on_stderr() {
    let (mut server, _) = Server::start();
    server.did_open(CLEAN, 1);
    server.read_until_method("textDocument/publishDiagnostics");
    server.request_shutdown();
    server.send(&serde_json::json!({ "jsonrpc": "2.0", "method": "exit" }));
    let status = server.child.wait().expect("wait for server exit");
    assert_eq!(status.code(), Some(0));
    let logged: Vec<String> = server.stderr.iter().collect();
    assert!(
        logged.is_empty(),
        "a clean session is quiet, got: {logged:?}"
    );
}

#[test]
fn the_stdio_flag_a_client_appends_still_starts_the_server() {
    let (mut server, response) = Server::start_with_args(&["--stdio"]);
    assert_eq!(response.get("id"), Some(&serde_json::json!(1)));
    assert_eq!(
        response["result"]["capabilities"]["textDocumentSync"]["change"],
        serde_json::json!(1),
        "`--stdio` should answer `initialize` like the bare command: {response}",
    );
    server.did_open(DUPLICATE, 1);
    let message = server.read_until_method("textDocument/publishDiagnostics");
    let published: Vec<String> = diagnostics_of(&message).iter().map(finding).collect();
    assert_eq!(
        published,
        [
            "E_DUPLICATE_SIZE 0:18-0:26",
            "E_MISSING_MATERIAL 1:2-1:25",
            "E_DUPLICATE_ARG 1:17-1:25",
            "E_DUPLICATE_ID 3:7-3:15",
            "E_INVALID_MEMBER 2:2-2:15",
            "E_INVALID_MEMBER 3:2-3:15",
        ]
    );
    server.shutdown();
}

#[test]
fn a_refused_revision_is_logged_with_the_event_and_the_lines_there_were() {
    // The second revision's insert is applied before its refused event, so the text has 5 lines.
    let (mut server, _) = Server::start();
    server.did_open("@cairn 2026.06\nstruct s size=3x3\n  bogus!!\n", 1);
    server.read_until_method("textDocument/publishDiagnostics");
    server.send(&serde_json::json!({
        "jsonrpc": "2.0",
        "method": "textDocument/didChange",
        "params": {
            "textDocument": { "uri": TEST_URI, "version": 2 },
            "contentChanges": [{
                "range": {
                    "start": { "line": 5, "character": 0 },
                    "end": { "line": 5, "character": 0 },
                },
                "text": "bogus!!",
            }],
        },
    }));
    assert_eq!(
        server.read_stderr_line(),
        format!(
            "cairn-lsp: ignoring `textDocument/didChange` for {TEST_URI}: contentChanges[0] edits \
             5:0..5:0, but the text it applies to has 4 lines (0 to 3)"
        )
    );
    server.send(&serde_json::json!({
        "jsonrpc": "2.0",
        "method": "textDocument/didChange",
        "params": {
            "textDocument": { "uri": TEST_URI, "version": 3 },
            "contentChanges": [
                {
                    "range": {
                        "start": { "line": 0, "character": 0 },
                        "end": { "line": 0, "character": 0 },
                    },
                    "text": "# note\n",
                },
                {
                    "range": {
                        "start": { "line": 9, "character": 0 },
                        "end": { "line": 9, "character": 0 },
                    },
                    "text": "bogus!!",
                },
            ],
        },
    }));
    assert_eq!(
        server.read_stderr_line(),
        format!(
            "cairn-lsp: ignoring `textDocument/didChange` for {TEST_URI}: contentChanges[1] edits \
             9:0..9:0, but the text it applies to has 5 lines (0 to 4)"
        )
    );
    server.shutdown();
}

#[test]
fn an_unreadable_frame_is_not_reported_as_the_client_closing_stdin() {
    for frame in [
        &b"Content-Length: 10\r\n\r\n{not json}"[..],
        &b"Content-Length: abc\r\n\r\n"[..],
    ] {
        let (mut server, _) = Server::start();
        server.send_raw(frame);
        drop(server.stdin);
        let status = server.child.wait().expect("wait for server exit");
        assert_eq!(status.code(), Some(1), "the transport failed");
        let logged: Vec<String> = server.stderr.iter().collect();
        // What stands between the two is `lsp-server`'s wording.
        assert!(
            logged.len() == 1
                && logged[0].starts_with("error: ")
                && logged[0].ends_with("; the session ended without `shutdown`"),
            "the reader's error should be the one line, got: {logged:?}",
        );
    }
}

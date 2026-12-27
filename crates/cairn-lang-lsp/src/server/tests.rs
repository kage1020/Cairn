//! The dispatch loop driven in-process over an in-memory connection.

use std::str::FromStr;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Condvar, Mutex};
use std::thread;
use std::time::Duration;

use cairn_lang_core::Edition;

use super::*;
use crate::test_fixtures::{CLEAN, DUPLICATE, PALE_OAK, SIGN, VARIANTS, java};

const TEST_URI: &str = "file:///test.crn";

/// A client that takes pushed diagnostics, re-pulls nothing and runs no client command.
const PUSHED: Client = Client {
    mode: DiagnosticsMode::Push,
    refreshes: false,
    runs_set_target: false,
};

/// How long a test waits for a message, so one that never arrives fails rather than hangs.
const READ_TIMEOUT: Duration = Duration::from_secs(20);

/// What [`main_loop`] ended with, its error as text.
type Ended = Result<Teardown, String>;

/// [`main_loop`] running on its own thread, with the client end of its connection.
struct Session {
    client: Connection,
    ended: mpsc::Receiver<Ended>,
}

impl Session {
    /// A session with a client that takes pushed diagnostics.
    fn start() -> Self {
        Self::start_with(PUSHED)
    }

    /// A session with a client that pulls diagnostics.
    fn start_pulling() -> Self {
        Self::start_with(Client {
            mode: DiagnosticsMode::Pull,
            ..PUSHED
        })
    }

    fn start_with(client: Client) -> Self {
        Self::start_diagnosing(client, compute_diagnostics)
    }

    /// A session whose findings `diagnose` computes.
    fn start_diagnosing(client: Client, diagnose: Diagnose) -> Self {
        Self::start_running(client, diagnose, HoverDocument::hover, Command::run)
    }

    /// A session with a client that takes pushed diagnostics, whose hovers `describe` answers.
    fn start_describing(describe: Describe) -> Self {
        Self::start_running(PUSHED, compute_diagnostics, describe, Command::run)
    }

    /// A session with a client that takes pushed diagnostics, whose commands `execute` runs.
    fn start_executing(execute: Execute) -> Self {
        Self::start_running(PUSHED, compute_diagnostics, HoverDocument::hover, execute)
    }

    fn start_running(
        client: Client,
        diagnose: Diagnose,
        describe: Describe,
        execute: Execute,
    ) -> Self {
        let (server, end) = Connection::memory();
        let (report_end, ended) = mpsc::channel();
        thread::spawn(move || {
            let teardown = main_loop(&server, client, diagnose, describe, execute)
                .map_err(|err| err.to_string());
            // A test no longer waiting for the end has failed already.
            let _ = report_end.send(teardown);
        });
        Self { client: end, ended }
    }

    /// Send one message, written as the JSON a client puts on the wire.
    fn send(&self, message: &serde_json::Value) {
        let message: Message = serde_json::from_value(message.clone()).expect("a JSON-RPC message");
        self.client
            .sender
            .send(message)
            .expect("the loop is running");
    }

    /// Take the next message the loop sent, as JSON, or fail the test.
    fn read_message(&self) -> serde_json::Value {
        match self.client.receiver.recv_timeout(READ_TIMEOUT) {
            Ok(message) => serde_json::to_value(message).expect("serialise message"),
            Err(err) => panic!("the loop sent nothing within {READ_TIMEOUT:?}: {err}"),
        }
    }

    /// Read messages until one with the given method arrives.
    fn read_until_method(&self, method: &str) -> serde_json::Value {
        loop {
            let message = self.read_message();
            if message.get("method").and_then(serde_json::Value::as_str) == Some(method) {
                return message;
            }
        }
    }

    /// Read messages until the response carrying `id` arrives.
    fn read_response(&self, id: i64) -> serde_json::Value {
        loop {
            let message = self.read_message();
            if message.get("id") == Some(&serde_json::json!(id)) {
                return message;
            }
        }
    }

    fn did_open(&self, text: &str, version: i32) {
        self.did_open_uri(TEST_URI, text, version);
    }

    fn did_open_uri(&self, uri: &str, text: &str, version: i32) {
        self.send(&serde_json::json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didOpen",
            "params": {
                "textDocument": {
                    "uri": uri,
                    "languageId": "cairn",
                    "version": version,
                    "text": text,
                },
            },
        }));
    }

    fn did_change(&self, uri: &str, text: &str, version: i32) {
        self.send(&serde_json::json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didChange",
            "params": {
                "textDocument": { "uri": uri, "version": version },
                "contentChanges": [{ "text": text }],
            },
        }));
    }

    fn did_close(&self, uri: &str) {
        self.send(&serde_json::json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didClose",
            "params": { "textDocument": { "uri": uri } },
        }));
    }

    /// Send a `textDocument/completion` request for a test that reads the next message itself.
    fn send_completion(&self, id: i64, uri: &str, line: u32, character: u32) {
        self.send(&serde_json::json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "textDocument/completion",
            "params": {
                "textDocument": { "uri": uri },
                "position": { "line": line, "character": character },
            },
        }));
    }

    /// Send a `textDocument/completion` request and return its response.
    fn request_completion(
        &self,
        id: i64,
        uri: &str,
        line: u32,
        character: u32,
    ) -> serde_json::Value {
        self.send_completion(id, uri, line, character);
        self.read_response(id)
    }

    /// Send a `textDocument/hover` request and return its response.
    fn request_hover(&self, id: i64, uri: &str, line: u32, character: u32) -> serde_json::Value {
        self.send(&serde_json::json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "textDocument/hover",
            "params": {
                "textDocument": { "uri": uri },
                "position": { "line": line, "character": character },
            },
        }));
        self.read_response(id)
    }

    /// Send a `textDocument/diagnostic` request for a test that reads the next message itself.
    fn send_pull(&self, id: i64, uri: &str, previous_result_id: Option<&str>) {
        self.send(&serde_json::json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "textDocument/diagnostic",
            "params": {
                "textDocument": { "uri": uri },
                "previousResultId": previous_result_id,
            },
        }));
    }

    /// Send a `textDocument/diagnostic` request and return its response.
    fn pull(&self, id: i64, uri: &str, previous_result_id: Option<&str>) -> serde_json::Value {
        self.send_pull(id, uri, previous_result_id);
        self.read_response(id)
    }

    /// Send `workspace/didChangeConfiguration` with `settings`.
    fn configure(&self, settings: &serde_json::Value) {
        self.send(&serde_json::json!({
            "jsonrpc": "2.0",
            "method": "workspace/didChangeConfiguration",
            "params": { "settings": settings },
        }));
    }

    /// Send a `textDocument/codeAction` request carrying `diagnostics` back, and return its
    /// response.
    fn request_code_actions(
        &self,
        id: i64,
        diagnostics: &serde_json::Value,
        only: Option<&[&str]>,
    ) -> serde_json::Value {
        self.send(&serde_json::json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "textDocument/codeAction",
            "params": {
                "textDocument": { "uri": TEST_URI },
                "range": { "start": { "line": 0, "character": 0 }, "end": { "line": 0, "character": 0 } },
                "context": { "diagnostics": diagnostics, "only": only },
            },
        }));
        self.read_response(id)
    }

    /// Send `shutdown` and assert its `null` result, leaving the loop running until `exit`.
    fn request_shutdown(&self) {
        self.send(&serde_json::json!({
            "jsonrpc": "2.0",
            "id": 99,
            "method": "shutdown",
        }));
        let response = self.read_response(99);
        assert_eq!(
            response.get("result"),
            Some(&serde_json::Value::Null),
            "shutdown should return null, got: {response}",
        );
    }

    /// Send `exit` and return what the loop ended with.
    fn exit(self) -> Ended {
        self.send(&serde_json::json!({ "jsonrpc": "2.0", "method": "exit" }));
        self.join()
    }

    /// Close the client's end without a word, and return what the loop ended with.
    fn hang_up(self) -> Ended {
        let Self { client, ended } = self;
        drop(client);
        Self::wait(&ended)
    }

    /// What the loop ended with, once it ends by itself.
    fn join(self) -> Ended {
        Self::wait(&self.ended)
    }

    fn wait(ended: &mpsc::Receiver<Ended>) -> Ended {
        match ended.recv_timeout(READ_TIMEOUT) {
            Ok(teardown) => teardown,
            Err(RecvTimeoutError::Timeout) => {
                panic!("the loop did not end within {READ_TIMEOUT:?}")
            }
            Err(RecvTimeoutError::Disconnected) => panic!("the loop thread panicked"),
        }
    }

    /// Run the `shutdown`/`exit` handshake and assert it ends the loop cleanly.
    fn shutdown(self) {
        self.request_shutdown();
        assert_eq!(self.exit(), Ok(Teardown::AfterShutdown));
    }

    /// Send `shutdown` and `exit` without reading, assert they end the loop cleanly, and return
    /// every message the loop sent that the test had not read, `shutdown`'s answer among them.
    fn end(self) -> Vec<serde_json::Value> {
        self.send(&serde_json::json!({ "jsonrpc": "2.0", "id": 99, "method": "shutdown" }));
        self.send(&serde_json::json!({ "jsonrpc": "2.0", "method": "exit" }));
        let Self { client, ended } = self;
        assert_eq!(Self::wait(&ended), Ok(Teardown::AfterShutdown));
        sent(&client)
    }
}

/// Every message `client` has been sent and not read, as JSON.
fn sent(client: &Connection) -> Vec<serde_json::Value> {
    client
        .receiver
        .try_iter()
        .map(|message| serde_json::to_value(message).expect("serialise message"))
        .collect()
}

/// The diagnostics of a `publishDiagnostics` notification, asserting it targets `uri`.
fn diagnostics_for<'m>(message: &'m serde_json::Value, uri: &str) -> &'m Vec<serde_json::Value> {
    assert_eq!(
        message["params"]["uri"].as_str(),
        Some(uri),
        "diagnostics should target the expected document",
    );
    message["params"]["diagnostics"]
        .as_array()
        .expect("diagnostics array")
}

fn diagnostics_of(message: &serde_json::Value) -> &Vec<serde_json::Value> {
    diagnostics_for(message, TEST_URI)
}

/// Labels of a completion response's item list.
fn completion_labels(response: &serde_json::Value) -> Vec<&str> {
    response["result"]["items"]
        .as_array()
        .expect("completion result should be a list of items")
        .iter()
        .map(|item| item["label"].as_str().expect("string label"))
        .collect()
}

#[test]
fn capabilities_advertise_full_sync_and_the_completion_triggers() {
    let capabilities = serde_json::to_value(server_capabilities()).expect("serialise");
    let sync = &capabilities["textDocumentSync"];
    assert_eq!(sync["openClose"], serde_json::json!(true));
    assert_eq!(sync["change"], serde_json::json!(1), "change kind FULL");
    assert_eq!(
        capabilities["completionProvider"]["triggerCharacters"],
        serde_json::json!(["@", "=", "."]),
    );
}

#[test]
fn capabilities_advertise_hover() {
    let capabilities = serde_json::to_value(server_capabilities()).expect("serialise");
    assert_eq!(capabilities["hoverProvider"], serde_json::json!(true));
}

#[test]
fn capabilities_advertise_pulled_diagnostics_for_one_document_at_a_time() {
    let capabilities = serde_json::to_value(server_capabilities()).expect("serialise");
    assert_eq!(
        capabilities["diagnosticProvider"],
        serde_json::json!({
            "identifier": "cairn",
            "interFileDependencies": false,
            "workspaceDiagnostics": false,
        }),
    );
}

#[test]
fn pull_is_negotiated_only_for_a_diagnostic_capability_object() {
    let declaring = |diagnostic| serde_json::json!({ "capabilities": { "textDocument": { "diagnostic": diagnostic } } });
    for (params, mode) in [
        (declaring(serde_json::json!({})), DiagnosticsMode::Pull),
        (
            declaring(serde_json::json!({ "relatedDocumentSupport": false })),
            DiagnosticsMode::Pull,
        ),
        (declaring(serde_json::Value::Null), DiagnosticsMode::Push),
        (declaring(serde_json::json!(false)), DiagnosticsMode::Push),
        (declaring(serde_json::json!(0)), DiagnosticsMode::Push),
        (declaring(serde_json::json!("")), DiagnosticsMode::Push),
        (declaring(serde_json::json!([])), DiagnosticsMode::Push),
        (
            serde_json::json!({ "capabilities": { "textDocument": { "publishDiagnostics": {} } } }),
            DiagnosticsMode::Push,
        ),
        (
            serde_json::json!({ "capabilities": {} }),
            DiagnosticsMode::Push,
        ),
    ] {
        assert_eq!(Client::negotiate(&params).mode, mode, "{params}");
    }
}

#[test]
fn capabilities_advertise_quick_fixes() {
    let capabilities = serde_json::to_value(server_capabilities()).expect("serialise");
    assert_eq!(
        capabilities["codeActionProvider"],
        serde_json::json!({ "codeActionKinds": ["quickfix"] }),
    );
}

#[test]
fn a_client_says_whether_it_re_pulls_on_refresh_and_runs_set_target() {
    let negotiated = |capabilities: serde_json::Value| {
        let client = Client::negotiate(&serde_json::json!({ "capabilities": capabilities }));
        (client.refreshes, client.runs_set_target)
    };
    assert_eq!(negotiated(serde_json::json!({})), (false, false));
    assert_eq!(
        negotiated(serde_json::json!({
            "workspace": { "diagnostics": { "refreshSupport": true } },
            "experimental": { "commands": { "commands": ["other.command", SET_TARGET] } },
        })),
        (true, true),
    );
    assert_eq!(
        negotiated(serde_json::json!({
            "workspace": { "diagnostics": { "refreshSupport": false } },
            "experimental": { "commands": { "commands": ["other.command"] } },
        })),
        (false, false),
    );
}

// ---------------------------------------------------------- notifications

#[test]
fn did_open_publishes_the_documents_diagnostics_with_its_version() {
    let session = Session::start();
    session.did_open(DUPLICATE, 1);
    let message = session.read_until_method("textDocument/publishDiagnostics");
    let uri = lsp_types::Uri::from_str(TEST_URI).expect("valid uri");
    let expected = serde_json::to_value(compute_diagnostics(&uri, DUPLICATE, &Pin::Nothing))
        .expect("serialise");
    assert_eq!(message["params"]["diagnostics"], expected);
    assert!(
        !diagnostics_of(&message).is_empty(),
        "the fixture is broken"
    );
    assert_eq!(message["params"]["version"], serde_json::json!(1));

    session.did_open(CLEAN, 2);
    let message = session.read_until_method("textDocument/publishDiagnostics");
    assert_eq!(diagnostics_of(&message).len(), 0);
    session.shutdown();
}

#[test]
fn did_change_republishes_and_echoes_the_version() {
    let session = Session::start();
    session.did_open(DUPLICATE, 1);
    let first = session.read_until_method("textDocument/publishDiagnostics");
    assert!(!diagnostics_of(&first).is_empty(), "broken file diagnosed");
    session.did_change(TEST_URI, CLEAN, 2);
    let second = session.read_until_method("textDocument/publishDiagnostics");
    assert_eq!(diagnostics_of(&second).len(), 0);
    assert_eq!(second["params"]["version"], serde_json::json!(2));
    session.shutdown();
}

#[test]
fn did_close_clears_diagnostics() {
    let session = Session::start();
    session.did_open(DUPLICATE, 1);
    let first = session.read_until_method("textDocument/publishDiagnostics");
    assert!(!diagnostics_of(&first).is_empty(), "broken file diagnosed");
    session.did_close(TEST_URI);
    let second = session.read_until_method("textDocument/publishDiagnostics");
    assert_eq!(diagnostics_of(&second).len(), 0);
    session.shutdown();
}

#[test]
fn documents_publish_under_their_own_uris() {
    let broken_uri = "file:///broken.crn";
    let clean_uri = "file:///clean.crn";
    let session = Session::start();
    session.did_open_uri(broken_uri, DUPLICATE, 1);
    let first = session.read_until_method("textDocument/publishDiagnostics");
    assert!(
        !diagnostics_for(&first, broken_uri).is_empty(),
        "broken file diagnosed"
    );
    session.did_open_uri(clean_uri, CLEAN, 1);
    let second = session.read_until_method("textDocument/publishDiagnostics");
    assert_eq!(diagnostics_for(&second, clean_uri).len(), 0);
    session.did_change(broken_uri, CLEAN, 2);
    let third = session.read_until_method("textDocument/publishDiagnostics");
    assert_eq!(diagnostics_for(&third, broken_uri).len(), 0);
    session.shutdown();
}

#[test]
fn malformed_notifications_do_not_end_the_loop() {
    let session = Session::start();
    session.send(&serde_json::json!({
        "jsonrpc": "2.0",
        "method": "textDocument/didOpen",
        "params": { "textDocument": { "uri": TEST_URI } },
    }));
    session.send(&serde_json::json!({
        "jsonrpc": "2.0",
        "method": "textDocument/didChange",
        "params": {
            "textDocument": { "uri": TEST_URI, "version": 2 },
            "contentChanges": [],
        },
    }));
    session.did_open(CLEAN, 3);
    let message = session.read_until_method("textDocument/publishDiagnostics");
    assert_eq!(diagnostics_of(&message).len(), 0);
    session.shutdown();
}

#[test]
fn an_unknown_notification_before_shutdown_is_ignored() {
    let session = Session::start();
    session.send(&serde_json::json!({
        "jsonrpc": "2.0",
        "method": "$/setTrace",
        "params": { "value": "off" },
    }));
    session.did_open(CLEAN, 1);
    let published = session.read_until_method("textDocument/publishDiagnostics");
    assert_eq!(diagnostics_of(&published).len(), 0);
    session.shutdown();
}

#[test]
fn a_deeply_nested_document_is_diagnosed_and_the_loop_keeps_serving() {
    // A stack overflow would abort the server, so the next document must still publish.
    let mut indented = String::from("struct a size=1x1\n");
    for level in 1..=500 {
        indented.push_str(&"  ".repeat(level));
        indented.push_str("level y=0\n");
    }
    let brackets = format!(
        "struct a size=1x1\n  window mat={}x{}\n",
        "[".repeat(400),
        "]".repeat(400),
    );

    for (shape, deep) in [("brackets", brackets), ("indent", indented)] {
        let session = Session::start();
        session.did_open(&deep, 1);
        let published = session.read_until_method("textDocument/publishDiagnostics");
        let diagnostics = diagnostics_of(&published);
        assert_eq!(
            diagnostics.len(),
            1,
            "{shape}: a parse failure publishes one diagnostic; got {diagnostics:?}",
        );
        assert!(
            diagnostics[0]["message"]
                .as_str()
                .expect("message")
                .contains("nesting"),
            "{shape}: the message should name the nesting limit; got {:?}",
            diagnostics[0]["message"],
        );
        session.did_open(CLEAN, 2);
        let after = session.read_until_method("textDocument/publishDiagnostics");
        assert_eq!(
            diagnostics_of(&after).len(),
            0,
            "{shape}: the server must still serve the next document",
        );
        session.shutdown();
    }
}

#[test]
fn a_document_queued_again_publishes_only_what_was_queued_last() {
    let (server, client) = Connection::memory();
    let (queue, queued) = mpsc::channel();
    let uri = |path: &str| lsp_types::Uri::from_str(path).expect("valid uri");
    let findings = |version, text: &str| Publication::Findings {
        version: Some(version),
        text: text.to_owned(),
        pin: Pin::Nothing,
    };
    for entry in [
        (uri("file:///a.crn"), findings(1, DUPLICATE)),
        (uri("file:///b.crn"), findings(1, CLEAN)),
        (uri("file:///a.crn"), findings(2, DUPLICATE)),
        (uri("file:///a.crn"), Publication::Cleared),
        (uri("file:///b.crn"), findings(2, DUPLICATE)),
    ] {
        queue.send(Job::Publish(entry)).expect("the queue is open");
    }
    drop(queue);
    serve_queued(
        &server,
        &queued,
        compute_diagnostics,
        &AtomicBool::new(false),
    )
    .expect("every publication is sent");

    assert_eq!(
        sent(&client),
        [
            publication("file:///a.crn", None, Vec::new()),
            publication(
                "file:///b.crn",
                Some(2),
                compute_diagnostics(&uri("file:///b.crn"), DUPLICATE, &Pin::Nothing),
            ),
        ],
    );
}

/// A `publishDiagnostics` notification as the client receives it.
fn publication(
    uri: &str,
    version: Option<i32>,
    diagnostics: Vec<lsp_types::Diagnostic>,
) -> serde_json::Value {
    serde_json::json!({
        "method": "textDocument/publishDiagnostics",
        "params": lsp_types::PublishDiagnosticsParams {
            uri: lsp_types::Uri::from_str(uri).expect("valid uri"),
            diagnostics,
            version,
        },
    })
}

#[test]
fn rapid_changes_publish_in_revision_order_ending_with_the_newest() {
    let session = Session::start();
    session.did_open(DUPLICATE, 1);
    for version in 2..=20 {
        let text = if version % 2 == 0 { CLEAN } else { DUPLICATE };
        session.did_change(TEST_URI, text, version);
    }
    let mut versions = Vec::new();
    loop {
        let published = session.read_until_method("textDocument/publishDiagnostics");
        let version = published["params"]["version"]
            .as_i64()
            .expect("a revision's version");
        versions.push(version);
        if version == 20 {
            assert!(diagnostics_of(&published).is_empty(), "version 20 is clean");
            break;
        }
    }
    assert!(
        versions.is_sorted_by(|older, newer| older < newer),
        "no revision may be published after a newer one: {versions:?}",
    );
    session.shutdown();
}

// --------------------------------------------------------- pulled diagnostics

/// The full report answering pull `id`, on `revision` of a text whose findings are `items`.
fn full_report(id: i64, revision: &str, items: &impl serde::Serialize) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "result": { "kind": "full", "resultId": revision, "items": items },
    })
}

/// The `unchanged` answer to pull `id`, naming `revision`.
fn unchanged_report(id: i64, revision: &str) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "result": { "kind": "unchanged", "resultId": revision },
    })
}

/// [`DUPLICATE`]'s findings, as [`TEST_URI`].
fn duplicate_findings() -> Vec<lsp_types::Diagnostic> {
    let uri = lsp_types::Uri::from_str(TEST_URI).expect("valid uri");
    compute_diagnostics(&uri, DUPLICATE, &Pin::Nothing)
}

#[test]
fn a_pull_answers_the_stored_text_with_its_findings_and_a_result_id() {
    let session = Session::start_pulling();
    session.did_open(DUPLICATE, 1);
    assert_eq!(
        session.pull(50, TEST_URI, None),
        full_report(50, "1", &duplicate_findings()),
    );
    session.shutdown();
}

#[test]
fn a_pull_answers_the_text_it_arrived_with() {
    let session = Session::start_pulling();
    session.did_open(DUPLICATE, 1);
    session.send_pull(65, TEST_URI, None);
    session.did_change(TEST_URI, CLEAN, 2);
    assert_eq!(
        session.read_response(65),
        full_report(65, "1", &duplicate_findings()),
    );
    assert_eq!(
        session.pull(66, TEST_URI, Some("1")),
        full_report(66, "2", &serde_json::json!([])),
    );
    session.shutdown();
}

#[test]
fn a_pull_naming_the_report_the_client_holds_is_answered_unchanged() {
    let session = Session::start_pulling();
    session.did_open(DUPLICATE, 1);
    assert_eq!(
        session.pull(51, TEST_URI, None),
        full_report(51, "1", &duplicate_findings()),
    );
    assert_eq!(
        session.pull(52, TEST_URI, Some("1")),
        unchanged_report(52, "1")
    );
    session.shutdown();
}

#[test]
fn a_pull_after_a_change_reports_the_new_text_whatever_the_client_holds() {
    let session = Session::start_pulling();
    session.did_open(DUPLICATE, 1);
    assert_eq!(
        session.pull(53, TEST_URI, None),
        full_report(53, "1", &duplicate_findings()),
    );
    session.did_change(TEST_URI, CLEAN, 2);
    assert_eq!(
        session.pull(54, TEST_URI, Some("1")),
        full_report(54, "2", &serde_json::json!([])),
    );
    session.did_close(TEST_URI);
    session.did_open(CLEAN, 1);
    assert_eq!(
        session.pull(55, TEST_URI, Some("2")),
        full_report(55, "3", &serde_json::json!([])),
        "a reopened document is a new revision, even with the text it had",
    );
    session.shutdown();
}

#[test]
fn a_refused_change_leaves_the_report_the_client_holds_current() {
    let session = Session::start_pulling();
    session.did_open(DUPLICATE, 1);
    assert_eq!(
        session.pull(56, TEST_URI, None),
        full_report(56, "1", &duplicate_findings()),
    );
    session.send(&change_events(
        2,
        &serde_json::json!([insert_at(9, 0, "bogus!!")]),
    ));
    assert_eq!(
        session.pull(57, TEST_URI, Some("1")),
        unchanged_report(57, "1")
    );
    session.shutdown();
}

#[test]
fn a_client_that_pulls_is_never_published_to() {
    let session = Session::start_pulling();
    session.did_open(DUPLICATE, 1);
    session.did_change(TEST_URI, DUPLICATE, 2);
    session.did_close(TEST_URI);
    session.did_open(DUPLICATE, 3);
    session.send_pull(58, TEST_URI, None);
    assert_eq!(
        session.read_message(),
        full_report(58, "3", &duplicate_findings()),
    );
    assert_eq!(
        session.end(),
        [serde_json::json!({ "id": 99, "result": null })]
    );
}

#[test]
fn a_client_diagnostics_are_pushed_to_may_still_pull_them() {
    let session = Session::start();
    session.did_open(DUPLICATE, 1);
    let published = session.read_until_method("textDocument/publishDiagnostics");
    assert_eq!(
        published,
        publication(TEST_URI, Some(1), duplicate_findings())
    );
    assert_eq!(
        session.pull(59, TEST_URI, None),
        full_report(59, "1", &duplicate_findings()),
        "both routes answer from the same passes",
    );
    session.shutdown();
}

#[test]
fn a_pull_for_a_document_that_is_not_open_is_cancelled_without_a_retrigger() {
    let not_open = |id: i64, uri: &str| {
        serde_json::json!({
            "id": id,
            "error": {
                "code": -32802,
                "message": format!("document not open: {uri}"),
                "data": { "retriggerRequest": false },
            },
        })
    };
    let session = Session::start_pulling();
    let never_opened = "file:///never-opened.crn";
    assert_eq!(
        session.pull(60, never_opened, None),
        not_open(60, never_opened)
    );
    session.did_open(CLEAN, 1);
    session.did_close(TEST_URI);
    assert_eq!(
        session.pull(61, TEST_URI, Some("1")),
        not_open(61, TEST_URI)
    );
    session.shutdown();
}

#[test]
fn a_pull_whose_params_do_not_parse_is_invalid_params() {
    let session = Session::start_pulling();
    session.send(&serde_json::json!({
        "jsonrpc": "2.0",
        "id": 62,
        "method": "textDocument/diagnostic",
        "params": { "textDocument": {} },
    }));
    assert_eq!(
        session.read_response(62),
        serde_json::json!({
            "id": 62,
            "error": {
                "code": -32602,
                "message": "malformed `textDocument/diagnostic` params: missing field `uri`",
            },
        }),
    );
    session.shutdown();
}

/// A [`Job::Report`] for [`TEST_URI`].
fn report(id: RequestId, text: &str, revision: u64) -> Job {
    Job::Report(Report {
        id,
        uri: lsp_types::Uri::from_str(TEST_URI).expect("valid uri"),
        text: text.to_owned(),
        pin: Pin::Nothing,
        revision: Revision::numbered(revision),
    })
}

#[test]
fn reports_are_answered_in_order_ahead_of_the_publications_queued_before_them() {
    let (server, client) = Connection::memory();
    let (queue, queued) = mpsc::channel();
    let uri = lsp_types::Uri::from_str(TEST_URI).expect("valid uri");
    let findings = Publication::Findings {
        version: Some(1),
        text: DUPLICATE.to_owned(),
        pin: Pin::Nothing,
    };
    for job in [
        Job::Publish((uri.clone(), findings)),
        report(RequestId::from(5), CLEAN, 3),
        report(RequestId::from(6), DUPLICATE, 4),
    ] {
        queue.send(job).expect("the queue is open");
    }
    drop(queue);
    serve_queued(
        &server,
        &queued,
        compute_diagnostics,
        &AtomicBool::new(false),
    )
    .expect("every job is done");

    assert_eq!(
        sent(&client),
        [
            serde_json::json!({
                "id": 5,
                "result": { "kind": "full", "resultId": "3", "items": [] },
            }),
            serde_json::json!({
                "id": 6,
                "result": {
                    "kind": "full",
                    "resultId": "4",
                    "items": compute_diagnostics(&uri, DUPLICATE, &Pin::Nothing),
                },
            }),
            publication(
                TEST_URI,
                Some(1),
                compute_diagnostics(&uri, DUPLICATE, &Pin::Nothing),
            ),
        ],
    );
}

#[test]
fn a_report_cancelled_while_queued_is_answered_cancelled() {
    let (server, client) = Connection::memory();
    let (queue, queued) = mpsc::channel();
    let named = RequestId::from("pull-7".to_owned());
    for job in [
        report(RequestId::from(5), DUPLICATE, 1),
        report(named.clone(), DUPLICATE, 1),
        report(RequestId::from(6), CLEAN, 2),
        Job::Cancel(RequestId::from(5)),
        Job::Cancel(named),
        Job::Cancel(RequestId::from(8)),
    ] {
        queue.send(job).expect("the queue is open");
    }
    drop(queue);
    serve_queued(
        &server,
        &queued,
        compute_diagnostics,
        &AtomicBool::new(false),
    )
    .expect("every job is done");

    let cancelled = |id: serde_json::Value| {
        serde_json::json!({
            "id": id,
            "error": {
                "code": -32800,
                "message": "`textDocument/diagnostic` cancelled by the client before its report \
                            was computed",
            },
        })
    };
    assert_eq!(
        sent(&client),
        [
            cancelled(serde_json::json!(5)),
            cancelled(serde_json::json!("pull-7")),
            serde_json::json!({
                "id": 6,
                "result": { "kind": "full", "resultId": "2", "items": [] },
            }),
        ],
    );
}

/// Set by [`stopping`], as `main_loop` sets it once `dispatch` returns.
static STOPPED_BY_DIAGNOSE: AtomicBool = AtomicBool::new(false);

/// No findings, computed by a thread that is told to stop as it computes them.
fn stopping(_: &lsp_types::Uri, _: &str, _: &Pin) -> Vec<lsp_types::Diagnostic> {
    STOPPED_BY_DIAGNOSE.store(true, Ordering::Relaxed);
    Vec::new()
}

#[test]
fn a_stopped_diagnostics_thread_does_nothing_still_queued() {
    let (server, client) = Connection::memory();
    let (queue, queued) = mpsc::channel();
    let findings = Publication::Findings {
        version: Some(1),
        text: CLEAN.to_owned(),
        pin: Pin::Nothing,
    };
    for job in [
        report(RequestId::from(5), CLEAN, 1),
        report(RequestId::from(6), CLEAN, 1),
        Job::Publish((
            lsp_types::Uri::from_str(TEST_URI).expect("valid uri"),
            findings,
        )),
    ] {
        queue.send(job).expect("the queue is open");
    }
    drop(queue);
    serve_queued(&server, &queued, stopping, &STOPPED_BY_DIAGNOSE).expect("the report is sent");

    assert_eq!(
        sent(&client),
        [serde_json::json!({
            "id": 5,
            "result": { "kind": "full", "resultId": "1", "items": [] },
        })],
    );
}

/// The receiving end of each queue of the [`Workers`] a test drives by hand.
struct Queues {
    diagnostics: mpsc::Receiver<Job>,
    hovers: mpsc::Receiver<HoverJob>,
    commands: mpsc::Receiver<CommandJob>,
}

/// The [`Workers`] a test drives by hand, with their queues.
fn workers() -> (Workers, Queues) {
    let (diagnostics, jobs) = mpsc::channel();
    let (hovers, pointed) = mpsc::channel();
    let (commands, asked) = mpsc::channel();
    let workers = Workers {
        diagnostics,
        diagnostics_ended: crossbeam_channel::never(),
        hovers,
        hovers_ended: crossbeam_channel::never(),
        commands,
        commands_ended: crossbeam_channel::never(),
    };
    let queues = Queues {
        diagnostics: jobs,
        hovers: pointed,
        commands: asked,
    };
    (workers, queues)
}

#[test]
fn a_cancel_request_is_handed_to_each_thread_in_either_mode() {
    let (workers, queues) = workers();
    let mut store = DocumentStore::new();
    for mode in [DiagnosticsMode::Push, DiagnosticsMode::Pull] {
        for id in [serde_json::json!(5), serde_json::json!("pull-5")] {
            let cancel = Notification::new(
                "$/cancelRequest".to_owned(),
                serde_json::json!({ "id": id }),
            );
            handle_notification(&workers, &mut store, cancel, mode, &Pin::Nothing)
                .expect("the queues are open");
        }
    }
    let by_number = || RequestId::from(5);
    let by_name = || RequestId::from("pull-5".to_owned());
    let ids = [by_number(), by_name(), by_number(), by_name()];
    assert_eq!(
        queues.diagnostics.try_iter().collect::<Vec<_>>(),
        ids.clone().map(Job::Cancel),
    );
    assert_eq!(
        queues.hovers.try_iter().collect::<Vec<_>>(),
        ids.clone().map(HoverJob::Cancel),
    );
    assert_eq!(
        queues.commands.try_iter().collect::<Vec<_>>(),
        ids.map(CommandJob::Cancel),
    );
}

#[test]
fn a_did_close_is_handed_to_the_hover_thread_in_either_mode() {
    let (workers, queues) = workers();
    let mut store = DocumentStore::new();
    let uri = || lsp_types::Uri::from_str(TEST_URI).expect("valid uri");
    for mode in [DiagnosticsMode::Push, DiagnosticsMode::Pull] {
        store.open(uri(), FLOOR.to_owned());
        let close = Notification::new(
            "textDocument/didClose".to_owned(),
            serde_json::json!({ "textDocument": { "uri": TEST_URI } }),
        );
        handle_notification(&workers, &mut store, close, mode, &Pin::Nothing)
            .expect("the queues are open");
    }
    assert_eq!(
        queues.diagnostics.try_iter().collect::<Vec<_>>(),
        [Job::Publish((uri(), Publication::Cleared))],
    );
    assert_eq!(
        queues.hovers.try_iter().collect::<Vec<_>>(),
        [HoverJob::Forget(uri()), HoverJob::Forget(uri())],
    );
    assert_eq!(queues.commands.try_iter().collect::<Vec<_>>(), []);
}

#[test]
fn a_cancel_for_a_pull_already_answered_sends_nothing() {
    let session = Session::start_pulling();
    session.did_open(CLEAN, 1);
    let answered = session.pull(63, TEST_URI, None);
    assert_eq!(
        answered,
        serde_json::json!({
            "id": 63,
            "result": { "kind": "full", "resultId": "1", "items": [] },
        }),
    );
    session.send(&serde_json::json!({
        "jsonrpc": "2.0",
        "method": "$/cancelRequest",
        "params": { "id": 63 },
    }));
    assert_eq!(
        session.end(),
        [serde_json::json!({ "id": 99, "result": null })]
    );
}

/// Findings that are never computed: the passes panic.
fn panicking(_: &lsp_types::Uri, _: &str, _: &Pin) -> Vec<lsp_types::Diagnostic> {
    panic!("the passes failed");
}

#[test]
fn a_panic_on_the_diagnostics_thread_ends_the_session_in_either_mode() {
    let panicked = Err("the diagnostics thread panicked: the passes failed".to_owned());

    let session = Session::start_diagnosing(PUSHED, panicking);
    session.did_open(CLEAN, 1);
    assert_eq!(session.join(), panicked, "a publication's panic");

    let pulling = Client {
        mode: DiagnosticsMode::Pull,
        ..PUSHED
    };
    let session = Session::start_diagnosing(pulling, panicking);
    session.did_open(CLEAN, 1);
    session.send_pull(64, TEST_URI, None);
    assert_eq!(session.join(), panicked, "a report's panic");
}

// ----------------------------------------------------------------- the pin

const PUBLISH: &str = "textDocument/publishDiagnostics";

fn pinning(edition: &str, target: &str) -> serde_json::Value {
    serde_json::json!({ "cairn": { "edition": edition, "target": target } })
}

/// The findings `compute_diagnostics` reports for `text` at `uri`, as the wire carries them.
fn findings(uri: &str, text: &str, pin: &Pin) -> serde_json::Value {
    let uri = lsp_types::Uri::from_str(uri).expect("valid uri");
    serde_json::to_value(compute_diagnostics(&uri, text, pin)).expect("serialise")
}

#[test]
fn a_setting_that_pins_a_target_republishes_every_open_document_against_it() {
    let session = Session::start();
    session.did_open_uri("file:///a.crn", SIGN, 1);
    session.did_open_uri("file:///b.crn", PALE_OAK, 1);
    for _ in 0..2 {
        let opened = session.read_until_method(PUBLISH);
        assert_eq!(
            opened["params"]["diagnostics"],
            serde_json::json!([]),
            "{opened}"
        );
    }
    session.configure(&pinning("java", "1.21"));
    let mut republished = [
        session.read_until_method(PUBLISH)["params"].take(),
        session.read_until_method(PUBLISH)["params"].take(),
    ];
    republished.sort_by_key(|params| params["uri"].to_string());
    assert_eq!(
        republished,
        [
            serde_json::json!({
                "uri": "file:///a.crn",
                "diagnostics": findings("file:///a.crn", SIGN, &java("1.21")),
            }),
            serde_json::json!({
                "uri": "file:///b.crn",
                "diagnostics": findings("file:///b.crn", PALE_OAK, &java("1.21")),
            }),
        ],
        "republished with no version, since no text changed",
    );
    session.did_change("file:///a.crn", PALE_OAK, 2);
    let changed = session.read_until_method(PUBLISH);
    assert_eq!(
        changed["params"],
        serde_json::json!({
            "uri": "file:///a.crn",
            "version": 2,
            "diagnostics": findings("file:///a.crn", PALE_OAK, &java("1.21")),
        }),
    );
    session.shutdown();
}

#[test]
fn settings_that_pin_what_is_pinned_already_republish_nothing() {
    let session = Session::start();
    session.configure(&pinning("java", "1.21.4"));
    session.did_open_uri("file:///a.crn", SIGN, 1);
    session.did_open_uri("file:///b.crn", SIGN, 1);
    for _ in 0..2 {
        session.read_until_method(PUBLISH);
    }
    session.configure(&pinning("java", "1.21.4"));
    session.did_change("file:///b.crn", CLEAN, 2);
    let next = session.read_until_method(PUBLISH);
    assert_eq!(
        (&next["params"]["uri"], &next["params"]["version"]),
        (&serde_json::json!("file:///b.crn"), &serde_json::json!(2)),
        "the change is the next publication, with nothing queued ahead of it: {next}",
    );
    session.shutdown();
}

#[test]
fn a_refused_setting_is_shown_and_the_rest_of_the_settings_still_pin() {
    let session = Session::start();
    session.did_open(VARIANTS, 1);
    session.read_until_method(PUBLISH);
    let settings = pinning("bedrock", "0.1");
    let refused = Pin::from_settings(&settings).expect_err("Bedrock ships no 0.1 target");
    assert_eq!(refused.pinned, Pin::Edition(Edition::Bedrock));
    session.configure(&settings);
    let shown = session.read_until_method("window/showMessage");
    assert_eq!(
        shown["params"],
        serde_json::json!({ "type": 1, "message": format!("cairn-lsp: {}", refused.reason) }),
    );
    let republished = session.read_until_method(PUBLISH);
    assert_eq!(
        republished["params"]["diagnostics"],
        findings(TEST_URI, VARIANTS, &refused.pinned),
    );
    assert_ne!(republished["params"]["diagnostics"], serde_json::json!([]));
    session.shutdown();
}

#[test]
fn a_new_pin_asks_a_client_that_pulls_and_can_be_told_to_pull_again_whatever_it_answers() {
    let session = Session::start_with(Client {
        mode: DiagnosticsMode::Pull,
        refreshes: true,
        ..PUSHED
    });
    session.did_open(SIGN, 1);
    let held = session.pull(80, TEST_URI, None);
    assert_eq!(held["result"]["items"], serde_json::json!([]));
    for (pin, answer) in [
        (
            "1.21.4",
            serde_json::json!({ "jsonrpc": "2.0", "id": "cairn-refresh-1", "result": null }),
        ),
        (
            "1.21",
            serde_json::json!({
                "jsonrpc": "2.0",
                "id": "cairn-refresh-2",
                "error": { "code": -32603, "message": "no views to refresh" },
            }),
        ),
    ] {
        session.configure(&pinning("java", pin));
        assert_eq!(
            session.read_message(),
            serde_json::json!({ "id": answer["id"], "method": "workspace/diagnostic/refresh" }),
        );
        session.send(&answer);
    }
    let after = session.pull(81, TEST_URI, Some("1"));
    assert_eq!(
        after["result"],
        serde_json::json!({
            "kind": "full",
            "resultId": "3",
            "items": findings(TEST_URI, SIGN, &java("1.21")),
        }),
    );
    session.shutdown();
}

#[test]
fn a_client_that_pulls_but_cannot_be_told_to_gets_the_new_findings_when_it_next_pulls() {
    let session = Session::start_pulling();
    session.did_open(SIGN, 1);
    session.pull(82, TEST_URI, None);
    session.configure(&pinning("java", "1.21.4"));
    session.send_pull(83, TEST_URI, Some("1"));
    let next = session.read_message();
    assert_eq!(
        next,
        serde_json::json!({
            "id": 83,
            "result": {
                "kind": "full",
                "resultId": "2",
                "items": findings(TEST_URI, SIGN, &java("1.21.4")),
            },
        }),
        "the pull's answer is the next message, with no refresh asked",
    );
    session.shutdown();
}

// ---------------------------------------------------------------- requests

#[test]
fn an_unknown_request_gets_method_not_found() {
    // -32601 is MethodNotFound.
    let session = Session::start();
    session.send(&serde_json::json!({
        "jsonrpc": "2.0",
        "id": 42,
        "method": "textDocument/definition",
        "params": {},
    }));
    let response = session.read_response(42);
    assert_eq!(response["error"]["code"], serde_json::json!(-32601));
    session.shutdown();
}

#[test]
fn a_hover_answers_from_the_stored_text_and_null_where_nothing_is_described() {
    let session = Session::start();
    let source = "struct s size=2x2\n  floor\n";
    session.did_open(source, 1);
    let floor = session.request_hover(70, TEST_URI, 1, 3);
    let expected = crate::hover::hover(source, lsp_types::Position::new(1, 3));
    assert!(expected.is_some(), "`floor` has a hover");
    assert_eq!(
        floor["result"],
        serde_json::to_value(expected).expect("serialise")
    );
    session.did_change(TEST_URI, "struct s size=2x2\n  tower\n", 2);
    let tower = session.request_hover(71, TEST_URI, 1, 3);
    assert_eq!(tower["result"], serde_json::Value::Null);
    assert!(tower.get("error").is_none(), "{tower}");
    session.shutdown();
}

#[test]
fn a_hover_on_an_unopened_document_or_with_malformed_params_is_invalid_params() {
    let session = Session::start();
    let unopened = session.request_hover(72, TEST_URI, 0, 0);
    assert_eq!(unopened["error"]["code"], serde_json::json!(-32602));
    assert_eq!(
        unopened["error"]["message"],
        serde_json::json!(format!("document not open: {TEST_URI}")),
    );
    session.send(&serde_json::json!({
        "jsonrpc": "2.0",
        "id": 73,
        "method": "textDocument/hover",
        "params": { "textDocument": { "uri": TEST_URI } },
    }));
    let malformed = session.read_response(73);
    assert_eq!(
        malformed["error"],
        serde_json::json!({
            "code": -32602,
            "message": "malformed `textDocument/hover` params: missing field `position`",
        }),
    );
    session.shutdown();
}

const FLOOR: &str = "struct s size=2x2\n  floor\n";
const WIDE: &str = "struct s size=3x3\n  floor\n";
const TOWER: &str = "struct s size=2x2\n  tower\n";

/// A [`HoverJob::Hover`] on the second line of `text`, which [`TEST_URI`] holds.
fn pointed(id: i32, text: &str) -> HoverJob {
    HoverJob::Hover(Pointed {
        id: RequestId::from(id),
        uri: lsp_types::Uri::from_str(TEST_URI).expect("valid uri"),
        text: text.to_owned(),
        position: lsp_types::Position::new(1, 3),
    })
}

/// Sends a hover request on the second line of [`TEST_URI`], for a test that reads the answer
/// itself.
fn send_hover(session: &Session, id: i64) {
    session.send(&serde_json::json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": "textDocument/hover",
        "params": {
            "textDocument": { "uri": TEST_URI },
            "position": { "line": 1, "character": 3 },
        },
    }));
}

#[test]
fn a_hover_is_handed_to_the_hover_thread_with_the_stored_text() {
    let (server, client) = Connection::memory();
    let (workers, queues) = workers();
    let mut store = DocumentStore::new();
    store.open(
        lsp_types::Uri::from_str(TEST_URI).expect("valid uri"),
        FLOOR.to_owned(),
    );
    let request = Request::new(
        RequestId::from(74),
        HoverRequest::METHOD.to_owned(),
        serde_json::json!({
            "textDocument": { "uri": TEST_URI },
            "position": { "line": 1, "character": 3 },
        }),
    );
    handle_hover(&server, &workers.hovers, &store, request).expect("the queue is open");
    assert_eq!(
        queues.hovers.try_iter().collect::<Vec<_>>(),
        [pointed(74, FLOOR)]
    );
    assert_eq!(sent(&client), Vec::<serde_json::Value>::new());
}

/// A hover saying whether one before it lowered the document, which this one then does.
#[expect(
    clippy::unnecessary_wraps,
    reason = "it answers in place of `HoverDocument::hover`, as a `Describe`"
)]
fn lowered_before(
    document: &HoverDocument,
    position: lsp_types::Position,
) -> Option<lsp_types::Hover> {
    let lowered = document.is_lowered();
    let _ = document.hover(position);
    Some(lsp_types::Hover {
        contents: lsp_types::HoverContents::Scalar(lsp_types::MarkedString::String(
            lowered.to_string(),
        )),
        range: None,
    })
}

#[test]
fn hovers_read_the_document_kept_while_its_text_is_the_same_whatever_the_pin_until_it_closes() {
    let session = Session::start_describing(lowered_before);
    let lowered = |id: i64| session.request_hover(id, TEST_URI, 1, 3)["result"]["contents"].take();
    session.did_open(FLOOR, 1);
    let first = lowered(80);
    session.configure(&pinning("java", "1.21"));
    let repinned = lowered(81);
    session.did_change(TEST_URI, WIDE, 2);
    let changed = lowered(82);
    session.did_close(TEST_URI);
    session.did_open(WIDE, 3);
    let reopened = lowered(83);
    assert_eq!(
        [first, repinned, changed, reopened],
        ["false", "true", "false", "false"],
    );
    session.shutdown();
}

#[test]
fn a_hover_cancelled_while_queued_is_answered_cancelled() {
    let (server, client) = Connection::memory();
    let (queue, queued) = mpsc::channel();
    for job in [
        pointed(5, TOWER),
        pointed(6, TOWER),
        HoverJob::Cancel(RequestId::from(5)),
        HoverJob::Cancel(RequestId::from(8)),
    ] {
        queue.send(job).expect("the queue is open");
    }
    drop(queue);
    serve_hovers(
        &server,
        &queued,
        HoverDocument::hover,
        &AtomicBool::new(false),
    )
    .expect("every hover is answered");

    assert_eq!(
        sent(&client),
        [
            serde_json::json!({
                "id": 5,
                "error": {
                    "code": -32800,
                    "message": "`textDocument/hover` cancelled by the client before it was \
                                answered",
                },
            }),
            serde_json::json!({ "id": 6, "result": null }),
        ],
    );
}

/// A hover that is never answered: describing the document panics.
fn panicking_hover(_: &HoverDocument, _: lsp_types::Position) -> Option<lsp_types::Hover> {
    panic!("the description failed");
}

#[test]
fn a_panic_on_the_hover_thread_ends_the_session() {
    let session = Session::start_describing(panicking_hover);
    session.did_open(FLOOR, 1);
    send_hover(&session, 75);
    assert_eq!(
        session.join(),
        Err("the hover thread panicked: the description failed".to_owned()),
    );
}

/// Set by [`stopping_hover`], as `main_loop` sets it once `dispatch` returns.
static STOPPED_BY_HOVER: AtomicBool = AtomicBool::new(false);

/// No description, answered by a thread that is told to stop as it answers.
fn stopping_hover(_: &HoverDocument, _: lsp_types::Position) -> Option<lsp_types::Hover> {
    STOPPED_BY_HOVER.store(true, Ordering::Relaxed);
    None
}

#[test]
fn a_stopped_hover_thread_answers_nothing_still_queued() {
    let (server, client) = Connection::memory();
    let (queue, queued) = mpsc::channel();
    for job in [pointed(1, FLOOR), pointed(2, FLOOR)] {
        queue.send(job).expect("the queue is open");
    }
    drop(queue);
    serve_hovers(&server, &queued, stopping_hover, &STOPPED_BY_HOVER).expect("the hover is sent");

    assert_eq!(
        sent(&client),
        [serde_json::json!({ "id": 1, "result": null })]
    );
}

/// Whether [`gated_hover`] may answer, and how it learns that it may.
static GATE: (Mutex<bool>, Condvar) = (Mutex::new(false), Condvar::new());

/// No description, answered once [`GATE`] opens.
fn gated_hover(_: &HoverDocument, _: lsp_types::Position) -> Option<lsp_types::Hover> {
    let (open, opened) = &GATE;
    let open = open.lock().expect("the gate is not poisoned");
    drop(
        opened
            .wait_while(open, |open| !*open)
            .expect("the gate is not poisoned"),
    );
    None
}

#[test]
fn a_cancel_sent_after_shutdown_reaches_a_hover_still_queued() {
    let session = Session::start_running(
        Client {
            mode: DiagnosticsMode::Pull,
            ..PUSHED
        },
        compute_diagnostics,
        gated_hover,
        Command::run,
    );
    session.did_open(FLOOR, 1);
    send_hover(&session, 76);
    send_hover(&session, 77);
    session.request_shutdown();
    session.send(&serde_json::json!({
        "jsonrpc": "2.0",
        "method": "$/cancelRequest",
        "params": { "id": 77 },
    }));
    // Refused at once, so answered only once the cancel ahead of it is queued.
    send_hover(&session, 78);
    let mut answers = Vec::new();
    while answers
        .last()
        .is_none_or(|answer: &serde_json::Value| answer["id"] != 78)
    {
        answers.push(session.read_message());
    }
    let (open, opened) = &GATE;
    *open.lock().expect("the gate is not poisoned") = true;
    opened.notify_all();
    while answers.len() < 3 {
        answers.push(session.read_message());
    }
    answers.sort_by_key(|answer| answer["id"].as_i64());
    assert_eq!(
        answers,
        [
            serde_json::json!({ "id": 76, "result": null }),
            serde_json::json!({
                "id": 77,
                "error": {
                    "code": -32800,
                    "message": "`textDocument/hover` cancelled by the client before it was \
                                answered",
                },
            }),
            serde_json::json!({
                "id": 78,
                "error": {
                    "code": -32600,
                    "message": "`textDocument/hover` received after `shutdown`; the server is \
                                shutting down",
                },
            }),
        ],
    );
    assert_eq!(session.exit(), Ok(Teardown::AfterShutdown));
}

#[test]
fn a_thread_s_error_or_panic_says_which_thread_it_came_from() {
    let ended = thread::scope(|scope| {
        let failing = scope.spawn(|| -> Result<(), DynError> { Err("the client is gone".into()) });
        let panicking = scope.spawn(|| -> Result<(), DynError> { panic!("the passes failed") });
        let building = scope.spawn(|| -> Result<(), DynError> { panic!("the build failed") });
        [
            joined(failing, Worker::Diagnostics),
            joined(panicking, Worker::Hover),
            joined(building, Worker::Command),
        ]
        .map(|ended| ended.map_err(|err| err.to_string()))
    });
    assert_eq!(
        ended,
        [
            Err("the diagnostics thread failed: the client is gone".to_owned()),
            Err("the hover thread panicked: the passes failed".to_owned()),
            Err("the command thread panicked: the build failed".to_owned()),
        ],
    );
}

#[test]
fn a_session_ends_with_each_error_less_a_stop_that_a_threads_own_error_explains() {
    let failed = |message: &str| -> Result<(), DynError> { Err(message.into()) };
    let diagnostics = "the diagnostics thread failed: the client is gone";
    let hover = "the hover thread panicked: the description failed";
    let command = "the command thread panicked: the build failed";
    let early = "exit notification received before shutdown request";
    let ended = |dispatched: Result<Teardown, DynError>, threads| {
        outcome(dispatched, threads).map_err(|err| err.to_string())
    };
    assert_eq!(
        ended(Ok(Teardown::AfterShutdown), [Ok(()), Ok(()), Ok(())]),
        Ok(Teardown::AfterShutdown),
    );
    assert_eq!(
        ended(
            Err(Stopped(Worker::Hover).into()),
            [Ok(()), failed(hover), Ok(())]
        ),
        Err(hover.to_owned()),
    );
    assert_eq!(
        ended(
            Ok(Teardown::AfterShutdown),
            [failed(diagnostics), Ok(()), Ok(())]
        ),
        Err(diagnostics.to_owned()),
    );
    assert_eq!(
        ended(
            Err(Stopped(Worker::Diagnostics).into()),
            [failed(diagnostics), failed(hover), failed(command)],
        ),
        Err(format!("{diagnostics}; {hover}; {command}")),
    );
    assert_eq!(
        ended(Err(early.into()), [failed(diagnostics), Ok(()), Ok(())]),
        Err(format!("{early}; {diagnostics}")),
    );
    assert_eq!(
        ended(Err(early.into()), [Ok(()), Ok(()), Ok(())]),
        Err(early.to_owned()),
    );
}

#[test]
fn a_code_action_request_answers_the_quick_fixes_for_the_diagnostics_it_carries_back() {
    let session = Session::start_with(Client {
        runs_set_target: true,
        ..PUSHED
    });
    session.configure(&pinning("java", "1.21"));
    session.did_open(PALE_OAK, 1);
    let published = session.read_until_method(PUBLISH);
    let diagnostics = &published["params"]["diagnostics"];
    let uri = lsp_types::Uri::from_str(TEST_URI).expect("valid uri");
    let carried = serde_json::from_value::<Vec<_>>(diagnostics.clone()).expect("diagnostics");
    let fixes = serde_json::to_value(code_actions(&uri, PALE_OAK, &carried, true)).expect("ok");
    assert_eq!(fixes.as_array().map(Vec::len), Some(2), "{fixes}");
    for (id, only) in [
        (90, None),
        (91, Some(&["quickfix"][..])),
        (92, Some(&[""][..])),
    ] {
        let answer = session.request_code_actions(id, diagnostics, only);
        assert_eq!(answer["result"], fixes, "only {only:?}");
    }
    for (id, only) in [(93, &["refactor"][..]), (94, &["quickfix.cairn"][..])] {
        let answer = session.request_code_actions(id, diagnostics, Some(only));
        assert_eq!(answer["result"], serde_json::json!([]), "only {only:?}");
    }
    session.shutdown();
}

#[test]
fn a_code_action_request_on_an_unopened_document_or_with_malformed_params_is_invalid_params() {
    let session = Session::start();
    let unopened = session.request_code_actions(95, &serde_json::json!([]), None);
    assert_eq!(
        unopened["error"],
        serde_json::json!({ "code": -32602, "message": format!("document not open: {TEST_URI}") }),
    );
    session.send(&serde_json::json!({
        "jsonrpc": "2.0",
        "id": 96,
        "method": "textDocument/codeAction",
        "params": { "textDocument": { "uri": TEST_URI } },
    }));
    let malformed = session.read_response(96);
    assert_eq!(malformed["error"]["code"], serde_json::json!(-32602));
    session.shutdown();
}

#[test]
fn completion_at_mat_slot_returns_declared_slot_names() {
    let session = Session::start();
    let source = "theme a:\n  slot floor -> @oak_planks\nstruct s size=2x2\n  floor mat_slot=";
    session.did_open(source, 1);
    let response = session.request_completion(7, TEST_URI, 3, 17);
    assert_eq!(completion_labels(&response), vec!["floor"]);
    session.shutdown();
}

#[test]
fn completion_reflects_did_change_revisions() {
    let session = Session::start();
    let source = "theme a:\n  slot floor -> @oak_planks\nstruct s size=2x2\n  floor mat_slot=";
    session.did_open(source, 1);
    let revised = "theme a:\n  slot floor -> @oak_planks\n  slot wall -> @cobblestone\n\
                   struct s size=2x2\n  floor mat_slot=";
    session.did_change(TEST_URI, revised, 2);
    let response = session.request_completion(8, TEST_URI, 4, 17);
    assert_eq!(completion_labels(&response), vec!["floor", "wall"]);
    session.shutdown();
}

#[test]
fn a_material_token_answer_cut_at_the_limit_says_it_is_incomplete() {
    let session = Session::start();
    let source = "theme a:\n  slot floor -> @";
    session.did_open(source, 1);
    let cut = session.request_completion(10, TEST_URI, 1, 17);
    assert_eq!(cut["result"]["isIncomplete"], serde_json::json!(true));
    assert_eq!(
        cut["result"]["items"].as_array().map(Vec::len),
        Some(crate::completion::MATERIAL_ITEM_LIMIT),
    );
    session.did_change(TEST_URI, "theme a:\n  slot floor -> @cherry_plan", 2);
    let whole = session.request_completion(11, TEST_URI, 1, 28);
    assert_eq!(whole["result"]["isIncomplete"], serde_json::json!(false));
    assert_eq!(completion_labels(&whole), ["cherry_planks"]);
    session.shutdown();
}

#[test]
fn completion_on_an_unopened_document_is_invalid_params() {
    // -32602 is InvalidParams.
    let session = Session::start();
    let response = session.request_completion(9, "file:///never-opened.crn", 0, 0);
    assert_eq!(response["error"]["code"], serde_json::json!(-32602));
    session.shutdown();
}

#[test]
fn a_position_one_line_past_the_document_is_refused() {
    let session = Session::start();
    session.did_open("st", 1);
    session.read_until_method("textDocument/publishDiagnostics");
    let response = session.request_completion(36, TEST_URI, 1, 0);
    assert_eq!(response["error"]["code"], serde_json::json!(-32602));
    session.shutdown();
}

#[test]
fn completion_answers_at_the_end_of_a_newline_terminated_document() {
    let session = Session::start();
    session.did_open("struct s size=2x2\n", 1);
    session.read_until_method("textDocument/publishDiagnostics");
    let response = session.request_completion(38, TEST_URI, 1, 0);
    let items = response["result"]["items"]
        .as_array()
        .unwrap_or_else(|| panic!("expected items at the empty final line, got: {response}"));
    assert!(!items.is_empty(), "the line exists, so it has candidates");
    session.shutdown();
}

#[test]
fn completion_answers_in_an_empty_document() {
    let session = Session::start();
    session.did_open("", 1);
    session.read_until_method("textDocument/publishDiagnostics");
    let response = session.request_completion(39, TEST_URI, 0, 0);
    let items = response["result"]["items"]
        .as_array()
        .unwrap_or_else(|| panic!("expected items in an empty document, got: {response}"));
    assert!(!items.is_empty(), "an empty document still has candidates");
    session.shutdown();
}

#[test]
fn capabilities_advertise_the_commands_the_server_runs() {
    let capabilities = serde_json::to_value(server_capabilities()).expect("serialise");
    assert_eq!(
        capabilities["executeCommandProvider"],
        serde_json::json!({ "commands": ["cairn.info", "cairn.diffBlocks"] }),
    );
}

#[test]
fn execute_command_runs_each_command_on_the_open_document() {
    let session = Session::start();
    session.did_open(CLEAN, 1);
    let execute = |id: i64, command: &str, argument: serde_json::Value| {
        session.send(&serde_json::json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "workspace/executeCommand",
            "params": { "command": command, "arguments": [argument] },
        }));
        session.read_response(id)
    };
    let open = serde_json::json!({ "uri": TEST_URI });
    let lock = if cfg!(windows) {
        r"\test.crn.lock"
    } else {
        "/test.crn.lock"
    };
    assert_eq!(
        execute(40, "cairn.info", open.clone())["result"]["verified_target"],
        serde_json::json!({ "path": lock, "status": "missing" }),
    );
    assert_eq!(
        execute(
            41,
            "cairn.diffBlocks",
            serde_json::json!({ "uri": TEST_URI, "structure": "untitled:Untitled-1" }),
        )["error"],
        serde_json::json!({
            "code": -32602,
            "message": "`cairn.diffBlocks` reads the structure file from disk, so `structure` \
                        needs a local `file:` URI, and got untitled:Untitled-1",
        }),
    );
    assert_eq!(
        execute(42, "cairn.lower", open)["error"],
        serde_json::json!({
            "code": -32602,
            "message": "unknown command `cairn.lower`; this server runs `cairn.info`, \
                        `cairn.diffBlocks`",
        }),
    );
    session.shutdown();
}

/// Sends a `cairn.info` request on [`TEST_URI`], for a test that reads the answer itself.
fn send_info(session: &Session, id: i64) {
    session.send(&serde_json::json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": "workspace/executeCommand",
        "params": { "command": "cairn.info", "arguments": [{ "uri": TEST_URI }] },
    }));
}

/// A `cairn.info` on `text`, as [`Command::from_params`] reads it from the store.
fn info_on(text: &str) -> Command {
    let uri = lsp_types::Uri::from_str(TEST_URI).expect("valid uri");
    let mut store = DocumentStore::new();
    store.open(uri, text.to_owned());
    let params = serde_json::json!({ "command": "cairn.info", "arguments": [{ "uri": TEST_URI }] });
    Command::from_params(&store, params).expect("the arguments are read")
}

/// The text of the document `command` runs on, as its result.
#[expect(
    clippy::unnecessary_wraps,
    reason = "it answers in place of `Command::run`, as an `Execute`"
)]
fn echoing(command: &Command) -> Result<serde_json::Value, CommandRefused> {
    let (Command::Info { source, .. } | Command::DiffBlocks { source, .. }) = command;
    Ok(serde_json::json!(source))
}

/// Whether [`gated_command`] may answer, and how it learns that it may.
static COMMAND_GATE: (Mutex<bool>, Condvar) = (Mutex::new(false), Condvar::new());

/// [`echoing`], once [`COMMAND_GATE`] opens.
fn gated_command(command: &Command) -> Result<serde_json::Value, CommandRefused> {
    let (open, opened) = &COMMAND_GATE;
    let open = open.lock().expect("the gate is not poisoned");
    drop(
        opened
            .wait_while(open, |open| !*open)
            .expect("the gate is not poisoned"),
    );
    echoing(command)
}

#[test]
fn a_running_command_holds_up_no_other_request_or_diagnostics_and_answers_on_the_text_it_was_sent_on()
 {
    let session = Session::start_executing(gated_command);
    session.did_open(FLOOR, 1);
    session.read_until_method("textDocument/publishDiagnostics");
    send_info(&session, 90);
    let completion = session.request_completion(91, TEST_URI, 1, 2);
    assert!(completion_labels(&completion).contains(&"walls"));
    assert_eq!(session.request_hover(92, TEST_URI, 1, 3)["id"], 92);
    session.did_change(TEST_URI, WIDE, 2);
    let published = session.read_until_method("textDocument/publishDiagnostics");
    assert_eq!(published["params"]["version"], 2);
    let (open, opened) = &COMMAND_GATE;
    *open.lock().expect("the gate is not poisoned") = true;
    opened.notify_all();
    assert_eq!(session.read_response(90)["result"], FLOOR);
    session.shutdown();
}

#[test]
fn a_command_cancelled_while_queued_is_answered_cancelled() {
    let (server, client) = Connection::memory();
    let (queue, asked) = mpsc::channel();
    for job in [
        CommandJob::Run(RequestId::from(5), info_on(FLOOR)),
        CommandJob::Run(RequestId::from(6), info_on(WIDE)),
        CommandJob::Cancel(RequestId::from(5)),
        CommandJob::Cancel(RequestId::from(8)),
    ] {
        queue.send(job).expect("the queue is open");
    }
    drop(queue);
    serve_commands(&server, &asked, echoing, &AtomicBool::new(false))
        .expect("every command is answered");

    assert_eq!(
        sent(&client),
        [
            serde_json::json!({
                "id": 5,
                "error": {
                    "code": -32800,
                    "message": "`workspace/executeCommand` cancelled by the client before it ran",
                },
            }),
            serde_json::json!({ "id": 6, "result": WIDE }),
        ],
    );
}

/// Set by [`stopping_command`], as `main_loop` sets it once `dispatch` returns.
static STOPPED_BY_COMMAND: AtomicBool = AtomicBool::new(false);

/// [`echoing`], by a thread that is told to stop as it answers.
fn stopping_command(command: &Command) -> Result<serde_json::Value, CommandRefused> {
    STOPPED_BY_COMMAND.store(true, Ordering::Relaxed);
    echoing(command)
}

#[test]
fn a_stopped_command_thread_runs_nothing_still_queued() {
    let (server, client) = Connection::memory();
    let (queue, asked) = mpsc::channel();
    for id in [1, 2] {
        queue
            .send(CommandJob::Run(RequestId::from(id), info_on(FLOOR)))
            .expect("the queue is open");
    }
    drop(queue);
    serve_commands(&server, &asked, stopping_command, &STOPPED_BY_COMMAND)
        .expect("the answer is sent");

    assert_eq!(
        sent(&client),
        [serde_json::json!({ "id": 1, "result": FLOOR })]
    );
}

/// A command that is never answered: its build panics.
fn panicking_command(_: &Command) -> Result<serde_json::Value, CommandRefused> {
    panic!("the build failed");
}

#[test]
fn a_panic_on_the_command_thread_ends_the_session() {
    let session = Session::start_executing(panicking_command);
    session.did_open(FLOOR, 1);
    send_info(&session, 93);
    assert_eq!(
        session.join(),
        Err("the command thread panicked: the build failed".to_owned()),
    );
}

// ------------------------------------- the store mirrors the client's open set

#[test]
fn did_change_after_did_close_leaves_the_document_closed() {
    let session = Session::start();
    session.did_open(DUPLICATE, 1);
    let opened = session.read_until_method("textDocument/publishDiagnostics");
    assert!(!diagnostics_of(&opened).is_empty(), "the fixture is broken");
    session.did_close(TEST_URI);
    let closed = session.read_until_method("textDocument/publishDiagnostics");
    assert!(diagnostics_of(&closed).is_empty(), "close clears the marks");
    session.did_change(TEST_URI, DUPLICATE, 2);
    session.send_completion(34, TEST_URI, 0, 0);
    let next = session.read_message();
    assert_eq!(
        next.get("id"),
        Some(&serde_json::json!(34)),
        "nothing may be published for a closed document, got: {next}",
    );
    assert_eq!(
        next["error"]["code"],
        serde_json::json!(-32602),
        "the document is closed, so completion has nothing to answer from",
    );
    session.shutdown();
}

#[test]
fn did_change_for_a_never_opened_document_is_ignored() {
    const OTHER_URI: &str = "file:///never-opened.crn";
    let session = Session::start();
    session.did_change(OTHER_URI, CLEAN, 1);
    session.send_completion(35, OTHER_URI, 0, 0);
    let next = session.read_message();
    assert_eq!(
        next.get("id"),
        Some(&serde_json::json!(35)),
        "nothing may be published for a document that was never opened, got: {next}",
    );
    assert_eq!(next["error"]["code"], serde_json::json!(-32602));
    session.shutdown();
}

#[test]
fn a_change_whose_did_open_was_dropped_is_also_dropped() {
    let session = Session::start();
    session.send(&serde_json::json!({
        "jsonrpc": "2.0",
        "method": "textDocument/didOpen",
        "params": {
            // No `languageId`, so this payload does not deserialise.
            "textDocument": { "uri": TEST_URI, "version": 1, "text": DUPLICATE },
        },
    }));
    session.did_change(TEST_URI, DUPLICATE, 2);
    session.send_completion(37, TEST_URI, 0, 0);
    let next = session.read_message();
    assert_eq!(
        next["error"]["code"],
        serde_json::json!(-32602),
        "neither notification opened the document, got: {next}",
    );

    session.did_open(DUPLICATE, 3);
    let published = session.read_until_method("textDocument/publishDiagnostics");
    assert!(
        !diagnostics_of(&published).is_empty(),
        "reopening republishes the fixture's findings",
    );
    session.shutdown();
}

// ----------------------------------------------------------- ranged changes

/// A `didChange` for [`TEST_URI`] carrying `events` as its `contentChanges`.
fn change_events(version: i32, events: &serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "jsonrpc": "2.0",
        "method": "textDocument/didChange",
        "params": {
            "textDocument": { "uri": TEST_URI, "version": version },
            "contentChanges": events,
        },
    })
}

/// A `contentChanges` event inserting `text` at `line:character`.
fn insert_at(line: u32, character: u32, text: &str) -> serde_json::Value {
    serde_json::json!({
        "range": {
            "start": { "line": line, "character": character },
            "end": { "line": line, "character": character },
        },
        "text": text,
    })
}

#[test]
fn a_ranged_change_is_applied_to_the_stored_text() {
    let session = Session::start();
    session.did_open("@cairn 2026.06\nstruct s size=3x3\n  bogus!!\n", 1);
    let first = session.read_until_method("textDocument/publishDiagnostics");
    assert_eq!(diagnostics_of(&first)[0]["code"], "E_PARSE");
    session.send(&change_events(
        2,
        &serde_json::json!([insert_at(0, 0, "# note\n")]),
    ));
    let second = session.read_until_method("textDocument/publishDiagnostics");
    assert_eq!(second["params"]["version"], 2);
    let diagnostics = diagnostics_of(&second);
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
    assert_eq!(diagnostics[0]["code"], "E_PARSE");
    assert_eq!(
        diagnostics[0]["range"]["start"]["line"], 3,
        "the error moved down one line with the inserted comment",
    );
    session.shutdown();
}

#[test]
fn a_ranged_change_outside_the_document_is_dropped() {
    let session = Session::start();
    session.did_open("struct s size=2x2\n", 1);
    session.read_until_method("textDocument/publishDiagnostics");
    session.send(&change_events(
        2,
        &serde_json::json!([insert_at(5, 0, "bogus!!")]),
    ));
    session.send_completion(39, TEST_URI, 1, 0);
    let response = session.read_message();
    assert_eq!(
        response["id"], 39,
        "a refused revision publishes nothing, got: {response}"
    );
    assert!(
        response["result"]["items"]
            .as_array()
            .is_some_and(|items| !items.is_empty()),
        "the refusal leaves the URI open, with a line 1 to complete on, got: {response}",
    );
    session.shutdown();
}

#[test]
fn a_did_change_with_no_events_publishes_nothing() {
    // Unlike in `malformed_notifications_do_not_end_the_loop`, the document is open.
    let session = Session::start();
    session.did_open(CLEAN, 1);
    session.read_until_method("textDocument/publishDiagnostics");
    session.send(&change_events(2, &serde_json::json!([])));
    session.send_completion(40, TEST_URI, 0, 0);
    let next = session.read_message();
    assert_eq!(
        next["id"], 40,
        "a didChange with no events publishes nothing, got: {next}"
    );
    session.shutdown();
}

#[test]
fn a_refused_revision_keeps_none_of_its_events() {
    let session = Session::start();
    session.did_open("@cairn 2026.06\nstruct s size=3x3\n  bogus!!\n", 1);
    let first = session.read_until_method("textDocument/publishDiagnostics");
    assert_eq!(diagnostics_of(&first)[0]["code"], "E_PARSE");
    session.send(&change_events(
        2,
        &serde_json::json!([insert_at(0, 0, "# note\n"), insert_at(9, 0, "bogus!!")]),
    ));
    session.send_completion(41, TEST_URI, 0, 0);
    let next = session.read_message();
    assert_eq!(
        next["id"], 41,
        "a refused revision publishes nothing, got: {next}"
    );
    session.send(&change_events(
        3,
        &serde_json::json!([{
            "range": {
                "start": { "line": 1, "character": 0 },
                "end": { "line": 1, "character": 6 },
            },
            "text": "struct",
        }]),
    ));
    let third = session.read_until_method("textDocument/publishDiagnostics");
    assert_eq!(third["params"]["version"], 3);
    assert_eq!(
        diagnostics_of(&third),
        diagnostics_of(&first),
        "version 3 is version 1's text, so it has version 1's diagnostics",
    );
    session.shutdown();
}

// ------------------------------------------ the window between shutdown and exit

/// Messages an editor sends between `shutdown` and `exit`.
fn interlopers() -> Vec<(&'static str, serde_json::Value)> {
    vec![
        (
            "$/cancelRequest",
            serde_json::json!({
                "jsonrpc": "2.0",
                "method": "$/cancelRequest",
                "params": { "id": 1 },
            }),
        ),
        (
            "didClose",
            serde_json::json!({
                "jsonrpc": "2.0",
                "method": "textDocument/didClose",
                "params": { "textDocument": { "uri": TEST_URI } },
            }),
        ),
        (
            "didChange",
            serde_json::json!({
                "jsonrpc": "2.0",
                "method": "textDocument/didChange",
                "params": {
                    "textDocument": { "uri": TEST_URI, "version": 2 },
                    "contentChanges": [{ "text": "struct s size=3x3\n" }],
                },
            }),
        ),
        (
            "completion request",
            serde_json::json!({
                "jsonrpc": "2.0",
                "id": 7,
                "method": "textDocument/completion",
                "params": {
                    "textDocument": { "uri": TEST_URI },
                    "position": { "line": 0, "character": 0 },
                },
            }),
        ),
    ]
}

#[test]
fn a_message_between_shutdown_and_exit_still_ends_the_loop_cleanly() {
    for (label, interloper) in interlopers() {
        let session = Session::start();
        session.did_open(CLEAN, 1);
        session.read_until_method("textDocument/publishDiagnostics");
        session.request_shutdown();
        session.send(&interloper);
        if interloper.get("id").is_some() {
            session.read_response(7);
        }
        assert_eq!(
            session.exit(),
            Ok(Teardown::AfterShutdown),
            "interloper: {label}"
        );
    }
}

#[test]
fn a_request_after_shutdown_is_refused_as_invalid() {
    // -32600 is InvalidRequest, which the LSP spec asks for in this window.
    let session = Session::start();
    session.did_open(CLEAN, 1);
    session.read_until_method("textDocument/publishDiagnostics");
    session.request_shutdown();
    let response = session.request_completion(31, TEST_URI, 0, 0);
    assert_eq!(response["error"]["code"], serde_json::json!(-32600));
    assert_eq!(session.exit(), Ok(Teardown::AfterShutdown));
}

#[test]
fn a_second_shutdown_is_refused_rather_than_answered_again() {
    let session = Session::start();
    session.request_shutdown();
    session.send(&serde_json::json!({
        "jsonrpc": "2.0",
        "id": 32,
        "method": "shutdown",
    }));
    let response = session.read_response(32);
    assert_eq!(response["error"]["code"], serde_json::json!(-32600));
    assert_eq!(response.get("result"), None);
    assert_eq!(session.exit(), Ok(Teardown::AfterShutdown));
}

#[test]
fn a_notification_after_shutdown_publishes_nothing() {
    let session = Session::start();
    session.did_open(CLEAN, 1);
    session.read_until_method("textDocument/publishDiagnostics");
    session.request_shutdown();
    session.did_change(TEST_URI, "struct s size=2x2 size=3x3\n", 2);
    session.send_completion(33, TEST_URI, 0, 0);
    let next = session.read_message();
    assert_eq!(
        next.get("id"),
        Some(&serde_json::json!(33)),
        "nothing may reach the client between the ignored notification and \
         the refused request, got: {next}",
    );
    assert_eq!(session.exit(), Ok(Teardown::AfterShutdown));
}

// ------------------------------------------------------- how the loop ends

#[test]
fn exit_before_shutdown_ends_the_loop_with_an_error() {
    let session = Session::start();
    assert_eq!(
        session.exit(),
        Err("exit notification received before shutdown request".to_owned()),
    );
}

#[test]
fn a_closed_connection_ends_the_loop_without_an_error() {
    let session = Session::start();
    session.did_open(CLEAN, 1);
    session.read_until_method("textDocument/publishDiagnostics");
    assert_eq!(session.hang_up(), Ok(Teardown::WithoutShutdown));

    let session = Session::start();
    session.request_shutdown();
    assert_eq!(session.hang_up(), Ok(Teardown::AfterShutdown));
}

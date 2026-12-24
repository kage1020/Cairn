//! A `cairn-lsp` run as a client runs it, the documents it is sent, and what it answers.

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::thread;
use std::time::Duration;

/// A document with a finding on every line.
pub const DUPLICATE: &str = "\
struct s size=4x4 size=5x5
  walls height=4 height=5
  door id=front
  door id=front
";
/// A document neither `check` nor lowering has anything to say about.
pub const CLEAN: &str = "\
theme t:
  slot wall -> @stone

struct s size=2x2
  floor mat_slot=wall
  walls height=4 mat_slot=wall
";
/// A floor above Java 1.21, for a session that pins it.
pub const FLOOR: &str = "\
@requires version>=1.21.4
theme t:
  slot wall -> @oak_planks
struct s size=3x3
  walls mat_slot=wall height=2
";
/// The document every test opens.
pub const TEST_URI: &str = "file:///test.crn";

/// How long a test waits for a message, so one that never arrives fails rather than hangs.
const READ_TIMEOUT: Duration = Duration::from_secs(20);

/// A spawned `cairn-lsp` whose stdout and stderr are drained by threads.
pub struct Server {
    child: Child,
    stdin: ChildStdin,
    messages: Receiver<serde_json::Value>,
    stderr: Receiver<String>,
}

/// How a [`Server`] left.
pub struct Ended {
    /// The exit code, or `None` when a signal ended the process.
    pub code: Option<i32>,
    /// The messages the test had not read.
    pub messages: Vec<serde_json::Value>,
    /// The stderr lines the test had not read.
    pub logged: Vec<String>,
}

impl Ended {
    fn wait(
        mut child: Child,
        messages: &Receiver<serde_json::Value>,
        stderr: &Receiver<String>,
    ) -> Self {
        let status = child.wait().expect("wait for server exit");
        Self {
            code: status.code(),
            messages: messages.iter().collect(),
            logged: stderr.iter().collect(),
        }
    }
}

impl Server {
    /// Spawn the binary and run the handshake, returning it and the raw `initialize` response.
    pub fn start() -> (Self, serde_json::Value) {
        Self::start_with_args(&[])
    }

    /// [`Server::start`] with `args` on the command line.
    pub fn start_with_args(args: &[&str]) -> (Self, serde_json::Value) {
        Self::start_with(args, &serde_json::json!({}))
    }

    /// [`Server::start`] for a client that declares `capabilities`.
    pub fn start_declaring(capabilities: &serde_json::Value) -> (Self, serde_json::Value) {
        Self::start_with(&[], capabilities)
    }

    fn start_with(args: &[&str], capabilities: &serde_json::Value) -> (Self, serde_json::Value) {
        let mut child = Command::new(env!("CARGO_BIN_EXE_cairn-lsp"))
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn cairn-lsp");
        let stdin = child.stdin.take().expect("piped stdin");

        let (message_tx, messages) = channel();
        let mut out = BufReader::new(child.stdout.take().expect("piped stdout"));
        thread::spawn(move || {
            while let Some(message) = read_framed(&mut out) {
                if message_tx.send(message).is_err() {
                    return;
                }
            }
        });

        let (stderr_tx, stderr) = channel();
        let err = BufReader::new(child.stderr.take().expect("piped stderr"));
        thread::spawn(move || {
            for line in err.lines().map_while(Result::ok) {
                if stderr_tx.send(line).is_err() {
                    return;
                }
            }
        });

        let mut server = Self {
            child,
            stdin,
            messages,
            stderr,
        };
        server.send(&serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": { "capabilities": capabilities },
        }));
        let response = server.read_message();
        server.send(&serde_json::json!({
            "jsonrpc": "2.0",
            "method": "initialized",
            "params": {},
        }));
        (server, response)
    }

    /// Write one Content-Length framed message.
    pub fn send(&mut self, message: &serde_json::Value) {
        let body = serde_json::to_string(message).expect("serialise message");
        write!(self.stdin, "Content-Length: {}\r\n\r\n{}", body.len(), body)
            .expect("write to server stdin");
        self.stdin.flush().expect("flush server stdin");
    }

    /// Write `bytes` to stdin as they are, for a frame no conforming client would send.
    pub fn send_raw(&mut self, bytes: &[u8]) {
        self.stdin.write_all(bytes).expect("write to server stdin");
        self.stdin.flush().expect("flush server stdin");
    }

    /// Take the next message the server sent, or fail the test.
    pub fn read_message(&mut self) -> serde_json::Value {
        match self.messages.recv_timeout(READ_TIMEOUT) {
            Ok(message) => message,
            Err(RecvTimeoutError::Timeout) => {
                panic!(
                    "server sent nothing within {READ_TIMEOUT:?}; stderr: {:?}",
                    self.drain_stderr()
                )
            }
            Err(RecvTimeoutError::Disconnected) => {
                panic!(
                    "server exited without answering; stderr: {:?}",
                    self.drain_stderr()
                )
            }
        }
    }

    /// The stderr lines that have already arrived, for panic messages only: a line can still be in
    /// flight, so a test waits with [`Server::read_stderr_line`] or reads [`Ended::logged`].
    fn drain_stderr(&mut self) -> Vec<String> {
        self.stderr.try_iter().collect()
    }

    /// Take the next line the server logged, or fail the test.
    pub fn read_stderr_line(&mut self) -> String {
        self.stderr
            .recv_timeout(READ_TIMEOUT)
            .unwrap_or_else(|error| panic!("the server logged no further line: {error}"))
    }

    /// Read messages until one with the given method arrives.
    pub fn read_until_method(&mut self, method: &str) -> serde_json::Value {
        loop {
            let message = self.read_message();
            if message.get("method").and_then(serde_json::Value::as_str) == Some(method) {
                return message;
            }
        }
    }

    /// Open [`TEST_URI`] with `text` as its revision `version`.
    pub fn did_open(&mut self, text: &str, version: i32) {
        self.send(&serde_json::json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didOpen",
            "params": {
                "textDocument": {
                    "uri": TEST_URI,
                    "languageId": "cairn",
                    "version": version,
                    "text": text,
                },
            },
        }));
    }

    /// Send `shutdown` and assert its `null` result, leaving the server running until `exit`.
    pub fn request_shutdown(&mut self) {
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

    /// Read messages until the response carrying `id` arrives.
    pub fn read_response(&mut self, id: i64) -> serde_json::Value {
        loop {
            let message = self.read_message();
            if message.get("id") == Some(&serde_json::json!(id)) {
                return message;
            }
        }
    }

    /// Send `exit` and wait for the process to leave.
    pub fn exit(mut self) -> Ended {
        self.send(&serde_json::json!({ "jsonrpc": "2.0", "method": "exit" }));
        Ended::wait(self.child, &self.messages, &self.stderr)
    }

    /// Close stdin, as a client that dies does, and wait for the process to leave.
    pub fn close_stdin(self) -> Ended {
        drop(self.stdin);
        Ended::wait(self.child, &self.messages, &self.stderr)
    }

    /// Run the `shutdown`/`exit` handshake and assert the process exits 0 with no further line on
    /// stderr.
    pub fn shutdown(mut self) {
        self.request_shutdown();
        let ended = self.exit();
        assert_eq!(ended.code, Some(0), "unexpected exit code");
        assert_eq!(ended.logged, Vec::<String>::new());
    }

    /// Send `shutdown` and `exit` without reading, assert the process exits 0, and return every
    /// message it wrote that the test had not read, `shutdown`'s answer among them.
    pub fn end(mut self) -> Vec<serde_json::Value> {
        self.send(&serde_json::json!({ "jsonrpc": "2.0", "id": 99, "method": "shutdown" }));
        let ended = self.exit();
        assert_eq!(ended.code, Some(0), "unexpected exit code");
        ended.messages
    }
}

/// Read one Content-Length framed message, or `None` at end of stream.
fn read_framed(reader: &mut impl BufRead) -> Option<serde_json::Value> {
    let mut content_length: Option<usize> = None;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).ok()? == 0 {
            return None;
        }
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        if let Some(value) = line.strip_prefix("Content-Length: ") {
            content_length = Some(value.parse().expect("numeric Content-Length"));
        }
    }
    let mut body = vec![0_u8; content_length?];
    reader.read_exact(&mut body).ok()?;
    serde_json::from_slice(&body).ok()
}

/// Extract the diagnostics array from a `publishDiagnostics` notification.
pub fn diagnostics_of(message: &serde_json::Value) -> &Vec<serde_json::Value> {
    assert_eq!(
        message["params"]["uri"].as_str(),
        Some(TEST_URI),
        "diagnostics should target the expected document",
    );
    message["params"]["diagnostics"]
        .as_array()
        .expect("diagnostics array")
}

/// What a message is: its method, or the id it answers.
pub fn label(message: &serde_json::Value) -> String {
    match message.get("method").and_then(serde_json::Value::as_str) {
        Some(method) => method.to_owned(),
        None => format!("answer to {}", message["id"]),
    }
}

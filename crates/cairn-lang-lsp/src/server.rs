//! The stdio JSON-RPC loop: diagnostics pushed on each change or answered when the client pulls
//! them, against what the client's settings pin; completion, hover, quick-fixes and commands from
//! the stored text.

use std::collections::{HashMap, VecDeque};
use std::convert::Infallible;
use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::thread;

use lsp_server::{
    Connection, ErrorCode, Message, Notification, Request, RequestId, Response, ResponseError,
};
use lsp_types::notification::{
    Cancel, DidChangeConfiguration, DidChangeTextDocument, DidCloseTextDocument,
    DidOpenTextDocument, Exit, Notification as _, PublishDiagnostics, ShowMessage,
};
use lsp_types::request::{
    CodeActionRequest, Completion, DocumentDiagnosticRequest, ExecuteCommand, HoverRequest,
    Request as _, Shutdown, WorkspaceDiagnosticRefresh,
};

use crate::code_action::{SET_TARGET, code_actions};
use crate::commands::{COMMANDS, Command, CommandRefused};
use crate::completion::completions;
use crate::diagnostics::compute_diagnostics;
use crate::hover::HoverDocument;
use crate::pin::{Pin, PinRefused};
use crate::store::{DocumentStore, Revision};

/// A transport or protocol failure, which ends the process.
type DynError = Box<dyn std::error::Error + Send + Sync>;

/// What computes the findings on one document's text against a pin, as [`compute_diagnostics`]
/// does.
type Diagnose = fn(&lsp_types::Uri, &str, &Pin) -> Vec<lsp_types::Diagnostic>;

/// What answers a hover on one document, as [`HoverDocument::hover`] does.
type Describe = fn(&HoverDocument, lsp_types::Position) -> Option<lsp_types::Hover>;

/// What runs a command, as [`Command::run`] does.
type Execute = fn(&Command) -> Result<serde_json::Value, CommandRefused>;

/// The capabilities the `initialize` response advertises.
fn server_capabilities() -> lsp_types::ServerCapabilities {
    lsp_types::ServerCapabilities {
        text_document_sync: Some(lsp_types::TextDocumentSyncCapability::Options(
            lsp_types::TextDocumentSyncOptions {
                open_close: Some(true),
                change: Some(lsp_types::TextDocumentSyncKind::FULL),
                ..lsp_types::TextDocumentSyncOptions::default()
            },
        )),
        completion_provider: Some(lsp_types::CompletionOptions {
            trigger_characters: Some(vec!["@".to_owned(), "=".to_owned(), ".".to_owned()]),
            ..lsp_types::CompletionOptions::default()
        }),
        hover_provider: Some(lsp_types::HoverProviderCapability::Simple(true)),
        code_action_provider: Some(lsp_types::CodeActionProviderCapability::Options(
            lsp_types::CodeActionOptions {
                code_action_kinds: Some(vec![lsp_types::CodeActionKind::QUICKFIX]),
                ..lsp_types::CodeActionOptions::default()
            },
        )),
        diagnostic_provider: Some(lsp_types::DiagnosticServerCapabilities::Options(
            lsp_types::DiagnosticOptions {
                identifier: Some("cairn".to_owned()),
                // A document's findings depend on no other document.
                inter_file_dependencies: false,
                workspace_diagnostics: false,
                ..lsp_types::DiagnosticOptions::default()
            },
        )),
        execute_command_provider: Some(lsp_types::ExecuteCommandOptions {
            commands: COMMANDS.iter().map(|&command| command.to_owned()).collect(),
            ..lsp_types::ExecuteCommandOptions::default()
        }),
        ..lsp_types::ServerCapabilities::default()
    }
}

/// How the client takes diagnostics, settled by what its `initialize` request says it supports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DiagnosticsMode {
    /// Published on every change, for a client that does not pull.
    Push,
    /// Answered when the client asks with `textDocument/diagnostic`, and never published, which
    /// would show the client each finding twice.
    Pull,
}

/// What the client's `initialize` request says it supports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Client {
    mode: DiagnosticsMode,
    /// Whether it re-pulls on `workspace/diagnostic/refresh`, which the server sends when the pin
    /// changes.
    refreshes: bool,
    /// Whether it runs [`SET_TARGET`], which a quick-fix for `E_VERSION_CAP` asks it to.
    runs_set_target: bool,
}

impl Client {
    /// The client whose `initialize` params are `params`, one that pulls when they declare the
    /// `textDocument.diagnostic` capability object.
    fn negotiate(params: &serde_json::Value) -> Self {
        let pulls = params
            .pointer("/capabilities/textDocument/diagnostic")
            .is_some_and(serde_json::Value::is_object);
        let refreshes = params
            .pointer("/capabilities/workspace/diagnostics/refreshSupport")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false);
        // Where a client lists the client-side commands it runs, as no standard capability does.
        let runs_set_target = params
            .pointer("/capabilities/experimental/commands/commands")
            .and_then(serde_json::Value::as_array)
            .is_some_and(|commands| commands.iter().any(|command| command == SET_TARGET));
        Self {
            mode: if pulls {
                DiagnosticsMode::Pull
            } else {
                DiagnosticsMode::Push
            },
            refreshes,
            runs_set_target,
        }
    }
}

/// Runs the language server over stdio until the client sends `exit`.
///
/// # Errors
///
/// A transport or protocol failure, an `exit` that no `shutdown` preceded, or a panic or failed
/// write on the diagnostics, hover or command thread.
pub fn run() -> Result<(), DynError> {
    let (connection, io_threads) = Connection::stdio();
    let capabilities = serde_json::to_value(server_capabilities())?;
    let params = connection.initialize(capabilities)?;
    let client = Client::negotiate(&params);
    let teardown = main_loop(
        &connection,
        client,
        compute_diagnostics,
        HoverDocument::hover,
        Command::run,
    )?;
    // The writer thread ends only once `connection` drops.
    drop(connection);
    match (io_threads.join(), teardown) {
        (Ok(()), Teardown::AfterShutdown) => Ok(()),
        (Ok(()), Teardown::WithoutShutdown) => {
            // A killed editor: nobody is left to tell, so not an error.
            eprintln!(
                "cairn-lsp: client closed stdin without `{}`; the session ended abnormally",
                Shutdown::METHOD,
            );
            Ok(())
        }
        (Err(err), Teardown::AfterShutdown) => Err(err.into()),
        (Err(err), Teardown::WithoutShutdown) => {
            Err(format!("{err}; the session ended without `{}`", Shutdown::METHOD).into())
        }
    }
}

/// How [`main_loop`] ended without an error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Teardown {
    AfterShutdown,
    /// The input closed, or the reader failed on a frame, before any `shutdown`.
    WithoutShutdown,
}

/// What the diagnostics thread publishes next for one document.
#[derive(Debug, PartialEq, Eq)]
enum Publication {
    /// The findings on one text against one pin, published with the `version` the client gave
    /// that text, or none when the pin changed and the text did not.
    Findings {
        version: Option<i32>,
        text: String,
        pin: Pin,
    },
    /// No findings, for a closed document.
    Cleared,
}

/// A document and what to publish for it.
type Queued = (lsp_types::Uri, Publication);

/// A `textDocument/diagnostic` request still to answer, with the text of the revision it names
/// and the pin that revision is checked against.
#[derive(Debug, PartialEq, Eq)]
struct Report {
    id: RequestId,
    uri: lsp_types::Uri,
    text: String,
    pin: Pin,
    revision: Revision,
}

/// What the diagnostics thread does next.
#[derive(Debug, PartialEq, Eq)]
enum Job {
    /// Publish for one document, in place of what is still queued for it.
    Publish(Queued),
    /// Answer one `textDocument/diagnostic` request.
    Report(Report),
    /// Answer the report this `$/cancelRequest` names as cancelled, if it is still queued.
    Cancel(RequestId),
}

/// A `textDocument/hover` request still to answer, with the stored text of the document it names.
#[derive(Debug, PartialEq, Eq)]
struct Pointed {
    id: RequestId,
    uri: lsp_types::Uri,
    text: String,
    position: lsp_types::Position,
}

/// What the hover thread does next.
#[derive(Debug, PartialEq, Eq)]
enum HoverJob {
    /// Answer one `textDocument/hover` request.
    Hover(Pointed),
    /// Answer the hover this `$/cancelRequest` names as cancelled, if it is still queued.
    Cancel(RequestId),
    /// Drop what is kept of a document the client closed.
    Forget(lsp_types::Uri),
}

/// What the command thread does next.
#[derive(Debug, PartialEq, Eq)]
enum CommandJob {
    /// Run the command one `workspace/executeCommand` request names, and answer it.
    Run(RequestId, Command),
    /// Answer the command this `$/cancelRequest` names as cancelled, if it is still queued.
    Cancel(RequestId),
}

/// A thread [`dispatch`] hands work to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Worker {
    Diagnostics,
    Hover,
    Command,
}

impl fmt::Display for Worker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Diagnostics => "diagnostics",
            Self::Hover => "hover",
            Self::Command => "command",
        })
    }
}

/// Why [`dispatch`] could not hand a worker its work: the thread ended first.
#[derive(Debug)]
struct Stopped(Worker);

impl fmt::Display for Stopped {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the {} thread stopped", self.0)
    }
}

impl std::error::Error for Stopped {}

/// What [`dispatch`] holds of each thread it hands work to: the queue it sends the work on, and a
/// channel that disconnects once that thread ends.
struct Workers {
    diagnostics: mpsc::Sender<Job>,
    diagnostics_ended: crossbeam_channel::Receiver<Infallible>,
    hovers: mpsc::Sender<HoverJob>,
    hovers_ended: crossbeam_channel::Receiver<Infallible>,
    commands: mpsc::Sender<CommandJob>,
    commands_ended: crossbeam_channel::Receiver<Infallible>,
}

impl Workers {
    /// Hands each thread the `$/cancelRequest` for `id`, which one of them may still have queued.
    fn cancel(&self, id: &RequestId) -> Result<(), Stopped> {
        self.hovers
            .send(HoverJob::Cancel(id.clone()))
            .map_err(|_| Stopped(Worker::Hover))?;
        self.commands
            .send(CommandJob::Cancel(id.clone()))
            .map_err(|_| Stopped(Worker::Command))?;
        self.diagnostics
            .send(Job::Cancel(id.clone()))
            .map_err(|_| Stopped(Worker::Diagnostics))
    }
}

/// Runs [`dispatch`] while one thread computes diagnostics, another answers hovers and a third runs
/// commands, so only requests of one kind wait on each; ends with an error as soon as one of them
/// stops before `dispatch` does, and once `dispatch` returns, lets none start another job.
fn main_loop(
    connection: &Connection,
    client: Client,
    diagnose: Diagnose,
    describe: Describe,
    execute: Execute,
) -> Result<Teardown, DynError> {
    let (diagnostics, queued) = mpsc::channel();
    let (hovers, pointed) = mpsc::channel();
    let (commands, asked) = mpsc::channel();
    let stopped = AtomicBool::new(false);
    thread::scope(|scope| {
        let stopped = &stopped;
        let (diagnostics_thread, diagnostics_ended) =
            spawn(scope, Worker::Diagnostics, move || {
                serve_queued(connection, &queued, diagnose, stopped)
            })?;
        let (hover_thread, hovers_ended) = spawn(scope, Worker::Hover, move || {
            serve_hovers(connection, &pointed, describe, stopped)
        })?;
        let (command_thread, commands_ended) = spawn(scope, Worker::Command, move || {
            serve_commands(connection, &asked, execute, stopped)
        })?;
        let workers = Workers {
            diagnostics,
            diagnostics_ended,
            hovers,
            hovers_ended,
            commands,
            commands_ended,
        };
        let dispatched = dispatch(connection, &workers, client);
        // Whatever ended `dispatch` ends the session, so what is still queued goes unanswered.
        stopped.store(true, Ordering::Relaxed);
        drop(workers);
        let ended = [
            joined(diagnostics_thread, Worker::Diagnostics),
            joined(hover_thread, Worker::Hover),
            joined(command_thread, Worker::Command),
        ];
        outcome(dispatched, ended)
    })
}

/// A worker thread to join, with a channel that disconnects once it ends.
type Spawned<'scope> = (
    thread::ScopedJoinHandle<'scope, Result<(), DynError>>,
    crossbeam_channel::Receiver<Infallible>,
);

/// Starts the thread that is `worker`, which ends once `serve` returns.
fn spawn<'scope>(
    scope: &'scope thread::Scope<'scope, '_>,
    worker: Worker,
    serve: impl FnOnce() -> Result<(), DynError> + Send + 'scope,
) -> Result<Spawned<'scope>, DynError> {
    let (alive, ended) = crossbeam_channel::bounded(0);
    let thread = thread::Builder::new()
        .name(format!("cairn-lsp-{worker}"))
        .spawn_scoped(scope, move || {
            let served = serve();
            // A panic drops `alive` too, as it unwinds, so `dispatch` wakes however this ends.
            drop(alive);
            served
        })?;
    Ok((thread, ended))
}

/// What a worker thread ended with, its error or panic said to come from `worker`.
fn joined(
    thread: thread::ScopedJoinHandle<'_, Result<(), DynError>>,
    worker: Worker,
) -> Result<(), DynError> {
    match thread.join() {
        Ok(Ok(())) => Ok(()),
        Ok(Err(err)) => Err(format!("the {worker} thread failed: {err}").into()),
        Err(panic) => {
            let message = panic_message(&*panic);
            Err(format!("the {worker} thread panicked: {message}").into())
        }
    }
}

/// How a session whose `dispatch` ended with `dispatched` and whose worker threads with `ended`
/// ends: every error among them, less a [`Stopped`] that a thread's own error explains.
fn outcome(
    dispatched: Result<Teardown, DynError>,
    ended: [Result<(), DynError>; 3],
) -> Result<Teardown, DynError> {
    let failed: Vec<String> = ended
        .into_iter()
        .filter_map(|ended| ended.err().map(|err| err.to_string()))
        .collect();
    match dispatched {
        Ok(teardown) if failed.is_empty() => Ok(teardown),
        Err(err) if failed.is_empty() => Err(err),
        Err(err) if !err.is::<Stopped>() => Err(format!("{err}; {}", failed.join("; ")).into()),
        Ok(_) | Err(_) => Err(failed.join("; ").into()),
    }
}

/// What a panic said, when it said it with a string.
fn panic_message(payload: &(dyn std::any::Any + Send)) -> &str {
    if let Some(message) = payload.downcast_ref::<&str>() {
        message
    } else if let Some(message) = payload.downcast_ref::<String>() {
        message
    } else {
        "a payload that is not a string"
    }
}

/// Does what `queued` holds until the queue closes or `stopped` is set: every report first, in the
/// order they came, then the publications, skipping every revision of a document that a newer one
/// queued after it replaces. A report cancelled while still queued is answered as cancelled.
fn serve_queued(
    connection: &Connection,
    queued: &mpsc::Receiver<Job>,
    diagnose: Diagnose,
    stopped: &AtomicBool,
) -> Result<(), DynError> {
    let mut pending: VecDeque<Queued> = VecDeque::new();
    let mut reports: VecDeque<Report> = VecDeque::new();
    loop {
        for job in queued.try_iter() {
            match job {
                Job::Report(report) => reports.push_back(report),
                Job::Publish((uri, publication)) => {
                    match pending.iter_mut().find(|(seen, _)| *seen == uri) {
                        Some((_, replaced)) => *replaced = publication,
                        None => pending.push_back((uri, publication)),
                    }
                }
                Job::Cancel(id) => {
                    let cancelled = reports
                        .iter()
                        .position(|report| report.id == id)
                        .and_then(|at| reports.remove(at));
                    if let Some(cancelled) = cancelled {
                        let method = DocumentDiagnosticRequest::METHOD;
                        let message = format!(
                            "`{method}` cancelled by the client before its report was computed"
                        );
                        respond_cancelled(connection, cancelled.id, message)?;
                    }
                }
            }
        }
        // A client waits on a report's id, and on no publication.
        let next = reports
            .pop_front()
            .map(Job::Report)
            .or_else(|| pending.pop_front().map(Job::Publish))
            .or_else(|| queued.recv().ok());
        let Some(job) = next else {
            return Ok(());
        };
        if stopped.load(Ordering::Relaxed) {
            return Ok(());
        }
        match job {
            Job::Report(report) => respond_with_report(connection, report, diagnose)?,
            Job::Publish((uri, Publication::Findings { version, text, pin })) => {
                let diagnostics = diagnose(&uri, &text, &pin);
                publish(connection, uri, version, diagnostics)?;
            }
            // An empty set clears the closed document's squiggles.
            Job::Publish((uri, Publication::Cleared)) => {
                publish(connection, uri, None, Vec::new())?;
            }
            // Received while nothing was queued, so no report is left to cancel.
            Job::Cancel(_) => {}
        }
    }
}

/// Does what `pointed` holds, in the order it came, until the queue closes or `stopped` is set,
/// answering each hover from the document kept while its text is the same. A hover cancelled while
/// still queued is answered as cancelled.
#[expect(
    clippy::mutable_key_type,
    reason = "documents are kept by `Uri`, which caches its authority in a `Cell`"
)]
fn serve_hovers(
    connection: &Connection,
    pointed: &mpsc::Receiver<HoverJob>,
    describe: Describe,
    stopped: &AtomicBool,
) -> Result<(), DynError> {
    let mut kept: HashMap<lsp_types::Uri, HoverDocument> = HashMap::new();
    let mut jobs: VecDeque<HoverJob> = VecDeque::new();
    loop {
        for job in pointed.try_iter() {
            let HoverJob::Cancel(id) = job else {
                jobs.push_back(job);
                continue;
            };
            let queued = jobs
                .iter()
                .position(|job| matches!(job, HoverJob::Hover(hover) if hover.id == id));
            if let Some(at) = queued {
                jobs.remove(at);
                let method = HoverRequest::METHOD;
                let message = format!("`{method}` cancelled by the client before it was answered");
                respond_cancelled(connection, id, message)?;
            }
        }
        let Some(job) = jobs.pop_front().or_else(|| pointed.recv().ok()) else {
            return Ok(());
        };
        if stopped.load(Ordering::Relaxed) {
            return Ok(());
        }
        match job {
            HoverJob::Hover(Pointed {
                id,
                uri,
                text,
                position,
            }) => {
                if kept
                    .get(&uri)
                    .is_none_or(|document| document.source() != text)
                {
                    kept.insert(uri.clone(), HoverDocument::new(text));
                }
                let document = &kept[&uri];
                let response = Response::new_ok(id, describe(document, position));
                connection.sender.send(Message::Response(response))?;
            }
            HoverJob::Forget(uri) => {
                kept.remove(&uri);
            }
            // Received while nothing was queued, so no hover is left to cancel.
            HoverJob::Cancel(_) => {}
        }
    }
}

/// Does what `asked` holds, in the order it came, until the queue closes or `stopped` is set. A
/// command cancelled while still queued is answered as cancelled.
fn serve_commands(
    connection: &Connection,
    asked: &mpsc::Receiver<CommandJob>,
    execute: Execute,
    stopped: &AtomicBool,
) -> Result<(), DynError> {
    let mut jobs: VecDeque<CommandJob> = VecDeque::new();
    loop {
        for job in asked.try_iter() {
            let CommandJob::Cancel(id) = job else {
                jobs.push_back(job);
                continue;
            };
            let queued = jobs
                .iter()
                .position(|job| matches!(job, CommandJob::Run(run, _) if *run == id));
            if let Some(at) = queued {
                jobs.remove(at);
                let method = ExecuteCommand::METHOD;
                let message = format!("`{method}` cancelled by the client before it ran");
                respond_cancelled(connection, id, message)?;
            }
        }
        let Some(job) = jobs.pop_front().or_else(|| asked.recv().ok()) else {
            return Ok(());
        };
        if stopped.load(Ordering::Relaxed) {
            return Ok(());
        }
        match job {
            CommandJob::Run(id, command) => {
                let response = match execute(&command) {
                    Ok(result) => Response::new_ok(id, result),
                    Err(refused) => Response::new_err(id, refused.code, refused.message),
                };
                connection.sender.send(Message::Response(response))?;
            }
            // Received while nothing was queued, so no command is left to cancel.
            CommandJob::Cancel(_) => {}
        }
    }
}

/// Dispatches messages until `exit`, closed input, or the end of one of the `workers`' threads.
/// Not `Connection::handle_shutdown`: it fails on any message between `shutdown` and `exit`, and
/// editors send `didClose` there.
fn dispatch(
    connection: &Connection,
    workers: &Workers,
    client: Client,
) -> Result<Teardown, DynError> {
    let queue = &workers.diagnostics;
    let mut store = DocumentStore::new();
    let mut pin = Pin::default();
    let mut refreshes_sent: u64 = 0;
    let mut shutdown_requested = false;
    loop {
        let message = crossbeam_channel::select! {
            recv(connection.receiver) -> message => message,
            recv(workers.diagnostics_ended) -> _ => return Err(Stopped(Worker::Diagnostics).into()),
            recv(workers.hovers_ended) -> _ => return Err(Stopped(Worker::Hover).into()),
            recv(workers.commands_ended) -> _ => return Err(Stopped(Worker::Command).into()),
        };
        let Ok(message) = message else {
            break;
        };
        match message {
            // Ahead of the `shutdown` arm, so a second `shutdown` is refused.
            Message::Request(request) if shutdown_requested => {
                let response = Response::new_err(
                    request.id,
                    ErrorCode::InvalidRequest as i32,
                    format!(
                        "`{}` received after `{}`; the server is shutting down",
                        request.method,
                        Shutdown::METHOD,
                    ),
                );
                connection.sender.send(Message::Response(response))?;
            }
            Message::Request(request) if request.method == Shutdown::METHOD => {
                shutdown_requested = true;
                let response = Response::new_ok(request.id, serde_json::Value::Null);
                connection.sender.send(Message::Response(response))?;
            }
            Message::Request(request) if request.method == DocumentDiagnosticRequest::METHOD => {
                handle_pull(connection, queue, &store, &pin, request)?;
            }
            Message::Request(request) if request.method == HoverRequest::METHOD => {
                handle_hover(connection, &workers.hovers, &store, request)?;
            }
            Message::Request(request) if request.method == ExecuteCommand::METHOD => {
                handle_command(connection, &workers.commands, &store, request)?;
            }
            Message::Request(request) => {
                handle_request(connection, &store, request, client.runs_set_target)?;
            }
            Message::Notification(notification) if notification.method == Exit::METHOD => {
                return if shutdown_requested {
                    Ok(Teardown::AfterShutdown)
                } else {
                    Err("exit notification received before shutdown request".into())
                };
            }
            // A cancel still reaches what was queued before `shutdown`.
            Message::Notification(notification)
                if shutdown_requested && notification.method != Cancel::METHOD => {}
            Message::Notification(notification)
                if notification.method == DidChangeConfiguration::METHOD =>
            {
                let Some(params) = parse_params::<lsp_types::DidChangeConfigurationParams>(
                    DidChangeConfiguration::METHOD,
                    notification.params,
                ) else {
                    continue;
                };
                if repin(connection, &mut pin, &params.settings)? {
                    store.renumber();
                    refresh(connection, queue, &store, &pin, client, &mut refreshes_sent)?;
                }
            }
            Message::Notification(notification) => {
                handle_notification(workers, &mut store, notification, client.mode, &pin)?;
            }
            // Only `workspace/diagnostic/refresh` is asked, and its answer carries nothing.
            Message::Response(Response {
                id,
                response_result: Err(error),
            }) => {
                eprintln!(
                    "cairn-lsp: the client refused `{}` {id}: {} (code {})",
                    WorkspaceDiagnosticRefresh::METHOD,
                    error.message,
                    error.code,
                );
            }
            Message::Response(_) => {}
        }
    }
    Ok(if shutdown_requested {
        Teardown::AfterShutdown
    } else {
        Teardown::WithoutShutdown
    })
}

/// Answers one request; a request left unanswered blocks the client on its id forever.
fn handle_request(
    connection: &Connection,
    store: &DocumentStore,
    request: Request,
    runs_set_target: bool,
) -> Result<(), DynError> {
    let response = if request.method == Completion::METHOD {
        match serde_json::from_value::<lsp_types::CompletionParams>(request.params) {
            Err(err) => Response::new_err(
                request.id,
                ErrorCode::InvalidParams as i32,
                format!("malformed `{}` params: {err}", Completion::METHOD),
            ),
            Ok(params) => {
                let position = params.text_document_position.position;
                let uri = params.text_document_position.text_document.uri;
                match store.get(&uri) {
                    None => Response::new_err(
                        request.id,
                        ErrorCode::InvalidParams as i32,
                        format!("document not open: {}", uri.as_str()),
                    ),
                    Some(source) => match completions(source, position) {
                        Some(list) => Response::new_ok(request.id, list),
                        None => Response::new_err(
                            request.id,
                            ErrorCode::InvalidParams as i32,
                            format!(
                                "position {}:{} is past the end of {}",
                                position.line,
                                position.character,
                                uri.as_str(),
                            ),
                        ),
                    },
                }
            }
        }
    } else if request.method == CodeActionRequest::METHOD {
        answer_code_action(store, request, runs_set_target)
    } else {
        Response::new_err(
            request.id,
            ErrorCode::MethodNotFound as i32,
            format!("method not supported: {}", request.method),
        )
    };
    connection.sender.send(Message::Response(response))?;
    Ok(())
}

/// Answers a `textDocument/hover` request at once when it is refused, and otherwise from the hover
/// thread, with `null` where nothing has a description.
fn handle_hover(
    connection: &Connection,
    hovers: &mpsc::Sender<HoverJob>,
    store: &DocumentStore,
    request: Request,
) -> Result<(), DynError> {
    let refused = match serde_json::from_value::<lsp_types::HoverParams>(request.params) {
        Err(err) => format!("malformed `{}` params: {err}", HoverRequest::METHOD),
        Ok(params) => {
            let lsp_types::TextDocumentPositionParams {
                text_document,
                position,
            } = params.text_document_position_params;
            let uri = text_document.uri;
            if let Some(text) = store.get(&uri) {
                let pointed = Pointed {
                    id: request.id,
                    text: text.to_owned(),
                    uri,
                    position,
                };
                hovers
                    .send(HoverJob::Hover(pointed))
                    .map_err(|_| Stopped(Worker::Hover))?;
                return Ok(());
            }
            format!("document not open: {}", uri.as_str())
        }
    };
    let response = Response::new_err(request.id, ErrorCode::InvalidParams as i32, refused);
    connection.sender.send(Message::Response(response))?;
    Ok(())
}

/// Answers a `workspace/executeCommand` request at once when its params are refused, and otherwise
/// from the command thread.
fn handle_command(
    connection: &Connection,
    commands: &mpsc::Sender<CommandJob>,
    store: &DocumentStore,
    request: Request,
) -> Result<(), DynError> {
    match Command::from_params(store, request.params) {
        Ok(command) => commands
            .send(CommandJob::Run(request.id, command))
            .map_err(|_| Stopped(Worker::Command))?,
        Err(refused) => {
            let response = Response::new_err(request.id, refused.code, refused.message);
            connection.sender.send(Message::Response(response))?;
        }
    }
    Ok(())
}

/// The answer to a `textDocument/codeAction` request: the quick-fixes for the diagnostics it
/// carries back, for a client that asks for quick-fixes.
fn answer_code_action(store: &DocumentStore, request: Request, runs_set_target: bool) -> Response {
    let params = match serde_json::from_value::<lsp_types::CodeActionParams>(request.params) {
        Ok(params) => params,
        Err(err) => {
            return Response::new_err(
                request.id,
                ErrorCode::InvalidParams as i32,
                format!("malformed `{}` params: {err}", CodeActionRequest::METHOD),
            );
        }
    };
    let uri = params.text_document.uri;
    let Some(source) = store.get(&uri) else {
        return Response::new_err(
            request.id,
            ErrorCode::InvalidParams as i32,
            format!("document not open: {}", uri.as_str()),
        );
    };
    let asks_for_quick_fixes = params.context.only.as_ref().is_none_or(|kinds| {
        kinds
            .iter()
            .any(|kind| kind.as_str().is_empty() || *kind == lsp_types::CodeActionKind::QUICKFIX)
    });
    let actions = if asks_for_quick_fixes {
        code_actions(&uri, source, &params.context.diagnostics, runs_set_target)
    } else {
        Vec::new()
    };
    Response::new_ok(request.id, actions)
}

/// Takes the pin `settings` ask for, showing the client a setting it refused; whether the pin
/// changed.
fn repin(
    connection: &Connection,
    pin: &mut Pin,
    settings: &serde_json::Value,
) -> Result<bool, DynError> {
    let asked = match Pin::from_settings(settings) {
        Ok(asked) => asked,
        Err(PinRefused { reason, pinned }) => {
            let params = lsp_types::ShowMessageParams {
                typ: lsp_types::MessageType::ERROR,
                message: format!("cairn-lsp: {reason}"),
            };
            let notification = Notification::new(
                ShowMessage::METHOD.to_owned(),
                serde_json::to_value(params)?,
            );
            connection
                .sender
                .send(Message::Notification(notification))?;
            pinned
        }
    };
    if asked == *pin {
        return Ok(false);
    }
    *pin = asked;
    Ok(true)
}

/// Has the client shown every open document's findings against a new pin: published again, or,
/// for a client that pulls, re-pulled once it is told to.
fn refresh(
    connection: &Connection,
    queue: &mpsc::Sender<Job>,
    store: &DocumentStore,
    pin: &Pin,
    client: Client,
    refreshes_sent: &mut u64,
) -> Result<(), DynError> {
    match client.mode {
        DiagnosticsMode::Push => {
            for (uri, text) in store.documents() {
                let findings = Publication::Findings {
                    version: None,
                    text: text.to_owned(),
                    pin: pin.clone(),
                };
                queue
                    .send(Job::Publish((uri.clone(), findings)))
                    .map_err(|_| Stopped(Worker::Diagnostics))?;
            }
        }
        DiagnosticsMode::Pull if client.refreshes => {
            *refreshes_sent += 1;
            let request = Request::new(
                RequestId::from(format!("cairn-refresh-{refreshes_sent}")),
                WorkspaceDiagnosticRefresh::METHOD.to_owned(),
                serde_json::Value::Null,
            );
            connection.sender.send(Message::Request(request))?;
        }
        // Such a client pulls when it next would, and the new revisions make it a full report.
        DiagnosticsMode::Pull => {}
    }
    Ok(())
}

/// Answers a `textDocument/diagnostic` request: at once when it is refused or the client holds
/// the stored revision's report already, and otherwise from the diagnostics thread.
fn handle_pull(
    connection: &Connection,
    queue: &mpsc::Sender<Job>,
    store: &DocumentStore,
    pin: &Pin,
    request: Request,
) -> Result<(), DynError> {
    let params = match serde_json::from_value::<lsp_types::DocumentDiagnosticParams>(request.params)
    {
        Ok(params) => params,
        Err(err) => {
            let method = DocumentDiagnosticRequest::METHOD;
            let message = format!("malformed `{method}` params: {err}");
            let response = Response::new_err(request.id, ErrorCode::InvalidParams as i32, message);
            connection.sender.send(Message::Response(response))?;
            return Ok(());
        }
    };
    let uri = params.text_document.uri;
    let Some((text, revision)) = store.get_with_revision(&uri) else {
        // A retry before the `didOpen` that brings the text is refused too, and the client pulls
        // after that `didOpen` anyway.
        let data = lsp_types::DiagnosticServerCancellationData {
            retrigger_request: false,
        };
        let error = ResponseError {
            code: ErrorCode::ServerCancelled as i32,
            message: format!("document not open: {}", uri.as_str()),
            data: Some(serde_json::to_value(data)?),
        };
        let response = Response {
            id: request.id,
            response_result: Err(error),
        };
        connection.sender.send(Message::Response(response))?;
        return Ok(());
    };
    // A new pin renumbers every document, so a revision names its report.
    let result_id = revision.to_string();
    if params.previous_result_id.as_deref() == Some(result_id.as_str()) {
        let unchanged = lsp_types::DocumentDiagnosticReport::Unchanged(
            lsp_types::RelatedUnchangedDocumentDiagnosticReport {
                related_documents: None,
                unchanged_document_diagnostic_report:
                    lsp_types::UnchangedDocumentDiagnosticReport { result_id },
            },
        );
        let result = lsp_types::DocumentDiagnosticReportResult::Report(unchanged);
        let response = Response::new_ok(request.id, result);
        connection.sender.send(Message::Response(response))?;
        return Ok(());
    }
    let report = Report {
        id: request.id,
        uri,
        text: text.to_owned(),
        pin: pin.clone(),
        revision,
    };
    queue
        .send(Job::Report(report))
        .map_err(|_| Stopped(Worker::Diagnostics))?;
    Ok(())
}

/// Sends `report`'s findings as the full report answering its request.
fn respond_with_report(
    connection: &Connection,
    report: Report,
    diagnose: Diagnose,
) -> Result<(), DynError> {
    let Report {
        id,
        uri,
        text,
        pin,
        revision,
    } = report;
    let full =
        lsp_types::DocumentDiagnosticReport::Full(lsp_types::RelatedFullDocumentDiagnosticReport {
            related_documents: None,
            full_document_diagnostic_report: lsp_types::FullDocumentDiagnosticReport {
                result_id: Some(revision.to_string()),
                items: diagnose(&uri, &text, &pin),
            },
        });
    let result = lsp_types::DocumentDiagnosticReportResult::Report(full);
    connection
        .sender
        .send(Message::Response(Response::new_ok(id, result)))?;
    Ok(())
}

/// Answers the request `id` names as cancelled, with `message` saying what was left undone.
fn respond_cancelled(
    connection: &Connection,
    id: RequestId,
    message: String,
) -> Result<(), DynError> {
    let response = Response::new_err(id, ErrorCode::RequestCanceled as i32, message);
    connection.sender.send(Message::Response(response))?;
    Ok(())
}

/// A notification's params, or `None`, logged, when they do not match the method's schema.
fn parse_params<T: serde::de::DeserializeOwned>(
    method: &str,
    params: serde_json::Value,
) -> Option<T> {
    match serde_json::from_value(params) {
        Ok(parsed) => Some(parsed),
        Err(err) => {
            eprintln!("cairn-lsp: ignoring malformed `{method}` notification: {err}");
            None
        }
    }
}

/// Mirrors one notification's text into the store and, for a client diagnostics are pushed to,
/// queues that document's publication against `pin`; hands a `$/cancelRequest` to each of the
/// `workers`' threads, and a `didClose` to the hover thread.
fn handle_notification(
    workers: &Workers,
    store: &mut DocumentStore,
    notification: Notification,
    mode: DiagnosticsMode,
    pin: &Pin,
) -> Result<(), DynError> {
    let pushed = mode == DiagnosticsMode::Push;
    let job = match notification.method.as_str() {
        DidOpenTextDocument::METHOD => {
            let Some(params) = parse_params::<lsp_types::DidOpenTextDocumentParams>(
                DidOpenTextDocument::METHOD,
                notification.params,
            ) else {
                return Ok(());
            };
            let lsp_types::TextDocumentItem {
                uri, version, text, ..
            } = params.text_document;
            let job = pushed.then(|| {
                let findings = Publication::Findings {
                    version: Some(version),
                    text: text.clone(),
                    pin: pin.clone(),
                };
                Job::Publish((uri.clone(), findings))
            });
            store.open(uri, text);
            job
        }
        DidChangeTextDocument::METHOD => {
            let Some(params) = parse_params::<lsp_types::DidChangeTextDocumentParams>(
                DidChangeTextDocument::METHOD,
                notification.params,
            ) else {
                return Ok(());
            };
            if params.content_changes.is_empty() {
                eprintln!(
                    "cairn-lsp: ignoring `{}` notification with empty contentChanges",
                    DidChangeTextDocument::METHOD,
                );
                return Ok(());
            }
            let uri = params.text_document.uri;
            // A refused revision publishes nothing: the editor may have no buffer to clear it from.
            let source = match store.apply(&uri, params.content_changes) {
                Ok(source) => source,
                Err(refused) => {
                    eprintln!(
                        "cairn-lsp: ignoring `{}` for {}: {refused}",
                        DidChangeTextDocument::METHOD,
                        uri.as_str(),
                    );
                    return Ok(());
                }
            };
            pushed.then(|| {
                let findings = Publication::Findings {
                    version: Some(params.text_document.version),
                    text: source.to_owned(),
                    pin: pin.clone(),
                };
                Job::Publish((uri, findings))
            })
        }
        DidCloseTextDocument::METHOD => {
            let Some(params) = parse_params::<lsp_types::DidCloseTextDocumentParams>(
                DidCloseTextDocument::METHOD,
                notification.params,
            ) else {
                return Ok(());
            };
            let uri = params.text_document.uri;
            store.close(&uri);
            workers
                .hovers
                .send(HoverJob::Forget(uri.clone()))
                .map_err(|_| Stopped(Worker::Hover))?;
            pushed.then(|| Job::Publish((uri, Publication::Cleared)))
        }
        Cancel::METHOD => {
            let Some(params) =
                parse_params::<lsp_types::CancelParams>(Cancel::METHOD, notification.params)
            else {
                return Ok(());
            };
            let id = match params.id {
                lsp_types::NumberOrString::Number(id) => RequestId::from(id),
                lsp_types::NumberOrString::String(id) => RequestId::from(id),
            };
            workers.cancel(&id)?;
            None
        }
        _ => return Ok(()),
    };
    if let Some(job) = job {
        workers
            .diagnostics
            .send(job)
            .map_err(|_| Stopped(Worker::Diagnostics))?;
    }
    Ok(())
}

/// Send a `textDocument/publishDiagnostics` notification for `uri`.
fn publish(
    connection: &Connection,
    uri: lsp_types::Uri,
    version: Option<i32>,
    diagnostics: Vec<lsp_types::Diagnostic>,
) -> Result<(), DynError> {
    let params = lsp_types::PublishDiagnosticsParams {
        uri,
        diagnostics,
        version,
    };
    let notification = Notification::new(
        PublishDiagnostics::METHOD.to_owned(),
        serde_json::to_value(params)?,
    );
    connection
        .sender
        .send(Message::Notification(notification))?;
    Ok(())
}

#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex};

use serde::Deserialize;
use serde_json::Value;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command};
use tokio::sync::{Notify, mpsc, oneshot, watch};

use crate::binary::Backend;
use crate::error::{Code, Error, ErrorDetail, Result};
use crate::kinds::LogRecord;
use crate::outputs::SessionOutput;
use crate::runpod::{OnProvision, Provision};
use crate::{Health, new_id};

const STDERR_TAIL: usize = 16 * 1024;
/// The default `--max-job-bytes` of `ggen session`.
const MAX_LINE_BYTES: usize = 16 << 20;

const KINDS: [&str; 9] = [
    "provision",
    "ready",
    "health",
    "status",
    "log",
    "succeeded",
    "failed",
    "cancelled",
    "error",
];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Event {
    #[serde(rename = "type")]
    kind: String,
    id: Option<String>,
    name: Option<String>,
    elapsed_ms: Option<u64>,
    health: Option<Health>,
    error: Option<ErrorDetail>,
    pub(crate) status: Option<String>,
    pub(crate) queue_position: Option<u32>,
    pub(crate) fraction: Option<f64>,
    pub(crate) record: Option<LogRecord>,
    log: Option<Vec<LogRecord>>,
    #[serde(default)]
    pub(crate) outputs: Vec<SessionOutput>,
    #[serde(default)]
    pub(crate) request: Value,
}

/// What a job hears from the session: updates, then one end.
pub(crate) enum JobEvent {
    Update(Event),
    Succeeded(Event),
    Failed(Error),
    Cancelled,
}

enum Out {
    Line(Vec<u8>),
    End,
}

struct Pending {
    serial: u64,
    events: mpsc::UnboundedSender<JobEvent>,
    refused: bool,
}

#[derive(Default)]
struct State {
    pending: HashMap<String, Pending>,
    queries: HashMap<String, oneshot::Sender<Result<Health>>>,
    closing: bool,
    exit: Option<Error>,
    serial: u64,
}

struct Inner {
    out: mpsc::UnboundedSender<Out>,
    state: Mutex<State>,
}

/// One `ggen session` process and the JSON lines exchanged with it.
pub(crate) struct Session {
    inner: Arc<Inner>,
    done: watch::Receiver<bool>,
    pub(crate) backend: Backend,
    pub(crate) pid: Option<u32>,
}

pub(crate) type Tail = Arc<Mutex<Vec<u8>>>;

pub(crate) fn tail_text(tail: &Tail) -> String {
    String::from_utf8_lossy(&tail.lock().unwrap()).into_owned()
}

/// Kills the process when the start is abandoned.
pub(crate) struct KillOnDrop(pub(crate) Option<Arc<Notify>>);

impl Drop for KillOnDrop {
    fn drop(&mut self) {
        if let Some(kill) = &self.0 {
            kill.notify_one();
        }
    }
}

/// How [`Session::start`] treats a session before it is ready.
#[derive(Default)]
pub(crate) struct Start {
    /// Called with each provision on the task that awaits the start.
    pub(crate) on_provision: Option<OnProvision>,
    /// An abandoned start ends the input, so the process stops what it provisioned, instead of
    /// killing the process.
    pub(crate) end_input: bool,
}

impl Session {
    pub(crate) async fn start(
        binary: &Path,
        args: Vec<OsString>,
        env: Vec<(&'static str, String)>,
        start: Start,
    ) -> Result<Self> {
        let mut command = Command::new(binary);
        command
            .arg("session")
            .args(args)
            .env_remove("GGEN_API_KEY")
            .envs(env)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        let mut child = command
            .spawn()
            .map_err(|e| Error::new(Code::ProcessExited, format!("{}: {e}", binary.display())))?;
        let pid = child.id();
        let stdin = child.stdin.take().expect("piped stdin");
        let stdout = child.stdout.take().expect("piped stdout");
        let stderr = child.stderr.take().expect("piped stderr");

        let (out, outbox) = mpsc::unbounded_channel();
        let inner = Arc::new(Inner {
            out,
            state: Mutex::new(State::default()),
        });
        let tail = Tail::default();
        let kill = Arc::new(Notify::new());
        let (ready_tx, mut ready) = oneshot::channel();
        let (provision_tx, mut provisions) = mpsc::unbounded_channel();
        let (done_tx, done) = watch::channel(false);
        tokio::spawn(write(stdin, outbox));
        let stderr = tokio::spawn(read_stderr(stderr, tail.clone()));
        let waiter = tokio::spawn(wait(child, kill.clone()));
        tokio::spawn(read(
            Reader {
                inner: inner.clone(),
                binary: binary.to_path_buf(),
                ready: Some(ready_tx),
                provisions: start.on_provision.is_some().then_some(provision_tx),
                stderr,
                waiter,
                tail,
                done: done_tx,
            },
            stdout,
        ));

        let mut abandon = KillOnDrop((!start.end_input).then_some(kill));
        let mut session = Self {
            inner,
            done,
            backend: Backend::Cpu,
            pid,
        };
        let started = loop {
            tokio::select! {
                biased;
                Some(provision) = provisions.recv() => {
                    if let Some(f) = &start.on_provision {
                        f(&provision);
                    }
                }
                started = &mut ready => break started,
            }
        };
        match started {
            Ok(Ok(backend)) => {
                abandon.0 = None;
                session.backend = backend;
                Ok(session)
            }
            Ok(Err(e)) => {
                abandon.0 = None;
                session.close().await;
                Err(e)
            }
            Err(_) => Err(Error::new(Code::ProcessExited, "the session ended")),
        }
    }

    fn check_open(state: &State) -> Result<()> {
        if let Some(exit) = &state.exit {
            return Err(exit.clone());
        }
        if state.closing {
            return Err(Error::new(Code::ProcessExited, "the session is closed"));
        }
        Ok(())
    }

    pub(crate) fn submit(
        &self,
        id: &str,
        request: &Value,
    ) -> Result<(u64, mpsc::UnboundedReceiver<JobEvent>)> {
        let mut line = serde_json::to_vec(
            &serde_json::json!({ "type": "submit", "id": id, "request": request }),
        )
        .map_err(|e| Error::new(Code::InputInvalid, e.to_string()))?;
        if line.len() + 1 > MAX_LINE_BYTES {
            return Err(Error::new(
                Code::PayloadTooLarge,
                format!("the request exceeds {MAX_LINE_BYTES} bytes"),
            ));
        }
        line.push(b'\n');
        let (events, receiver) = mpsc::unbounded_channel();
        let mut state = self.inner.state.lock().unwrap();
        Self::check_open(&state)?;
        if state.pending.contains_key(id) {
            return Err(Error::new(
                Code::JobConflict,
                format!("job {id} is already running"),
            ));
        }
        state.serial += 1;
        let serial = state.serial;
        state.pending.insert(
            id.to_owned(),
            Pending {
                serial,
                events,
                refused: false,
            },
        );
        let _ = self.inner.out.send(Out::Line(line));
        Ok((serial, receiver))
    }

    /// Asks the process to cancel the job of `serial`, unless it ended; a later job of the same
    /// ID is left alone.
    pub(crate) fn cancel(&self, id: &str, serial: u64) {
        let state = self.inner.state.lock().unwrap();
        if state.pending.get(id).is_some_and(|p| p.serial == serial) {
            let line = serde_json::json!({ "type": "cancel", "id": id }).to_string() + "\n";
            let _ = self.inner.out.send(Out::Line(line.into_bytes()));
        }
    }

    pub(crate) async fn health(&self) -> Result<Health> {
        let id = new_id();
        let (answer, receiver) = oneshot::channel();
        {
            let mut state = self.inner.state.lock().unwrap();
            Self::check_open(&state)?;
            state.queries.insert(id.clone(), answer);
            let line = serde_json::json!({ "type": "health", "id": id }).to_string() + "\n";
            let _ = self.inner.out.send(Out::Line(line.into_bytes()));
        }
        let forget = ForgetQuery {
            inner: &self.inner,
            id: &id,
        };
        let answer = receiver.await;
        drop(forget);
        answer.unwrap_or_else(|_| Err(Error::new(Code::ProcessExited, "the session ended")))
    }

    /// Ends the input, so the process cancels its jobs and exits, and waits for it.
    pub(crate) async fn close(&self) {
        self.inner.state.lock().unwrap().closing = true;
        let _ = self.inner.out.send(Out::End);
        let mut done = self.done.clone();
        let _ = done.wait_for(|done| *done).await;
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.inner.state.lock().unwrap().closing = true;
        let _ = self.inner.out.send(Out::End);
    }
}

struct ForgetQuery<'a> {
    inner: &'a Inner,
    id: &'a str,
}

impl Drop for ForgetQuery<'_> {
    fn drop(&mut self) {
        self.inner.state.lock().unwrap().queries.remove(self.id);
    }
}

impl Inner {
    fn receive(&self, event: Event) {
        let Some(id) = event.id.clone() else {
            return;
        };
        let mut state = self.state.lock().unwrap();
        if matches!(event.kind.as_str(), "health" | "error")
            && let Some(query) = state.queries.remove(&id)
        {
            let answer = match event.health {
                Some(health) if event.kind == "health" => Ok(health),
                _ => Err(ErrorDetail::into_error(event.error)),
            };
            let _ = query.send(answer);
            return;
        }
        let Some(pending) = state.pending.get(&id) else {
            return;
        };
        let message = match event.kind.as_str() {
            "status" | "log" => JobEvent::Update(event),
            "succeeded" => JobEvent::Succeeded(event),
            "failed" => {
                let mut failure = ErrorDetail::into_error(event.error);
                failure.log = event.log.unwrap_or_default();
                JobEvent::Failed(failure)
            }
            "cancelled" => JobEvent::Cancelled,
            "error" => JobEvent::Failed(ErrorDetail::into_error(event.error)),
            _ => return,
        };
        let end = !matches!(message, JobEvent::Update(_));
        let _ = pending.events.send(message);
        if end {
            state.pending.remove(&id);
        }
    }

    fn refuse(&self, event: &Value, failure: Error) {
        let Some(id) = event.get("id").and_then(Value::as_str) else {
            return;
        };
        let terminal = matches!(
            event.get("type").and_then(Value::as_str),
            Some("succeeded" | "failed" | "cancelled" | "error")
        );
        let mut state = self.state.lock().unwrap();
        if let Some(query) = state.queries.remove(id) {
            let _ = query.send(Err(failure));
            return;
        }
        if terminal {
            if let Some(pending) = state.pending.remove(id) {
                let _ = pending.events.send(JobEvent::Failed(failure));
            }
            return;
        }
        let Some(pending) = state.pending.get_mut(id) else {
            return;
        };
        if !pending.refused {
            pending.refused = true;
            let _ = pending.events.send(JobEvent::Failed(failure));
            let line = serde_json::json!({ "type": "cancel", "id": id }).to_string() + "\n";
            let _ = self.out.send(Out::Line(line.into_bytes()));
        }
    }
}

async fn write(mut stdin: ChildStdin, mut outbox: mpsc::UnboundedReceiver<Out>) {
    while let Some(Out::Line(line)) = outbox.recv().await {
        if stdin.write_all(&line).await.is_err() {
            return;
        }
    }
}

pub(crate) async fn read_stderr(mut stderr: ChildStderr, tail: Tail) {
    let mut buf = vec![0; 8192];
    while let Ok(n) = stderr.read(&mut buf).await {
        if n == 0 {
            return;
        }
        let mut tail = tail.lock().unwrap();
        tail.extend_from_slice(&buf[..n]);
        if tail.len() > STDERR_TAIL {
            let excess = tail.len() - STDERR_TAIL;
            tail.drain(..excess);
        }
    }
}

async fn wait(mut child: Child, kill: Arc<Notify>) -> String {
    let status = tokio::select! {
        status = child.wait() => status,
        () = kill.notified() => {
            let _ = child.start_kill();
            child.wait().await
        }
    };
    match status {
        Ok(status) => format!(" ({status})"),
        Err(e) => format!(" ({e})"),
    }
}

struct Reader {
    inner: Arc<Inner>,
    binary: PathBuf,
    ready: Option<oneshot::Sender<Result<Backend>>>,
    provisions: Option<mpsc::UnboundedSender<Provision>>,
    stderr: tokio::task::JoinHandle<()>,
    waiter: tokio::task::JoinHandle<String>,
    tail: Tail,
    done: watch::Sender<bool>,
}

async fn read(mut r: Reader, stdout: ChildStdout) {
    let mut stdout = BufReader::with_capacity(64 << 10, stdout);
    let mut line = Vec::new();
    let mut ready = false;
    loop {
        line.clear();
        match stdout.read_until(b'\n', &mut line).await {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        let event = match serde_json::from_slice::<Event>(&line) {
            Ok(event) => event,
            Err(e) => {
                let Ok(value) = serde_json::from_slice::<Value>(&line) else {
                    continue;
                };
                let kind = value.get("type").and_then(Value::as_str);
                if !value.is_object() || kind.is_some_and(|kind| !KINDS.contains(&kind)) {
                    continue;
                }
                let failure = Error::new(Code::Internal, format!("an unreadable event: {e}"));
                if ready {
                    r.inner.refuse(&value, failure);
                } else if let Some(started) = r.ready.take() {
                    let _ = started.send(Err(failure));
                }
                continue;
            }
        };
        if ready {
            r.inner.receive(event);
        } else if event.kind == "provision" {
            if let (Some(provisions), Some(name), Some(status), Some(elapsed_ms)) =
                (&r.provisions, event.name, event.status, event.elapsed_ms)
            {
                let _ = provisions.send(Provision {
                    name,
                    status,
                    elapsed_ms,
                });
            }
        } else if event.kind == "ready" {
            r.provisions = None;
            ready = true;
            let backend = event.health.map_or(Backend::Cpu, |h| h.backend);
            if let Some(started) = r.ready.take() {
                let _ = started.send(Ok(backend));
            }
        } else if event.kind == "error"
            && let Some(started) = r.ready.take()
        {
            let failure = ErrorDetail::into_error(event.error).with_stderr(tail_text(&r.tail));
            let _ = started.send(Err(failure));
        }
    }
    let _ = r.stderr.await;
    let how = r.waiter.await.unwrap_or_default();
    let failure = Error::new(
        Code::ProcessExited,
        format!("{} exited{how}", r.binary.display()),
    )
    .with_stderr(tail_text(&r.tail));
    let (pending, queries, closing) = {
        let mut state = r.inner.state.lock().unwrap();
        state.exit = Some(failure.clone());
        (
            std::mem::take(&mut state.pending),
            std::mem::take(&mut state.queries),
            state.closing,
        )
    };
    if let Some(started) = r.ready.take() {
        let _ = started.send(Err(failure.clone()));
    }
    let _ = r.inner.out.send(Out::End);
    for job in pending.into_values() {
        let end = if closing {
            Error::new(Code::Cancelled, "the session was closed")
        } else {
            failure.clone()
        };
        let _ = job.events.send(JobEvent::Failed(end));
    }
    for query in queries.into_values() {
        let _ = query.send(Err(failure.clone()));
    }
    let _ = r.done.send(true);
}

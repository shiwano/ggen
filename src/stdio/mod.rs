mod local;
mod relay;
#[cfg(test)]
mod tests;

pub use local::Local;
pub use relay::{Failure, Relay};

use crate::error::{Code, Error};
use crate::server::jobs::is_terminal;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, VecDeque},
    fs::File,
    io::{self, BufRead, Read, Write},
    path::{Path, PathBuf},
    sync::{
        Arc, Condvar, Mutex, MutexGuard, Once,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc,
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};

const WAIT_MS: u64 = 30000;
const CANCEL_WAIT: Duration = Duration::from_secs(10);
/// How long the waits for a job may go without an answer before it fails.
const NO_ANSWER_LIMIT: Duration = Duration::from_secs(300);

pub enum Wait {
    Job(Value),
    /// The server did not answer, and may answer a later wait.
    NoAnswer(Error),
}

pub trait Backend: Send + Sync + 'static {
    fn health(&self) -> Result<Value, Error>;
    fn upload(&self, id: &str, media_type: &str, file: &Upload) -> Result<(), Error>;
    fn submitted(&self, _uploads: &[String]) {}
    fn submit(&self, id: &str, body: &Value) -> Result<Value, Error>;
    fn cancel(&self, id: &str) -> Result<Value, Error>;
    fn wait(&self, id: &str, since: u64) -> Result<Wait, Error>;
    fn output(&self, id: &str, name: &str, index: Option<usize>) -> Result<Box<dyn Read>, Error>;
    /// The log records from `start`.
    fn log(&self, id: &str, start: usize) -> Result<Vec<Value>, Error>;
    fn delete(&self, _id: &str) {}
}

/// A file to upload, whose reads fail once the session is closing or the job is cancelled.
pub struct Upload<'a> {
    path: &'a Path,
    stopped: Stopped<'a>,
}

#[derive(Clone, Copy)]
struct Stopped<'a> {
    closing: &'a AtomicBool,
    settled: &'a AtomicBool,
}

impl Stopped<'_> {
    fn get(&self) -> bool {
        self.closing.load(Ordering::Relaxed) || self.settled.load(Ordering::Relaxed)
    }
}

impl<'a> Upload<'a> {
    pub fn stopped(&self) -> bool {
        self.stopped.get()
    }

    /// The file and its length.
    pub fn open(&self) -> io::Result<(impl Read + 'a, u64)> {
        let file = File::open(self.path)?;
        let length = file.metadata()?.len();
        Ok((
            UploadReader {
                inner: file,
                stopped: self.stopped,
            },
            length,
        ))
    }
}

struct UploadReader<'a, R> {
    inner: R,
    stopped: Stopped<'a>,
}

impl<R: Read> Read for UploadReader<'_, R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.stopped.get() {
            return Err(io::Error::other("the upload is stopped"));
        }
        self.inner.read(buffer)
    }
}

pub struct Options {
    pub output_dir: Option<PathBuf>,
    /// How long a finished job and its outputs last without `output_dir`.
    pub output_ttl: Duration,
    pub max_line_bytes: u64,
    /// Called once, when the session starts closing.
    pub on_close: fn(),
}

struct Entry {
    request: Value,
    body: Value,
    finished: Option<Value>,
    /// The final info of a job whose outputs failed to save; a resubmit saves them again.
    unsaved: Option<Value>,
    /// The revision of the last `status` event sent.
    revision: u64,
    /// The `backend.submit` calls in flight; the job is deleted only once none is.
    submitting: usize,
    /// Whether the backend has taken the job.
    accepted: bool,
    /// Whether a cancel came before the backend took the job.
    cancel: bool,
    /// Whether the closing session sent its cancel.
    cancelled_by_close: bool,
    /// Names the directory of the outputs with a TTL, so that a job run again after it expired
    /// never writes to a path a client has seen.
    run: u64,
    expires: Option<Instant>,
}

struct Submission {
    id: String,
    request: Value,
    /// Set, with `entries` locked, once the job has an entry or its final message.
    settled: AtomicBool,
}

impl Submission {
    fn new(id: &str, request: &Value) -> Arc<Self> {
        Arc::new(Self {
            id: id.into(),
            request: request.clone(),
            settled: AtomicBool::new(false),
        })
    }
}

/// The submissions not run yet, in order. Locked after `entries`.
#[derive(Default)]
struct Queue {
    waiting: VecDeque<Arc<Submission>>,
    current: Option<Arc<Submission>>,
    closed: bool,
}

#[derive(Default)]
struct Reported {
    status: Value,
    log: usize,
}

struct Shared<B> {
    backend: B,
    output: Box<dyn Fn(&Value) + Send + Sync>,
    dir: PathBuf,
    ttl: Option<Duration>,
    runs: AtomicU64,
    /// The runs whose expired outputs are not removed yet, such as one open on Windows.
    expired: Mutex<Vec<u64>>,
    entries: Mutex<HashMap<String, Entry>>,
    queue: Mutex<Queue>,
    queued: Condvar,
    watchers: Mutex<Vec<JoinHandle<()>>>,
    /// Whether the session is closing: it takes no new job and stops the uploads.
    closing: AtomicBool,
    no_answer_limit: Duration,
}

type Entries<'a> = MutexGuard<'a, HashMap<String, Entry>>;

fn terminal(info: &Value) -> bool {
    is_terminal(&info["status"])
}

fn status_event(id: &str, info: &Value) -> Value {
    json!({"type": "status", "id": id, "status": info["status"],
        "queuePosition": info["queuePosition"], "fraction": info["fraction"]})
}

fn directory_name(id: &str) -> String {
    const RESERVED: [&str; 4] = ["con", "prn", "aux", "nul"];
    let reserved = RESERVED.contains(&id)
        || (id.len() == 4
            && (id.starts_with("com") || id.starts_with("lpt"))
            && id.as_bytes()[3].is_ascii_digit());
    let name: String = id
        .chars()
        .enumerate()
        .map(|(i, c)| {
            if (c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') && !(reserved && i == 0) {
                c.to_string()
            } else {
                format!("_{:02x}", u32::from(c))
            }
        })
        .collect();
    if name.len() <= 128 {
        return name;
    }
    let digest = format!("{:x}", sha2::Sha256::digest(id.as_bytes()));
    format!("{}~{}", &name[..100], &digest[..16])
}

fn extension(media_type: &str) -> &str {
    match media_type {
        "image/png" => "png",
        "audio/wav" => "wav",
        "audio/ogg" => "ogg",
        "video/webm" => "webm",
        "application/json" => "json",
        _ => "bin",
    }
}

pub fn media_type(header: &[u8]) -> Option<&'static str> {
    if header.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if header.len() >= 12 && &header[..4] == b"RIFF" && &header[8..12] == b"WAVE" {
        Some("audio/wav")
    } else if header.starts_with(b"\x1a\x45\xdf\xa3") {
        Some("video/webm")
    } else {
        None
    }
}

/// The `id` of a line, read while the other fields are skipped without the
/// depth limit and number range a full parse enforces.
struct IdOnly(Option<String>);

impl<'de> serde::Deserialize<'de> for IdOnly {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Fields;
        impl<'de> serde::de::Visitor<'de> for Fields {
            type Value = IdOnly;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("an object")
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut map: A,
            ) -> Result<IdOnly, A::Error> {
                let mut id = None;
                while let Some(key) = map.next_key::<String>()? {
                    if key == "id" {
                        id = Some(map.next_value()?);
                    } else {
                        map.next_value::<serde::de::IgnoredAny>()?;
                    }
                }
                Ok(IdOnly(id))
            }
        }
        deserializer.deserialize_map(Fields)
    }
}

fn at(error: Error, field: &str) -> Error {
    error.about(field).at(field)
}

impl<B: Backend> Shared<B> {
    fn new(
        backend: B,
        dir: PathBuf,
        ttl: Option<Duration>,
        output: impl Fn(&Value) + Send + Sync + 'static,
    ) -> Self {
        Self {
            backend,
            output: Box::new(output),
            dir,
            ttl,
            runs: AtomicU64::new(0),
            expired: Mutex::default(),
            entries: Mutex::default(),
            queue: Mutex::default(),
            queued: Condvar::new(),
            watchers: Mutex::default(),
            closing: AtomicBool::new(false),
            no_answer_limit: NO_ANSWER_LIMIT,
        }
    }

    fn add_watcher(&self, watcher: JoinHandle<()>) {
        let mut watchers = self.watchers.lock().unwrap();
        watchers.retain(|watcher| !watcher.is_finished());
        watchers.push(watcher);
    }

    fn emit(&self, message: Value) {
        (self.output)(&message);
    }

    fn reject(&self, id: Option<&str>, error: &Error) {
        let mut message = error.event();
        if let Some(id) = id {
            message["id"] = json!(id);
        }
        self.emit(message);
    }

    /// Returns whether no record up to `info["logCount"]` is left unsent.
    fn report_log(&self, id: &str, info: &Value, reported: &mut Reported) -> bool {
        let count = info["logCount"].as_u64().unwrap_or(0) as usize;
        if count <= reported.log {
            return true;
        }
        let Ok(records) = self.backend.log(id, reported.log) else {
            return false;
        };
        reported.log += records.len();
        for record in records {
            self.emit(json!({"type": "log", "id": id, "record": record}));
        }
        true
    }

    /// Sends the records left before the job's final message, retrying a failed read.
    fn report_final_log(&self, id: &str, info: &Value, reported: &mut Reported) {
        let mut delay = Duration::from_millis(500);
        for _ in 0..5 {
            if self.report_log(id, info, reported) || self.closing.load(Ordering::Relaxed) {
                return;
            }
            std::thread::sleep(delay);
            delay *= 2;
        }
    }

    fn report(&self, id: &str, info: &Value, reported: &mut Reported) {
        self.report_log(id, info, reported);
        if terminal(info) {
            return;
        }
        let status = status_event(id, info);
        if status != reported.status {
            self.emit_status(id, info);
            reported.status = status;
        }
    }

    /// Sends `info` as a `status` event unless one of a later revision was sent.
    fn emit_status(&self, id: &str, info: &Value) {
        let revision = info["revision"].as_u64().unwrap_or(0);
        let mut entries = self.entries.lock().unwrap();
        if let Some(entry) = entries.get_mut(id) {
            if revision < entry.revision {
                return;
            }
            entry.revision = revision;
        }
        self.emit(status_event(id, info));
    }

    fn upload_file(&self, path: &str, field: &str, settled: &AtomicBool) -> Result<String, Error> {
        let unreadable = |e: io::Error| Error::invalid(format!("{field}: {e}")).at(field);
        let upload = Upload {
            path: Path::new(path),
            stopped: Stopped {
                closing: &self.closing,
                settled,
            },
        };
        let (mut file, _) = upload.open().map_err(unreadable)?;
        let mut header = Vec::new();
        (&mut file)
            .take(12)
            .read_to_end(&mut header)
            .map_err(unreadable)?;
        let media_type = media_type(&header).ok_or_else(|| {
            Error::invalid(format!(
                "{field}: unsupported media format; give PNG, WAV or WebM"
            ))
            .at(field)
        })?;
        let mut hash = Sha256::new();
        hash.update(&header);
        io::copy(&mut file, &mut hash).map_err(unreadable)?;
        let id = format!("sha256:{:x}", hash.finalize());
        self.backend
            .upload(&id, media_type, &upload)
            .map_err(|e| at(e, field))?;
        Ok(id)
    }

    fn resolve_media(
        &self,
        value: &mut Value,
        field: &str,
        uploads: &mut Vec<String>,
        settled: &AtomicBool,
    ) -> Result<(), Error> {
        match value {
            Value::Object(fields) => {
                if let Some(path) = fields.remove("path") {
                    let path = path
                        .as_str()
                        .ok_or_else(|| Error::invalid(format!("{field}.path: expected a string")))
                        .map_err(|e| e.at(format!("{field}.path")))?;
                    let id = self.upload_file(path, field, settled)?;
                    fields.insert("upload".into(), json!(id));
                    uploads.push(id);
                }
                for (key, item) in fields.iter_mut() {
                    self.resolve_media(item, &format!("{field}.{key}"), uploads, settled)?;
                }
            }
            Value::Array(items) => {
                for (i, item) in items.iter_mut().enumerate() {
                    self.resolve_media(item, &format!("{field}[{i}]"), uploads, settled)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn save(&self, id: &str, name: &str, index: Option<usize>, path: &Path) -> Result<(), Error> {
        let dir = path.parent().unwrap();
        std::fs::create_dir_all(dir)?;
        let mut source = self.backend.output(id, name, index)?;
        let mut file = crate::temp::shared_file(dir)?;
        io::copy(&mut source, &mut file)?;
        file.persist(path).map_err(io::Error::from)?;
        Ok(())
    }

    fn materialize(&self, id: &str, outputs: &Value) -> Result<Value, Error> {
        let directory = match self.ttl {
            Some(_) => {
                let run = self.entries.lock().unwrap().get(id).map_or(0, |e| e.run);
                self.run_directory(run)
            }
            None => self.dir.clone(),
        }
        .join(directory_name(id));
        let mut saved = Vec::new();
        for output in outputs.as_array().into_iter().flatten() {
            let mut output = output.as_object().cloned().unwrap_or_default();
            output.remove("path");
            let name = output
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            if name.is_empty()
                || !name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
            {
                return Err(Error::internal(format!("invalid output name {name:?}")));
            }
            let field = |key| {
                output
                    .get(key)
                    .and_then(Value::as_str)
                    .ok_or_else(|| Error::internal(format!("output {name:?} has no string {key}")))
            };
            let ext = extension(field("mediaType")?).to_owned();
            if field("type")? == "images" {
                let items = output.get_mut("items").and_then(Value::as_array_mut);
                for (index, item) in items.into_iter().flatten().enumerate() {
                    let item = item.as_object_mut().ok_or_else(|| {
                        Error::internal(format!("invalid item {index} of output {name:?}"))
                    })?;
                    let path = directory.join(&name).join(format!("{index}.{ext}"));
                    self.save(id, &name, Some(index), &path)?;
                    item.insert("file".into(), json!(path));
                }
            } else {
                let path = directory.join(format!("{name}.{ext}"));
                self.save(id, &name, None, &path)?;
                output.insert("file".into(), json!(path));
            }
            saved.push(Value::Object(output));
        }
        Ok(json!(saved))
    }

    fn run_directory(&self, run: u64) -> PathBuf {
        self.dir.join(run.to_string())
    }

    /// Forgets the jobs finished longer than the TTL ago and removes their outputs.
    fn expire(&self) {
        let now = Instant::now();
        let mut entries = self.entries.lock().unwrap();
        let queue = self.queue.lock().unwrap();
        let resubmitted = |id: &str| {
            let mut submissions = queue.current.iter().chain(&queue.waiting);
            submissions.any(|submission| submission.id == id)
        };
        let removed: Vec<_> = entries
            .extract_if(|id, entry| {
                entry.submitting == 0
                    && entry.expires.is_some_and(|at| at <= now)
                    && !resubmitted(id)
            })
            .collect();
        drop(queue);
        drop(entries);
        let mut expired = self.expired.lock().unwrap();
        for (id, entry) in removed {
            if entry.unsaved.is_some() {
                self.backend.delete(&id);
            }
            expired.push(entry.run);
        }
        expired.retain(|&run| {
            std::fs::remove_dir_all(self.run_directory(run))
                .is_err_and(|error| error.kind() != io::ErrorKind::NotFound)
        });
    }

    fn finish(&self, id: &str, info: &Value) {
        let failed = |error: Value| {
            let log = self.backend.log(id, 0).unwrap_or_default();
            json!({"type": "failed", "id": id, "error": error, "log": log})
        };
        let mut unsaved = false;
        let message = match info["status"].as_str() {
            Some("succeeded") => match self.materialize(id, &info["outputs"]) {
                Ok(outputs) => json!({"type": "succeeded", "id": id,
                    "request": info["request"], "outputs": outputs}),
                Err(error) => {
                    unsaved = true;
                    failed(error.detail())
                }
            },
            Some("failed") => failed(info["error"].clone()),
            _ => json!({"type": "cancelled", "id": id}),
        };
        self.settle(id, message, unsaved.then_some(info));
    }

    /// Ends a job with its final `message`, keeping `unsaved` to save its outputs
    /// on a resubmission.
    fn settle(&self, id: &str, message: Value, unsaved: Option<&Value>) {
        let mut entries = self.entries.lock().unwrap();
        let Some(entry) = entries
            .get_mut(id)
            .filter(|entry| entry.finished.is_none() && entry.unsaved.is_none())
        else {
            return;
        };
        entry.expires = self.ttl.and_then(|ttl| Instant::now().checked_add(ttl));
        if let Some(info) = unsaved {
            entry.unsaved = Some(info.clone());
            return self.emit(message);
        }
        entry.finished = Some(message.clone());
        self.emit(message);
        if entry.submitting > 0 {
            return;
        }
        drop(entries);
        self.backend.delete(id);
    }

    /// Ends a `backend.submit` of a job, deleting it if it finished meanwhile and
    /// no other submit is in flight. Returns the entries, still locked, while it runs.
    fn end_submit(&self, id: &str) -> Option<Entries<'_>> {
        let mut entries = self.entries.lock().unwrap();
        let entry = entries.get_mut(id)?;
        entry.submitting -= 1;
        entry.accepted = true;
        if entry.finished.is_some() {
            if entry.submitting == 0 {
                drop(entries);
                self.backend.delete(id);
            }
            return None;
        }
        if entry.unsaved.is_some() {
            return None;
        }
        let requested = std::mem::take(&mut entry.cancel);
        let closing = self.closing.load(Ordering::Relaxed);
        if entry.submitting == 0 && !entry.cancelled_by_close && (requested || closing) {
            entry.cancelled_by_close = closing;
            drop(entries);
            if let Err(error) = self.backend.cancel(id)
                && requested
            {
                self.reject(Some(id), &error);
            }
            return None;
        }
        Some(entries)
    }

    fn watch(self: Arc<Self>, id: String, mut info: Value, mut reported: Reported) {
        let mut delay = Duration::from_millis(500);
        let mut unanswered: Option<Instant> = None;
        while !terminal(&info) {
            let revision = info["revision"].as_u64().unwrap_or(0);
            info = match self.backend.wait(&id, revision) {
                Ok(Wait::Job(info)) => {
                    delay = Duration::from_millis(500);
                    unanswered = None;
                    info
                }
                Ok(Wait::NoAnswer(_)) if self.closing.load(Ordering::Relaxed) => {
                    json!({"status": "cancelled"})
                }
                Ok(Wait::NoAnswer(mut error)) => {
                    let since = *unanswered.get_or_insert_with(Instant::now);
                    if since.elapsed() >= self.no_answer_limit {
                        error.message += &format!(
                            "; the server did not answer for {} seconds",
                            self.no_answer_limit.as_secs()
                        );
                        // Reading the log would wait for the same server.
                        let message = json!({"type": "failed", "id": id,
                            "error": error.detail(), "log": []});
                        return self.settle(&id, message, None);
                    }
                    std::thread::sleep(delay);
                    delay = (delay * 2).min(Duration::from_secs(5));
                    continue;
                }
                Err(error) => json!({"status": "failed", "error": error.detail()}),
            };
            self.report(&id, &info, &mut reported);
        }
        self.report_final_log(&id, &info, &mut reported);
        self.finish(&id, &info);
    }

    /// Runs the queued submissions in order until the queue is closed and empty.
    fn run_queue(self: &Arc<Self>) {
        let mut queue = self.queue.lock().unwrap();
        loop {
            if let Some(submission) = queue.waiting.pop_front() {
                queue.current = Some(submission.clone());
                drop(queue);
                self.submit(&submission);
                queue = self.queue.lock().unwrap();
                queue.current = None;
            } else if queue.closed {
                return;
            } else {
                queue = self.queued.wait(queue).unwrap();
            }
        }
    }

    fn enqueue(&self, id: &str, request: &Value) {
        let submission = Submission::new(id, request);
        self.queue.lock().unwrap().waiting.push_back(submission);
        self.queued.notify_one();
    }

    fn close_queue(&self) {
        self.queue.lock().unwrap().closed = true;
        self.queued.notify_one();
    }

    /// Ends a job that never reached the backend.
    fn finish_unsent(&self, entries: &mut HashMap<String, Entry>, submission: &Submission) {
        submission.settled.store(true, Ordering::Relaxed);
        let message = json!({"type": "cancelled", "id": submission.id});
        entries.insert(
            submission.id.clone(),
            Entry {
                request: crate::operations::integral_numbers(submission.request.clone()),
                body: Value::Null,
                finished: Some(message.clone()),
                unsaved: None,
                revision: 0,
                submitting: 0,
                accepted: false,
                cancel: false,
                cancelled_by_close: true,
                run: self.runs.fetch_add(1, Ordering::Relaxed),
                expires: self.ttl.and_then(|ttl| Instant::now().checked_add(ttl)),
            },
        );
        self.emit(message);
    }

    fn submit(self: &Arc<Self>, submission: &Submission) {
        let Submission {
            id,
            request,
            settled,
        } = submission;
        let mut entries = self.entries.lock().unwrap();
        if settled.load(Ordering::Relaxed) {
            return;
        }
        if !request.is_object() {
            settled.store(true, Ordering::Relaxed);
            return self.reject(
                Some(id),
                &Error::invalid("request: expected an object").at("request"),
            );
        }
        let original = crate::operations::integral_numbers(request.clone());
        if entries.contains_key(id) {
            settled.store(true, Ordering::Relaxed);
            return self.resubmit(entries, id, &original);
        }
        if self.closing.load(Ordering::Relaxed) {
            return self.finish_unsent(&mut entries, submission);
        }
        drop(entries);
        self.submit_new(submission, original);
    }

    /// Answers the submission of a job that has an entry.
    fn resubmit(self: &Arc<Self>, mut entries: Entries, id: &str, request: &Value) {
        let Some(entry) = entries.get_mut(id) else {
            return;
        };
        if entry.request != *request {
            return self.reject(Some(id), &Error::new(Code::JobConflict, "job conflict"));
        }
        if let Some(finished) = &entry.finished {
            return self.emit(finished.clone());
        }
        if let Some(info) = entry.unsaved.take() {
            entry.expires = None;
            drop(entries);
            let (shared, id) = (self.clone(), id.to_owned());
            return self.add_watcher(std::thread::spawn(move || shared.finish(&id, &info)));
        }
        entry.submitting += 1;
        let body = entry.body.clone();
        drop(entries);
        let result = self.backend.submit(id, &body);
        let Some(mut entries) = self.end_submit(id) else {
            return;
        };
        match result {
            Ok(info) if !terminal(&info) => {
                let entry = entries.get_mut(id).unwrap();
                let revision = info["revision"].as_u64().unwrap_or(0);
                if revision >= entry.revision {
                    entry.revision = revision;
                    self.emit(status_event(id, &info));
                }
            }
            Ok(_) => {}
            Err(error) => self.reject(Some(id), &error),
        }
    }

    /// Uploads the files of a job without an entry and sends it to the backend.
    fn submit_new(self: &Arc<Self>, submission: &Submission, original: Value) {
        let Submission {
            id,
            request,
            settled,
        } = submission;
        let mut body = request.clone();
        let mut uploads = Vec::new();
        let resolved = match body.get_mut("inputs") {
            Some(inputs) => self.resolve_media(inputs, "inputs", &mut uploads, settled),
            None => Ok(()),
        };
        let body = crate::operations::integral_numbers(body);
        let mut entries = self.entries.lock().unwrap();
        if settled.load(Ordering::Relaxed) {
            drop(entries);
            return self.backend.submitted(&uploads);
        }
        if self.closing.load(Ordering::Relaxed) {
            self.finish_unsent(&mut entries, submission);
            drop(entries);
            return self.backend.submitted(&uploads);
        }
        settled.store(true, Ordering::Relaxed);
        if let Err(error) = resolved {
            drop(entries);
            self.backend.submitted(&uploads);
            return self.reject(Some(id), &error);
        }
        entries.insert(
            id.clone(),
            Entry {
                request: original,
                body: body.clone(),
                finished: None,
                unsaved: None,
                revision: 0,
                submitting: 1,
                accepted: false,
                cancel: false,
                cancelled_by_close: false,
                run: self.runs.fetch_add(1, Ordering::Relaxed),
                expires: None,
            },
        );
        drop(entries);
        let result = self.backend.submit(id, &body);
        self.backend.submitted(&uploads);
        let info = match result {
            Ok(info) => info,
            Err(error) => {
                let mut entries = self.entries.lock().unwrap();
                if entries.remove(id).is_some_and(|entry| entry.cancel) {
                    return self.finish_unsent(&mut entries, submission);
                }
                drop(entries);
                return self.reject(Some(id), &error);
            }
        };
        self.end_submit(id);
        let mut reported = Reported::default();
        if terminal(&info) {
            self.report_final_log(id, &info, &mut reported);
            return self.finish(id, &info);
        }
        self.report(id, &info, &mut reported);
        let shared = self.clone();
        let id = id.to_owned();
        self.add_watcher(std::thread::spawn(move || shared.watch(id, info, reported)));
    }

    fn cancel(&self, id: &str) {
        let mut entries = self.entries.lock().unwrap();
        match entries.get_mut(id) {
            None => match self.take_queued(id) {
                Some(submission) => self.finish_unsent(&mut entries, &submission),
                None => self.reject(Some(id), &Error::new(Code::NotFound, "job not found")),
            },
            Some(entry) if entry.finished.is_some() || entry.unsaved.is_some() => {}
            Some(entry) if !entry.accepted => entry.cancel = true,
            Some(_) => {
                drop(entries);
                if let Err(error) = self.backend.cancel(id) {
                    self.reject(Some(id), &error);
                }
            }
        }
    }

    /// The first submission of a job that is not settled, removed from the queue unless running.
    fn take_queued(&self, id: &str) -> Option<Arc<Submission>> {
        let mut queue = self.queue.lock().unwrap();
        let current = queue.current.clone().filter(|submission| {
            submission.id == id && !submission.settled.load(Ordering::Relaxed)
        });
        current.or_else(|| {
            let index = queue.waiting.iter().position(|s| s.id == id)?;
            queue.waiting.remove(index)
        })
    }

    fn handle(self: &Arc<Self>, line: &[u8]) {
        let message: Map<String, Value> = match serde_json::from_slice(line) {
            Ok(Value::Object(message)) => message,
            Ok(_) => return self.reject(None, &Error::invalid("expected a JSON object")),
            Err(error) => {
                let id = serde_json::from_slice::<IdOnly>(line)
                    .ok()
                    .and_then(|m| m.0);
                return self.reject(id.as_deref(), &Error::invalid(error.to_string()));
            }
        };
        let id = message.get("id").and_then(Value::as_str);
        let Some(id) = id else {
            return self.reject(None, &Error::invalid("id: expected a string").at("id"));
        };
        match message.get("type").and_then(Value::as_str) {
            Some("submit") => self.enqueue(id, message.get("request").unwrap_or(&Value::Null)),
            Some("cancel") => self.cancel(id),
            Some("health") => {
                let (shared, id) = (self.clone(), id.to_owned());
                std::thread::spawn(move || match shared.backend.health() {
                    Ok(health) => {
                        shared.emit(json!({"type": "health", "id": id, "health": health}))
                    }
                    Err(error) => shared.reject(Some(&id), &error),
                });
            }
            _ => self.reject(Some(id), &Error::invalid("type: unknown value").at("type")),
        }
    }

    /// Cancels the jobs not yet finished and fails the uploads in flight; a job
    /// whose submit is in flight is cancelled by `end_submit`.
    fn cancel_pending(&self) {
        self.closing.store(true, Ordering::Relaxed);
        let pending: Vec<_> = self
            .entries
            .lock()
            .unwrap()
            .iter_mut()
            .filter(|(_, entry)| {
                entry.finished.is_none()
                    && entry.unsaved.is_none()
                    && entry.submitting == 0
                    && !entry.cancelled_by_close
            })
            .map(|(id, entry)| {
                entry.cancelled_by_close = true;
                id.clone()
            })
            .collect();
        for id in pending {
            let _ = self.backend.cancel(&id);
        }
    }

    fn close(&self) {
        self.cancel_pending();
        let watchers = std::mem::take(&mut *self.watchers.lock().unwrap());
        for watcher in watchers {
            let _ = watcher.join();
        }
    }
}

enum Line {
    Text(Vec<u8>),
    TooLarge,
}

fn read_lines(mut input: impl BufRead, max: u64, lines: mpsc::Sender<Line>) {
    loop {
        let mut line = Vec::new();
        let mut too_large = false;
        loop {
            let buffer = match input.fill_buf() {
                Ok(buffer) => buffer,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => return,
            };
            if buffer.is_empty() {
                if !line.is_empty() || too_large {
                    break;
                }
                return;
            }
            let (chunk, found) = match buffer.iter().position(|&b| b == b'\n') {
                Some(end) => (&buffer[..end], end + 1),
                None => (buffer, 0),
            };
            if !too_large {
                if (line.len() + chunk.len()) as u64 > max {
                    too_large = true;
                    line = Vec::new();
                } else {
                    line.extend_from_slice(chunk);
                }
            }
            let consumed = if found > 0 { found } else { buffer.len() };
            input.consume(consumed);
            if found > 0 {
                break;
            }
        }
        let line = if too_large {
            Line::TooLarge
        } else {
            if line.last() == Some(&b'\r') {
                line.pop();
            }
            if line.iter().all(u8::is_ascii_whitespace) {
                continue;
            }
            Line::Text(line)
        };
        if lines.send(line).is_err() {
            return;
        }
    }
}

pub fn run(
    backend: impl Backend,
    options: Options,
    input: impl BufRead + Send + 'static,
    output: Box<dyn Write + Send>,
    stopped: impl Fn() -> bool + Send + Sync + 'static,
) -> i32 {
    let fail = |output: Box<dyn Write + Send>, error: Error| {
        let mut output = output;
        let _ = writeln!(output, "{}", error.event());
        let _ = output.flush();
        1
    };
    let health = match backend.health() {
        Ok(health) => health,
        Err(error) => return fail(output, error),
    };
    let ttl = options.output_dir.is_none().then_some(options.output_ttl);
    let mut temporary = None;
    let dir = match options.output_dir {
        Some(dir) => std::fs::create_dir_all(&dir).and_then(|()| std::path::absolute(dir)),
        None => crate::temp::Dir::new().map(|dir| temporary.insert(dir).path().to_owned()),
    };
    let dir = match dir {
        Ok(dir) => dir,
        Err(error) => return fail(output, error.into()),
    };
    let output = Mutex::new(output);
    let shared = Arc::new(Shared::new(backend, dir, ttl, move |message| {
        let mut output = output.lock().unwrap();
        let _ = writeln!(output, "{message}");
        let _ = output.flush();
    }));
    shared.emit(json!({"type": "ready", "health": health}));
    let submitter = std::thread::spawn({
        let shared = shared.clone();
        move || shared.run_queue()
    });
    let (send, lines) = mpsc::channel();
    let max = options.max_line_bytes;
    let begin_close = {
        let (shared, on_close) = (Arc::downgrade(&shared), options.on_close);
        let called = Arc::new(Once::new());
        move || {
            let shared = shared.upgrade();
            if let Some(shared) = &shared {
                shared.closing.store(true, Ordering::Relaxed);
            }
            called.call_once(on_close);
            if let Some(shared) = shared {
                shared.cancel_pending();
            }
        }
    };
    std::thread::spawn({
        let begin_close = begin_close.clone();
        move || {
            read_lines(input, max, send);
            begin_close();
        }
    });
    let stopped = Arc::new(stopped);
    let finished = Arc::new(AtomicBool::new(false));
    {
        let (stopped, finished) = (stopped.clone(), finished.clone());
        let begin_close = begin_close.clone();
        std::thread::spawn(move || {
            while !finished.load(Ordering::Relaxed) {
                if stopped() {
                    return begin_close();
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        });
    }
    loop {
        let line = lines.recv_timeout(Duration::from_millis(100));
        shared.expire();
        match line {
            Ok(Line::Text(line)) => shared.handle(&line),
            Ok(Line::TooLarge) => shared.reject(
                None,
                &Error::new(Code::PayloadTooLarge, "line exceeds --max-job-bytes"),
            ),
            Err(mpsc::RecvTimeoutError::Timeout) if !stopped() => {}
            Err(_) => break,
        }
    }
    begin_close();
    shared.close_queue();
    let _ = submitter.join();
    shared.close();
    finished.store(true, Ordering::Relaxed);
    drop(temporary);
    0
}

/// Runs `request` as one job, saving its outputs under `dir`, and returns its
/// final message: `succeeded`, `failed`, `cancelled` or `error`. Once `stopped`,
/// it cancels the job and returns `cancelled` if the job has not ended within
/// `CANCEL_WAIT`.
pub fn run_once(
    backend: impl Backend,
    request: &Value,
    dir: PathBuf,
    report: impl Fn(&Value) + Send + Sync + 'static,
    stopped: impl Fn() -> bool,
) -> Value {
    if let Err(error) = backend.health() {
        return error.event();
    }
    if stopped() {
        return json!({"type": "cancelled"});
    }
    let id = &format!("run-{:016x}", fastrand::u64(..));
    let (send, finished) = mpsc::channel();
    let shared = Arc::new(Shared::new(backend, dir, None, move |message| {
        if is_terminal(&message["type"]) || message["type"] == "error" {
            let _ = send.send(message.clone());
        } else {
            report(message);
        }
    }));
    shared.submit(&Submission::new(id, request));
    let mut cancelled = None;
    loop {
        match finished.recv_timeout(Duration::from_millis(100)) {
            Ok(message) => {
                shared.close();
                return message;
            }
            Err(mpsc::RecvTimeoutError::Timeout) => match cancelled {
                None if stopped() => {
                    cancelled = Some(Instant::now());
                    shared.cancel(id);
                }
                Some(at) if at.elapsed() >= CANCEL_WAIT => break,
                _ => {}
            },
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    shared.closing.store(true, Ordering::Relaxed);
    json!({"type": "cancelled", "id": id})
}

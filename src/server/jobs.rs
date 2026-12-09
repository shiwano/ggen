use super::progress::{Bytes, Count, Segments};
use crate::error::{Code, Error, string_enum};
use crate::joblog::{JobLog, Level};
use crate::models::Record;
use crate::operations::{FETCH, lookup, rules, validate_with};
use crate::output::Artifact;
use crate::session::Session;
use chrono::{SecondsFormat, Utc};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

fn missing() -> Error {
    Error::new(Code::NotFound, "job or output not found")
}
fn conflict() -> Error {
    Error::new(Code::JobConflict, "job conflict")
}
pub(crate) fn integral_numbers(value: Value) -> Value {
    match value {
        Value::Number(n) if n.is_f64() => n
            .as_f64()
            .filter(|f| f.fract() == 0.0 && (-(2f64.powi(63))..2f64.powi(63)).contains(f))
            .map_or(Value::Number(n), |f| json!(f as i64)),
        Value::Array(items) => Value::Array(items.into_iter().map(integral_numbers).collect()),
        Value::Object(fields) => Value::Object(
            fields
                .into_iter()
                .map(|(key, value)| (key, integral_numbers(value)))
                .collect(),
        ),
        value => value,
    }
}
fn now() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}

string_enum! { enum Status {
    Downloading = "downloading",
    Queued = "queued",
    Loading = "loading",
    Running = "running",
    Succeeded = "succeeded",
    Failed = "failed",
    Cancelled = "cancelled",
} }
impl Status {
    fn terminal(self) -> bool {
        matches!(self, Self::Succeeded | Self::Failed | Self::Cancelled)
    }
}

const BATCH: Duration = Duration::from_millis(250);

enum Tracker {
    Idle,
    Bytes(Bytes),
    Segments(Segments),
}
impl Tracker {
    fn fraction(&self) -> Option<f64> {
        match self {
            Self::Idle => None,
            Self::Bytes(bytes) => bytes.fraction(),
            Self::Segments(segments) => segments.fraction(),
        }
    }
}

/// The sizes of a download's files as they arrive; dropping it stops asking for more.
struct Sizes {
    sizes: mpsc::Receiver<(usize, u64)>,
    done: Arc<AtomicBool>,
}
impl Drop for Sizes {
    fn drop(&mut self) {
        self.done.store(true, Ordering::Relaxed);
    }
}

/// Where a file's bytes count in the job's fraction.
struct Meter<'a> {
    id: &'a str,
    seq: u64,
    index: Option<usize>,
    sizes: Option<&'a mpsc::Receiver<(usize, u64)>>,
    verify: bool,
}

enum Transfer {
    Check,
    Wait,
    Count(u64, Option<u64>),
}

struct Job {
    id: String,
    kind: String,
    original: Value,
    resolved: Value,
    request: Value,
    status: Status,
    revision: u64,
    bumped: Instant,
    pending: bool,
    /// The fraction and the log count as of the last revision.
    published: (Option<f64>, usize),
    queue_position: Option<usize>,
    tracker: Tracker,
    created_at: String,
    started_at: Option<String>,
    finished_at: Option<String>,
    expires: Option<(Instant, String)>,
    ttl: Duration,
    error: Option<Error>,
    outputs: Value,
    artifacts: Vec<Artifact>,
    config: String,
    prepares: bool,
    fetch: bool,
    upscale_factor: i64,
    seq: u64,
    log: JobLog,
    uploads: super::media::Retained,
    waiters: Arc<tokio::sync::Notify>,
}
impl Job {
    fn bump(&mut self) {
        self.revision += 1;
        self.bumped = Instant::now();
        self.pending = false;
        self.published = (self.tracker.fraction(), self.log.len());
        self.waiters.notify_waiters();
    }
    /// Bumps the revision for a change of the fraction or the log, at most once per `BATCH`.
    /// Returns whether to notify, for a bump or for the flush to wake.
    fn touch(&mut self) -> bool {
        if self.bumped.elapsed() >= BATCH {
            self.bump();
            return true;
        }
        !std::mem::replace(&mut self.pending, true)
    }
    fn flush_at(&self) -> Option<Instant> {
        self.pending.then(|| self.bumped + BATCH)
    }
    fn change(&mut self, status: Status) {
        self.status = status;
        self.queue_position = None;
        self.tracker = if status == Status::Running {
            Tracker::Segments(Segments::default())
        } else {
            Tracker::Idle
        };
        self.bump();
        if status == Status::Running && self.started_at.is_none() {
            self.started_at = Some(now());
        }
        if status.terminal() {
            let finished = Utc::now();
            let expires = chrono::Duration::from_std(self.ttl)
                .ok()
                .and_then(|ttl| finished.checked_add_signed(ttl));
            self.finished_at = Some(finished.to_rfc3339_opts(SecondsFormat::Millis, true));
            self.expires = expires.map(|at| {
                let at = at.to_rfc3339_opts(SecondsFormat::Millis, true);
                (Instant::now() + self.ttl, at)
            });
        }
    }
    fn fail(&mut self, error: Error) {
        self.error = Some(error);
        self.change(Status::Failed);
    }
    fn set_queue_position(&mut self, position: usize) {
        if self.queue_position != Some(position) {
            self.queue_position = Some(position);
            self.bump();
        }
    }
    fn summary(&self) -> Value {
        json!({
            "id": self.id,
            "kind": self.kind,
            "status": self.status.as_str(),
            "createdAt": self.created_at,
            "finishedAt": self.finished_at,
        })
    }
    fn info(&self) -> Value {
        json!({
            "id": self.id,
            "kind": self.kind,
            "request": self.resolved,
            "configId": self.config,
            "status": self.status.as_str(),
            "revision": self.revision,
            "logCount": self.published.1,
            "queuePosition": self.queue_position,
            "fraction": self.published.0,
            "createdAt": self.created_at,
            "startedAt": self.started_at,
            "finishedAt": self.finished_at,
            "expiresAt": self.expires.as_ref().map(|(_, at)| at),
            "error": self.error.as_ref().map(|e| {
                json!({"code": e.code.as_str(), "message": e.message})
            }),
            "outputs": self.outputs,
        })
    }
}

struct Loaded {
    config: String,
    family: String,
    variant: Option<String>,
}

#[derive(Default)]
struct State {
    jobs: HashMap<String, Job>,
    seq: u64,
    loaded: Option<Loaded>,
    active: Option<String>,
    stop: bool,
    unload: u64,
    unloaded: u64,
}
impl State {
    fn can_reuse(&self, job: &Job) -> bool {
        !job.prepares
            && self
                .loaded
                .as_ref()
                .is_some_and(|loaded| loaded.config == job.config)
    }

    fn queue(&self) -> Vec<String> {
        let mut jobs: Vec<_> = self
            .jobs
            .iter()
            .filter(|(_, j)| j.status == Status::Queued)
            .collect();
        jobs.sort_by_key(|(_, j)| (!self.can_reuse(j), j.seq));
        jobs.into_iter().map(|(id, _)| id.clone()).collect()
    }
    fn positions(&mut self) {
        for (n, id) in self.queue().into_iter().enumerate() {
            self.jobs.get_mut(&id).unwrap().set_queue_position(n);
        }
    }
    fn unfinished(&mut self, id: &str, seq: u64) -> Option<&mut Job> {
        self.jobs
            .get_mut(id)
            .filter(|j| j.seq == seq && !j.status.terminal())
    }
    fn proceed(&mut self, id: &str, seq: u64) -> Option<&mut Job> {
        if self.stop {
            return None;
        }
        self.unfinished(id, seq)
    }
}

type Paths = HashMap<String, PathBuf>;
type LoadedSession = Result<Box<dyn Session>, Error>;
pub type Loader = fn(&str, &Paths, &str) -> LoadedSession;

#[derive(Debug)]
pub struct Submission {
    pub created: bool,
    pub job: Value,
}

fn model_files(components: &Value) -> Vec<(String, &Value)> {
    let mut files = Vec::new();
    for (name, component) in components.as_object().unwrap() {
        files.push((name.clone(), component));
        for (i, lora) in component["loras"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
        {
            files.push((format!("{name}.loras[{i}]"), lora));
        }
    }
    files
}

trait Engine: Send + 'static {
    fn prepare(
        &self,
        _request: &mut Value,
        _paths: &Paths,
        _backend: &str,
        _active: &mut dyn FnMut() -> bool,
    ) -> Result<(), Error> {
        Ok(())
    }
    fn load(
        &self,
        request: &Value,
        paths: &Paths,
        backend: &str,
        upscale_factor: i64,
    ) -> LoadedSession;
}

struct Native;
#[cfg(feature = "native")]
impl Engine for Native {
    fn prepare(
        &self,
        request: &mut Value,
        paths: &Paths,
        backend: &str,
        active: &mut dyn FnMut() -> bool,
    ) -> Result<(), Error> {
        crate::ffi::prepare(request, paths, backend, active)
    }
    fn load(
        &self,
        request: &Value,
        paths: &Paths,
        backend: &str,
        upscale_factor: i64,
    ) -> LoadedSession {
        crate::ffi::load(request, paths, backend, upscale_factor)
    }
}
#[cfg(not(feature = "native"))]
impl Engine for Native {
    fn load(&self, _: &Value, _: &Paths, _: &str, _: i64) -> LoadedSession {
        Err(Error::internal("native engine disabled"))
    }
}

struct Injected<F>(F);
impl<F> Engine for Injected<F>
where
    F: Fn(&str, &Paths, &str) -> LoadedSession + Send + 'static,
{
    fn load(&self, request: &Value, paths: &Paths, backend: &str, _: i64) -> LoadedSession {
        (self.0)(request["family"].as_str().unwrap(), paths, backend)
    }
}

struct Task {
    id: String,
    seq: u64,
    config: String,
    request: Value,
    upscale_factor: i64,
    reload: bool,
    _uploads: super::media::Retained,
}

fn log_device_memory(backend: &str, phase: &str) {
    if crate::backend_kind(backend) == "cpu" {
        return;
    }
    if let Some(device) = crate::device::devices()
        .into_iter()
        .find(|device| device.id == backend && device.memory_total > 0)
    {
        let line = format!(
            "VRAM {phase} device={} freeBytes={} totalBytes={}\n",
            device.id, device.memory_free, device.memory_total
        );
        crate::joblog::write(Level::Debug, &line);
    }
}

enum Outcome {
    Finished(Result<Vec<Artifact>, Error>),
    Download,
}

pub struct Jobs {
    state: Mutex<State>,
    changed: Condvar,
    dirs: Vec<PathBuf>,
    download_hosts: Vec<String>,
    offline: AtomicBool,
    weights: bool,
    ttl: AtomicU64,
}

pub const DEFAULT_TTL: Duration = Duration::from_secs(3600);

impl Jobs {
    pub fn start(
        dirs: Vec<PathBuf>,
        backend: String,
        download_hosts: Vec<String>,
    ) -> (Arc<Self>, std::thread::JoinHandle<()>) {
        Self::spawn(dirs, backend, download_hosts, true, Native)
    }
    pub fn fake(dirs: Vec<PathBuf>) -> (Arc<Self>, std::thread::JoinHandle<()>) {
        Self::fake_with_hosts(dirs, Vec::new())
    }
    pub fn fake_with_hosts(
        dirs: Vec<PathBuf>,
        download_hosts: Vec<String>,
    ) -> (Arc<Self>, std::thread::JoinHandle<()>) {
        let loader = |_: &str, _: &Paths, _: &str| -> LoadedSession {
            Ok(Box::new(crate::fake::FakeSession))
        };
        Self::spawn(dirs, "cpu".into(), download_hosts, false, Injected(loader))
    }
    pub fn with_loader(
        dirs: Vec<PathBuf>,
        backend: String,
        loader: Loader,
    ) -> (Arc<Self>, std::thread::JoinHandle<()>) {
        Self::spawn(dirs, backend, Vec::new(), true, Injected(loader))
    }

    fn spawn(
        dirs: Vec<PathBuf>,
        backend: String,
        download_hosts: Vec<String>,
        weights: bool,
        engine: impl Engine,
    ) -> (Arc<Self>, std::thread::JoinHandle<()>) {
        let jobs = Arc::new(Self {
            state: Mutex::default(),
            changed: Condvar::new(),
            dirs,
            download_hosts,
            offline: AtomicBool::new(false),
            weights,
            ttl: AtomicU64::new(DEFAULT_TTL.as_millis() as u64),
        });
        let worker = jobs.clone();
        let downloads = jobs.clone();
        let expiry = jobs.clone();
        let thread = std::thread::spawn(move || {
            std::thread::scope(|scope| {
                scope.spawn(move || downloads.download());
                scope.spawn(move || expiry.expire());
                worker.work(&backend, engine);
            })
        });
        (jobs, thread)
    }

    pub fn submit(&self, id: &str, body: Value) -> Result<Submission, Error> {
        self.submit_with_uploads(id, body, None)
    }

    pub fn submit_with_uploads(
        &self,
        id: &str,
        body: Value,
        uploads: Option<&super::uploads::Uploads>,
    ) -> Result<Submission, Error> {
        let body = integral_numbers(body);
        if id.len() > 128
            || id.is_empty()
            || id == "."
            || id == ".."
            || !id
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
        {
            return Err(Error::invalid("invalid jobId").at("jobId"));
        }
        let existing = |state: &State| {
            state.jobs.get(id).map(|job| {
                if job.original == body {
                    Ok(Submission {
                        created: false,
                        job: job.info(),
                    })
                } else {
                    Err(conflict())
                }
            })
        };
        if let Some(result) = existing(&self.state.lock().unwrap()) {
            return result;
        }
        let hosts = (!self.offline.load(Ordering::Relaxed)).then_some(&self.download_hosts[..]);
        let resolved = validate_with(&body, &self.dirs, hosts)?;
        let kind = resolved["kind"].as_str().unwrap().to_owned();
        let fetch = kind == FETCH;
        let mut request = resolved.clone();
        let (family, variant, media, upscale_factor) = if fetch {
            let operation = lookup(resolved["model"]["kind"].as_str().unwrap()).unwrap();
            request = json!({
                "family": operation["family"],
                "components": resolved["model"]["components"],
                "verify": resolved["verify"],
            });
            let family = operation["family"].as_str().unwrap();
            (family, operation["variant"].as_str(), Default::default(), 0)
        } else {
            let operation = lookup(&kind).unwrap();
            let family = operation["family"].as_str().unwrap();
            let variant = operation["variant"].as_str();
            request["family"] = operation["family"].clone();
            if let Some(variant) = variant {
                request["variant"] = variant.into();
            }
            request["operation"] = operation["operation"].clone();
            let media = super::media::resolve(&mut request, &operation["inputs"], uploads)?;
            if (family, variant) == ("minimax_h3", Some("ref2va")) {
                rules::check_videos(&request)?;
            }
            super::media::check_vorbis(&request)?;
            rules::check_frame(&request)?;
            let upscale_factor = rules::upscale_factor(family, &request, media.video_size)?;
            rules::check_output_size(family, &request, media.image_size, media.video_size)?;
            (family, variant, media, upscale_factor)
        };
        let prepares = |key: &String| rules::prepares_request(family, key);
        let components = request["components"].as_object().unwrap();
        let files: Vec<_> = components
            .iter()
            .filter(|(key, _)| !prepares(key))
            .map(|(k, c)| {
                let loras = c["loras"].as_array().map(|l| {
                    l.iter()
                        .map(|l| [&l["file"], &l["strength"]])
                        .collect::<Vec<_>>()
                });
                (k, &c["file"], loras)
            })
            .collect();
        let config = format!(
            "{:x}",
            Sha256::digest(json!([family, variant, files, upscale_factor]).to_string())
        );
        let prepares = components.keys().any(prepares);
        let needs_download = self.weights
            && (fetch
                || model_files(&request["components"])
                    .iter()
                    .any(|(_, component)| {
                        !self
                            .dirs
                            .iter()
                            .any(|d| d.join(component["file"].as_str().unwrap()).is_file())
                    }));
        let mut state = self.state.lock().unwrap();
        if let Some(result) = existing(&state) {
            return result;
        }
        let upload_entries = uploads
            .filter(|_| !media.uploads.is_empty())
            .map(|store| store.lock_current(&media.uploads))
            .transpose()
            .map_err(super::media::missing)?;
        state.seq += 1;
        let mut job = Job {
            id: id.into(),
            kind,
            original: body,
            resolved,
            request,
            status: Status::Queued,
            revision: 1,
            bumped: Instant::now(),
            pending: false,
            published: (None, 0),
            waiters: Arc::default(),
            queue_position: None,
            tracker: Tracker::Idle,
            created_at: now(),
            started_at: None,
            finished_at: None,
            expires: None,
            ttl: Duration::from_millis(self.ttl.load(Ordering::Relaxed)),
            error: None,
            outputs: json!([]),
            artifacts: vec![],
            config,
            prepares,
            fetch,
            upscale_factor,
            seq: state.seq,
            log: JobLog::default(),
            uploads: media.retained(),
        };
        if needs_download {
            job.status = Status::Downloading;
        } else if fetch {
            job.change(Status::Succeeded);
        }
        state.jobs.insert(id.into(), job);
        drop(upload_entries);
        state.positions();
        self.notify_changed();
        Ok(Submission {
            created: true,
            job: state.jobs[id].info(),
        })
    }

    pub fn list(&self, statuses: Option<&str>) -> Result<Value, Error> {
        let filter = statuses
            .map(|statuses| {
                statuses
                    .split(',')
                    .map(|name| {
                        Status::ALL
                            .iter()
                            .copied()
                            .find(|status| status.as_str() == name)
                            .ok_or_else(|| {
                                Error::invalid(format!("status: unknown value {name}")).at("status")
                            })
                    })
                    .collect::<Result<Vec<_>, _>>()
            })
            .transpose()?;
        let state = self.state.lock().unwrap();
        let mut jobs: Vec<_> = state
            .jobs
            .values()
            .filter(|job| filter.as_ref().is_none_or(|f| f.contains(&job.status)))
            .collect();
        jobs.sort_by_key(|job| job.seq);
        let jobs: Vec<_> = jobs.into_iter().map(Job::summary).collect();
        Ok(json!({ "jobs": jobs }))
    }

    fn notify_changed(&self) {
        self.changed.notify_all();
    }

    pub async fn wait(&self, id: &str, since: Option<u64>, wait: u64) -> Result<Value, Error> {
        let deadline = tokio::time::Instant::now() + Duration::from_millis(wait.min(60000));
        let check = || {
            let state = self.state.lock().unwrap();
            let job = state.jobs.get(id).ok_or_else(missing)?;
            let ready = state.stop || since.is_none_or(|n| job.revision > n);
            Ok::<_, Error>(if ready {
                Err(job.info())
            } else {
                Ok(job.waiters.clone())
            })
        };
        loop {
            let waiters = match check()? {
                Ok(waiters) => waiters,
                Err(info) => return Ok(info),
            };
            let notified = waiters.notified();
            tokio::pin!(notified);
            notified.as_mut().enable();
            if let Err(info) = check()? {
                return Ok(info);
            }
            if tokio::time::timeout_at(deadline, notified).await.is_err() {
                return self.get(id, None, 0);
            }
        }
    }

    pub fn get(&self, id: &str, since: Option<u64>, wait: u64) -> Result<Value, Error> {
        let state = self.state.lock().unwrap();
        let (state, _) = self
            .changed
            .wait_timeout_while(state, Duration::from_millis(wait.min(60000)), |s| {
                !s.stop && since.is_some_and(|n| s.jobs.get(id).is_some_and(|j| j.revision <= n))
            })
            .unwrap();
        state.jobs.get(id).map(Job::info).ok_or_else(missing)
    }

    pub fn cancel(&self, id: &str) -> Result<Value, Error> {
        let mut state = self.state.lock().unwrap();
        let j = state.jobs.get_mut(id).ok_or_else(missing)?;
        if !j.status.terminal() {
            j.log.end();
            j.change(Status::Cancelled);
        }
        let uploads = std::mem::take(&mut j.uploads);
        let info = j.info();
        state.positions();
        self.notify_changed();
        drop(state);
        drop(uploads);
        Ok(info)
    }

    pub fn delete(&self, id: &str) -> Result<(), Error> {
        let mut state = self.state.lock().unwrap();
        if !state.jobs.get(id).ok_or_else(missing)?.status.terminal() {
            return Err(conflict());
        }
        let removed = state.jobs.remove(id);
        removed.iter().for_each(|job| job.waiters.notify_waiters());
        self.notify_changed();
        drop(state);
        drop(removed);
        Ok(())
    }
    pub fn output(
        &self,
        id: &str,
        name: &str,
        index: Option<usize>,
    ) -> Result<(crate::output::ArtifactReader, u64, &'static str), Error> {
        let state = self.state.lock().unwrap();
        let j = state.jobs.get(id).ok_or_else(missing)?;
        let file = j
            .artifacts
            .iter()
            .find(|file| file.name == name && file.index == index)
            .ok_or_else(missing)?;
        Ok((file.reader()?, file.size, file.media_type))
    }
    /// The log records from `start`, and the offset after them.
    pub fn log(&self, id: &str, start: usize) -> Result<(Vec<Value>, usize), Error> {
        let state = self.state.lock().unwrap();
        let j = state.jobs.get(id).ok_or_else(missing)?;
        Ok((j.log.records(start), j.log.len()))
    }

    fn write_log(&self, id: &str, seq: u64, level: Option<Level>, text: &str) {
        let mut state = self.state.lock().unwrap();
        if let Some(j) = state.unfinished(id, seq)
            && j.log.write(level, text)
            && j.touch()
        {
            self.notify_changed();
        }
    }
    pub fn loaded(&self) -> Value {
        let s = self.state.lock().unwrap();
        s.loaded
            .as_ref()
            .map(|loaded| {
                let mut value = json!({"family": loaded.family, "configId": loaded.config});
                if let Some(variant) = &loaded.variant {
                    value["variant"] = variant.as_str().into();
                }
                value
            })
            .unwrap_or(Value::Null)
    }
    pub fn unload(&self) -> Result<(), Error> {
        let mut state = self.state.lock().unwrap();
        if state.active.is_some() {
            return Err(conflict());
        }
        state.unload += 1;
        let epoch = state.unload;
        self.notify_changed();
        drop(
            self.changed
                .wait_while(state, |s| !s.stop && s.unloaded < epoch)
                .unwrap(),
        );
        Ok(())
    }
    pub fn set_offline(&self) {
        self.offline.store(true, Ordering::Relaxed);
    }

    pub fn set_ttl(&self, ttl: Duration) {
        self.ttl.store(
            ttl.as_millis().try_into().unwrap_or(u64::MAX),
            Ordering::Relaxed,
        );
    }

    fn expire(&self) {
        let mut state = self.state.lock().unwrap();
        while !state.stop {
            let now = Instant::now();
            let expired: Vec<_> = state
                .jobs
                .iter()
                .filter(|(_, job)| job.expires.as_ref().is_some_and(|(at, _)| *at <= now))
                .map(|(id, _)| id.clone())
                .collect();
            let removed: Vec<_> = expired
                .iter()
                .filter_map(|id| state.jobs.remove(id))
                .collect();
            removed.iter().for_each(|job| job.waiters.notify_waiters());
            let mut flushed = false;
            for job in state.jobs.values_mut() {
                if job.flush_at().is_some_and(|at| at <= now) {
                    job.bump();
                    flushed = true;
                }
            }
            if flushed {
                self.notify_changed();
            }
            let next = state
                .jobs
                .values()
                .filter_map(|job| job.expires.as_ref().map(|(at, _)| *at))
                .chain(state.jobs.values().filter_map(Job::flush_at))
                .min();
            let timeout = next.map_or(DEFAULT_TTL, |at| at.saturating_duration_since(now));
            if !removed.is_empty() {
                drop(state);
                drop(removed);
                state = self.state.lock().unwrap();
                continue;
            }
            state = self.changed.wait_timeout(state, timeout).unwrap().0;
        }
    }

    pub fn stop(&self) {
        let mut state = self.state.lock().unwrap();
        state.stop = true;
        state
            .jobs
            .values()
            .for_each(|job| job.waiters.notify_waiters());
        drop(state);
        self.notify_changed();
    }

    fn download(&self) {
        loop {
            let mut state = self.state.lock().unwrap();
            if state.stop {
                return;
            }
            let next = state
                .jobs
                .iter()
                .filter(|(_, j)| j.status == Status::Downloading)
                .min_by_key(|(_, j)| j.seq)
                .map(|(id, j)| (id.clone(), j.seq, j.request.clone()));
            let Some((id, seq, request)) = next else {
                drop(self.changed.wait(state).unwrap());
                continue;
            };
            drop(state);
            let files = model_files(&request["components"]);
            let verify = request["verify"] == true;
            let sizes = self.start_download(&id, seq, &files, verify);
            let result = files
                .iter()
                .enumerate()
                .try_for_each(|(index, (name, c))| {
                    let meter = Meter {
                        id: &id,
                        seq,
                        index: Some(index),
                        sizes: Some(&sizes.sizes),
                        verify,
                    };
                    let path = self.resolve(&meter, name, c, true)?;
                    if let Some(size) = path.and_then(|p| std::fs::metadata(p).ok()) {
                        let _ = self.report(&meter, Transfer::Count(size.len(), Some(size.len())));
                    }
                    Ok::<_, Error>(())
                })
                .map_err(|e| {
                    let family = request["family"].as_str().unwrap_or_default();
                    Error::new(e.code, format!("{family}: {}", e.message))
                });
            let mut uploads = super::media::Retained::default();
            state = self.state.lock().unwrap();
            if let Some(j) = state.unfinished(&id, seq) {
                match result {
                    Ok(()) if j.fetch => {
                        j.change(Status::Succeeded);
                        uploads = std::mem::take(&mut j.uploads);
                    }
                    Ok(()) => j.change(Status::Queued),
                    Err(error) => {
                        j.fail(error);
                        uploads = std::mem::take(&mut j.uploads);
                    }
                }
            }
            state.positions();
            self.notify_changed();
            drop(state);
            drop(uploads);
        }
    }

    fn work(&self, backend: &str, engine: impl Engine) {
        let mut session: Option<Box<dyn Session>> = None;
        while let Some(mut task) = self.next(&mut session) {
            let (id, seq) = (task.id.clone(), task.seq);
            let sink = |level: Option<Level>, text: &str| self.write_log(&id, seq, level, text);
            let outcome = crate::joblog::capture(&sink, || {
                self.run(&mut task, &mut session, &engine, backend)
            });
            self.finish(&task, outcome);
        }
    }

    fn release(&self, session: &mut Option<Box<dyn Session>>) {
        let mut state = self.state.lock().unwrap();
        state.loaded = None;
        state.positions();
        self.notify_changed();
        drop(state);
        drop(session.take());
    }

    fn next(&self, session: &mut Option<Box<dyn Session>>) -> Option<Task> {
        loop {
            let mut state = self.state.lock().unwrap();
            if state.stop {
                return None;
            }
            if state.unloaded != state.unload {
                drop(state);
                self.release(session);
                let mut state = self.state.lock().unwrap();
                state.unloaded = state.unload;
                self.notify_changed();
                continue;
            }
            let Some(id) = state.queue().into_iter().next() else {
                drop(self.changed.wait(state).unwrap());
                continue;
            };
            let job = &state.jobs[&id];
            let task = Task {
                config: job.config.clone(),
                request: job.request.clone(),
                _uploads: job.uploads.clone(),
                seq: job.seq,
                upscale_factor: job.upscale_factor,
                reload: !state.can_reuse(job),
                id,
            };
            state.active = Some(task.id.clone());
            state
                .jobs
                .get_mut(&task.id)
                .unwrap()
                .change(Status::Loading);
            state.positions();
            self.notify_changed();
            return Some(task);
        }
    }

    fn paths(&self, task: &Task) -> Result<Option<Paths>, Error> {
        if !self.weights {
            return Ok(Some(Paths::new()));
        }
        let files = model_files(&task.request["components"]);
        let mut counts = Vec::new();
        let indices: Vec<_> = files
            .iter()
            .map(|(_, component)| {
                self.stale_size(component).map(|size| {
                    counts.push(Count {
                        done: 0,
                        total: Some(size),
                    });
                    counts.len() - 1
                })
            })
            .collect();
        if !counts.is_empty() {
            self.track(&task.id, task.seq, Bytes::new(counts));
        }
        files
            .into_iter()
            .zip(indices)
            .map(|((name, component), index)| {
                let meter = Meter {
                    id: &task.id,
                    seq: task.seq,
                    index,
                    sizes: None,
                    verify: false,
                };
                self.resolve(&meter, &name, component, false)
                    .map(|path| path.map(|path| (name, path)))
            })
            .collect()
    }

    /// The size of the local file of `component` when its sha256 must be computed again.
    fn stale_size(&self, component: &Value) -> Option<u64> {
        component["sha256"].as_str()?;
        let path = crate::models::find_model(&self.dirs, component["file"].as_str()?).ok()??;
        matches!(crate::models::read_record(&path), Ok(Record::Stale))
            .then(|| std::fs::metadata(&path).ok().map(|m| m.len()))?
    }

    fn track(&self, id: &str, seq: u64, bytes: Bytes) {
        let mut state = self.state.lock().unwrap();
        if let Some(j) = state.proceed(id, seq) {
            j.tracker = Tracker::Bytes(bytes);
            if j.touch() {
                self.notify_changed();
            }
        }
    }

    /// Tracks the bytes of a job's download, and asks for the size of each missing file.
    fn start_download(
        &self,
        id: &str,
        seq: u64,
        files: &[(String, &Value)],
        verify: bool,
    ) -> Sizes {
        let (send, sizes) = mpsc::channel();
        let mut missing = Vec::new();
        let counts = files
            .iter()
            .enumerate()
            .map(|(index, (_, component))| {
                let file = component["file"].as_str().unwrap();
                let local = crate::models::find_model(&self.dirs, file).ok().flatten();
                let Some(path) = local else {
                    if let Some(url) = component["url"].as_str()
                        && !self.offline.load(Ordering::Relaxed)
                    {
                        missing.push((index, url.to_owned()));
                    }
                    return Count {
                        done: 0,
                        total: None,
                    };
                };
                let size = std::fs::metadata(&path).ok().map(|m| m.len());
                let stale = (verify && component["sha256"].is_string())
                    || self.stale_size(component).is_some();
                Count {
                    done: if stale { 0 } else { size.unwrap_or(0) },
                    total: size,
                }
            })
            .collect();
        self.track(id, seq, Bytes::new(counts));
        let done = Arc::new(AtomicBool::new(false));
        if !missing.is_empty() {
            let done = done.clone();
            let _ = std::thread::Builder::new()
                .spawn(move || super::downloads::sizes(missing, send, done));
        }
        Sizes { sizes, done }
    }

    fn run(
        &self,
        task: &mut Task,
        session: &mut Option<Box<dyn Session>>,
        engine: &impl Engine,
        backend: &str,
    ) -> Outcome {
        let paths = match self.paths(task) {
            Ok(None) => return Outcome::Download,
            Ok(Some(paths)) => paths,
            Err(error) => return Outcome::Finished(Err(error)),
        };
        if task.reload && session.is_some() {
            self.release(session);
            log_device_memory(backend, "after_drop");
        }
        Outcome::Finished(self.generate(task, &paths, session, engine, backend))
    }

    fn generate(
        &self,
        task: &mut Task,
        paths: &Paths,
        session: &mut Option<Box<dyn Session>>,
        engine: &impl Engine,
        backend: &str,
    ) -> Result<Vec<Artifact>, Error> {
        let (id, seq) = (task.id.as_str(), task.seq);
        engine.prepare(&mut task.request, paths, backend, &mut || {
            self.state.lock().unwrap().proceed(id, seq).is_some()
        })?;
        let reused = session.is_some();
        let result = self.generate_prepared(task, paths, session, engine, backend);
        if !reused || !matches!(&result, Err(error) if error.code == Code::OutOfMemory) {
            return result;
        }

        let mut state = self.state.lock().unwrap();
        state
            .proceed(id, seq)
            .ok_or_else(Error::cancelled)?
            .change(Status::Loading);
        self.notify_changed();
        drop(state);
        crate::joblog::write(
            Level::Warn,
            "Retrying generation with a fresh session after out of memory.\n",
        );
        self.release(session);
        log_device_memory(backend, "after_drop");
        self.generate_prepared(task, paths, session, engine, backend)
    }

    fn generate_prepared(
        &self,
        task: &Task,
        paths: &Paths,
        session: &mut Option<Box<dyn Session>>,
        engine: &impl Engine,
        backend: &str,
    ) -> Result<Vec<Artifact>, Error> {
        let (id, seq) = (task.id.as_str(), task.seq);
        let session = match session {
            Some(session) => session,
            None => {
                log_device_memory(backend, "before_load");
                self.state
                    .lock()
                    .unwrap()
                    .proceed(id, seq)
                    .ok_or_else(Error::cancelled)?;
                let loaded = engine.load(&task.request, paths, backend, task.upscale_factor)?;
                log_device_memory(backend, "after_load");
                session.insert(loaded)
            }
        };
        let mut state = self.state.lock().unwrap();
        state.loaded = Some(Loaded {
            config: task.config.clone(),
            family: task.request["family"].as_str().unwrap().to_owned(),
            variant: task.request["variant"].as_str().map(str::to_owned),
        });
        state
            .proceed(id, seq)
            .ok_or_else(Error::cancelled)?
            .change(Status::Running);
        state.positions();
        self.notify_changed();
        drop(state);
        let mut progress = |stage: &str, completed, total| {
            let mut state = self.state.lock().unwrap();
            let Some(j) = state.proceed(id, seq) else {
                return false;
            };
            let Tracker::Segments(segments) = &mut j.tracker else {
                return true;
            };
            let (changed, segment) = segments.update(stage, completed, total);
            let logged = segment.is_some_and(|line| j.log.write(Some(Level::Debug), &line));
            if (changed || logged) && j.touch() {
                self.notify_changed();
            }
            true
        };
        let files = session.generate(&task.request, &mut progress)?;
        crate::output::apply_formats(&task.request, files, &mut progress)
    }

    fn finish(&self, task: &Task, outcome: Outcome) {
        let outcome = match outcome {
            Outcome::Finished(Ok(files)) => {
                let fps = rules::output_fps(&task.request);
                Some(crate::output::describe(&task.id, &files, fps).map(|outputs| (files, outputs)))
            }
            Outcome::Finished(Err(error)) => Some(Err(error)),
            Outcome::Download => None,
        };
        let mut state = self.state.lock().unwrap();
        if let Some(j) = state.unfinished(&task.id, task.seq) {
            j.log.end();
            match outcome {
                None => j.change(Status::Downloading),
                Some(Ok((files, outputs))) => {
                    j.uploads = Default::default();
                    j.outputs = outputs;
                    j.artifacts = files;
                    j.change(Status::Succeeded);
                }
                Some(Err(error)) => {
                    j.uploads = Default::default();
                    j.log.write(Some(Level::Error), &error.message);
                    j.log.end();
                    j.fail(error);
                }
            }
        }
        state.active = None;
        state.positions();
        self.notify_changed();
    }

    fn resolve(
        &self,
        meter: &Meter,
        name: &str,
        component: &Value,
        download: bool,
    ) -> Result<Option<PathBuf>, Error> {
        self.locate(meter, name, component, download)
            .map_err(|message| Error::new(Code::ModelUnavailable, message))
    }

    fn locate(
        &self,
        meter: &Meter,
        name: &str,
        component: &Value,
        download: bool,
    ) -> Result<Option<PathBuf>, String> {
        let file = component["file"].as_str().unwrap();
        let local = crate::models::find_model(&self.dirs, file).map_err(|e| e.to_string())?;
        if let Some(path) = local {
            if let Some(expected) = component["sha256"].as_str() {
                self.verify(meter, file, &path, expected, meter.verify)?;
            }
            return Ok(Some(path));
        }
        let url = component["url"]
            .as_str()
            .ok_or_else(|| format!("{file}: model unavailable"))?;
        if !download {
            return Ok(None);
        }
        if self.offline.load(Ordering::Relaxed) {
            return Err(format!("{file}: not in the model dir and --offline is set"));
        }
        let root = self.dirs.first().ok_or("model dir missing")?;
        let path = crate::models::model_path(root, file).map_err(|e| e.to_string())?;
        let parent = path.parent().unwrap_or(Path::new("."));
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        let lock_path = crate::models::lock_path(&path);
        let lock = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&lock_path)
            .map_err(|e| e.to_string())?;
        loop {
            match lock.try_lock() {
                Ok(()) => break,
                Err(std::fs::TryLockError::WouldBlock) => {
                    self.report(meter, Transfer::Wait)?;
                    std::thread::sleep(Duration::from_millis(200));
                }
                Err(std::fs::TryLockError::Error(error)) => return Err(error.to_string()),
            }
        }
        if path.is_file() {
            drop(lock);
            return self.locate(meter, name, component, download);
        }
        let part = crate::models::partial_path(&path);
        let (etag, source) = crate::models::partial_record(&part, url);
        let mut temp = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&part)
            .map_err(|e| e.to_string())?;
        let partial = super::downloads::Partial {
            etag: etag.as_deref(),
            source: source.as_deref(),
            save: &mut |etag, source| crate::models::write_partial_record(&part, url, etag, source),
        };
        let info = |text: String| self.write_log(meter.id, meter.seq, Some(Level::Info), &text);
        info(format!(
            "Downloading {name} from {}\n",
            super::downloads::redacted(url)
        ));
        super::downloads::fetch(
            url,
            &mut temp,
            component["sha256"].as_str(),
            partial,
            |event| match event {
                super::downloads::Event::Check => self.report(meter, Transfer::Check),
                super::downloads::Event::Hashed(done) => {
                    self.report(meter, Transfer::Count(done, None))
                }
                super::downloads::Event::Received(done, total) => {
                    self.report(meter, Transfer::Count(done, total))
                }
                super::downloads::Event::Resumed(from) => {
                    info(format!("Resuming {name} at {from} bytes\n"));
                    Ok(())
                }
            },
        )?;
        let size = temp.metadata().map(|m| m.len()).unwrap_or_default();
        drop(temp);
        crate::models::remove_partial_record(&part);
        let temp = tempfile::TempPath::try_from_path(&part).map_err(|e| e.to_string())?;
        match temp.persist_noclobber(&path) {
            Ok(()) => {}
            Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists && path.is_file() => {
                drop(e.path);
                drop(lock);
                return self.locate(meter, name, component, download);
            }
            Err(e) => {
                let _ = e.path.keep();
                return Err(e.error.to_string());
            }
        }
        if let Some(expected) = component["sha256"].as_str() {
            let _ = crate::models::write_record(&path, expected);
        }
        let _ = std::fs::remove_file(&lock_path);
        drop(lock);
        info(format!("Downloaded {name} ({size} bytes)\n"));
        Ok(Some(path))
    }

    fn verify(
        &self,
        meter: &Meter,
        file: &str,
        path: &Path,
        expected: &str,
        rehash: bool,
    ) -> Result<(), String> {
        let record = match rehash {
            true => Record::Stale,
            false => crate::models::read_record(path).map_err(|e| format!("{file}: {e}"))?,
        };
        let digest = match record {
            Record::Missing => return Ok(()),
            Record::Current(digest) => digest,
            Record::Stale => crate::models::rehash(path, |done, total| {
                self.report(meter, Transfer::Count(done, Some(total)))
            })
            .map_err(|e| format!("{file}: {e}"))?,
        };
        if !digest.eq_ignore_ascii_case(expected) {
            return Err(format!("{file}: SHA-256 mismatch"));
        }
        Ok(())
    }

    fn report(&self, meter: &Meter, transfer: Transfer) -> Result<(), String> {
        let mut state = self.state.lock().unwrap();
        let Some(j) = state.proceed(meter.id, meter.seq) else {
            return Err("cancelled".into());
        };
        let Tracker::Bytes(bytes) = &mut j.tracker else {
            return Ok(());
        };
        let mut changed = false;
        for (index, size) in meter.sizes.into_iter().flat_map(mpsc::Receiver::try_iter) {
            changed |= bytes.size(index, size);
        }
        if let Some(index) = meter.index {
            changed |= match transfer {
                Transfer::Check => false,
                Transfer::Wait => bytes.wait(),
                Transfer::Count(done, total) => bytes.count(index, done, total),
            };
        }
        if changed && j.touch() {
            self.notify_changed();
        }
        Ok(())
    }
}

#[test]
fn statuses_match_the_job_schema() {
    let statuses: Vec<_> = Status::ALL.iter().map(|status| status.as_str()).collect();
    let schema = &crate::openapi::openapi()["components"]["schemas"]["JobStatus"];
    assert_eq!(schema["enum"], json!(statuses));
}

#[test]
fn session_release_keeps_job_state_accessible() {
    use std::sync::mpsc::{self, Sender};

    struct BlockingDrop(Sender<Sender<()>>);

    impl Session for BlockingDrop {
        fn generate(
            &mut self,
            _: &Value,
            _: &mut dyn FnMut(&str, i64, i64) -> bool,
        ) -> Result<Vec<Artifact>, Error> {
            Ok(Vec::new())
        }
    }

    impl Drop for BlockingDrop {
        fn drop(&mut self) {
            let (release, wait) = mpsc::channel();
            if self.0.send(release).is_ok() {
                let _ = wait.recv();
            }
        }
    }

    let timeout = Duration::from_secs(5);
    let dir = tempfile::tempdir().unwrap();
    for file in ["first", "second"] {
        std::fs::write(dir.path().join(file), []).unwrap();
    }
    let (release_started, releases) = mpsc::channel();
    let (jobs, worker) = Jobs::spawn(
        vec![dir.path().into()],
        "cpu".into(),
        Vec::new(),
        true,
        Injected(move |_: &str, _: &Paths, _: &str| -> LoadedSession {
            Ok(Box::new(BlockingDrop(release_started.clone())))
        }),
    );
    let submit = |file: &str| {
        let component = json!({"file":file});
        jobs.submit(
            file,
            json!({"kind":"krea2/image.generate",
                "components":{"diffusionModel":component,"llm":component,"vae":component},
                "inputs":{"width":256,"height":256,"prompt":"test"},"params":{"seed":1}}),
        )
        .unwrap();
    };
    let wait_for_success = |id: &str| {
        let mut info = jobs.get(id, None, 0).unwrap();
        while info["status"] != "succeeded" {
            assert_ne!(info["status"], "failed");
            let revision = info["revision"].as_u64();
            info = jobs.get(id, revision, timeout.as_millis() as u64).unwrap();
            assert_ne!(info["revision"].as_u64(), revision);
        }
    };
    let inspect = || {
        let (send, recv) = mpsc::channel();
        let jobs = jobs.clone();
        std::thread::spawn(move || {
            let loaded = jobs.loaded();
            let status = jobs.get("second", None, 0).unwrap()["status"].clone();
            let state = jobs.state.lock().unwrap();
            let _ = send.send((loaded, status, state.unloaded == state.unload));
        });
        recv.recv_timeout(timeout).unwrap()
    };

    submit("first");
    wait_for_success("first");
    submit("second");
    let release = releases.recv_timeout(timeout).unwrap();
    assert_eq!(inspect(), (Value::Null, json!("loading"), true));
    release.send(()).unwrap();
    wait_for_success("second");

    let unload = {
        let jobs = jobs.clone();
        std::thread::spawn(move || jobs.unload())
    };
    let release = releases.recv_timeout(timeout).unwrap();
    assert_eq!(inspect(), (Value::Null, json!("succeeded"), false));
    release.send(()).unwrap();
    unload.join().unwrap().unwrap();
    assert_eq!(inspect(), (Value::Null, json!("succeeded"), true));

    jobs.stop();
    worker.join().unwrap();
}

#[test]
fn offline_locate_never_downloads() {
    let dir = tempfile::tempdir().unwrap();
    let jobs = Jobs {
        dirs: vec![dir.path().into()],
        download_hosts: vec!["127.0.0.1".into()],
        offline: AtomicBool::new(true),
        weights: true,
        state: Mutex::default(),
        changed: Condvar::new(),
        ttl: AtomicU64::new(0),
    };
    let component = json!({"file": "127.0.0.1/model.gguf", "url": "http://127.0.0.1:9/model.gguf"});
    let meter = Meter {
        id: "job",
        seq: 0,
        index: None,
        sizes: None,
        verify: false,
    };
    let error = jobs.locate(&meter, "model", &component, true).unwrap_err();
    assert!(error.contains("--offline"), "{error}");
    assert!(!dir.path().join("127.0.0.1").exists());
}

#[test]
fn drama_queue_prioritizes_only_jobs_that_can_reuse_the_speech_session() {
    let dir = tempfile::tempdir().unwrap();
    for file in ["older.gguf", "speech.gguf", "asr.gguf"] {
        std::fs::write(dir.path().join(file), []).unwrap();
    }
    let jobs = Jobs {
        dirs: vec![dir.path().into()],
        download_hosts: Vec::new(),
        offline: AtomicBool::new(false),
        weights: true,
        state: Mutex::default(),
        changed: Condvar::new(),
        ttl: AtomicU64::new(0),
    };
    let uploads = super::uploads::Uploads::new().unwrap();
    let mut wav = Vec::new();
    std::io::Read::read_to_end(
        &mut crate::output::pcm_wav(
            &mut crate::output::OutputWriter::new().unwrap(),
            1,
            16000,
            &[0.0; 16],
        )
        .unwrap()
        .reader()
        .unwrap(),
        &mut wav,
    )
    .unwrap();
    let upload = format!("sha256:{:x}", Sha256::digest(&wav));
    uploads.put(&upload, "audio/wav", wav.as_slice()).unwrap();
    let mut body = json!({
        "kind":"fish_drama3/audio.speech",
        "components":{"model":{"file":"older.gguf"}},
        "inputs":{"prompt":"Hello."}, "params":{}
    });
    jobs.submit("older", body.clone()).unwrap();
    body["components"]["model"]["file"] = json!("speech.gguf");
    body["components"]["asr"] = json!({"file":"asr.gguf"});
    body["inputs"]["audios"] = json!([{"upload":upload}]);
    jobs.submit_with_uploads("transcribe", body.clone(), Some(&uploads))
        .unwrap();
    body["inputs"]["referenceText"] = json!("Good morning.");
    jobs.submit_with_uploads("reuse", body, Some(&uploads))
        .unwrap();

    let mut state = jobs.state.lock().unwrap();
    state.loaded = Some(Loaded {
        config: state.jobs["transcribe"].config.clone(),
        family: "fish_drama3".into(),
        variant: None,
    });
    assert_eq!(state.jobs["transcribe"].config, state.jobs["reuse"].config);
    assert_eq!(state.queue(), ["reuse", "older", "transcribe"]);
}

#[test]
fn integral_floats_are_submitted_as_integers() {
    assert_eq!(
        integral_numbers(json!({"steps":8.0,"cfgScale":4.5,"frames":[{"frame":2.0}],"big":1e300})),
        json!({"steps":8,"cfgScale":4.5,"frames":[{"frame":2}],"big":1e300})
    );
}

use crate::error::{Code, Error};
use crate::joblog::{JobLog, Level};
use crate::operations::{FETCH, integral_numbers, lookup, rules, validate_with};
use crate::session::Session;
use job::{Job, Status, Tracker, now};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};
use weights::model_files;
use worker::{Engine, Injected, Native};

mod job;
#[cfg(test)]
mod tests;
mod weights;
mod worker;

fn missing() -> Error {
    Error::new(Code::NotFound, "job or output not found")
}
fn conflict() -> Error {
    Error::new(Code::JobConflict, "job conflict")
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
    fn busy(&self) -> bool {
        self.jobs.values().any(|job| !job.status.terminal())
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

    fn new(dirs: Vec<PathBuf>, download_hosts: Vec<String>, weights: bool) -> Self {
        Self {
            state: Mutex::default(),
            changed: Condvar::new(),
            dirs,
            download_hosts,
            offline: AtomicBool::new(false),
            weights,
            ttl: AtomicU64::new(DEFAULT_TTL.as_millis() as u64),
        }
    }

    fn spawn(
        dirs: Vec<PathBuf>,
        backend: String,
        download_hosts: Vec<String>,
        weights: bool,
        engine: impl Engine,
    ) -> (Arc<Self>, std::thread::JoinHandle<()>) {
        let jobs = Arc::new(Self::new(dirs, download_hosts, weights));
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
        let mut resolved = validate_with(&body, &self.dirs, hosts)?;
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
            if family == "minimax_h3" && rules::h3_takes_references(variant) {
                rules::check_videos(&request)?;
            }
            super::media::check_vorbis(&request)?;
            super::media::check_audio(&request)?;
            rules::resolve_frames(&mut request)?;
            resolved["formats"] = request["formats"].clone();
            let upscale_factor = rules::upscale_factor(family, &request, media.video_size)?;
            rules::check_output_size(family, &request, media.image_size, media.video_size)?;
            rules::check_video_masks(&request, media.video_size, media.mask_size)?;
            rules::check_images(family, &request, &media.image_sizes)?;
            (family, variant, media, upscale_factor)
        };
        fn weight(c: &Value) -> (&Value, Option<String>) {
            (
                &c["file"],
                c["sha256"].as_str().map(str::to_ascii_lowercase),
            )
        }
        let prepares = |key: &String| rules::prepares_request(family, key);
        let components = request["components"].as_object().unwrap();
        let files: Vec<_> = components
            .iter()
            .filter(|(key, _)| !prepares(key))
            .map(|(k, c)| {
                let loras = c["loras"].as_array().map(|l| {
                    l.iter()
                        .map(|l| (weight(l), &l["strength"]))
                        .collect::<Vec<_>>()
                });
                (k, weight(c), loras)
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
        if state.stop {
            return Err(Error::stopping());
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
        let mut uploads = super::media::Retained::default();
        if !j.status.terminal() {
            j.log.end();
            uploads = j.change(Status::Cancelled);
        }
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
    /// Whether a job is queued or running, and the number of jobs ever submitted.
    pub fn activity(&self) -> (bool, u64) {
        let state = self.state.lock().unwrap();
        (State::busy(&state), state.seq)
    }

    /// Stops unless a job was submitted after the `submitted`th or is still queued or running.
    pub fn stop_if_idle(&self, submitted: u64) -> bool {
        let state = self.state.lock().unwrap();
        if State::busy(&state) || state.seq != submitted {
            return false;
        }
        self.stop_locked(state);
        true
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
            let mut changed = !removed.is_empty();
            for job in state.jobs.values_mut() {
                if job.flush_at().is_some_and(|at| at <= now) {
                    job.bump();
                    changed = true;
                }
            }
            if changed {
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
        self.stop_locked(self.state.lock().unwrap());
    }

    fn stop_locked(&self, mut state: std::sync::MutexGuard<State>) {
        state.stop = true;
        state
            .jobs
            .values()
            .for_each(|job| job.waiters.notify_waiters());
        drop(state);
        self.notify_changed();
    }
}

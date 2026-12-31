use crate::error::{Code, Error};
use crate::joblog::Level;
use crate::operations::integral_numbers;
use crate::session::Session;
pub use job::is_terminal;
use job::{Job, Outcome, Stage, StatusName};
use request::Prepared;
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{
        Arc, Condvar, Mutex, MutexGuard,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};
use worker::{Engine, Injected, Native};

mod job;
mod request;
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
    /// What a change let go of, dropped once unlocked, since it may hold files.
    released: Vec<Box<dyn Send>>,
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
            .filter(|(_, j)| j.is(Stage::Queued))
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
        self.jobs.values().any(|job| job.finished().is_none())
    }

    fn unfinished(&mut self, id: &str, seq: u64) -> Option<&mut Job> {
        self.jobs
            .get_mut(id)
            .filter(|j| j.seq == seq && j.finished().is_none())
    }
    fn proceed(&mut self, id: &str, seq: u64) -> Option<&mut Job> {
        if self.stop {
            return None;
        }
        self.unfinished(id, seq)
    }
    /// Finishes a job unless it already has.
    fn finish(&mut self, id: &str, outcome: Outcome) {
        match self.jobs.get_mut(id) {
            Some(job) if job.finished().is_none() => {
                self.released.push(Box::new(job.finish(outcome)));
            }
            _ => self.released.push(Box::new(outcome)),
        }
    }
    /// Finishes the job a thread worked on, unless it has finished meanwhile.
    fn finish_run(&mut self, id: &str, seq: u64, outcome: Outcome) {
        if self.unfinished(id, seq).is_some() {
            self.finish(id, outcome);
        } else {
            self.released.push(Box::new(outcome));
        }
    }
    fn remove(&mut self, id: &str) {
        if let Some(job) = self.jobs.remove(id) {
            job.wake();
            self.released.push(Box::new(job));
        }
    }
    fn stop(&mut self) {
        self.stop = true;
        self.jobs.values().for_each(Job::wake);
    }
    /// Removes the expired jobs and flushes the revisions due. Returns whether anything changed.
    fn expire(&mut self, now: Instant) -> bool {
        let expired: Vec<_> = self
            .jobs
            .iter()
            .filter(|(_, job)| job.expires().is_some_and(|at| at <= now))
            .map(|(id, _)| id.clone())
            .collect();
        expired.iter().for_each(|id| self.remove(id));
        let mut changed = !expired.is_empty();
        for job in self.jobs.values_mut() {
            if job.flush_at().is_some_and(|at| at <= now) {
                job.bump();
                changed = true;
            }
        }
        changed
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
        let request = Prepared::new(&body, &self.dirs, hosts, uploads)?;
        let needs_download =
            self.weights && (request.fetch || weights::missing(&self.dirs, &request.request)?);
        let mut state = self.state.lock().unwrap();
        if let Some(result) = existing(&state) {
            return result;
        }
        if state.stop {
            return Err(Error::stopping());
        }
        let upload_entries = uploads
            .filter(|_| !request.uploads.is_empty())
            .map(|store| store.lock_current(&request.uploads))
            .transpose()
            .map_err(super::media::missing)?;
        state.seq += 1;
        let fetch = request.fetch;
        let ttl = Duration::from_millis(self.ttl.load(Ordering::Relaxed));
        let stage = if needs_download {
            Stage::Downloading
        } else {
            Stage::Queued
        };
        let job = Job::new(id, body, request, stage, state.seq, ttl);
        state.jobs.insert(id.into(), job);
        drop(upload_entries);
        if fetch && !needs_download {
            state.finish(id, Outcome::done());
        }
        state.positions();
        let job = state.jobs[id].info();
        self.publish(state);
        Ok(Submission { created: true, job })
    }

    pub fn list(&self, statuses: Option<&str>) -> Result<Value, Error> {
        let filter = statuses
            .map(|statuses| {
                statuses
                    .split(',')
                    .map(|name| {
                        StatusName::ALL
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
            .filter(|job| {
                filter
                    .as_ref()
                    .is_none_or(|f| f.contains(&job.status.name()))
            })
            .collect();
        jobs.sort_by_key(|job| job.seq);
        let jobs: Vec<_> = jobs.into_iter().map(Job::summary).collect();
        Ok(json!({ "jobs": jobs }))
    }

    /// Applies `change` to the state and publishes it.
    fn update<T>(&self, change: impl FnOnce(&mut State) -> T) -> T {
        let mut state = self.state.lock().unwrap();
        let result = change(&mut state);
        self.publish(state);
        result
    }

    /// Unlocks a changed state: renumbers the queue, wakes the threads and drops what was released.
    fn publish(&self, mut state: MutexGuard<State>) {
        state.positions();
        let released = std::mem::take(&mut state.released);
        self.changed.notify_all();
        drop(state);
        drop(released);
    }

    /// Applies `change`, which returns whether it changed the fraction or the log, to a job.
    /// Returns whether the job goes on.
    fn progress(&self, id: &str, seq: u64, change: impl FnOnce(&mut Job) -> bool) -> bool {
        let mut state = self.state.lock().unwrap();
        let Some(job) = state.proceed(id, seq) else {
            return false;
        };
        if change(job) && job.touch() {
            self.changed.notify_all();
        }
        true
    }

    fn info(&self, id: &str) -> Result<Value, Error> {
        let state = self.state.lock().unwrap();
        state.jobs.get(id).map(Job::info).ok_or_else(missing)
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
                return self.info(id);
            }
        }
    }

    /// `wait` for a thread outside an async runtime.
    pub fn get(&self, id: &str, since: Option<u64>, wait: u64) -> Result<Value, Error> {
        if since.is_none() || wait == 0 {
            return self.info(id);
        }
        tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()?
            .block_on(self.wait(id, since, wait))
    }

    pub fn cancel(&self, id: &str) -> Result<Value, Error> {
        self.update(|state| {
            state.finish(id, Outcome::Cancelled);
            state.jobs.get(id).map(Job::info).ok_or_else(missing)
        })
    }

    pub fn delete(&self, id: &str) -> Result<(), Error> {
        self.update(|state| {
            let job = state.jobs.get(id).ok_or_else(missing)?;
            if job.finished().is_none() {
                return Err(conflict());
            }
            state.remove(id);
            Ok(())
        })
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
            .artifacts()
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
            self.changed.notify_all();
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
        let epoch = self.update(|state| {
            if state.active.is_some() {
                return Err(conflict());
            }
            state.unload += 1;
            Ok(state.unload)
        })?;
        let state = self.state.lock().unwrap();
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
        self.update(|state| {
            let idle = !state.busy() && state.seq == submitted;
            if idle {
                state.stop();
            }
            idle
        })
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
            if state.expire(now) {
                self.publish(state);
                state = self.state.lock().unwrap();
                continue;
            }
            let next = state
                .jobs
                .values()
                .flat_map(|job| [job.expires(), job.flush_at()])
                .flatten()
                .min();
            let timeout = next.map_or(DEFAULT_TTL, |at| at.saturating_duration_since(now));
            state = self.changed.wait_timeout(state, timeout).unwrap().0;
        }
    }

    pub fn stop(&self) {
        self.update(State::stop);
    }
}

use super::job::Status;
use super::job::Tracker;
use super::weights::{self, Meter, Stamps, model_files};
use super::{Jobs, Loaded, LoadedSession, Paths};
use crate::{
    error::{Code, Error},
    joblog::Level,
    operations::rules,
    output::Artifact,
    server::{
        media::Retained,
        progress::{Bytes, Count},
    },
    session::Session,
};
use serde_json::Value;

pub(super) trait Engine: Send + 'static {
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

pub(super) struct Native;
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

pub(super) struct Injected<F>(pub(super) F);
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
    _uploads: Retained,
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

impl Jobs {
    pub(super) fn work(&self, backend: &str, engine: impl Engine) {
        let mut session: Option<Box<dyn Session>> = None;
        let mut stamps = Stamps::new();
        while let Some(mut task) = self.next(&mut session) {
            let (id, seq) = (task.id.clone(), task.seq);
            let sink = |level: Option<Level>, text: &str| self.write_log(&id, seq, level, text);
            let outcome = crate::joblog::capture(&sink, || {
                self.run(&mut task, &mut session, &mut stamps, &engine, backend)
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
        let located = files
            .iter()
            .map(|(_, component)| self.locate(component))
            .collect::<Result<Vec<_>, _>>()?;
        let counts: Vec<_> = located
            .iter()
            .flatten()
            .filter(|local| local.stale())
            .map(|local| Count {
                done: 0,
                total: Some(local.size),
            })
            .collect();
        if !counts.is_empty() {
            self.track(&task.id, task.seq, Bytes::new(counts), None);
        }
        let mut paths = Paths::new();
        let mut index = 0;
        for ((name, component), local) in files.into_iter().zip(located) {
            let Some(local) = local else {
                weights::url(component)?;
                return Ok(None);
            };
            let meter = Meter {
                id: &task.id,
                seq: task.seq,
                index,
            };
            self.verify(&meter, component, &local, false)?;
            index += usize::from(local.stale());
            paths.insert(name, local.path);
        }
        Ok(Some(paths))
    }

    fn run(
        &self,
        task: &mut Task,
        session: &mut Option<Box<dyn Session>>,
        stamps: &mut Stamps,
        engine: &impl Engine,
        backend: &str,
    ) -> Outcome {
        let paths = match self.paths(task) {
            Ok(None) => return Outcome::Download,
            Ok(Some(paths)) => paths,
            Err(error) => return Outcome::Finished(Err(error)),
        };
        let current = match weights::stamps(&paths, task.request["family"].as_str().unwrap()) {
            Ok(stamps) => stamps,
            Err(error) => return Outcome::Finished(Err(error)),
        };
        if session.is_some() && (task.reload || current != *stamps) {
            self.release(session);
            log_device_memory(backend, "after_drop");
        }
        *stamps = current;
        Outcome::Finished(self.run_on_session(task, &paths, session, engine, backend))
    }

    fn run_on_session(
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
        let result = self.run_prepared(task, paths, session, engine, backend);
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
            "Retrying the job with a fresh session after out of memory.\n",
        );
        self.release(session);
        log_device_memory(backend, "after_drop");
        self.run_prepared(task, paths, session, engine, backend)
    }

    fn run_prepared(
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
        let files = session.run(&task.request, &mut progress)?;
        crate::output::apply_formats(&task.request, files, &mut progress)
    }

    fn finish(&self, task: &Task, outcome: Outcome) {
        let outcome = match outcome {
            Outcome::Finished(Ok(files)) => {
                let fps = rules::output_fps(&task.request);
                Some(
                    crate::output::describe(&task.id, &files, fps.as_ref())
                        .map(|outputs| (files, outputs)),
                )
            }
            Outcome::Finished(Err(error)) => Some(Err(error)),
            Outcome::Download => None,
        };
        let mut uploads = Retained::default();
        let mut state = self.state.lock().unwrap();
        if let Some(j) = state.unfinished(&task.id, task.seq) {
            j.log.end();
            uploads = match outcome {
                None => j.change(Status::Downloading),
                Some(Ok((files, outputs))) => {
                    j.outputs = outputs;
                    j.artifacts = files;
                    j.change(Status::Succeeded)
                }
                Some(Err(error)) => j.fail(error),
            };
        }
        state.active = None;
        state.positions();
        self.notify_changed();
        drop(state);
        drop(uploads);
    }
}

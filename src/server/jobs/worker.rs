use super::job::{Outcome, Stage, Tracker};
use super::weights::{self, Local, Meter, Stamps, model_files};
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

enum Run {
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
        self.update(|state| state.loaded = None);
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
                self.update(|state| state.unloaded = state.unload);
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
            state.jobs.get_mut(&task.id).unwrap().enter(Stage::Loading);
            self.publish(state);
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
            let stale = local.as_ref().is_some_and(Local::stale);
            // Hashing the files before takes long enough for this one to change.
            let local = if index > 0 {
                self.locate(component)?
            } else {
                local
            };
            let Some(local) = local else {
                weights::url(component)?;
                return Ok(None);
            };
            let meter = Meter {
                id: &task.id,
                seq: task.seq,
                index,
            };
            paths.insert(name, self.verify(&meter, component, local, false)?);
            index += usize::from(stale);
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
    ) -> Run {
        let paths = match self.paths(task) {
            Ok(None) => return Run::Download,
            Ok(Some(paths)) => paths,
            Err(error) => return Run::Finished(Err(error)),
        };
        let current = match weights::stamps(&paths, task.request["family"].as_str().unwrap()) {
            Ok(stamps) => stamps,
            Err(error) => return Run::Finished(Err(error)),
        };
        if session.is_some() && (task.reload || current != *stamps) {
            self.release(session);
            log_device_memory(backend, "after_drop");
        }
        *stamps = current;
        Run::Finished(self.run_on_session(task, &paths, session, engine, backend))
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

        self.update(|state| {
            let job = state.proceed(id, seq).ok_or_else(Error::cancelled)?;
            job.enter(Stage::Loading);
            Ok::<_, Error>(())
        })?;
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
        self.update(|state| {
            state.loaded = Some(Loaded {
                config: task.config.clone(),
                family: task.request["family"].as_str().unwrap().to_owned(),
                variant: task.request["variant"].as_str().map(str::to_owned),
            });
            let job = state.proceed(id, seq).ok_or_else(Error::cancelled)?;
            job.enter(Stage::Running);
            Ok::<_, Error>(())
        })?;
        let mut progress = |stage: &str, completed, total| {
            self.progress(id, seq, |job| {
                let Tracker::Segments(segments) = &mut job.tracker else {
                    return false;
                };
                let (changed, segment) = segments.update(stage, completed, total);
                let logged = segment.is_some_and(|line| job.log.write(Some(Level::Debug), &line));
                changed || logged
            })
        };
        let files = session.run(&task.request, &mut progress)?;
        crate::output::apply_formats(&task.request, files, &mut progress)
    }

    fn finish(&self, task: &Task, run: Run) {
        let outcome = match run {
            Run::Finished(Ok(artifacts)) => {
                let fps = rules::output_fps(&task.request);
                match crate::output::describe(&task.id, &artifacts, fps.as_ref()) {
                    Ok(outputs) => Some(Outcome::Succeeded { outputs, artifacts }),
                    Err(error) => Some(Outcome::Failed(error)),
                }
            }
            Run::Finished(Err(error)) => Some(Outcome::Failed(error)),
            Run::Download => None,
        };
        self.update(|state| {
            state.active = None;
            if let Some(outcome) = outcome {
                state.finish_run(&task.id, task.seq, outcome);
            } else if let Some(job) = state.unfinished(&task.id, task.seq) {
                job.log.end();
                job.enter(Stage::Downloading);
            }
        });
    }
}

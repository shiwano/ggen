use super::{
    Jobs, Paths,
    job::{Status, Tracker},
};
use crate::error::Error;
use crate::joblog::Level;
use crate::models::{Record, find_model, read_record};
use crate::server::{
    downloads,
    media::Retained,
    progress::{Bytes, Count},
};
use serde_json::Value;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::Duration,
};

/// The sizes of a download's files as they arrive; dropping it stops asking for more.
pub(super) struct Sizes {
    sizes: mpsc::Receiver<(usize, u64)>,
    done: Arc<AtomicBool>,
}
impl Drop for Sizes {
    fn drop(&mut self) {
        self.done.store(true, Ordering::Relaxed);
    }
}

/// Where a file's bytes count in the job's fraction.
pub(super) struct Meter<'a> {
    pub id: &'a str,
    pub seq: u64,
    pub index: usize,
}

pub(super) enum Step {
    Check,
    Wait,
    Count(u64, Option<u64>),
}

/// A model file in the model dirs.
pub(super) struct Local {
    pub path: PathBuf,
    pub size: u64,
    /// What is known of its SHA-256, when the component gives one.
    record: Option<Record>,
}
impl Local {
    /// Whether the file has to be hashed.
    pub fn stale(&self) -> bool {
        matches!(self.record, Some(Record::Missing | Record::Stale))
    }
}

pub(super) type Stamps = HashMap<String, (PathBuf, u64, std::time::SystemTime)>;

pub(super) fn model_files(components: &Value) -> Vec<(String, &Value)> {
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

fn file(component: &Value) -> &str {
    component["file"].as_str().unwrap()
}

/// Whether a file of the request is in none of `dirs`.
pub(super) fn missing(dirs: &[PathBuf], request: &Value) -> Result<bool, Error> {
    for (_, component) in model_files(&request["components"]) {
        if find_model(dirs, file(component))?.is_none() {
            return Ok(true);
        }
    }
    Ok(false)
}

pub(super) fn url(component: &Value) -> Result<&str, Error> {
    component["url"]
        .as_str()
        .ok_or_else(|| Error::unavailable("model unavailable").about(file(component)))
}

impl Jobs {
    pub(super) fn download(&self) {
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
            self.start_download(&id, seq, &files, verify);
            let result = files
                .iter()
                .enumerate()
                .try_for_each(|(index, (name, component))| {
                    let meter = Meter {
                        id: &id,
                        seq,
                        index,
                    };
                    let path = self.obtain(&meter, name, component, verify)?;
                    if let Ok(size) = std::fs::metadata(path).map(|m| m.len()) {
                        let _ = self.report(&meter, Step::Count(size, Some(size)));
                    }
                    Ok::<_, Error>(())
                })
                .map_err(|e| e.about(request["family"].as_str().unwrap_or_default()));
            let mut uploads = Retained::default();
            state = self.state.lock().unwrap();
            if let Some(j) = state.unfinished(&id, seq) {
                match result {
                    Ok(()) if j.fetch => uploads = j.change(Status::Succeeded),
                    Ok(()) => uploads = j.change(Status::Queued),
                    Err(error) => uploads = j.fail(error),
                }
            }
            state.positions();
            self.notify_changed();
            drop(state);
            drop(uploads);
        }
    }

    pub(super) fn track(&self, id: &str, seq: u64, bytes: Bytes, sizes: Option<Sizes>) {
        let mut state = self.state.lock().unwrap();
        if let Some(j) = state.proceed(id, seq) {
            j.tracker = Tracker::Bytes(bytes, sizes);
            if j.touch() {
                self.notify_changed();
            }
        }
    }

    /// Tracks the bytes of a job's download, and asks for the size of each missing file.
    fn start_download(&self, id: &str, seq: u64, files: &[(String, &Value)], verify: bool) {
        let mut missing = Vec::new();
        let counts = files
            .iter()
            .enumerate()
            .map(|(index, (_, component))| {
                if let Some(local) = self.locate(component).ok().flatten() {
                    let hashed = local.stale() || (verify && local.record.is_some());
                    return Count {
                        done: if hashed { 0 } else { local.size },
                        total: Some(local.size),
                    };
                }
                if let Some(url) = component["url"].as_str()
                    && !self.offline.load(Ordering::Relaxed)
                {
                    missing.push((index, url.to_owned()));
                }
                Count {
                    done: 0,
                    total: None,
                }
            })
            .collect();
        let sizes = (!missing.is_empty()).then(|| {
            let (send, sizes) = mpsc::channel();
            let done = Arc::new(AtomicBool::new(false));
            let stop = done.clone();
            let _ =
                std::thread::Builder::new().spawn(move || downloads::sizes(missing, send, stop));
            Sizes { sizes, done }
        });
        self.track(id, seq, Bytes::new(counts), sizes);
    }

    pub(super) fn report(&self, meter: &Meter, step: Step) -> Result<(), Error> {
        let mut state = self.state.lock().unwrap();
        let Some(j) = state.proceed(meter.id, meter.seq) else {
            return Err(Error::cancelled());
        };
        let Tracker::Bytes(bytes, sizes) = &mut j.tracker else {
            return Ok(());
        };
        let mut changed = false;
        for (index, size) in sizes.iter().flat_map(|sizes| sizes.sizes.try_iter()) {
            changed |= bytes.size(index, size);
        }
        changed |= match step {
            Step::Check => false,
            Step::Wait => bytes.wait(),
            Step::Count(done, total) => bytes.count(meter.index, done, total),
        };
        if changed && j.touch() {
            self.notify_changed();
        }
        Ok(())
    }

    pub(super) fn locate(&self, component: &Value) -> Result<Option<Local>, Error> {
        let file = file(component);
        let Some(path) = find_model(&self.dirs, file)? else {
            return Ok(None);
        };
        let record = component["sha256"]
            .as_str()
            .map(|_| read_record(&path))
            .transpose()
            .map_err(|e| Error::from(e).about(file))?;
        Ok(Some(Local {
            size: std::fs::metadata(&path)?.len(),
            path,
            record,
        }))
    }

    /// The component's file, verified, after downloading it unless it is in the model dirs.
    pub(super) fn obtain(
        &self,
        meter: &Meter,
        name: &str,
        component: &Value,
        rehash: bool,
    ) -> Result<PathBuf, Error> {
        match self.locate(component)? {
            Some(local) => {
                self.verify(meter, component, &local, rehash)?;
                Ok(local.path)
            }
            None => self.fetch(meter, name, component, rehash),
        }
    }

    fn fetch(
        &self,
        meter: &Meter,
        name: &str,
        component: &Value,
        rehash: bool,
    ) -> Result<PathBuf, Error> {
        let file = file(component);
        let url = url(component)?;
        if self.offline.load(Ordering::Relaxed) {
            return Err(Error::unavailable(format!(
                "{file}: not in the model dir and --offline is set"
            )));
        }
        let root = self
            .dirs
            .first()
            .ok_or_else(|| Error::unavailable("model dir missing"))?;
        let path = crate::models::model_path(root, file)?;
        let parent = path.parent().unwrap_or(Path::new("."));
        std::fs::create_dir_all(parent)?;
        let lock = crate::models::DownloadLock::acquire(&path, || {
            self.report(meter, Step::Wait)?;
            std::thread::sleep(Duration::from_millis(200));
            Ok(())
        })?;
        if path.is_file() {
            drop(lock);
            return self.obtain(meter, name, component, rehash);
        }
        let part = crate::models::partial_path(&path);
        let (etag, source) = crate::models::partial_record(&part, url);
        let mut temp = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&part)?;
        let partial = downloads::Partial {
            etag: etag.as_deref(),
            source: source.as_deref(),
            save: &mut |etag, source| crate::models::write_partial_record(&part, url, etag, source),
        };
        let info = |text: String| self.write_log(meter.id, meter.seq, Some(Level::Info), &text);
        info(format!(
            "Downloading {name} from {}\n",
            downloads::redacted(url)
        ));
        downloads::fetch(
            url,
            &mut temp,
            component["sha256"].as_str(),
            partial,
            |event| match event {
                downloads::Event::Check => self.report(meter, Step::Check),
                downloads::Event::Hashed(done) => self.report(meter, Step::Count(done, None)),
                downloads::Event::Received(done, total) => {
                    self.report(meter, Step::Count(done, total))
                }
                downloads::Event::Resumed(from) => {
                    info(format!("Resuming {name} at {from} bytes\n"));
                    Ok(())
                }
            },
        )?;
        let size = temp.metadata().map(|m| m.len()).unwrap_or_default();
        drop(temp);
        crate::models::remove_partial_record(&part);
        let temp = tempfile::TempPath::try_from_path(&part)?;
        match temp.persist_noclobber(&path) {
            Ok(()) => {}
            Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists && path.is_file() => {
                drop(e.path);
                drop(lock);
                return self.obtain(meter, name, component, rehash);
            }
            Err(e) => {
                let _ = e.path.keep();
                return Err(e.error.into());
            }
        }
        if let Some(expected) = component["sha256"].as_str() {
            let _ = crate::models::write_record(&path, expected);
        }
        drop(lock);
        info(format!("Downloaded {name} ({size} bytes)\n"));
        Ok(path)
    }

    pub(super) fn verify(
        &self,
        meter: &Meter,
        component: &Value,
        local: &Local,
        rehash: bool,
    ) -> Result<(), Error> {
        let Some(expected) = component["sha256"].as_str() else {
            return Ok(());
        };
        let file = file(component);
        let recorded = match &local.record {
            _ if rehash => None,
            Some(Record::Current(digest)) => Some(digest.clone()),
            // Hashing another component may have recorded the same file since.
            _ => match read_record(&local.path).map_err(|e| Error::from(e).about(file))? {
                Record::Current(digest) => Some(digest),
                Record::Missing | Record::Stale => None,
            },
        };
        let digest = match recorded {
            Some(digest) => digest,
            None => crate::models::rehash(&local.path, |done, total| {
                self.report(meter, Step::Count(done, Some(total)))
            })
            .map_err(|e| e.about(file))?,
        };
        if !digest.eq_ignore_ascii_case(expected) {
            return Err(Error::unavailable(format!("{file}: SHA-256 mismatch")));
        }
        Ok(())
    }
}

pub(super) fn stamps(paths: &Paths, family: &str) -> Result<Stamps, Error> {
    paths
        .iter()
        .filter(|(name, _)| !crate::operations::rules::prepares_request(family, name))
        .map(|(name, path)| {
            let metadata = path.metadata()?;
            let stamp = (path.clone(), metadata.len(), metadata.modified()?);
            Ok((name.clone(), stamp))
        })
        .collect()
}

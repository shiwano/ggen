use super::{
    Jobs, Paths,
    job::{Status, Tracker},
};
use crate::error::Error;
use crate::joblog::Level;
use crate::models::Record;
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
    pub(super) sizes: mpsc::Receiver<(usize, u64)>,
    pub(super) done: Arc<AtomicBool>,
}
impl Drop for Sizes {
    fn drop(&mut self) {
        self.done.store(true, Ordering::Relaxed);
    }
}

/// Where a file's bytes count in the job's fraction.
pub(super) struct Meter<'a> {
    pub(super) id: &'a str,
    pub(super) seq: u64,
    pub(super) index: Option<usize>,
    pub(super) sizes: Option<&'a mpsc::Receiver<(usize, u64)>>,
    pub(super) verify: bool,
}

pub(super) enum Transfer {
    Check,
    Wait,
    Count(u64, Option<u64>),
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

    pub(super) fn track(&self, id: &str, seq: u64, bytes: Bytes) {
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
            let _ =
                std::thread::Builder::new().spawn(move || downloads::sizes(missing, send, done));
        }
        Sizes { sizes, done }
    }

    fn report(&self, meter: &Meter, transfer: Transfer) -> Result<(), Error> {
        let mut state = self.state.lock().unwrap();
        let Some(j) = state.proceed(meter.id, meter.seq) else {
            return Err(Error::cancelled());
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

    pub(super) fn stale_size(&self, component: &Value) -> Option<u64> {
        component["sha256"].as_str()?;
        let path = crate::models::find_model(&self.dirs, component["file"].as_str()?).ok()??;
        matches!(
            crate::models::read_record(&path),
            Ok(Record::Missing | Record::Stale)
        )
        .then(|| std::fs::metadata(&path).ok().map(|m| m.len()))?
    }

    pub(super) fn resolve(
        &self,
        meter: &Meter,
        name: &str,
        component: &Value,
        download: bool,
    ) -> Result<Option<PathBuf>, Error> {
        let file = component["file"].as_str().unwrap();
        let local = crate::models::find_model(&self.dirs, file)?;
        if let Some(path) = local {
            if let Some(expected) = component["sha256"].as_str() {
                self.verify(meter, file, &path, expected, meter.verify)?;
            }
            return Ok(Some(path));
        }
        let url = component["url"]
            .as_str()
            .ok_or_else(|| Error::unavailable(format!("{file}: model unavailable")))?;
        if !download {
            return Ok(None);
        }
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
            self.report(meter, Transfer::Wait)?;
            std::thread::sleep(Duration::from_millis(200));
            Ok(())
        })?;
        if path.is_file() {
            drop(lock);
            return self.resolve(meter, name, component, download);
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
                downloads::Event::Check => self.report(meter, Transfer::Check),
                downloads::Event::Hashed(done) => self.report(meter, Transfer::Count(done, None)),
                downloads::Event::Received(done, total) => {
                    self.report(meter, Transfer::Count(done, total))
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
                return self.resolve(meter, name, component, download);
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
        Ok(Some(path))
    }

    fn verify(
        &self,
        meter: &Meter,
        file: &str,
        path: &Path,
        expected: &str,
        rehash: bool,
    ) -> Result<(), Error> {
        let named = |e: Error| e.about(file);
        let record = match rehash {
            true => Record::Stale,
            false => crate::models::read_record(path).map_err(|e| named(e.into()))?,
        };
        let digest = match record {
            Record::Current(digest) => digest,
            Record::Missing | Record::Stale => crate::models::rehash(path, |done, total| {
                self.report(meter, Transfer::Count(done, Some(total)))
            })
            .map_err(named)?,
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

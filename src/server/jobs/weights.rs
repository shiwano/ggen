use super::{Jobs, Meter, Transfer};
use crate::error::{Code, Error};
use crate::joblog::Level;
use crate::models::Record;
use crate::server::downloads;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::Duration;

impl Jobs {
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
            Record::Current(digest) => digest,
            Record::Missing | Record::Stale => crate::models::rehash(path, |done, total| {
                self.report(meter, Transfer::Count(done, Some(total)))
            })
            .map_err(|e| format!("{file}: {e}"))?,
        };
        if !digest.eq_ignore_ascii_case(expected) {
            return Err(format!("{file}: SHA-256 mismatch"));
        }
        Ok(())
    }
}

pub(super) fn stamps(paths: &super::Paths, family: &str) -> Result<super::Stamps, Error> {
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

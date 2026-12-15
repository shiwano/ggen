use super::{Jobs, Meter, Transfer};
use crate::error::Error;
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
        let lock_path = crate::models::lock_path(&path);
        let lock = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&lock_path)?;
        loop {
            match lock.try_lock() {
                Ok(()) => break,
                Err(std::fs::TryLockError::WouldBlock) => {
                    self.report(meter, Transfer::Wait)?;
                    std::thread::sleep(Duration::from_millis(200));
                }
                Err(std::fs::TryLockError::Error(error)) => return Err(error.into()),
            }
        }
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
    ) -> Result<(), Error> {
        let named = |e: Error| Error::new(e.code, format!("{file}: {}", e.message));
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

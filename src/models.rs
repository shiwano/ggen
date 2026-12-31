use crate::error::Error;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs::File,
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::Mutex,
    time::UNIX_EPOCH,
};

/// The path of `file` in `root`; an `InvalidInput` error if a link leads outside it.
pub fn model_path(root: &Path, file: &str) -> io::Result<PathBuf> {
    let path = root.join(file);
    let base = match root.canonicalize() {
        Ok(path) => path,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(path),
        Err(e) => return Err(e),
    };
    let mut current = base.clone();
    for part in Path::new(file).components() {
        current.push(part);
        match std::fs::symlink_metadata(&current) {
            Ok(_) => {
                let real = current.canonicalize()?;
                if !real.starts_with(&base) {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        "model outside model dir",
                    ));
                }
                current = real;
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
    }
    Ok(current)
}

pub fn find_model(dirs: &[PathBuf], file: &str) -> io::Result<Option<PathBuf>> {
    for dir in dirs {
        let path = model_path(dir, file)?;
        if path.is_file() {
            return Ok(Some(path));
        }
    }
    Ok(None)
}

/// The stamp and SHA-256 of each file whose record could not be written.
static UNRECORDED: Mutex<Option<HashMap<PathBuf, (Stamp, String)>>> = Mutex::new(None);

pub enum Record {
    Missing,
    Current(String),
    Stale,
}

const RECORD: &str = ".ggen.json";
const PARTIAL: &str = ".ggen-part";
const PARTIAL_RECORD: &str = ".ggen-part.json";
const LOCK: &str = ".ggen-lock";

/// Whether the name is one that ggen gives to a file beside a model file.
pub fn reserved(file: &str) -> bool {
    [RECORD, PARTIAL, PARTIAL_RECORD, LOCK]
        .iter()
        .any(|suffix| file.ends_with(suffix))
}

fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

#[derive(Clone, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct Stamp {
    size: u64,
    mtime_ns: u64,
}

/// What `<file>.ggen.json` holds.
#[derive(Deserialize, Serialize)]
struct FileRecord {
    #[serde(flatten)]
    stamp: Stamp,
    sample: Option<String>,
    sha256: String,
}

/// What `<file>.ggen-part.json` holds.
#[derive(Default, Deserialize, Serialize)]
struct PartialRecord {
    url: String,
    etag: Option<String>,
    source: Option<String>,
}

fn stamp(path: &Path) -> io::Result<Stamp> {
    let metadata = std::fs::metadata(path)?;
    let mtime = metadata
        .modified()?
        .duration_since(UNIX_EPOCH)
        .map_err(io::Error::other)?;
    Ok(Stamp {
        size: metadata.len(),
        mtime_ns: u64::try_from(mtime.as_nanos()).map_err(io::Error::other)?,
    })
}

const SAMPLES: u64 = 16;
const SAMPLE_BYTES: u64 = 1 << 20;

/// The SHA-256 of `SAMPLES` evenly spaced spans of `SAMPLE_BYTES`, the first and last included.
fn sample(path: &Path, size: u64) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hash = Sha256::new();
    let mut buf = vec![0; SAMPLE_BYTES as usize];
    let offsets: Vec<u64> = if size <= SAMPLES * SAMPLE_BYTES {
        (0..size.div_ceil(SAMPLE_BYTES))
            .map(|i| i * SAMPLE_BYTES)
            .collect()
    } else {
        let last = size - SAMPLE_BYTES;
        (0..SAMPLES).map(|i| last * i / (SAMPLES - 1)).collect()
    };
    for offset in offsets {
        file.seek(SeekFrom::Start(offset))?;
        let len = SAMPLE_BYTES.min(size - offset) as usize;
        file.read_exact(&mut buf[..len])?;
        hash.update(&buf[..len]);
    }
    Ok(format!("{:x}", hash.finalize()))
}

pub fn read_record(path: &Path) -> io::Result<Record> {
    let record = read_written_record(path)?;
    if matches!(record, Record::Current(_)) {
        return Ok(record);
    }
    let unrecorded = UNRECORDED.lock().unwrap();
    match unrecorded.as_ref().and_then(|files| files.get(path)) {
        Some((hashed, digest)) if *hashed == stamp(path)? => Ok(Record::Current(digest.clone())),
        _ => Ok(record),
    }
}

fn read_written_record(path: &Path) -> io::Result<Record> {
    let text = match std::fs::read_to_string(beside(path, RECORD)) {
        Ok(text) => text,
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::PermissionDenied
            ) =>
        {
            return Ok(Record::Missing);
        }
        Err(e) => return Err(e),
    };
    let current = stamp(path)?;
    let Some(record) = serde_json::from_str::<FileRecord>(&text)
        .ok()
        .filter(|record| record.stamp.size == current.size)
        .filter(|FileRecord { sha256, .. }| {
            sha256.len() == 64 && sha256.bytes().all(|c| c.is_ascii_hexdigit())
        })
    else {
        return Ok(Record::Stale);
    };
    let digest = record.sha256.to_ascii_lowercase();
    if record.stamp == current {
        return Ok(Record::Current(digest));
    }
    let Some(recorded) = record.sample else {
        return Ok(Record::Stale);
    };
    if sample(path, current.size)? != recorded || stamp(path)? != current {
        return Ok(Record::Stale);
    }
    let _ = write_stamped(path, current, recorded, &digest);
    Ok(Record::Current(digest))
}

pub fn write_record(path: &Path, digest: &str) -> io::Result<()> {
    let stamp = stamp(path)?;
    let sample = sample(path, stamp.size)?;
    write_stamped(path, stamp, sample, digest)
}

fn write_stamped(path: &Path, stamp: Stamp, sample: String, digest: &str) -> io::Result<()> {
    let record = FileRecord {
        stamp,
        sample: Some(sample),
        sha256: digest.to_ascii_lowercase(),
    };
    let target = beside(path, RECORD);
    let mut temp = crate::temp::shared_file(target.parent().unwrap_or(Path::new(".")))?;
    temp.write_all(&serde_json::to_vec(&record)?)?;
    temp.persist(&target)?;
    Ok(())
}

pub fn rehash(
    path: &Path,
    mut check: impl FnMut(u64, u64) -> Result<(), Error>,
) -> Result<String, Error> {
    let before = stamp(path).map_err(Error::model_io)?;
    let mut file = File::open(path).map_err(Error::model_io)?;
    let total = before.size;
    let mut hash = Sha256::new();
    let mut buf = vec![0; 1 << 20];
    let mut completed = 0;
    loop {
        check(completed, total)?;
        let count = file.read(&mut buf).map_err(Error::model_io)?;
        if count == 0 {
            break;
        }
        hash.update(&buf[..count]);
        completed += count as u64;
    }
    let sample = sample(path, total).map_err(Error::model_io)?;
    if stamp(path).map_err(Error::model_io)? != before {
        return Err(Error::internal("changed while verifying"));
    }
    let digest = format!("{:x}", hash.finalize());
    if write_stamped(path, before.clone(), sample, &digest).is_err() {
        UNRECORDED
            .lock()
            .unwrap()
            .get_or_insert_default()
            .insert(path.into(), (before, digest.clone()));
    }
    Ok(digest)
}

pub fn default_dir() -> Option<PathBuf> {
    let var = |name| std::env::var_os(name).filter(|value| !value.is_empty());
    if let Some(dir) = var("GGEN_MODEL_DIR") {
        return Some(PathBuf::from(dir));
    }
    let cache = match var("XDG_CACHE_HOME") {
        Some(cache) => PathBuf::from(cache),
        None => {
            PathBuf::from(var(if cfg!(windows) { "USERPROFILE" } else { "HOME" })?).join(".cache")
        }
    };
    Some(cache.join("ggen").join("models"))
}

pub fn partial_path(path: &Path) -> PathBuf {
    beside(path, PARTIAL)
}

/// Held while a file is downloaded; its lock file is removed when dropped.
pub struct DownloadLock {
    path: PathBuf,
    _file: File,
}

impl DownloadLock {
    /// Locks the download of `path`, calling `wait` between tries while another process holds it.
    pub fn acquire(
        path: &Path,
        mut wait: impl FnMut() -> Result<(), Error>,
    ) -> Result<Self, Error> {
        let path = beside(path, LOCK);
        loop {
            let file = std::fs::OpenOptions::new()
                .create(true)
                .truncate(false)
                .write(true)
                .open(&path)
                .map_err(Error::model_io)?;
            loop {
                match file.try_lock() {
                    Ok(()) => break,
                    Err(std::fs::TryLockError::WouldBlock) => wait()?,
                    Err(std::fs::TryLockError::Error(error)) => return Err(Error::model_io(error)),
                }
            }
            // The previous holder removed the file it had locked, and another
            // process may have locked a new one since.
            if is_at(&file, &path).map_err(Error::model_io)? {
                return Ok(Self { path, _file: file });
            }
            drop(file);
            wait()?;
        }
    }
}

impl Drop for DownloadLock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

fn is_at(file: &File, path: &Path) -> io::Result<bool> {
    match std::fs::OpenOptions::new().write(true).open(path) {
        Ok(current) => Ok(file_id(file)? == file_id(&current)?),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        // Windows denies opening a removed file that a process still has open.
        Err(error) if cfg!(windows) && error.kind() == io::ErrorKind::PermissionDenied => Ok(false),
        Err(error) => Err(error),
    }
}

#[cfg(unix)]
fn file_id(file: &File) -> io::Result<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    let metadata = file.metadata()?;
    Ok((metadata.dev(), metadata.ino()))
}
#[cfg(windows)]
fn file_id(file: &File) -> io::Result<(u64, u64)> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle,
    };
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let index = (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow);
    Ok((info.dwVolumeSerialNumber.into(), index))
}

fn partial_record_path(part: &Path) -> PathBuf {
    beside(part, PARTIAL_RECORD.strip_prefix(PARTIAL).unwrap())
}

pub fn partial_record(part: &Path, url: &str) -> (Option<String>, Option<String>) {
    let record = std::fs::read_to_string(partial_record_path(part))
        .ok()
        .and_then(|text| serde_json::from_str::<PartialRecord>(&text).ok())
        .filter(|record| record.url == url)
        .unwrap_or_default();
    (record.etag, record.source)
}

pub fn write_partial_record(part: &Path, url: &str, etag: Option<&str>, source: &str) {
    let path = partial_record_path(part);
    let _ = std::fs::remove_file(&path);
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    if let Ok(mut file) = options.open(&path) {
        let record = PartialRecord {
            url: url.into(),
            etag: etag.map(Into::into),
            source: Some(source.into()),
        };
        let _ = serde_json::to_writer(&mut file, &record);
    }
}

pub fn remove_partial_record(part: &Path) {
    let _ = std::fs::remove_file(partial_record_path(part));
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[cfg(unix)]
    #[test]
    fn partial_records_are_private() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let part = dir.path().join("model.ggen-part");
        write_partial_record(&part, "https://a/b", None, "https://c/d?signature=x");
        let mode = std::fs::metadata(partial_record_path(&part))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
        assert_eq!(
            partial_record(&part, "https://a/b").1.as_deref(),
            Some("https://c/d?signature=x")
        );
    }

    #[cfg(unix)]
    #[test]
    fn records_have_the_permissions_of_a_created_file() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("weights");
        std::fs::write(&path, b"abc").unwrap();
        let digest = rehash(&path, |_, _| Ok(())).unwrap();
        let record = beside(&path, RECORD);
        let mode = |path| std::fs::metadata(path).unwrap().permissions().mode();
        assert_eq!(mode(&record), mode(&path));

        std::fs::set_permissions(&record, PermissionsExt::from_mode(0o000)).unwrap();
        read_record(&path).unwrap();
        assert_eq!(rehash(&path, |_, _| Ok(())).unwrap(), digest);
        assert_eq!(mode(&record), mode(&path));
    }

    #[cfg(unix)]
    #[test]
    fn a_digest_that_cannot_be_recorded_is_remembered_until_the_file_changes() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("weights");
        std::fs::write(&path, b"abc").unwrap();
        let writable = |mode| {
            std::fs::set_permissions(dir.path(), PermissionsExt::from_mode(mode)).unwrap();
        };
        writable(0o555);
        let digest = rehash(&path, |_, _| Ok(())).unwrap();
        let record = read_record(&path);
        std::fs::write(&path, b"abcd").unwrap();
        let changed = read_record(&path);
        writable(0o755);
        assert!(matches!(record.unwrap(), Record::Current(d) if d == digest));
        assert!(!matches!(changed.unwrap(), Record::Current(_)));
    }

    #[test]
    fn samples_span_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("weights");
        let size = SAMPLES * SAMPLE_BYTES * 3 + 7;
        let mut bytes = vec![0; size as usize];
        let before = {
            std::fs::write(&path, &bytes).unwrap();
            sample(&path, size).unwrap()
        };
        for (offset, changed) in [(0, true), (size - 1, true), (SAMPLE_BYTES, false)] {
            bytes[offset as usize] = 1;
            std::fs::write(&path, &bytes).unwrap();
            assert_eq!(sample(&path, size).unwrap() != before, changed);
            bytes[offset as usize] = 0;
        }
    }

    #[test]
    fn records_follow_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("weights");
        std::fs::write(&path, b"abc").unwrap();
        let digest = format!("{:x}", Sha256::digest(b"abc"));
        assert!(matches!(read_record(&path).unwrap(), Record::Missing));

        write_record(&path, &digest.to_ascii_uppercase()).unwrap();
        assert!(matches!(read_record(&path).unwrap(), Record::Current(d) if d == digest));

        let touch = |secs| {
            let file = File::options().write(true).open(&path).unwrap();
            file.set_modified(UNIX_EPOCH + std::time::Duration::from_secs(secs))
                .unwrap();
        };
        touch(1);
        assert!(matches!(read_record(&path).unwrap(), Record::Current(d) if d == digest));
        let record: Value =
            serde_json::from_str(&std::fs::read_to_string(beside(&path, RECORD)).unwrap()).unwrap();
        assert_eq!(record["mtimeNs"], stamp(&path).unwrap().mtime_ns);

        std::fs::write(&path, b"abd").unwrap();
        touch(2);
        assert!(matches!(read_record(&path).unwrap(), Record::Stale));
        std::fs::write(&path, b"abc").unwrap();

        let mut record = record;
        record.as_object_mut().unwrap().remove("sample");
        std::fs::write(beside(&path, RECORD), record.to_string()).unwrap();
        touch(3);
        assert!(matches!(read_record(&path).unwrap(), Record::Stale));
        assert_eq!(rehash(&path, |_, _| Ok(())).unwrap(), digest);
        assert!(matches!(read_record(&path).unwrap(), Record::Current(d) if d == digest));

        touch(4);
        assert!(matches!(read_record(&path).unwrap(), Record::Current(d) if d == digest));

        std::fs::write(beside(&path, RECORD), "{").unwrap();
        assert!(matches!(read_record(&path).unwrap(), Record::Stale));
        assert_eq!(
            rehash(&path, |_, _| Err(Error::cancelled())).unwrap_err(),
            Error::cancelled()
        );
    }
}

#[test]
fn a_waiting_download_does_not_take_a_removed_lock_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("model");
    let first = DownloadLock::acquire(&path, || unreachable!()).unwrap();
    let lock_file = first.path.clone();
    let mut first = Some(first);
    let mut replaced = None;
    let mut waits = 0;
    let second = DownloadLock::acquire(&path, || {
        waits += 1;
        if first.take().is_some() {
            let file = File::create_new(&lock_file).unwrap();
            file.lock().unwrap();
            replaced = Some(file);
        } else {
            replaced = None;
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(waits, 2);
    assert!(lock_file.exists());
    drop(second);
    assert!(!lock_file.exists());
}

use crate::error::Error;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs::File,
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::Mutex,
    time::UNIX_EPOCH,
};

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
                        io::ErrorKind::PermissionDenied,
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
static UNRECORDED: Mutex<Option<HashMap<PathBuf, (Value, String)>>> = Mutex::new(None);

pub enum Record {
    Missing,
    Current(String),
    Stale,
}

pub fn reserved(file: &str) -> bool {
    [".ggen.json", ".ggen-part", ".ggen-part.json", ".ggen-lock"]
        .iter()
        .any(|suffix| file.ends_with(suffix))
}

fn record_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".ggen.json");
    name.into()
}

fn stamp(path: &Path) -> io::Result<Value> {
    let metadata = std::fs::metadata(path)?;
    let mtime = metadata
        .modified()?
        .duration_since(UNIX_EPOCH)
        .map_err(io::Error::other)?;
    let mtime = u64::try_from(mtime.as_nanos()).map_err(io::Error::other)?;
    Ok(json!({"size": metadata.len(), "mtimeNs": mtime}))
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
    let text = match std::fs::read_to_string(record_path(path)) {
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
    let record: Value = serde_json::from_str(&text).unwrap_or_default();
    let current = stamp(path)?;
    let Some(digest) = record["sha256"]
        .as_str()
        .filter(|d| d.len() == 64 && d.bytes().all(|c| c.is_ascii_hexdigit()))
        .map(str::to_ascii_lowercase)
    else {
        return Ok(Record::Stale);
    };
    if record["size"] != current["size"] {
        return Ok(Record::Stale);
    }
    if record["mtimeNs"] == current["mtimeNs"] {
        return Ok(Record::Current(digest));
    }
    let Some(recorded) = record["sample"].as_str() else {
        return Ok(Record::Stale);
    };
    let size = current["size"].as_u64().unwrap();
    if sample(path, size)? != recorded || stamp(path)? != current {
        return Ok(Record::Stale);
    }
    let _ = write_stamped(path, current, recorded, &digest);
    Ok(Record::Current(digest))
}

pub fn write_record(path: &Path, digest: &str) -> io::Result<()> {
    let stamp = stamp(path)?;
    let sample = sample(path, stamp["size"].as_u64().unwrap())?;
    write_stamped(path, stamp, &sample, digest)
}

fn write_stamped(path: &Path, mut record: Value, sample: &str, digest: &str) -> io::Result<()> {
    record["sample"] = json!(sample);
    record["sha256"] = json!(digest.to_ascii_lowercase());
    let target = record_path(path);
    let mut temp = crate::temp::shared_file(target.parent().unwrap_or(Path::new(".")))?;
    temp.write_all(record.to_string().as_bytes())?;
    temp.persist(&target)?;
    Ok(())
}

pub fn rehash(
    path: &Path,
    mut check: impl FnMut(u64, u64) -> Result<(), Error>,
) -> Result<String, Error> {
    let before = stamp(path)?;
    let mut file = File::open(path)?;
    let total = before["size"].as_u64().unwrap();
    let mut hash = Sha256::new();
    let mut buf = vec![0; 1 << 20];
    let mut completed = 0;
    loop {
        check(completed, total)?;
        let count = file.read(&mut buf)?;
        if count == 0 {
            break;
        }
        hash.update(&buf[..count]);
        completed += count as u64;
    }
    let sample = sample(path, total)?;
    if stamp(path)? != before {
        return Err(Error::internal("changed while verifying"));
    }
    let digest = format!("{:x}", hash.finalize());
    if write_stamped(path, before.clone(), &sample, &digest).is_err() {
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
    let mut name = path.as_os_str().to_owned();
    name.push(".ggen-part");
    name.into()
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
        let mut name = path.as_os_str().to_owned();
        name.push(".ggen-lock");
        let path = PathBuf::from(name);
        loop {
            let file = std::fs::OpenOptions::new()
                .create(true)
                .truncate(false)
                .write(true)
                .open(&path)?;
            loop {
                match file.try_lock() {
                    Ok(()) => break,
                    Err(std::fs::TryLockError::WouldBlock) => wait()?,
                    Err(std::fs::TryLockError::Error(error)) => return Err(error.into()),
                }
            }
            // The previous holder removed the file it had locked, and another
            // process may have locked a new one since.
            if is_at(&file, &path)? {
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
    let mut name = part.as_os_str().to_owned();
    name.push(".json");
    name.into()
}

pub fn partial_record(part: &Path, url: &str) -> (Option<String>, Option<String>) {
    let record = std::fs::read_to_string(partial_record_path(part))
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .filter(|record| record["url"] == url)
        .unwrap_or_default();
    let field = |key: &str| record[key].as_str().map(str::to_owned);
    (field("etag"), field("source"))
}

pub fn write_partial_record(part: &Path, url: &str, etag: Option<&str>, source: &str) {
    let path = partial_record_path(part);
    let _ = std::fs::remove_file(&path);
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    if let Ok(mut file) = options.open(&path) {
        let record = json!({"url": url, "etag": etag, "source": source});
        let _ = std::io::Write::write_all(&mut file, record.to_string().as_bytes());
    }
}

pub fn remove_partial_record(part: &Path) {
    let _ = std::fs::remove_file(partial_record_path(part));
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let record = record_path(&path);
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
            serde_json::from_str(&std::fs::read_to_string(record_path(&path)).unwrap()).unwrap();
        assert_eq!(record["mtimeNs"], stamp(&path).unwrap()["mtimeNs"]);

        std::fs::write(&path, b"abd").unwrap();
        touch(2);
        assert!(matches!(read_record(&path).unwrap(), Record::Stale));
        std::fs::write(&path, b"abc").unwrap();

        let mut record = record;
        record.as_object_mut().unwrap().remove("sample");
        std::fs::write(record_path(&path), record.to_string()).unwrap();
        touch(3);
        assert!(matches!(read_record(&path).unwrap(), Record::Stale));
        assert_eq!(rehash(&path, |_, _| Ok(())).unwrap(), digest);
        assert!(matches!(read_record(&path).unwrap(), Record::Current(d) if d == digest));

        touch(4);
        assert!(matches!(read_record(&path).unwrap(), Record::Current(d) if d == digest));

        std::fs::write(record_path(&path), "{").unwrap();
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

use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::path::Path;
use std::sync::{
    Arc, Mutex, MutexGuard,
    atomic::{AtomicU64, Ordering},
};
use std::time::{Duration, Instant};

use crate::{
    codec::{read_png, read_wav},
    error::{Code, Error},
    temp::Dir,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tempfile::{NamedTempFile, TempPath};

pub struct Uploads {
    directory: Arc<Dir>,
    entries: Mutex<HashMap<String, Arc<Upload>>>,
    max_bytes: u64,
    seq: AtomicU64,
    ttl: Duration,
}

pub(super) struct Upload {
    path: TempPath,
    metadata: Value,
    seq: u64,
    used: Mutex<Instant>,
    image_size: Mutex<Option<(u32, u32)>>,
    valid_audio: Mutex<bool>,
    _directory: Arc<Dir>,
}

pub enum Started {
    Existing(Value),
    New(Pending),
}

pub struct Pending {
    id: String,
    digest: String,
    media_type: String,
    temp: NamedTempFile,
    hash: Sha256,
    size: u64,
    max_bytes: u64,
}

impl Pending {
    pub fn write(&mut self, chunk: &[u8]) -> Result<(), Error> {
        self.size += chunk.len() as u64;
        if self.size > self.max_bytes {
            return Err(too_large());
        }
        self.temp.write_all(chunk)?;
        self.hash.update(chunk);
        Ok(())
    }
}

impl Upload {
    pub(super) fn path(&self) -> &Path {
        &self.path
    }
    /// The size of the PNG, which is decoded once.
    pub(super) fn image_size(&self) -> io::Result<(u32, u32)> {
        let mut decoded = self.image_size.lock().unwrap();
        if let Some(size) = *decoded {
            return Ok(size);
        }
        let (width, height, _) = read_png(&self.path)?;
        Ok(*decoded.insert((width, height)))
    }
    /// Checks the WAV, which is decoded once.
    pub(super) fn check_audio(&self) -> io::Result<()> {
        let mut valid = self.valid_audio.lock().unwrap();
        if !*valid {
            read_wav(&self.path)?;
            *valid = true;
        }
        Ok(())
    }
    fn touch(&self) {
        *self.used.lock().unwrap() = Instant::now();
    }
}

fn rejected(message: &str) -> Error {
    Error::invalid(message).at("upload")
}

pub fn too_large() -> Error {
    Error::new(Code::PayloadTooLarge, "upload exceeds --max-upload-bytes").at("upload")
}

impl Uploads {
    pub fn new() -> io::Result<Self> {
        Self::with_limit(u64::MAX)
    }

    pub fn with_limit(max_bytes: u64) -> io::Result<Self> {
        Ok(Self {
            directory: Arc::new(Dir::new()?),
            entries: Mutex::new(HashMap::new()),
            max_bytes,
            seq: AtomicU64::new(0),
            ttl: super::jobs::DEFAULT_TTL,
        })
    }

    pub fn with_ttl(self, ttl: Duration) -> Self {
        Self { ttl, ..self }
    }

    fn entries(&self) -> MutexGuard<'_, HashMap<String, Arc<Upload>>> {
        let mut entries = self.entries.lock().unwrap();
        let now = Instant::now();
        let expired: Vec<_> = entries
            .extract_if(|_, upload| {
                Arc::strong_count(upload) == 1
                    && now.saturating_duration_since(*upload.used.lock().unwrap()) >= self.ttl
            })
            .collect();
        if expired.is_empty() {
            return entries;
        }
        // Removes the files unlocked.
        drop(entries);
        drop(expired);
        self.entries.lock().unwrap()
    }

    pub fn sweep(&self) -> Duration {
        drop(self.entries());
        (self.ttl / 4).clamp(Duration::from_millis(10), Duration::from_secs(60))
    }

    pub fn max_bytes(&self) -> u64 {
        self.max_bytes
    }

    pub fn list(&self) -> Value {
        let entries = self.entries();
        let mut uploads: Vec<_> = entries.values().collect();
        uploads.sort_by_key(|upload| upload.seq);
        let uploads: Vec<_> = uploads.iter().map(|upload| &upload.metadata).collect();
        json!({ "uploads": uploads })
    }

    pub fn metadata(&self, id: &str) -> Option<Value> {
        let entries = self.entries();
        let upload = entries.get(id)?;
        upload.touch();
        Some(upload.metadata.clone())
    }

    pub fn path(&self, id: &str) -> Option<std::path::PathBuf> {
        Some(self.entries().get(id)?.path().to_owned())
    }

    pub(super) fn get(&self, id: &str, media_type: &str) -> Option<Arc<Upload>> {
        self.entries()
            .get(id)
            .filter(|upload| upload.metadata["mediaType"] == media_type)
            .inspect(|upload| upload.touch())
            .cloned()
    }

    pub(super) fn lock_current<'a>(
        &self,
        uploads: impl IntoIterator<Item = &'a (Arc<Upload>, String)>,
    ) -> Result<MutexGuard<'_, HashMap<String, Arc<Upload>>>, &'a str> {
        let entries = self.entries.lock().unwrap();
        for (upload, field) in uploads {
            let id = upload.metadata["upload"].as_str().unwrap();
            if !entries
                .get(id)
                .is_some_and(|entry| Arc::ptr_eq(entry, upload))
            {
                return Err(field);
            }
        }
        Ok(entries)
    }

    pub fn delete(&self, id: &str) -> bool {
        let upload = self.entries().remove(id);
        upload.is_some()
    }

    pub fn begin(&self, id: &str, media_type: &str) -> Result<Started, Error> {
        if let Some(existing) = self.metadata(id) {
            return Ok(Started::Existing(existing));
        }
        let digest = id
            .strip_prefix("sha256:")
            .filter(|s| {
                s.len() == 64
                    && s.bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            })
            .ok_or_else(|| rejected("invalid upload ID"))?;
        let media_type = media_type
            .split(';')
            .next()
            .unwrap()
            .trim()
            .to_ascii_lowercase();
        if !matches!(
            media_type.as_str(),
            "image/png" | "audio/wav" | "video/webm"
        ) {
            return Err(rejected("invalid Content-Type"));
        }
        Ok(Started::New(Pending {
            id: id.into(),
            digest: digest.into(),
            media_type,
            temp: NamedTempFile::new_in(self.directory.path())?,
            hash: Sha256::new(),
            size: 0,
            max_bytes: self.max_bytes,
        }))
    }

    pub fn finish(&self, pending: Pending) -> Result<Value, Error> {
        if format!("{:x}", pending.hash.finalize()) != pending.digest {
            return Err(rejected("SHA-256 mismatch"));
        }
        let mut entries = self.entries();
        if let Some(existing) = entries.get(&pending.id) {
            existing.touch();
            return Ok(existing.metadata.clone());
        }
        let created_at = chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
        let metadata = json!({"upload": pending.id, "size": pending.size,
            "mediaType": pending.media_type, "createdAt": created_at});
        entries.insert(
            pending.id,
            Arc::new(Upload {
                path: pending.temp.into_temp_path(),
                metadata: metadata.clone(),
                seq: self.seq.fetch_add(1, Ordering::Relaxed),
                used: Mutex::new(Instant::now()),
                image_size: Mutex::default(),
                valid_audio: Mutex::default(),
                _directory: self.directory.clone(),
            }),
        );
        Ok(metadata)
    }

    pub fn put(&self, id: &str, media_type: &str, mut body: impl Read) -> Result<Value, Error> {
        let mut pending = match self.begin(id, media_type)? {
            Started::Existing(metadata) => return Ok(metadata),
            Started::New(pending) => pending,
        };
        let mut buffer = [0; 65536];
        loop {
            let count = body.read(&mut buffer)?;
            if count == 0 {
                return self.finish(pending);
            }
            pending.write(&buffer[..count])?;
        }
    }
}

#[test]
fn admission_requires_the_validated_upload_to_still_be_registered() {
    let store = Uploads::new().unwrap();
    let bytes = b"upload";
    let id = format!("sha256:{:x}", Sha256::digest(bytes));
    store.put(&id, "image/png", bytes.as_slice()).unwrap();
    let upload = store.get(&id, "image/png").unwrap();
    let validated = [(upload, "inputs.images[0]".to_owned())];
    let entries = store.lock_current(&validated).ok().unwrap();
    assert!(store.entries.try_lock().is_err());
    drop(entries);

    assert!(store.delete(&id));
    assert_eq!(
        store.lock_current(&validated).err(),
        Some("inputs.images[0]")
    );
    store.put(&id, "image/png", bytes.as_slice()).unwrap();
    assert_eq!(
        store.lock_current(&validated).err(),
        Some("inputs.images[0]")
    );
}

#[test]
fn an_upload_is_decoded_once() {
    let store = Uploads::new().unwrap();
    let mut png = Vec::new();
    crate::codec::write_png(&mut png, 2, 1, &[0; 6]).unwrap();
    let id = format!("sha256:{:x}", Sha256::digest(&png));
    store.put(&id, "image/png", png.as_slice()).unwrap();
    let upload = store.get(&id, "image/png").unwrap();
    assert_eq!(upload.image_size().unwrap(), (2, 1));
    std::fs::write(upload.path(), b"").unwrap();
    assert_eq!(upload.image_size().unwrap(), (2, 1));

    let id = format!("sha256:{:x}", Sha256::digest(b"broken"));
    store.put(&id, "audio/wav", b"broken".as_slice()).unwrap();
    let upload = store.get(&id, "audio/wav").unwrap();
    assert!(upload.check_audio().is_err());
    assert!(upload.check_audio().is_err());
}

#[test]
fn media_type_parameters_and_case_are_ignored() {
    let store = Uploads::with_limit(4).unwrap();
    let bytes = b"abcd";
    let id = format!("sha256:{:x}", Sha256::digest(bytes));
    let stored = store
        .put(&id, "Image/PNG; charset=binary", bytes.as_slice())
        .unwrap();
    assert_eq!(stored["mediaType"], "image/png");
    let larger = b"abcde";
    let id = format!("sha256:{:x}", Sha256::digest(larger));
    assert_eq!(
        store.put(&id, "image/png", larger.as_slice()).unwrap_err(),
        too_large()
    );
    assert_eq!(store.list()["uploads"].as_array().unwrap().len(), 1);
}

#[test]
fn unused_uploads_expire_but_referenced_ones_remain() {
    let store = Uploads::new().unwrap().with_ttl(Duration::from_millis(100));
    let put = |bytes: &[u8]| {
        let id = format!("sha256:{:x}", Sha256::digest(bytes));
        store.put(&id, "image/png", bytes).unwrap();
        id
    };
    let held = put(b"held");
    let upload = store.get(&held, "image/png").unwrap();
    let dropped = put(b"dropped");
    let file = store.path(&dropped).unwrap();
    std::thread::sleep(Duration::from_millis(150));
    store.sweep();
    assert!(!file.exists());
    assert!(store.metadata(&dropped).is_none());
    assert!(store.metadata(&held).is_some());
    drop(upload);
    std::thread::sleep(Duration::from_millis(150));
    assert_eq!(store.list(), json!({"uploads": []}));
}

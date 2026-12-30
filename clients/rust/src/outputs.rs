use std::collections::{BTreeMap, HashMap};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::error::{Code, Error, Result};
use crate::kinds::{Image, Output};

/// The outputs of a job by name, and the request as run.
#[derive(Clone, Debug)]
pub struct RawResult {
    pub outputs: BTreeMap<String, Output>,
    /// The request as run, with defaults and the seed filled in.
    pub request: Value,
}

/// Where [`File::save`] moved each session file, and the file's identity there, so that a
/// resubmitted job's outputs point to it. `saving` is held from finding a file to recording its
/// move.
#[derive(Debug, Default)]
pub(crate) struct Moves {
    paths: Mutex<HashMap<PathBuf, (PathBuf, FileId)>>,
    saving: Mutex<()>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FileId(u64, u64);

#[cfg(unix)]
fn identity(path: &Path) -> io::Result<FileId> {
    use std::os::unix::fs::MetadataExt;
    let metadata = std::fs::metadata(path)?;
    Ok(FileId(metadata.dev(), metadata.ino()))
}

#[cfg(windows)]
fn identity(path: &Path) -> io::Result<FileId> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle,
    };
    let file = std::fs::File::open(path)?;
    // SAFETY: BY_HANDLE_FILE_INFORMATION is plain data, and the handle is open for the call.
    let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
    if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let index = (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow);
    Ok(FileId(u64::from(info.dwVolumeSerialNumber), index))
}

/// An output file. It is removed after [`Builder::output_ttl`](crate::Builder::output_ttl) or at
/// [`GGen::close`](crate::GGen::close) unless saved.
#[derive(Clone, Debug)]
pub struct File {
    pub name: String,
    pub media_type: String,
    pub size: u64,
    pub sha256: String,
    origin: PathBuf,
    moves: Arc<Moves>,
}

impl File {
    /// The absolute path of the file. It fails once another file was saved over it.
    pub fn path(&self) -> io::Result<PathBuf> {
        let moved = self.moves.paths.lock().unwrap().get(&self.origin).cloned();
        let Some((path, id)) = moved else {
            return Ok(self.origin.clone());
        };
        if identity(&path).is_ok_and(|now| now != id) {
            return Err(io::Error::other(format!(
                "{} no longer holds {}; it was overwritten",
                path.display(),
                self.name
            )));
        }
        Ok(path)
    }

    /// Reads the file.
    pub async fn bytes(&self) -> io::Result<Vec<u8>> {
        tokio::fs::read(self.path()?).await
    }

    /// Opens the file for reading.
    pub async fn open(&self) -> io::Result<tokio::fs::File> {
        tokio::fs::File::open(self.path()?).await
    }

    /// Moves the file to `path`, copying it across file systems. [`File::path`] returns `path`
    /// afterwards, also in the result of a resubmitted job.
    pub async fn save(&self, path: impl AsRef<Path>) -> io::Result<()> {
        let target = std::path::absolute(path)?;
        let file = self.clone();
        tokio::task::spawn_blocking(move || file.save_blocking(target))
            .await
            .map_err(io::Error::other)?
    }

    fn save_blocking(&self, target: PathBuf) -> io::Result<()> {
        let _saving = self.moves.saving.lock().unwrap_or_else(|e| e.into_inner());
        let source = &self.path()?;
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut id = identity(source)?;
        if let Err(e) = std::fs::rename(source, &target) {
            if e.kind() != io::ErrorKind::CrossesDevices {
                return Err(e);
            }
            id = copy_file(source, &target)?;
            let _ = std::fs::remove_file(source);
        }
        self.moves
            .paths
            .lock()
            .unwrap()
            .insert(self.origin.clone(), (target, id));
        Ok(())
    }
}

/// Copies `source` to `target` through a temporary file and returns the identity of the copy.
fn copy_file(source: &Path, target: &Path) -> io::Result<FileId> {
    let name = target.file_name().unwrap_or_default().to_string_lossy();
    let temp = target.with_file_name(format!(".{name}.{}.tmp", crate::new_id()));
    let copied = std::fs::copy(source, &temp)
        .and_then(|_| identity(&temp))
        .and_then(|id| std::fs::rename(&temp, target).map(|()| id));
    if copied.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    copied
}

pub(crate) async fn read_json<T: DeserializeOwned>(file: &File) -> io::Result<T> {
    serde_json::from_slice(&file.bytes().await?)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

/// A sequence of images, such as the frames of a video.
#[derive(Clone, Debug)]
pub struct Images {
    pub name: String,
    pub media_type: String,
    pub count: u32,
    pub width: u32,
    pub height: u32,
    /// Set for the frames of a video.
    pub fps: Option<f64>,
    pub items: Vec<Image>,
}

impl Images {
    pub(crate) fn decode(file: File, metadata: &Metadata) -> Result<Self> {
        let (width, height) = (metadata.get("width")?, metadata.get("height")?);
        let items = metadata.get::<Vec<SessionFile>>("items")?;
        Ok(Self {
            items: items
                .into_iter()
                .enumerate()
                .map(|(i, item)| Image {
                    file: File {
                        name: format!("{}/{i}", file.name),
                        size: item.size,
                        sha256: item.sha256,
                        origin: item.file,
                        ..file.clone()
                    },
                    width,
                    height,
                })
                .collect(),
            count: metadata.get("count")?,
            width,
            height,
            fps: metadata.get("fps")?,
            name: file.name,
            media_type: file.media_type,
        })
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SessionOutput {
    name: String,
    #[serde(rename = "type")]
    kind: String,
    media_type: String,
    #[serde(flatten)]
    metadata: Metadata,
}

#[derive(Deserialize)]
struct SessionFile {
    size: u64,
    sha256: String,
    file: PathBuf,
}

/// The properties of an output that not every type has.
#[derive(Deserialize)]
#[serde(transparent)]
pub(crate) struct Metadata(Map<String, Value>);

impl Metadata {
    /// The property `key`, or its type's default where it is absent.
    pub(crate) fn get<T: DeserializeOwned + Default>(&self, key: &str) -> Result<T> {
        match self.0.get(key) {
            None => Ok(T::default()),
            Some(value) => T::deserialize(value)
                .map_err(|e| Error::new(Code::Internal, format!("output {key}: {e}"))),
        }
    }
}

impl SessionOutput {
    pub(crate) fn into_output(self, moves: &Arc<Moves>) -> Result<(String, Output)> {
        let file = File {
            name: self.name.clone(),
            media_type: self.media_type,
            size: self.metadata.get("size")?,
            sha256: self.metadata.get("sha256")?,
            origin: self.metadata.get("file")?,
            moves: moves.clone(),
        };
        let output = Output::decode(&self.kind, file, &self.metadata)?.ok_or_else(|| {
            Error::new(
                Code::Internal,
                format!("output {} of unknown type {:?}", self.name, self.kind),
            )
        })?;
        Ok((self.name, output))
    }
}

pub(crate) trait FromOutput: Sized {
    fn from_output(output: Output) -> Option<Self>;
}

pub(crate) fn take_optional<T: FromOutput>(
    outputs: &mut BTreeMap<String, Output>,
    name: &str,
) -> Result<Option<T>> {
    outputs
        .remove(name)
        .map(|output| {
            T::from_output(output).ok_or_else(|| {
                Error::new(
                    Code::Internal,
                    format!("output {name} has an unexpected type"),
                )
            })
        })
        .transpose()
}

pub(crate) fn take<T: FromOutput>(outputs: &mut BTreeMap<String, Output>, name: &str) -> Result<T> {
    take_optional(outputs, name)?
        .ok_or_else(|| Error::new(Code::Internal, format!("the result lacks output {name}")))
}

#[cfg(test)]
mod tests {
    use super::{Arc, Code, Moves, SessionOutput};
    use serde_json::json;

    #[test]
    fn images_with_an_item_without_a_file_are_an_error() {
        let output: SessionOutput = serde_json::from_value(json!({
            "name": "images", "type": "images", "mediaType": "image/png",
            "count": 1, "width": 1, "height": 1, "items": [{}],
        }))
        .unwrap();
        let decoded = output.into_output(&Arc::new(Moves::default()));
        assert!(matches!(decoded, Err(e) if e.code == Code::Internal));
    }
}

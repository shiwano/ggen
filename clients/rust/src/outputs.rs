use std::collections::{BTreeMap, HashMap};
use std::io;
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::Deserialize;
use serde_json::Value;

use crate::error::{Code, Error, Result};
use crate::kinds::{
    BeatsContent, CamerasContent, CaptionContent, ClassesContent, DetectionsContent,
    EmbeddingContent, FacesContent, IntrinsicsContent, PosesContent, ShotsContent, TracksContent,
    TrajectoriesContent, TranscriptContent,
};

/// The outputs of a job by name, and the request as run.
#[derive(Clone, Debug)]
pub struct RawResult {
    pub outputs: BTreeMap<String, Output>,
    /// The request as run, with defaults and the seed filled in.
    pub request: Value,
}

/// An output of a job.
#[derive(Clone, Debug)]
pub enum Output {
    Image(Image),
    Images(Images),
    Audio(Audio),
    Video(Video),
    Transcript(Transcript),
    Beats(Beats),
    Raster(Raster),
    Intrinsics(Intrinsics),
    Embedding(Embedding),
    Detections(Detections),
    Shots(Shots),
    Tracks(Tracks),
    Poses(Poses),
    Faces(Faces),
    Caption(Caption),
    Classes(Classes),
    Trajectories(Trajectories),
    Cameras(Cameras),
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

/// A PNG image.
#[derive(Clone, Debug)]
pub struct Image {
    pub file: File,
    pub width: u32,
    pub height: u32,
}

/// A WAV or Ogg Vorbis file.
#[derive(Clone, Debug)]
pub struct Audio {
    pub file: File,
    pub sample_rate: u32,
    pub channels: u32,
}

/// A WebM file of `count` frames.
#[derive(Clone, Debug)]
pub struct Video {
    pub file: File,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub count: u32,
    /// The audio track, if any.
    pub audio: Option<AudioTrack>,
}

/// A [`TranscriptContent`] as JSON.
#[derive(Clone, Debug)]
pub struct Transcript {
    pub file: File,
}

impl Transcript {
    /// Reads and parses the file.
    pub async fn read(&self) -> io::Result<TranscriptContent> {
        serde_json::from_slice(&self.bytes().await?)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }
}

/// A [`BeatsContent`] as JSON.
#[derive(Clone, Debug)]
pub struct Beats {
    pub file: File,
}

impl Beats {
    /// Reads and parses the file.
    pub async fn read(&self) -> io::Result<BeatsContent> {
        serde_json::from_slice(&self.bytes().await?)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }
}

/// Float32 values without a header, `channels` per pixel, row by row from the top left; for
/// video, frame after frame.
#[derive(Clone, Debug)]
pub struct Raster {
    pub file: File,
    pub width: u32,
    pub height: u32,
    pub channels: u32,
    /// `float32`.
    pub dtype: String,
    /// `little`.
    pub byte_order: String,
    /// `hwc`.
    pub layout: String,
    /// The number of frames, for video.
    pub count: Option<u32>,
    /// For video.
    pub fps: Option<f64>,
}

/// An [`IntrinsicsContent`] as JSON.
#[derive(Clone, Debug)]
pub struct Intrinsics {
    pub file: File,
}

impl Intrinsics {
    /// Reads and parses the file.
    pub async fn read(&self) -> io::Result<IntrinsicsContent> {
        serde_json::from_slice(&self.bytes().await?)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }
}

/// An [`EmbeddingContent`] as JSON.
#[derive(Clone, Debug)]
pub struct Embedding {
    pub file: File,
}

impl Embedding {
    /// Reads and parses the file.
    pub async fn read(&self) -> io::Result<EmbeddingContent> {
        serde_json::from_slice(&self.bytes().await?)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }
}

/// A [`DetectionsContent`] as JSON.
#[derive(Clone, Debug)]
pub struct Detections {
    pub file: File,
}

impl Detections {
    /// Reads and parses the file.
    pub async fn read(&self) -> io::Result<DetectionsContent> {
        serde_json::from_slice(&self.bytes().await?)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }
}

/// A [`ShotsContent`] as JSON.
#[derive(Clone, Debug)]
pub struct Shots {
    pub file: File,
}

impl Shots {
    /// Reads and parses the file.
    pub async fn read(&self) -> io::Result<ShotsContent> {
        serde_json::from_slice(&self.bytes().await?)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }
}

/// A [`TracksContent`] as JSON.
#[derive(Clone, Debug)]
pub struct Tracks {
    pub file: File,
}

impl Tracks {
    /// Reads and parses the file.
    pub async fn read(&self) -> io::Result<TracksContent> {
        serde_json::from_slice(&self.bytes().await?)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }
}

/// A [`PosesContent`] as JSON.
#[derive(Clone, Debug)]
pub struct Poses {
    pub file: File,
}

impl Poses {
    /// Reads and parses the file.
    pub async fn read(&self) -> io::Result<PosesContent> {
        serde_json::from_slice(&self.bytes().await?)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }
}

/// A [`FacesContent`] as JSON.
#[derive(Clone, Debug)]
pub struct Faces {
    pub file: File,
}

impl Faces {
    /// Reads and parses the file.
    pub async fn read(&self) -> io::Result<FacesContent> {
        serde_json::from_slice(&self.bytes().await?)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }
}

/// A [`CaptionContent`] as JSON.
#[derive(Clone, Debug)]
pub struct Caption {
    pub file: File,
}

impl Caption {
    /// Reads and parses the file.
    pub async fn read(&self) -> io::Result<CaptionContent> {
        serde_json::from_slice(&self.bytes().await?)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }
}

/// A [`ClassesContent`] as JSON.
#[derive(Clone, Debug)]
pub struct Classes {
    pub file: File,
}

impl Classes {
    /// Reads and parses the file.
    pub async fn read(&self) -> io::Result<ClassesContent> {
        serde_json::from_slice(&self.bytes().await?)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }
}

/// A [`TrajectoriesContent`] as JSON.
#[derive(Clone, Debug)]
pub struct Trajectories {
    pub file: File,
}

impl Trajectories {
    /// Reads and parses the file.
    pub async fn read(&self) -> io::Result<TrajectoriesContent> {
        serde_json::from_slice(&self.bytes().await?)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }
}

/// A [`CamerasContent`] as JSON.
#[derive(Clone, Debug)]
pub struct Cameras {
    pub file: File,
}

impl Cameras {
    /// Reads and parses the file.
    pub async fn read(&self) -> io::Result<CamerasContent> {
        serde_json::from_slice(&self.bytes().await?)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }
}

/// The audio track of a [`Video`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioTrack {
    pub sample_rate: u32,
    pub channels: u32,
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

macro_rules! file_output {
    ($($t:ident),*) => {$(
        impl Deref for $t {
            type Target = File;

            fn deref(&self) -> &File {
                &self.file
            }
        }
    )*};
}

file_output!(
    Image,
    Audio,
    Video,
    Transcript,
    Beats,
    Raster,
    Intrinsics,
    Embedding,
    Detections,
    Shots,
    Tracks,
    Poses,
    Faces,
    Caption,
    Classes,
    Trajectories,
    Cameras
);

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SessionOutput {
    name: String,
    #[serde(rename = "type")]
    kind: String,
    media_type: String,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    sha256: String,
    #[serde(default)]
    file: PathBuf,
    #[serde(default)]
    width: u32,
    #[serde(default)]
    height: u32,
    #[serde(default)]
    sample_rate: u32,
    #[serde(default)]
    channels: u32,
    #[serde(default)]
    dtype: String,
    #[serde(default)]
    byte_order: String,
    #[serde(default)]
    layout: String,
    fps: Option<f64>,
    #[serde(default)]
    count: u32,
    audio: Option<AudioTrack>,
    #[serde(default)]
    items: Vec<SessionItem>,
}

#[derive(Deserialize)]
struct SessionItem {
    size: u64,
    sha256: String,
    file: PathBuf,
}

impl SessionOutput {
    pub(crate) fn into_output(self, moves: &Arc<Moves>) -> Result<(String, Output)> {
        let file = File {
            name: self.name.clone(),
            media_type: self.media_type.clone(),
            size: self.size,
            sha256: self.sha256,
            origin: self.file,
            moves: moves.clone(),
        };
        let output = match self.kind.as_str() {
            "image" => Output::Image(Image {
                file,
                width: self.width,
                height: self.height,
            }),
            "audio" => Output::Audio(Audio {
                file,
                sample_rate: self.sample_rate,
                channels: self.channels,
            }),
            "video" => Output::Video(Video {
                file,
                width: self.width,
                height: self.height,
                fps: self.fps.unwrap_or_default(),
                count: self.count,
                audio: self.audio,
            }),
            "transcript" => Output::Transcript(Transcript { file }),
            "beats" => Output::Beats(Beats { file }),
            "raster" => Output::Raster(Raster {
                file,
                width: self.width,
                height: self.height,
                channels: self.channels,
                dtype: self.dtype,
                byte_order: self.byte_order,
                layout: self.layout,
                count: self.fps.map(|_| self.count),
                fps: self.fps,
            }),
            "intrinsics" => Output::Intrinsics(Intrinsics { file }),
            "embedding" => Output::Embedding(Embedding { file }),
            "detections" => Output::Detections(Detections { file }),
            "shots" => Output::Shots(Shots { file }),
            "tracks" => Output::Tracks(Tracks { file }),
            "poses" => Output::Poses(Poses { file }),
            "faces" => Output::Faces(Faces { file }),
            "caption" => Output::Caption(Caption { file }),
            "classes" => Output::Classes(Classes { file }),
            "trajectories" => Output::Trajectories(Trajectories { file }),
            "cameras" => Output::Cameras(Cameras { file }),
            "images" => Output::Images(Images {
                items: self
                    .items
                    .into_iter()
                    .enumerate()
                    .map(|(i, item)| Image {
                        file: File {
                            name: format!("{}/{i}", self.name),
                            media_type: self.media_type.clone(),
                            size: item.size,
                            sha256: item.sha256,
                            origin: item.file,
                            moves: moves.clone(),
                        },
                        width: self.width,
                        height: self.height,
                    })
                    .collect(),
                name: self.name.clone(),
                media_type: self.media_type,
                count: self.count,
                width: self.width,
                height: self.height,
                fps: self.fps,
            }),
            other => {
                return Err(Error::new(
                    Code::Internal,
                    format!("output {} of unknown type {other:?}", self.name),
                ));
            }
        };
        Ok((self.name, output))
    }
}

pub(crate) trait FromOutput: Sized {
    fn from_output(output: Output) -> Option<Self>;
}

macro_rules! from_output {
    ($($t:ident),*) => {$(
        impl FromOutput for $t {
            fn from_output(output: Output) -> Option<Self> {
                match output {
                    Output::$t(o) => Some(o),
                    _ => None,
                }
            }
        }
    )*};
}

from_output!(
    Image,
    Images,
    Audio,
    Video,
    Transcript,
    Beats,
    Raster,
    Intrinsics,
    Embedding,
    Detections,
    Shots,
    Tracks,
    Poses,
    Faces,
    Caption,
    Classes,
    Trajectories,
    Cameras
);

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

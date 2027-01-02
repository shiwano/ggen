// Code generated from openapi.json by tests/kinds.rs. DO NOT EDIT.

use std::io;
use std::ops::Deref;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::binary::Backend;
use crate::error::Result;
use crate::outputs::{
    File, FromOutput, Images, Metadata, RawResult, read_json, take, take_optional,
};
use crate::request::{
    Component, ComponentWithLoras, Request, VideoFormats, decode_request, encode, is_default,
    sealed,
};

/// The kind of an [`Error`](crate::Error): one of the server's error codes, [`Code::BinaryUnavailable`] or [`Code::ProcessExited`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Code {
    InputInvalid,
    Unsupported,
    ModelUnavailable,
    NotFound,
    JobConflict,
    Unauthorized,
    PayloadTooLarge,
    RequestTimeout,
    OutOfMemory,
    Cancelled,
    VersionMismatch,
    ProviderFailed,
    ServerStopping,
    Internal,
    BinaryUnavailable,
    ProcessExited,
}

impl Code {
    pub fn as_str(self) -> &'static str {
        match self {
            Code::InputInvalid => "INPUT_INVALID",
            Code::Unsupported => "UNSUPPORTED",
            Code::ModelUnavailable => "MODEL_UNAVAILABLE",
            Code::NotFound => "NOT_FOUND",
            Code::JobConflict => "JOB_CONFLICT",
            Code::Unauthorized => "UNAUTHORIZED",
            Code::PayloadTooLarge => "PAYLOAD_TOO_LARGE",
            Code::RequestTimeout => "REQUEST_TIMEOUT",
            Code::OutOfMemory => "OUT_OF_MEMORY",
            Code::Cancelled => "CANCELLED",
            Code::VersionMismatch => "VERSION_MISMATCH",
            Code::ProviderFailed => "PROVIDER_FAILED",
            Code::ServerStopping => "SERVER_STOPPING",
            Code::Internal => "INTERNAL",
            Code::BinaryUnavailable => "BINARY_UNAVAILABLE",
            Code::ProcessExited => "PROCESS_EXITED",
        }
    }

    /// The code of `name`, [`Code::Internal`] for one this crate does not know.
    pub(crate) fn parse(name: &str) -> Code {
        match name {
            "INPUT_INVALID" => Code::InputInvalid,
            "UNSUPPORTED" => Code::Unsupported,
            "MODEL_UNAVAILABLE" => Code::ModelUnavailable,
            "NOT_FOUND" => Code::NotFound,
            "JOB_CONFLICT" => Code::JobConflict,
            "UNAUTHORIZED" => Code::Unauthorized,
            "PAYLOAD_TOO_LARGE" => Code::PayloadTooLarge,
            "REQUEST_TIMEOUT" => Code::RequestTimeout,
            "OUT_OF_MEMORY" => Code::OutOfMemory,
            "CANCELLED" => Code::Cancelled,
            "VERSION_MISMATCH" => Code::VersionMismatch,
            "PROVIDER_FAILED" => Code::ProviderFailed,
            "SERVER_STOPPING" => Code::ServerStopping,
            "INTERNAL" => Code::Internal,
            "BINARY_UNAVAILABLE" => Code::BinaryUnavailable,
            "PROCESS_EXITED" => Code::ProcessExited,
            _ => Code::Internal,
        }
    }
}

/// The state of the server.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Health {
    pub backend: Backend,
    /// The `index` of the device in `devices` that runs jobs.
    pub device: u32,
    pub devices: Vec<HealthDevice>,
    /// The loaded model, if any.
    pub loaded: Option<LoadedSession>,
    pub status: String,
    pub version: String,
}

/// A device of the session's backend. Memory is in bytes.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct HealthDevice {
    pub index: u32,
    /// Bytes.
    #[serde(rename = "memoryFree")]
    pub memory_free: u64,
    /// Bytes.
    #[serde(rename = "memoryTotal")]
    pub memory_total: u64,
    pub name: String,
}

/// The model configuration a session holds.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct LoadedSession {
    #[serde(rename = "configId")]
    pub config_id: String,
    pub family: String,
    /// `None` for the family's default variant.
    pub variant: Option<String>,
}

/// One line of a job log.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct LogRecord {
    pub level: String,
    pub message: String,
}

/// An input file: `path` in a request. The request of a result has `upload`, the uploaded content the session ran with, in its place.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Media {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upload: Option<String>,
}

/// An input file placed at a frame.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuideMedia {
    pub frame: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upload: Option<String>,
}

/// A WebM file, or frames with their frame rate and an optional audio track.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum VideoInput {
    Frames {
        #[serde(skip_serializing_if = "Option::is_none")]
        audio: Option<Media>,
        fps: f64,
        #[serde(default)]
        frames: Vec<Media>,
    },
    File(Media),
}

/// An earlier take: its text and its audio.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Take {
    pub audio: Media,
    pub text: String,
}

/// A voice sample: its audio and what it says.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceReference {
    pub audio: Media,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// A pixel in the image.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Point {
    /// Whether the pixel belongs to the subject; `None` is `true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreground: Option<bool>,
    pub x: u32,
    pub y: u32,
}

/// The region [x0, x1) × [y0, y1) in the image.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoundingBox {
    pub x0: u32,
    pub x1: u32,
    pub y0: u32,
    pub y1: u32,
}

/// The contents of a [`Beats`](crate::Beats).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BeatsContent {
    /// Each beat's time in seconds from the start of the audio, in order.
    pub beats: Vec<f64>,
    /// The beats that start a bar, in order.
    pub downbeats: Vec<f64>,
}

/// The camera that a frame of a video was taken with.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Camera {
    /// The 3×4 matrix [R | t], row by row: the point p of the world is at R p + t from the camera, X to the right, Y down and Z forward.
    pub extrinsics: [[f64; 4]; 3],
    /// The 3×3 camera matrix in pixels, row by row, with the center of the top-left pixel at (0.5, 0.5).
    pub intrinsics: [[f64; 3]; 3],
}

/// The contents of a [`Cameras`](crate::Cameras).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CamerasContent {
    /// One for each frame.
    pub cameras: Vec<Camera>,
    /// The frame rate of the video.
    pub fps: f64,
}

/// The contents of a [`Caption`](crate::Caption).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptionContent {
    /// What the image or video shows, in English.
    pub text: String,
}

/// How likely a class is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClassScore {
    /// The name of the class.
    pub label: String,
    /// From 0 to 1. Those of all classes add up to 1.
    pub score: f64,
}

/// The contents of a [`Classes`](crate::Classes).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClassesContent {
    /// Every class of the model, by descending score.
    pub classes: Vec<ClassScore>,
}

/// An object found in an image.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Detection {
    #[serde(rename = "box")]
    pub bounding_box: BoundingBox,
    /// The name of the object's class, or the prompt that names it.
    pub label: String,
    /// From 0 to 1.
    pub score: f64,
}

/// The contents of a [`Detections`](crate::Detections).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DetectionsContent {
    /// The objects found, by descending score.
    pub detections: Vec<Detection>,
}

/// The contents of an [`Embedding`](crate::Embedding).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EmbeddingContent {
    /// Unit length: the dot product of two vectors is their cosine similarity.
    pub vector: Vec<f64>,
}

/// A point of a face.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Landmark {
    /// In pixels from the left edge of the image, which it can lie outside of.
    pub x: f64,
    /// In pixels from the top edge of the image, which it can lie outside of.
    pub y: f64,
}

/// A face found in an image.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Face {
    #[serde(rename = "box")]
    pub bounding_box: BoundingBox,
    /// The five of the face, in order: the subject's right eye, left eye, nose tip, right mouth corner and left mouth corner.
    pub landmarks: Vec<Landmark>,
    /// From 0 to 1.
    pub score: f64,
}

/// The contents of a [`Faces`](crate::Faces).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FacesContent {
    /// The faces found, by descending score.
    pub faces: Vec<Face>,
}

/// The contents of an [`Intrinsics`](crate::Intrinsics).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct IntrinsicsContent {
    /// The 3×3 camera matrix in pixels, row by row, with the center of the top-left pixel at (0.5, 0.5).
    pub matrix: [[f64; 3]; 3],
}

/// A point of a body.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Keypoint {
    /// How sure the model is of the point. At 0 or below, `x` and `y` have no meaning.
    pub score: f64,
    /// In pixels from the left edge of the image, which it can lie outside of.
    pub x: f64,
    /// In pixels from the top edge of the image, which it can lie outside of.
    pub y: f64,
}

/// A person in an image.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pose {
    /// The 133 keypoints of COCO-WholeBody in its order: 17 of the body from the nose down, 6 of the feet, 68 of the face, 21 of the left hand and 21 of the right.
    pub keypoints: Vec<Keypoint>,
}

/// The contents of a [`Poses`](crate::Poses).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PosesContent {
    /// The people, in the order of `boxes`.
    pub poses: Vec<Pose>,
}

/// The frames [start, end) of a video.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shot {
    pub end: u32,
    pub start: u32,
}

/// The contents of a [`Shots`](crate::Shots).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShotsContent {
    /// The frame rate of the video.
    pub fps: f64,
    /// The shots, in order.
    pub shots: Vec<Shot>,
}

/// Where an object is in a frame of a video.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TrackedBox {
    #[serde(rename = "box")]
    pub bounding_box: BoundingBox,
    /// 0-based.
    pub frame: u32,
    /// From 0 to 1.
    pub score: f64,
}

/// An object followed through a video.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ObjectTrack {
    /// Where the object is, by frame.
    pub boxes: Vec<TrackedBox>,
    /// The number of the object, from 1.
    pub id: u32,
    /// The name of the object's class, or the prompt that names it.
    pub label: String,
}

/// The contents of a [`Tracks`](crate::Tracks).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TracksContent {
    /// The frame rate of the video.
    pub fps: f64,
    /// The objects, by `id`.
    pub tracks: Vec<ObjectTrack>,
}

/// Where a point is in a frame of a video.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TrackedPoint {
    /// Whether the point is in sight. Where it is not, its place is a guess.
    pub visible: bool,
    /// In pixels from the left edge of the frame, which it can lie outside of.
    pub x: f64,
    /// In pixels from the top edge of the frame, which it can lie outside of.
    pub y: f64,
}

/// Where a point goes through a video.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Trajectory {
    /// One for each frame.
    pub positions: Vec<TrackedPoint>,
}

/// The contents of a [`Trajectories`](crate::Trajectories).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TrajectoriesContent {
    /// The frame rate of the video.
    pub fps: f64,
    /// One for each of `points`, in its order.
    pub trajectories: Vec<Trajectory>,
}

/// A part of a transcript, timed in seconds from the start of the audio.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TranscriptSpan {
    /// Seconds from the start of the audio.
    pub end: f64,
    /// The speaker's label, `None` when the family does not tell speakers apart.
    pub speaker: Option<String>,
    /// Seconds from the start of the audio.
    pub start: f64,
    pub text: String,
}

/// The contents of a [`Transcript`](crate::Transcript).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TranscriptContent {
    /// The language's code, `None` when no speech was heard.
    pub language: Option<String>,
    /// The transcript's parts in order, each a word, a character, a tokenizer piece or a speaker's turn by the family and the language.
    pub spans: Vec<TranscriptSpan>,
    pub text: String,
}

/// An output of a job.
#[derive(Clone, Debug)]
pub enum Output {
    Audio(Audio),
    Beats(Beats),
    Cameras(Cameras),
    Caption(Caption),
    Classes(Classes),
    Detections(Detections),
    Embedding(Embedding),
    Faces(Faces),
    Image(Image),
    Images(Images),
    Intrinsics(Intrinsics),
    Poses(Poses),
    Raster(Raster),
    Shots(Shots),
    Tracks(Tracks),
    Trajectories(Trajectories),
    Transcript(Transcript),
    Video(Video),
}

impl Output {
    /// The output of type `kind`, or `None` for an unknown one.
    pub(crate) fn decode(kind: &str, file: File, metadata: &Metadata) -> Result<Option<Self>> {
        Ok(Some(match kind {
            "audio" => Self::Audio(Audio {
                file,
                channels: metadata.get("channels")?,
                sample_rate: metadata.get("sampleRate")?,
            }),
            "beats" => Self::Beats(Beats { file }),
            "cameras" => Self::Cameras(Cameras { file }),
            "caption" => Self::Caption(Caption { file }),
            "classes" => Self::Classes(Classes { file }),
            "detections" => Self::Detections(Detections { file }),
            "embedding" => Self::Embedding(Embedding { file }),
            "faces" => Self::Faces(Faces { file }),
            "image" => Self::Image(Image {
                file,
                height: metadata.get("height")?,
                width: metadata.get("width")?,
            }),
            "images" => Self::Images(Images::decode(file, metadata)?),
            "intrinsics" => Self::Intrinsics(Intrinsics { file }),
            "poses" => Self::Poses(Poses { file }),
            "raster" => Self::Raster(Raster {
                file,
                byte_order: metadata.get("byteOrder")?,
                channels: metadata.get("channels")?,
                count: metadata.get("count")?,
                dtype: metadata.get("dtype")?,
                fps: metadata.get("fps")?,
                height: metadata.get("height")?,
                layout: metadata.get("layout")?,
                width: metadata.get("width")?,
            }),
            "shots" => Self::Shots(Shots { file }),
            "tracks" => Self::Tracks(Tracks { file }),
            "trajectories" => Self::Trajectories(Trajectories { file }),
            "transcript" => Self::Transcript(Transcript { file }),
            "video" => Self::Video(Video {
                file,
                audio: metadata.get("audio")?,
                count: metadata.get("count")?,
                fps: metadata.get("fps")?,
                height: metadata.get("height")?,
                width: metadata.get("width")?,
            }),
            _ => return Ok(None),
        }))
    }
}

/// A WAV or Ogg Vorbis file.
#[derive(Clone, Debug)]
pub struct Audio {
    pub file: File,
    pub channels: u32,
    pub sample_rate: u32,
}

impl Deref for Audio {
    type Target = File;

    fn deref(&self) -> &File {
        &self.file
    }
}

impl FromOutput for Audio {
    fn from_output(output: Output) -> Option<Self> {
        match output {
            Output::Audio(o) => Some(o),
            _ => None,
        }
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
        read_json(&self.file).await
    }
}

impl Deref for Beats {
    type Target = File;

    fn deref(&self) -> &File {
        &self.file
    }
}

impl FromOutput for Beats {
    fn from_output(output: Output) -> Option<Self> {
        match output {
            Output::Beats(o) => Some(o),
            _ => None,
        }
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
        read_json(&self.file).await
    }
}

impl Deref for Cameras {
    type Target = File;

    fn deref(&self) -> &File {
        &self.file
    }
}

impl FromOutput for Cameras {
    fn from_output(output: Output) -> Option<Self> {
        match output {
            Output::Cameras(o) => Some(o),
            _ => None,
        }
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
        read_json(&self.file).await
    }
}

impl Deref for Caption {
    type Target = File;

    fn deref(&self) -> &File {
        &self.file
    }
}

impl FromOutput for Caption {
    fn from_output(output: Output) -> Option<Self> {
        match output {
            Output::Caption(o) => Some(o),
            _ => None,
        }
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
        read_json(&self.file).await
    }
}

impl Deref for Classes {
    type Target = File;

    fn deref(&self) -> &File {
        &self.file
    }
}

impl FromOutput for Classes {
    fn from_output(output: Output) -> Option<Self> {
        match output {
            Output::Classes(o) => Some(o),
            _ => None,
        }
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
        read_json(&self.file).await
    }
}

impl Deref for Detections {
    type Target = File;

    fn deref(&self) -> &File {
        &self.file
    }
}

impl FromOutput for Detections {
    fn from_output(output: Output) -> Option<Self> {
        match output {
            Output::Detections(o) => Some(o),
            _ => None,
        }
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
        read_json(&self.file).await
    }
}

impl Deref for Embedding {
    type Target = File;

    fn deref(&self) -> &File {
        &self.file
    }
}

impl FromOutput for Embedding {
    fn from_output(output: Output) -> Option<Self> {
        match output {
            Output::Embedding(o) => Some(o),
            _ => None,
        }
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
        read_json(&self.file).await
    }
}

impl Deref for Faces {
    type Target = File;

    fn deref(&self) -> &File {
        &self.file
    }
}

impl FromOutput for Faces {
    fn from_output(output: Output) -> Option<Self> {
        match output {
            Output::Faces(o) => Some(o),
            _ => None,
        }
    }
}

/// A PNG image.
#[derive(Clone, Debug)]
pub struct Image {
    pub file: File,
    pub height: u32,
    pub width: u32,
}

impl Deref for Image {
    type Target = File;

    fn deref(&self) -> &File {
        &self.file
    }
}

impl FromOutput for Image {
    fn from_output(output: Output) -> Option<Self> {
        match output {
            Output::Image(o) => Some(o),
            _ => None,
        }
    }
}

impl FromOutput for Images {
    fn from_output(output: Output) -> Option<Self> {
        match output {
            Output::Images(o) => Some(o),
            _ => None,
        }
    }
}

/// An [`IntrinsicsContent`] as JSON.
#[derive(Clone, Debug)]
pub struct Intrinsics {
    pub file: File,
}

impl Intrinsics {
    /// Reads and parses the file.
    pub async fn read(&self) -> io::Result<IntrinsicsContent> {
        read_json(&self.file).await
    }
}

impl Deref for Intrinsics {
    type Target = File;

    fn deref(&self) -> &File {
        &self.file
    }
}

impl FromOutput for Intrinsics {
    fn from_output(output: Output) -> Option<Self> {
        match output {
            Output::Intrinsics(o) => Some(o),
            _ => None,
        }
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
        read_json(&self.file).await
    }
}

impl Deref for Poses {
    type Target = File;

    fn deref(&self) -> &File {
        &self.file
    }
}

impl FromOutput for Poses {
    fn from_output(output: Output) -> Option<Self> {
        match output {
            Output::Poses(o) => Some(o),
            _ => None,
        }
    }
}

/// Float32 values without a header, `channels` per pixel, row by row from the top left; for video, frame after frame.
#[derive(Clone, Debug)]
pub struct Raster {
    pub file: File,
    pub byte_order: String,
    pub channels: u32,
    /// The number of frames. Present for video.
    pub count: Option<u32>,
    pub dtype: String,
    /// Present for video.
    pub fps: Option<f64>,
    pub height: u32,
    pub layout: String,
    pub width: u32,
}

impl Deref for Raster {
    type Target = File;

    fn deref(&self) -> &File {
        &self.file
    }
}

impl FromOutput for Raster {
    fn from_output(output: Output) -> Option<Self> {
        match output {
            Output::Raster(o) => Some(o),
            _ => None,
        }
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
        read_json(&self.file).await
    }
}

impl Deref for Shots {
    type Target = File;

    fn deref(&self) -> &File {
        &self.file
    }
}

impl FromOutput for Shots {
    fn from_output(output: Output) -> Option<Self> {
        match output {
            Output::Shots(o) => Some(o),
            _ => None,
        }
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
        read_json(&self.file).await
    }
}

impl Deref for Tracks {
    type Target = File;

    fn deref(&self) -> &File {
        &self.file
    }
}

impl FromOutput for Tracks {
    fn from_output(output: Output) -> Option<Self> {
        match output {
            Output::Tracks(o) => Some(o),
            _ => None,
        }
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
        read_json(&self.file).await
    }
}

impl Deref for Trajectories {
    type Target = File;

    fn deref(&self) -> &File {
        &self.file
    }
}

impl FromOutput for Trajectories {
    fn from_output(output: Output) -> Option<Self> {
        match output {
            Output::Trajectories(o) => Some(o),
            _ => None,
        }
    }
}

/// A [`TranscriptContent`] as JSON.
#[derive(Clone, Debug)]
pub struct Transcript {
    pub file: File,
}

impl Transcript {
    /// Reads and parses the file.
    pub async fn read(&self) -> io::Result<TranscriptContent> {
        read_json(&self.file).await
    }
}

impl Deref for Transcript {
    type Target = File;

    fn deref(&self) -> &File {
        &self.file
    }
}

impl FromOutput for Transcript {
    fn from_output(output: Output) -> Option<Self> {
        match output {
            Output::Transcript(o) => Some(o),
            _ => None,
        }
    }
}

/// A WebM file of `count` frames.
#[derive(Clone, Debug)]
pub struct Video {
    pub file: File,
    /// The audio track, if any.
    pub audio: Option<AudioTrack>,
    /// Number of frames.
    pub count: u32,
    pub fps: f64,
    pub height: u32,
    pub width: u32,
}

/// The audio track of a [`Video`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioTrack {
    pub channels: u32,
    #[serde(rename = "sampleRate")]
    pub sample_rate: u32,
}

impl Deref for Video {
    type Target = File;

    fn deref(&self) -> &File {
        &self.file
    }
}

impl FromOutput for Video {
    fn from_output(output: Output) -> Option<Self> {
        match output {
            Output::Video(o) => Some(o),
            _ => None,
        }
    }
}

/// An audio output format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AudioFormat {
    Wav,
    Ogg,
}

/// The formats of an audio output. `None` is `wav`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioFormats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<AudioFormat>,
}

/// A beats output format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BeatsFormat {
    Json,
}

/// The formats of a beats output. `None` is `json`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BeatsFormats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub beats: Option<BeatsFormat>,
}

/// A caption output format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CaptionFormat {
    Json,
}

/// The formats of a caption output. `None` is `json`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptionFormats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<CaptionFormat>,
}

/// A classes output format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClassesFormat {
    Json,
}

/// The formats of a classes output. `None` is `json`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassesFormats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub classes: Option<ClassesFormat>,
}

/// A detections output format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DetectionsFormat {
    Json,
}

/// The formats of a detections output. `None` is `json`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DetectionsFormats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detections: Option<DetectionsFormat>,
}

/// An embedding output format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EmbeddingFormat {
    Json,
}

/// The formats of an embedding output. `None` is `json`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmbeddingFormats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub embedding: Option<EmbeddingFormat>,
}

/// A faces output format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FacesFormat {
    Json,
}

/// The formats of a faces output. `None` is `json`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FacesFormats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub faces: Option<FacesFormat>,
}

/// An image output format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ImageFormat {
    Png,
}

/// The formats of an image output. `None` is `png`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageFormats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<ImageFormat>,
}

/// A poses output format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PosesFormat {
    Json,
}

/// The formats of a poses output. `None` is `json`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PosesFormats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poses: Option<PosesFormat>,
}

/// A raster output format: little-endian float32 values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RasterFormat {
    F32,
}

/// The formats of a raster output. `None` is `f32`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RasterFormats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raster: Option<RasterFormat>,
}

/// A shots output format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ShotsFormat {
    Json,
}

/// The formats of a shots output. `None` is `json`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShotsFormats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shots: Option<ShotsFormat>,
}

/// A tracks output format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TracksFormat {
    Json,
}

/// The formats of a tracks output. `None` is `json`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TracksFormats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracks: Option<TracksFormat>,
}

/// A trajectories output format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TrajectoriesFormat {
    Json,
}

/// The formats of a trajectories output. `None` is `json`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrajectoriesFormats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trajectories: Option<TrajectoriesFormat>,
}

/// A transcript output format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TranscriptFormat {
    Json,
}

/// The formats of a transcript output. `None` is `json`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscriptFormats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transcript: Option<TranscriptFormat>,
}

/// The input keys of `kind` that hold files.
pub(crate) fn media_inputs(kind: &str) -> &'static [&'static str] {
    match kind {
        "anyline/image.lineart" => &["images"],
        "beat_this/audio.beats" => &["audios"],
        "ben2/image.matte" => &["images"],
        "birefnet/image.matte" => &["images"],
        "birefnet:matting/image.matte" => &["images"],
        "bs_roformer/audio.separate" => &["audios"],
        "chatterbox/audio.revoice" => &["audios", "references"],
        "chatterbox/audio.speech" => &["references"],
        "cohere_asr2/audio.transcribe" => &["audios"],
        "cosyvoice3/audio.revoice" => &["audios", "references"],
        "cosyvoice3/audio.speech" => &["references"],
        "cotracker3/video.track" => &["videos"],
        "ddcolor/image.colorize" => &["images"],
        "depth_anything3/image.geometry" => &["images"],
        "depth_anything3:video/video.geometry" => &["videos"],
        "dinov2/image.embed" => &["images"],
        "dwpose/image.pose" => &["images"],
        "fgt/video.inpaint" => &["masks", "videos"],
        "fibo2/image.edit" => &["images"],
        "fish_drama3/audio.speech" => &["previousTakes", "references"],
        "flux3/image.edit" => &["images"],
        "git/image.caption" => &["images"],
        "git:vatex/video.caption" => &["videos"],
        "htdemucs/audio.separate" => &["audios"],
        "irodori_tts/audio.speech" => &["references"],
        "kandinsky_imagesr/image.upscale" => &["images"],
        "lama/image.inpaint" => &["images", "masks"],
        "ltx2/video.generate" => &["images"],
        "ltx2:base/video.generate" => &["images"],
        "meanvc2/audio.revoice" => &["audios", "references"],
        "minimax_h3/video.generate" => &["images"],
        "minimax_h3:base/video.generate" => &["images"],
        "minimax_h3:ref2va/video.generate" => {
            &["audios", "guideAudios", "guideImages", "images", "videos"]
        }
        "minimax_h3:ref2va_base/video.generate" => {
            &["audios", "guideAudios", "guideImages", "images", "videos"]
        }
        "minimax_h3_image/image.edit" => &["images"],
        "moge2/image.geometry" => &["images"],
        "moge3/image.geometry" => &["images"],
        "moss_transcribe_diarize/audio.transcribe" => &["audios"],
        "nafnet/image.enhance" => &["images"],
        "nafnet:deblur/image.enhance" => &["images"],
        "qwen3_asr/audio.transcribe" => &["audios"],
        "qwen3_tts/audio.speech" => &["references"],
        "qwen_image2_1/image.edit" => &["images"],
        "real_cugan/image.upscale" => &["images"],
        "realesrgan/image.upscale" => &["images"],
        "realesrgan:animevideov3/image.upscale" => &["images"],
        "relay_vsr/video.upscale" => &["videos"],
        "rf_detr/image.detect" => &["images"],
        "rf_detr/video.track" => &["videos"],
        "rife/video.interpolate" => &["videos"],
        "rtmw/image.pose" => &["images"],
        "sam/image.segment" => &["images"],
        "sam2_1/image.segment" => &["images"],
        "sam2_1/video.segment" => &["videos"],
        "sam3/image.segment" => &["images"],
        "sam3_1/image.segment" => &["images"],
        "sam3_1/video.segment" => &["videos"],
        "seedvr2/video.upscale" => &["videos"],
        "sidon/audio.enhance" => &["audios"],
        "siglip2/image.embed" => &["images"],
        "transnet2/video.shots" => &["videos"],
        "video_depth_anything/video.geometry" => &["videos"],
        "video_depth_anything:metric/video.geometry" => &["videos"],
        "videomae/video.classify" => &["videos"],
        "videoprism/video.embed" => &["videos"],
        "vitmatte/image.matte" => &["images", "masks"],
        "voice_isolator/audio.enhance" => &["audios"],
        "voxcpm2/audio.speech" => &["references"],
        "yunet/image.detect" => &["images"],
        "zonos2/audio.speech" => &["references"],
        "zonos3/audio.speech" => &["references"],
        _ => &[],
    }
}

/// The keys inside a media input that hold files.
pub(crate) const NESTED_MEDIA: &[&str] = &["audio", "frames"];

/// A sampling method.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Sampler {
    #[serde(rename = "euler")]
    Euler,
    #[serde(rename = "euler_a")]
    EulerA,
    #[serde(rename = "heun")]
    Heun,
    #[serde(rename = "dpm2")]
    Dpm2,
    #[serde(rename = "dpm++2s_a")]
    Dpmpp2sA,
    #[serde(rename = "dpm++2m")]
    Dpmpp2m,
    #[serde(rename = "dpm++2mv2")]
    Dpmpp2mv2,
    #[serde(rename = "ipndm")]
    Ipndm,
    #[serde(rename = "ipndm_v")]
    IpndmV,
    #[serde(rename = "lcm")]
    Lcm,
    #[serde(rename = "ddim_trailing")]
    DdimTrailing,
    #[serde(rename = "tcd")]
    Tcd,
    #[serde(rename = "res_multistep")]
    ResMultistep,
    #[serde(rename = "res_2s")]
    Res2s,
    #[serde(rename = "er_sde")]
    ErSde,
    #[serde(rename = "euler_cfg_pp")]
    EulerCfgPp,
    #[serde(rename = "euler_ge")]
    EulerGe,
    #[serde(rename = "lms")]
    Lms,
}

/// A noise schedule.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Scheduler {
    #[serde(rename = "discrete")]
    Discrete,
    #[serde(rename = "karras")]
    Karras,
    #[serde(rename = "exponential")]
    Exponential,
    #[serde(rename = "sgm_uniform")]
    SgmUniform,
    #[serde(rename = "simple")]
    Simple,
    #[serde(rename = "smoothstep")]
    Smoothstep,
    #[serde(rename = "kl_optimal")]
    KlOptimal,
    #[serde(rename = "lcm")]
    Lcm,
    #[serde(rename = "bong_tangent")]
    BongTangent,
    #[serde(rename = "ltx2")]
    Ltx2,
    #[serde(rename = "logit_normal")]
    LogitNormal,
    #[serde(rename = "flux2")]
    Flux2,
    #[serde(rename = "flux")]
    Flux,
    #[serde(rename = "beta")]
    Beta,
    #[serde(rename = "llada_image")]
    LladaImage,
}

/// A request of `ace_step/audio.generate`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AceStepAudioGenerate {
    pub inputs: AceStepAudioGenerateInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: AudioFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: AceStepAudioGenerateComponents,
}

/// The inputs of `ace_step/audio.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AceStepAudioGenerateInputs {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bpm: Option<u32>,
    #[serde(rename = "cfgScale", skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyscale: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(rename = "lmCfgScale", skip_serializing_if = "Option::is_none")]
    pub lm_cfg_scale: Option<f64>,
    #[serde(
        rename = "lmRepetitionPenalty",
        skip_serializing_if = "Option::is_none"
    )]
    pub lm_repetition_penalty: Option<f64>,
    #[serde(rename = "lmTemperature", skip_serializing_if = "Option::is_none")]
    pub lm_temperature: Option<f64>,
    #[serde(rename = "lmTopK", skip_serializing_if = "Option::is_none")]
    pub lm_top_k: Option<u32>,
    #[serde(rename = "lmTopP", skip_serializing_if = "Option::is_none")]
    pub lm_top_p: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lyrics: Option<String>,
    #[serde(rename = "negativePrompt", skip_serializing_if = "Option::is_none")]
    pub negative_prompt: Option<String>,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampler: Option<AceStepAudioGenerateSampler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shift: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thinking: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timesignature: Option<String>,
}

/// The `sampler` of [`AceStepAudioGenerateInputs`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AceStepAudioGenerateSampler {
    #[serde(rename = "euler")]
    Euler,
    #[serde(rename = "heun")]
    Heun,
}

/// The components of `ace_step/audio.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AceStepAudioGenerateComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `ace_step/audio.generate`.
#[derive(Clone, Debug)]
pub struct AceStepAudioGenerateResult {
    pub audio: Audio,
    /// The request as run, with defaults and the seed filled in.
    pub request: AceStepAudioGenerate,
}

impl sealed::Sealed for AceStepAudioGenerate {}

impl Request for AceStepAudioGenerate {
    type Result = AceStepAudioGenerateResult;

    fn encode(&self) -> Result<Value> {
        encode("ace_step/audio.generate", self)
    }

    fn decode(mut result: RawResult) -> Result<AceStepAudioGenerateResult> {
        Ok(AceStepAudioGenerateResult {
            audio: take(&mut result.outputs, "audio")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `anima/image.generate`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AnimaImageGenerate {
    pub inputs: AnimaImageGenerateInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ImageFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: AnimaImageGenerateComponents,
}

/// The inputs of `anima/image.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AnimaImageGenerateInputs {
    #[serde(rename = "cfgScale", skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eta: Option<f64>,
    pub height: u32,
    #[serde(rename = "negativePrompt", skip_serializing_if = "Option::is_none")]
    pub negative_prompt: Option<String>,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampler: Option<Sampler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduler: Option<Scheduler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shift: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
    pub width: u32,
}

/// The components of `anima/image.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AnimaImageGenerateComponents {
    #[serde(rename = "diffusionModel", skip_serializing_if = "Option::is_none")]
    pub diffusion_model: Option<ComponentWithLoras>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vae: Option<Component>,
}

/// The result of `anima/image.generate`.
#[derive(Clone, Debug)]
pub struct AnimaImageGenerateResult {
    pub image: Image,
    /// The request as run, with defaults and the seed filled in.
    pub request: AnimaImageGenerate,
}

impl sealed::Sealed for AnimaImageGenerate {}

impl Request for AnimaImageGenerate {
    type Result = AnimaImageGenerateResult;

    fn encode(&self) -> Result<Value> {
        encode("anima/image.generate", self)
    }

    fn decode(mut result: RawResult) -> Result<AnimaImageGenerateResult> {
        Ok(AnimaImageGenerateResult {
            image: take(&mut result.outputs, "image")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `anyline/image.lineart`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AnylineImageLineart {
    pub inputs: AnylineImageLineartInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ImageFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: AnylineImageLineartComponents,
}

/// The inputs of `anyline/image.lineart`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AnylineImageLineartInputs {
    #[serde(default)]
    pub images: Vec<Media>,
    #[serde(rename = "inputSize", skip_serializing_if = "Option::is_none")]
    pub input_size: Option<u32>,
    #[serde(rename = "lowerBound", skip_serializing_if = "Option::is_none")]
    pub lower_bound: Option<u32>,
    #[serde(rename = "minSize", skip_serializing_if = "Option::is_none")]
    pub min_size: Option<u32>,
    #[serde(rename = "upperBound", skip_serializing_if = "Option::is_none")]
    pub upper_bound: Option<u32>,
}

/// The components of `anyline/image.lineart`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AnylineImageLineartComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `anyline/image.lineart`.
#[derive(Clone, Debug)]
pub struct AnylineImageLineartResult {
    pub image: Image,
    /// The request as run, with defaults and the seed filled in.
    pub request: AnylineImageLineart,
}

impl sealed::Sealed for AnylineImageLineart {}

impl Request for AnylineImageLineart {
    type Result = AnylineImageLineartResult;

    fn encode(&self) -> Result<Value> {
        encode("anyline/image.lineart", self)
    }

    fn decode(mut result: RawResult) -> Result<AnylineImageLineartResult> {
        Ok(AnylineImageLineartResult {
            image: take(&mut result.outputs, "image")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `beat_this/audio.beats`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BeatThisAudioBeats {
    pub inputs: BeatThisAudioBeatsInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: BeatsFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: BeatThisAudioBeatsComponents,
}

/// The inputs of `beat_this/audio.beats`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BeatThisAudioBeatsInputs {
    #[serde(default)]
    pub audios: Vec<Media>,
}

/// The components of `beat_this/audio.beats`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BeatThisAudioBeatsComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `beat_this/audio.beats`.
#[derive(Clone, Debug)]
pub struct BeatThisAudioBeatsResult {
    pub beats: Beats,
    /// The request as run, with defaults and the seed filled in.
    pub request: BeatThisAudioBeats,
}

impl sealed::Sealed for BeatThisAudioBeats {}

impl Request for BeatThisAudioBeats {
    type Result = BeatThisAudioBeatsResult;

    fn encode(&self) -> Result<Value> {
        encode("beat_this/audio.beats", self)
    }

    fn decode(mut result: RawResult) -> Result<BeatThisAudioBeatsResult> {
        Ok(BeatThisAudioBeatsResult {
            beats: take(&mut result.outputs, "beats")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `ben2/image.matte`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ben2ImageMatte {
    pub inputs: Ben2ImageMatteInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ImageFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Ben2ImageMatteComponents,
}

/// The inputs of `ben2/image.matte`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ben2ImageMatteInputs {
    #[serde(default)]
    pub images: Vec<Media>,
    #[serde(rename = "inputSize", skip_serializing_if = "Option::is_none")]
    pub input_size: Option<u32>,
    #[serde(rename = "refineForeground", skip_serializing_if = "Option::is_none")]
    pub refine_foreground: Option<bool>,
}

/// The components of `ben2/image.matte`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ben2ImageMatteComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `ben2/image.matte`.
#[derive(Clone, Debug)]
pub struct Ben2ImageMatteResult {
    pub image: Image,
    pub mask: Image,
    /// The request as run, with defaults and the seed filled in.
    pub request: Ben2ImageMatte,
}

impl sealed::Sealed for Ben2ImageMatte {}

impl Request for Ben2ImageMatte {
    type Result = Ben2ImageMatteResult;

    fn encode(&self) -> Result<Value> {
        encode("ben2/image.matte", self)
    }

    fn decode(mut result: RawResult) -> Result<Ben2ImageMatteResult> {
        Ok(Ben2ImageMatteResult {
            image: take(&mut result.outputs, "image")?,
            mask: take(&mut result.outputs, "mask")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `birefnet/image.matte`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BirefnetImageMatte {
    pub inputs: BirefnetImageMatteInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ImageFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: BirefnetImageMatteComponents,
}

/// The inputs of `birefnet/image.matte`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BirefnetImageMatteInputs {
    #[serde(default)]
    pub images: Vec<Media>,
    #[serde(rename = "inputSize", skip_serializing_if = "Option::is_none")]
    pub input_size: Option<u32>,
}

/// The components of `birefnet/image.matte`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BirefnetImageMatteComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `birefnet/image.matte`.
#[derive(Clone, Debug)]
pub struct BirefnetImageMatteResult {
    pub image: Image,
    pub mask: Image,
    /// The request as run, with defaults and the seed filled in.
    pub request: BirefnetImageMatte,
}

impl sealed::Sealed for BirefnetImageMatte {}

impl Request for BirefnetImageMatte {
    type Result = BirefnetImageMatteResult;

    fn encode(&self) -> Result<Value> {
        encode("birefnet/image.matte", self)
    }

    fn decode(mut result: RawResult) -> Result<BirefnetImageMatteResult> {
        Ok(BirefnetImageMatteResult {
            image: take(&mut result.outputs, "image")?,
            mask: take(&mut result.outputs, "mask")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `birefnet:matting/image.matte`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BirefnetMattingImageMatte {
    pub inputs: BirefnetMattingImageMatteInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ImageFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: BirefnetMattingImageMatteComponents,
}

/// The inputs of `birefnet:matting/image.matte`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BirefnetMattingImageMatteInputs {
    #[serde(default)]
    pub images: Vec<Media>,
    #[serde(rename = "inputSize", skip_serializing_if = "Option::is_none")]
    pub input_size: Option<u32>,
}

/// The components of `birefnet:matting/image.matte`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BirefnetMattingImageMatteComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `birefnet:matting/image.matte`.
#[derive(Clone, Debug)]
pub struct BirefnetMattingImageMatteResult {
    pub image: Image,
    pub mask: Image,
    /// The request as run, with defaults and the seed filled in.
    pub request: BirefnetMattingImageMatte,
}

impl sealed::Sealed for BirefnetMattingImageMatte {}

impl Request for BirefnetMattingImageMatte {
    type Result = BirefnetMattingImageMatteResult;

    fn encode(&self) -> Result<Value> {
        encode("birefnet:matting/image.matte", self)
    }

    fn decode(mut result: RawResult) -> Result<BirefnetMattingImageMatteResult> {
        Ok(BirefnetMattingImageMatteResult {
            image: take(&mut result.outputs, "image")?,
            mask: take(&mut result.outputs, "mask")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `bs_roformer/audio.separate`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BsRoformerAudioSeparate {
    pub inputs: BsRoformerAudioSeparateInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: AudioFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: BsRoformerAudioSeparateComponents,
}

/// The inputs of `bs_roformer/audio.separate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BsRoformerAudioSeparateInputs {
    #[serde(default)]
    pub audios: Vec<Media>,
}

/// The components of `bs_roformer/audio.separate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BsRoformerAudioSeparateComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `bs_roformer/audio.separate`.
#[derive(Clone, Debug)]
pub struct BsRoformerAudioSeparateResult {
    pub instrumental: Audio,
    pub vocals: Audio,
    /// The request as run, with defaults and the seed filled in.
    pub request: BsRoformerAudioSeparate,
}

impl sealed::Sealed for BsRoformerAudioSeparate {}

impl Request for BsRoformerAudioSeparate {
    type Result = BsRoformerAudioSeparateResult;

    fn encode(&self) -> Result<Value> {
        encode("bs_roformer/audio.separate", self)
    }

    fn decode(mut result: RawResult) -> Result<BsRoformerAudioSeparateResult> {
        Ok(BsRoformerAudioSeparateResult {
            instrumental: take(&mut result.outputs, "instrumental")?,
            vocals: take(&mut result.outputs, "vocals")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `chatterbox/audio.revoice`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChatterboxAudioRevoice {
    pub inputs: ChatterboxAudioRevoiceInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: AudioFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: ChatterboxAudioRevoiceComponents,
}

/// The inputs of `chatterbox/audio.revoice`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChatterboxAudioRevoiceInputs {
    #[serde(default)]
    pub audios: Vec<Media>,
    #[serde(rename = "flowCfgScale", skip_serializing_if = "Option::is_none")]
    pub flow_cfg_scale: Option<f64>,
    #[serde(default)]
    pub references: Vec<VoiceReference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
}

/// The components of `chatterbox/audio.revoice`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChatterboxAudioRevoiceComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `chatterbox/audio.revoice`.
#[derive(Clone, Debug)]
pub struct ChatterboxAudioRevoiceResult {
    pub audio: Audio,
    /// The request as run, with defaults and the seed filled in.
    pub request: ChatterboxAudioRevoice,
}

impl sealed::Sealed for ChatterboxAudioRevoice {}

impl Request for ChatterboxAudioRevoice {
    type Result = ChatterboxAudioRevoiceResult;

    fn encode(&self) -> Result<Value> {
        encode("chatterbox/audio.revoice", self)
    }

    fn decode(mut result: RawResult) -> Result<ChatterboxAudioRevoiceResult> {
        Ok(ChatterboxAudioRevoiceResult {
            audio: take(&mut result.outputs, "audio")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `chatterbox/audio.speech`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChatterboxAudioSpeech {
    pub inputs: ChatterboxAudioSpeechInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: AudioFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: ChatterboxAudioSpeechComponents,
}

/// The inputs of `chatterbox/audio.speech`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChatterboxAudioSpeechInputs {
    #[serde(rename = "cfgScale", skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exaggeration: Option<f64>,
    #[serde(rename = "flowCfgScale", skip_serializing_if = "Option::is_none")]
    pub flow_cfg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<ChatterboxAudioSpeechLanguage>,
    #[serde(rename = "maxTokens", skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    #[serde(rename = "minP", skip_serializing_if = "Option::is_none")]
    pub min_p: Option<f64>,
    pub prompt: String,
    #[serde(default)]
    pub references: Vec<VoiceReference>,
    #[serde(rename = "repetitionPenalty", skip_serializing_if = "Option::is_none")]
    pub repetition_penalty: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    #[serde(rename = "topP", skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f64>,
}

/// The `language` of [`ChatterboxAudioSpeechInputs`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ChatterboxAudioSpeechLanguage {
    #[serde(rename = "ar")]
    Ar,
    #[serde(rename = "da")]
    Da,
    #[serde(rename = "de")]
    De,
    #[serde(rename = "el")]
    El,
    #[serde(rename = "en")]
    En,
    #[serde(rename = "es")]
    Es,
    #[serde(rename = "fi")]
    Fi,
    #[serde(rename = "fr")]
    Fr,
    #[serde(rename = "hi")]
    Hi,
    #[serde(rename = "it")]
    It,
    #[serde(rename = "ja")]
    Ja,
    #[serde(rename = "ko")]
    Ko,
    #[serde(rename = "ms")]
    Ms,
    #[serde(rename = "nl")]
    Nl,
    #[serde(rename = "no")]
    No,
    #[serde(rename = "pl")]
    Pl,
    #[serde(rename = "pt")]
    Pt,
    #[serde(rename = "sv")]
    Sv,
    #[serde(rename = "sw")]
    Sw,
    #[serde(rename = "tr")]
    Tr,
    #[serde(rename = "zh")]
    Zh,
}

/// The components of `chatterbox/audio.speech`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChatterboxAudioSpeechComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `chatterbox/audio.speech`.
#[derive(Clone, Debug)]
pub struct ChatterboxAudioSpeechResult {
    pub audio: Audio,
    /// The request as run, with defaults and the seed filled in.
    pub request: ChatterboxAudioSpeech,
}

impl sealed::Sealed for ChatterboxAudioSpeech {}

impl Request for ChatterboxAudioSpeech {
    type Result = ChatterboxAudioSpeechResult;

    fn encode(&self) -> Result<Value> {
        encode("chatterbox/audio.speech", self)
    }

    fn decode(mut result: RawResult) -> Result<ChatterboxAudioSpeechResult> {
        Ok(ChatterboxAudioSpeechResult {
            audio: take(&mut result.outputs, "audio")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `cohere_asr2/audio.transcribe`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CohereAsr2AudioTranscribe {
    pub inputs: CohereAsr2AudioTranscribeInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: TranscriptFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: CohereAsr2AudioTranscribeComponents,
}

/// The inputs of `cohere_asr2/audio.transcribe`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CohereAsr2AudioTranscribeInputs {
    #[serde(default)]
    pub audios: Vec<Media>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<CohereAsr2AudioTranscribeLanguage>,
    #[serde(rename = "maxTokens", skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    #[serde(rename = "numBeams", skip_serializing_if = "Option::is_none")]
    pub num_beams: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamps: Option<bool>,
    #[serde(rename = "transcriptMode", skip_serializing_if = "Option::is_none")]
    pub transcript_mode: Option<CohereAsr2AudioTranscribeTranscriptMode>,
}

/// The `language` of [`CohereAsr2AudioTranscribeInputs`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CohereAsr2AudioTranscribeLanguage {
    #[serde(rename = "ar")]
    Ar,
    #[serde(rename = "de")]
    De,
    #[serde(rename = "el")]
    El,
    #[serde(rename = "en")]
    En,
    #[serde(rename = "es")]
    Es,
    #[serde(rename = "fr")]
    Fr,
    #[serde(rename = "it")]
    It,
    #[serde(rename = "ja")]
    Ja,
    #[serde(rename = "ko")]
    Ko,
    #[serde(rename = "nl")]
    Nl,
    #[serde(rename = "pl")]
    Pl,
    #[serde(rename = "pt")]
    Pt,
    #[serde(rename = "vi")]
    Vi,
    #[serde(rename = "zh")]
    Zh,
}

/// The `transcriptMode` of [`CohereAsr2AudioTranscribeInputs`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CohereAsr2AudioTranscribeTranscriptMode {
    #[serde(rename = "verbatim")]
    Verbatim,
    #[serde(rename = "clean")]
    Clean,
}

/// The components of `cohere_asr2/audio.transcribe`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CohereAsr2AudioTranscribeComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `cohere_asr2/audio.transcribe`.
#[derive(Clone, Debug)]
pub struct CohereAsr2AudioTranscribeResult {
    pub transcript: Transcript,
    /// The request as run, with defaults and the seed filled in.
    pub request: CohereAsr2AudioTranscribe,
}

impl sealed::Sealed for CohereAsr2AudioTranscribe {}

impl Request for CohereAsr2AudioTranscribe {
    type Result = CohereAsr2AudioTranscribeResult;

    fn encode(&self) -> Result<Value> {
        encode("cohere_asr2/audio.transcribe", self)
    }

    fn decode(mut result: RawResult) -> Result<CohereAsr2AudioTranscribeResult> {
        Ok(CohereAsr2AudioTranscribeResult {
            transcript: take(&mut result.outputs, "transcript")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `cosyvoice3/audio.revoice`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Cosyvoice3AudioRevoice {
    pub inputs: Cosyvoice3AudioRevoiceInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: AudioFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Cosyvoice3AudioRevoiceComponents,
}

/// The inputs of `cosyvoice3/audio.revoice`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Cosyvoice3AudioRevoiceInputs {
    #[serde(default)]
    pub audios: Vec<Media>,
    #[serde(default)]
    pub references: Vec<VoiceReference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
}

/// The components of `cosyvoice3/audio.revoice`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Cosyvoice3AudioRevoiceComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `cosyvoice3/audio.revoice`.
#[derive(Clone, Debug)]
pub struct Cosyvoice3AudioRevoiceResult {
    pub audio: Audio,
    /// The request as run, with defaults and the seed filled in.
    pub request: Cosyvoice3AudioRevoice,
}

impl sealed::Sealed for Cosyvoice3AudioRevoice {}

impl Request for Cosyvoice3AudioRevoice {
    type Result = Cosyvoice3AudioRevoiceResult;

    fn encode(&self) -> Result<Value> {
        encode("cosyvoice3/audio.revoice", self)
    }

    fn decode(mut result: RawResult) -> Result<Cosyvoice3AudioRevoiceResult> {
        Ok(Cosyvoice3AudioRevoiceResult {
            audio: take(&mut result.outputs, "audio")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `cosyvoice3/audio.speech`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Cosyvoice3AudioSpeech {
    pub inputs: Cosyvoice3AudioSpeechInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: AudioFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Cosyvoice3AudioSpeechComponents,
}

/// The inputs of `cosyvoice3/audio.speech`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Cosyvoice3AudioSpeechInputs {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instruct: Option<String>,
    pub prompt: String,
    #[serde(default)]
    pub references: Vec<VoiceReference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
    #[serde(rename = "topK", skip_serializing_if = "Option::is_none")]
    pub top_k: Option<u32>,
}

/// The components of `cosyvoice3/audio.speech`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Cosyvoice3AudioSpeechComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `cosyvoice3/audio.speech`.
#[derive(Clone, Debug)]
pub struct Cosyvoice3AudioSpeechResult {
    pub audio: Audio,
    /// The request as run, with defaults and the seed filled in.
    pub request: Cosyvoice3AudioSpeech,
}

impl sealed::Sealed for Cosyvoice3AudioSpeech {}

impl Request for Cosyvoice3AudioSpeech {
    type Result = Cosyvoice3AudioSpeechResult;

    fn encode(&self) -> Result<Value> {
        encode("cosyvoice3/audio.speech", self)
    }

    fn decode(mut result: RawResult) -> Result<Cosyvoice3AudioSpeechResult> {
        Ok(Cosyvoice3AudioSpeechResult {
            audio: take(&mut result.outputs, "audio")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `cotracker3/video.track`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Cotracker3VideoTrack {
    pub inputs: Cotracker3VideoTrackInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: TrajectoriesFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Cotracker3VideoTrackComponents,
}

/// The inputs of `cotracker3/video.track`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Cotracker3VideoTrackInputs {
    #[serde(default)]
    pub points: Vec<Point>,
    #[serde(default)]
    pub videos: Vec<VideoInput>,
}

/// The components of `cotracker3/video.track`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Cotracker3VideoTrackComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `cotracker3/video.track`.
#[derive(Clone, Debug)]
pub struct Cotracker3VideoTrackResult {
    pub trajectories: Trajectories,
    /// The request as run, with defaults and the seed filled in.
    pub request: Cotracker3VideoTrack,
}

impl sealed::Sealed for Cotracker3VideoTrack {}

impl Request for Cotracker3VideoTrack {
    type Result = Cotracker3VideoTrackResult;

    fn encode(&self) -> Result<Value> {
        encode("cotracker3/video.track", self)
    }

    fn decode(mut result: RawResult) -> Result<Cotracker3VideoTrackResult> {
        Ok(Cotracker3VideoTrackResult {
            trajectories: take(&mut result.outputs, "trajectories")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `ddcolor/image.colorize`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DdcolorImageColorize {
    pub inputs: DdcolorImageColorizeInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ImageFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: DdcolorImageColorizeComponents,
}

/// The inputs of `ddcolor/image.colorize`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DdcolorImageColorizeInputs {
    #[serde(default)]
    pub images: Vec<Media>,
}

/// The components of `ddcolor/image.colorize`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DdcolorImageColorizeComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `ddcolor/image.colorize`.
#[derive(Clone, Debug)]
pub struct DdcolorImageColorizeResult {
    pub image: Image,
    /// The request as run, with defaults and the seed filled in.
    pub request: DdcolorImageColorize,
}

impl sealed::Sealed for DdcolorImageColorize {}

impl Request for DdcolorImageColorize {
    type Result = DdcolorImageColorizeResult;

    fn encode(&self) -> Result<Value> {
        encode("ddcolor/image.colorize", self)
    }

    fn decode(mut result: RawResult) -> Result<DdcolorImageColorizeResult> {
        Ok(DdcolorImageColorizeResult {
            image: take(&mut result.outputs, "image")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `depth_anything3/image.geometry`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DepthAnything3ImageGeometry {
    pub inputs: DepthAnything3ImageGeometryInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: RasterFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: DepthAnything3ImageGeometryComponents,
}

/// The inputs of `depth_anything3/image.geometry`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DepthAnything3ImageGeometryInputs {
    #[serde(default)]
    pub images: Vec<Media>,
    #[serde(rename = "inputSize", skip_serializing_if = "Option::is_none")]
    pub input_size: Option<u32>,
}

/// The components of `depth_anything3/image.geometry`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DepthAnything3ImageGeometryComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `depth_anything3/image.geometry`.
#[derive(Clone, Debug)]
pub struct DepthAnything3ImageGeometryResult {
    pub confidence: Raster,
    pub depth: Raster,
    pub intrinsics: Intrinsics,
    pub points: Raster,
    /// The request as run, with defaults and the seed filled in.
    pub request: DepthAnything3ImageGeometry,
}

impl sealed::Sealed for DepthAnything3ImageGeometry {}

impl Request for DepthAnything3ImageGeometry {
    type Result = DepthAnything3ImageGeometryResult;

    fn encode(&self) -> Result<Value> {
        encode("depth_anything3/image.geometry", self)
    }

    fn decode(mut result: RawResult) -> Result<DepthAnything3ImageGeometryResult> {
        Ok(DepthAnything3ImageGeometryResult {
            confidence: take(&mut result.outputs, "confidence")?,
            depth: take(&mut result.outputs, "depth")?,
            intrinsics: take(&mut result.outputs, "intrinsics")?,
            points: take(&mut result.outputs, "points")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `depth_anything3:video/video.geometry`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DepthAnything3VideoVideoGeometry {
    pub inputs: DepthAnything3VideoVideoGeometryInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: RasterFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: DepthAnything3VideoVideoGeometryComponents,
}

/// The inputs of `depth_anything3:video/video.geometry`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DepthAnything3VideoVideoGeometryInputs {
    #[serde(rename = "inputSize", skip_serializing_if = "Option::is_none")]
    pub input_size: Option<u32>,
    #[serde(default)]
    pub videos: Vec<VideoInput>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<u32>,
}

/// The components of `depth_anything3:video/video.geometry`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DepthAnything3VideoVideoGeometryComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `depth_anything3:video/video.geometry`.
#[derive(Clone, Debug)]
pub struct DepthAnything3VideoVideoGeometryResult {
    pub cameras: Cameras,
    pub depth: Raster,
    pub points: Raster,
    /// The request as run, with defaults and the seed filled in.
    pub request: DepthAnything3VideoVideoGeometry,
}

impl sealed::Sealed for DepthAnything3VideoVideoGeometry {}

impl Request for DepthAnything3VideoVideoGeometry {
    type Result = DepthAnything3VideoVideoGeometryResult;

    fn encode(&self) -> Result<Value> {
        encode("depth_anything3:video/video.geometry", self)
    }

    fn decode(mut result: RawResult) -> Result<DepthAnything3VideoVideoGeometryResult> {
        Ok(DepthAnything3VideoVideoGeometryResult {
            cameras: take(&mut result.outputs, "cameras")?,
            depth: take(&mut result.outputs, "depth")?,
            points: take(&mut result.outputs, "points")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `dinov2/image.embed`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Dinov2ImageEmbed {
    pub inputs: Dinov2ImageEmbedInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: EmbeddingFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Dinov2ImageEmbedComponents,
}

/// The inputs of `dinov2/image.embed`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Dinov2ImageEmbedInputs {
    #[serde(default)]
    pub images: Vec<Media>,
}

/// The components of `dinov2/image.embed`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Dinov2ImageEmbedComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `dinov2/image.embed`.
#[derive(Clone, Debug)]
pub struct Dinov2ImageEmbedResult {
    pub embedding: Embedding,
    /// The request as run, with defaults and the seed filled in.
    pub request: Dinov2ImageEmbed,
}

impl sealed::Sealed for Dinov2ImageEmbed {}

impl Request for Dinov2ImageEmbed {
    type Result = Dinov2ImageEmbedResult;

    fn encode(&self) -> Result<Value> {
        encode("dinov2/image.embed", self)
    }

    fn decode(mut result: RawResult) -> Result<Dinov2ImageEmbedResult> {
        Ok(Dinov2ImageEmbedResult {
            embedding: take(&mut result.outputs, "embedding")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `dwpose/image.pose`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DwposeImagePose {
    pub inputs: DwposeImagePoseInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: PosesFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: DwposeImagePoseComponents,
}

/// The inputs of `dwpose/image.pose`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DwposeImagePoseInputs {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub boxes: Vec<BoundingBox>,
    #[serde(rename = "drawBody", skip_serializing_if = "Option::is_none")]
    pub draw_body: Option<bool>,
    #[serde(rename = "drawFace", skip_serializing_if = "Option::is_none")]
    pub draw_face: Option<bool>,
    #[serde(rename = "drawHands", skip_serializing_if = "Option::is_none")]
    pub draw_hands: Option<bool>,
    #[serde(default)]
    pub images: Vec<Media>,
    #[serde(rename = "scoreThreshold", skip_serializing_if = "Option::is_none")]
    pub score_threshold: Option<f64>,
}

/// The components of `dwpose/image.pose`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DwposeImagePoseComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `dwpose/image.pose`.
#[derive(Clone, Debug)]
pub struct DwposeImagePoseResult {
    pub image: Image,
    pub poses: Poses,
    /// The request as run, with defaults and the seed filled in.
    pub request: DwposeImagePose,
}

impl sealed::Sealed for DwposeImagePose {}

impl Request for DwposeImagePose {
    type Result = DwposeImagePoseResult;

    fn encode(&self) -> Result<Value> {
        encode("dwpose/image.pose", self)
    }

    fn decode(mut result: RawResult) -> Result<DwposeImagePoseResult> {
        Ok(DwposeImagePoseResult {
            image: take(&mut result.outputs, "image")?,
            poses: take(&mut result.outputs, "poses")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `fgt/video.inpaint`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FgtVideoInpaint {
    pub inputs: FgtVideoInpaintInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: VideoFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: FgtVideoInpaintComponents,
}

/// The inputs of `fgt/video.inpaint`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FgtVideoInpaintInputs {
    #[serde(rename = "maskGrow", skip_serializing_if = "Option::is_none")]
    pub mask_grow: Option<u32>,
    #[serde(default)]
    pub masks: Vec<VideoInput>,
    #[serde(rename = "trackIds", default, skip_serializing_if = "Vec::is_empty")]
    pub track_ids: Vec<u32>,
    #[serde(default)]
    pub videos: Vec<VideoInput>,
}

/// The components of `fgt/video.inpaint`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FgtVideoInpaintComponents {
    #[serde(rename = "flowModel", skip_serializing_if = "Option::is_none")]
    pub flow_model: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `fgt/video.inpaint`. It has the outputs of its [`VideoFormats`].
#[derive(Clone, Debug)]
pub struct FgtVideoInpaintResult {
    /// With [`VideoFormats::Audio`] if any.
    pub audio: Option<Audio>,
    /// With [`VideoFormats::VideoFrames`] or [`VideoFormats::Frames`].
    pub frames: Option<Images>,
    /// With [`VideoFormats::Frame`].
    pub image: Option<Image>,
    /// With [`VideoFormats::Video`] or [`VideoFormats::VideoFrames`].
    pub video: Option<Video>,
    /// The request as run, with defaults and the seed filled in.
    pub request: FgtVideoInpaint,
}

impl sealed::Sealed for FgtVideoInpaint {}

impl Request for FgtVideoInpaint {
    type Result = FgtVideoInpaintResult;

    fn encode(&self) -> Result<Value> {
        encode("fgt/video.inpaint", self)
    }

    fn decode(mut result: RawResult) -> Result<FgtVideoInpaintResult> {
        Ok(FgtVideoInpaintResult {
            audio: take_optional(&mut result.outputs, "audio")?,
            frames: take_optional(&mut result.outputs, "frames")?,
            image: take_optional(&mut result.outputs, "image")?,
            video: take_optional(&mut result.outputs, "video")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `fibo2/image.edit`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Fibo2ImageEdit {
    pub inputs: Fibo2ImageEditInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ImageFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Fibo2ImageEditComponents,
}

/// The inputs of `fibo2/image.edit`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Fibo2ImageEditInputs {
    #[serde(rename = "cfgScale", skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eta: Option<f64>,
    pub height: u32,
    #[serde(default)]
    pub images: Vec<Media>,
    #[serde(rename = "negativePrompt", skip_serializing_if = "Option::is_none")]
    pub negative_prompt: Option<String>,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampler: Option<Sampler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduler: Option<Scheduler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shift: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
    pub width: u32,
}

/// The components of `fibo2/image.edit`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Fibo2ImageEditComponents {
    #[serde(rename = "diffusionModel", skip_serializing_if = "Option::is_none")]
    pub diffusion_model: Option<ComponentWithLoras>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vae: Option<Component>,
}

/// The result of `fibo2/image.edit`.
#[derive(Clone, Debug)]
pub struct Fibo2ImageEditResult {
    pub image: Image,
    /// The request as run, with defaults and the seed filled in.
    pub request: Fibo2ImageEdit,
}

impl sealed::Sealed for Fibo2ImageEdit {}

impl Request for Fibo2ImageEdit {
    type Result = Fibo2ImageEditResult;

    fn encode(&self) -> Result<Value> {
        encode("fibo2/image.edit", self)
    }

    fn decode(mut result: RawResult) -> Result<Fibo2ImageEditResult> {
        Ok(Fibo2ImageEditResult {
            image: take(&mut result.outputs, "image")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `fibo2/image.generate`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Fibo2ImageGenerate {
    pub inputs: Fibo2ImageGenerateInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ImageFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Fibo2ImageGenerateComponents,
}

/// The inputs of `fibo2/image.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Fibo2ImageGenerateInputs {
    #[serde(rename = "cfgScale", skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eta: Option<f64>,
    pub height: u32,
    #[serde(rename = "negativePrompt", skip_serializing_if = "Option::is_none")]
    pub negative_prompt: Option<String>,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampler: Option<Sampler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduler: Option<Scheduler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shift: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
    pub width: u32,
}

/// The components of `fibo2/image.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Fibo2ImageGenerateComponents {
    #[serde(rename = "diffusionModel", skip_serializing_if = "Option::is_none")]
    pub diffusion_model: Option<ComponentWithLoras>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vae: Option<Component>,
}

/// The result of `fibo2/image.generate`.
#[derive(Clone, Debug)]
pub struct Fibo2ImageGenerateResult {
    pub image: Image,
    /// The request as run, with defaults and the seed filled in.
    pub request: Fibo2ImageGenerate,
}

impl sealed::Sealed for Fibo2ImageGenerate {}

impl Request for Fibo2ImageGenerate {
    type Result = Fibo2ImageGenerateResult;

    fn encode(&self) -> Result<Value> {
        encode("fibo2/image.generate", self)
    }

    fn decode(mut result: RawResult) -> Result<Fibo2ImageGenerateResult> {
        Ok(Fibo2ImageGenerateResult {
            image: take(&mut result.outputs, "image")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `fish_drama3/audio.speech`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FishDrama3AudioSpeech {
    pub inputs: FishDrama3AudioSpeechInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: AudioFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: FishDrama3AudioSpeechComponents,
}

/// The inputs of `fish_drama3/audio.speech`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FishDrama3AudioSpeechInputs {
    #[serde(rename = "maxFrames", skip_serializing_if = "Option::is_none")]
    pub max_frames: Option<u32>,
    #[serde(
        rename = "previousTakes",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    pub previous_takes: Vec<Take>,
    pub prompt: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub references: Vec<VoiceReference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(rename = "shortenLongPauses", skip_serializing_if = "Option::is_none")]
    pub shorten_long_pauses: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    #[serde(rename = "topK", skip_serializing_if = "Option::is_none")]
    pub top_k: Option<u32>,
    #[serde(rename = "topP", skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f64>,
}

/// The components of `fish_drama3/audio.speech`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FishDrama3AudioSpeechComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asr: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `fish_drama3/audio.speech`.
#[derive(Clone, Debug)]
pub struct FishDrama3AudioSpeechResult {
    pub audio: Audio,
    /// The request as run, with defaults and the seed filled in.
    pub request: FishDrama3AudioSpeech,
}

impl sealed::Sealed for FishDrama3AudioSpeech {}

impl Request for FishDrama3AudioSpeech {
    type Result = FishDrama3AudioSpeechResult;

    fn encode(&self) -> Result<Value> {
        encode("fish_drama3/audio.speech", self)
    }

    fn decode(mut result: RawResult) -> Result<FishDrama3AudioSpeechResult> {
        Ok(FishDrama3AudioSpeechResult {
            audio: take(&mut result.outputs, "audio")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `flux3/image.edit`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Flux3ImageEdit {
    pub inputs: Flux3ImageEditInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ImageFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Flux3ImageEditComponents,
}

/// The inputs of `flux3/image.edit`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Flux3ImageEditInputs {
    #[serde(rename = "cfgScale", skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eta: Option<f64>,
    pub height: u32,
    #[serde(default)]
    pub images: Vec<Media>,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampler: Option<Sampler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduler: Option<Scheduler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shift: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
    pub width: u32,
}

/// The components of `flux3/image.edit`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Flux3ImageEditComponents {
    #[serde(rename = "diffusionModel", skip_serializing_if = "Option::is_none")]
    pub diffusion_model: Option<ComponentWithLoras>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vae: Option<Component>,
}

/// The result of `flux3/image.edit`.
#[derive(Clone, Debug)]
pub struct Flux3ImageEditResult {
    pub image: Image,
    /// The request as run, with defaults and the seed filled in.
    pub request: Flux3ImageEdit,
}

impl sealed::Sealed for Flux3ImageEdit {}

impl Request for Flux3ImageEdit {
    type Result = Flux3ImageEditResult;

    fn encode(&self) -> Result<Value> {
        encode("flux3/image.edit", self)
    }

    fn decode(mut result: RawResult) -> Result<Flux3ImageEditResult> {
        Ok(Flux3ImageEditResult {
            image: take(&mut result.outputs, "image")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `flux3/image.generate`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Flux3ImageGenerate {
    pub inputs: Flux3ImageGenerateInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ImageFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Flux3ImageGenerateComponents,
}

/// The inputs of `flux3/image.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Flux3ImageGenerateInputs {
    #[serde(rename = "cfgScale", skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eta: Option<f64>,
    pub height: u32,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampler: Option<Sampler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduler: Option<Scheduler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shift: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
    pub width: u32,
}

/// The components of `flux3/image.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Flux3ImageGenerateComponents {
    #[serde(rename = "diffusionModel", skip_serializing_if = "Option::is_none")]
    pub diffusion_model: Option<ComponentWithLoras>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vae: Option<Component>,
}

/// The result of `flux3/image.generate`.
#[derive(Clone, Debug)]
pub struct Flux3ImageGenerateResult {
    pub image: Image,
    /// The request as run, with defaults and the seed filled in.
    pub request: Flux3ImageGenerate,
}

impl sealed::Sealed for Flux3ImageGenerate {}

impl Request for Flux3ImageGenerate {
    type Result = Flux3ImageGenerateResult;

    fn encode(&self) -> Result<Value> {
        encode("flux3/image.generate", self)
    }

    fn decode(mut result: RawResult) -> Result<Flux3ImageGenerateResult> {
        Ok(Flux3ImageGenerateResult {
            image: take(&mut result.outputs, "image")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `git/image.caption`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GitImageCaption {
    pub inputs: GitImageCaptionInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: CaptionFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: GitImageCaptionComponents,
}

/// The inputs of `git/image.caption`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GitImageCaptionInputs {
    #[serde(default)]
    pub images: Vec<Media>,
}

/// The components of `git/image.caption`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GitImageCaptionComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `git/image.caption`.
#[derive(Clone, Debug)]
pub struct GitImageCaptionResult {
    pub caption: Caption,
    /// The request as run, with defaults and the seed filled in.
    pub request: GitImageCaption,
}

impl sealed::Sealed for GitImageCaption {}

impl Request for GitImageCaption {
    type Result = GitImageCaptionResult;

    fn encode(&self) -> Result<Value> {
        encode("git/image.caption", self)
    }

    fn decode(mut result: RawResult) -> Result<GitImageCaptionResult> {
        Ok(GitImageCaptionResult {
            caption: take(&mut result.outputs, "caption")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `git:vatex/video.caption`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GitVatexVideoCaption {
    pub inputs: GitVatexVideoCaptionInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: CaptionFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: GitVatexVideoCaptionComponents,
}

/// The inputs of `git:vatex/video.caption`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GitVatexVideoCaptionInputs {
    #[serde(default)]
    pub videos: Vec<VideoInput>,
}

/// The components of `git:vatex/video.caption`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GitVatexVideoCaptionComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `git:vatex/video.caption`.
#[derive(Clone, Debug)]
pub struct GitVatexVideoCaptionResult {
    pub caption: Caption,
    /// The request as run, with defaults and the seed filled in.
    pub request: GitVatexVideoCaption,
}

impl sealed::Sealed for GitVatexVideoCaption {}

impl Request for GitVatexVideoCaption {
    type Result = GitVatexVideoCaptionResult;

    fn encode(&self) -> Result<Value> {
        encode("git:vatex/video.caption", self)
    }

    fn decode(mut result: RawResult) -> Result<GitVatexVideoCaptionResult> {
        Ok(GitVatexVideoCaptionResult {
            caption: take(&mut result.outputs, "caption")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `htdemucs/audio.separate`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HtdemucsAudioSeparate {
    pub inputs: HtdemucsAudioSeparateInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: AudioFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: HtdemucsAudioSeparateComponents,
}

/// The inputs of `htdemucs/audio.separate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HtdemucsAudioSeparateInputs {
    #[serde(default)]
    pub audios: Vec<Media>,
}

/// The components of `htdemucs/audio.separate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HtdemucsAudioSeparateComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `htdemucs/audio.separate`.
#[derive(Clone, Debug)]
pub struct HtdemucsAudioSeparateResult {
    pub bass: Audio,
    pub drums: Audio,
    pub other: Audio,
    pub vocals: Audio,
    /// The request as run, with defaults and the seed filled in.
    pub request: HtdemucsAudioSeparate,
}

impl sealed::Sealed for HtdemucsAudioSeparate {}

impl Request for HtdemucsAudioSeparate {
    type Result = HtdemucsAudioSeparateResult;

    fn encode(&self) -> Result<Value> {
        encode("htdemucs/audio.separate", self)
    }

    fn decode(mut result: RawResult) -> Result<HtdemucsAudioSeparateResult> {
        Ok(HtdemucsAudioSeparateResult {
            bass: take(&mut result.outputs, "bass")?,
            drums: take(&mut result.outputs, "drums")?,
            other: take(&mut result.outputs, "other")?,
            vocals: take(&mut result.outputs, "vocals")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `ideogram4/image.generate`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ideogram4ImageGenerate {
    pub inputs: Ideogram4ImageGenerateInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ImageFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Ideogram4ImageGenerateComponents,
}

/// The inputs of `ideogram4/image.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ideogram4ImageGenerateInputs {
    #[serde(rename = "cfgScale", skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eta: Option<f64>,
    pub height: u32,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampler: Option<Sampler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduler: Option<Scheduler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shift: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
    pub width: u32,
}

/// The components of `ideogram4/image.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ideogram4ImageGenerateComponents {
    #[serde(rename = "diffusionModel", skip_serializing_if = "Option::is_none")]
    pub diffusion_model: Option<ComponentWithLoras>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm: Option<Component>,
    #[serde(
        rename = "uncondDiffusionModel",
        skip_serializing_if = "Option::is_none"
    )]
    pub uncond_diffusion_model: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vae: Option<Component>,
}

/// The result of `ideogram4/image.generate`.
#[derive(Clone, Debug)]
pub struct Ideogram4ImageGenerateResult {
    pub image: Image,
    /// The request as run, with defaults and the seed filled in.
    pub request: Ideogram4ImageGenerate,
}

impl sealed::Sealed for Ideogram4ImageGenerate {}

impl Request for Ideogram4ImageGenerate {
    type Result = Ideogram4ImageGenerateResult;

    fn encode(&self) -> Result<Value> {
        encode("ideogram4/image.generate", self)
    }

    fn decode(mut result: RawResult) -> Result<Ideogram4ImageGenerateResult> {
        Ok(Ideogram4ImageGenerateResult {
            image: take(&mut result.outputs, "image")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `irodori_tts/audio.speech`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct IrodoriTtsAudioSpeech {
    pub inputs: IrodoriTtsAudioSpeechInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: AudioFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: IrodoriTtsAudioSpeechComponents,
}

/// The inputs of `irodori_tts/audio.speech`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct IrodoriTtsAudioSpeechInputs {
    #[serde(rename = "captionCfgScale", skip_serializing_if = "Option::is_none")]
    pub caption_cfg_scale: Option<f64>,
    #[serde(rename = "cfgMaxT", skip_serializing_if = "Option::is_none")]
    pub cfg_max_t: Option<f64>,
    #[serde(rename = "cfgMinT", skip_serializing_if = "Option::is_none")]
    pub cfg_min_t: Option<f64>,
    #[serde(rename = "cfgMode", skip_serializing_if = "Option::is_none")]
    pub cfg_mode: Option<IrodoriTtsAudioSpeechCfgMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<f64>,
    #[serde(rename = "durationScale", skip_serializing_if = "Option::is_none")]
    pub duration_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instruct: Option<String>,
    pub prompt: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub references: Vec<VoiceReference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduler: Option<IrodoriTtsAudioSpeechScheduler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(rename = "speakerCfgScale", skip_serializing_if = "Option::is_none")]
    pub speaker_cfg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
    #[serde(rename = "swayCoefficient", skip_serializing_if = "Option::is_none")]
    pub sway_coefficient: Option<f64>,
    #[serde(rename = "textCfgScale", skip_serializing_if = "Option::is_none")]
    pub text_cfg_scale: Option<f64>,
}

/// The `cfgMode` of [`IrodoriTtsAudioSpeechInputs`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IrodoriTtsAudioSpeechCfgMode {
    #[serde(rename = "independent")]
    Independent,
    #[serde(rename = "joint")]
    Joint,
    #[serde(rename = "alternating")]
    Alternating,
}

/// The `scheduler` of [`IrodoriTtsAudioSpeechInputs`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IrodoriTtsAudioSpeechScheduler {
    #[serde(rename = "linear")]
    Linear,
    #[serde(rename = "sway")]
    Sway,
}

/// The components of `irodori_tts/audio.speech`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct IrodoriTtsAudioSpeechComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `irodori_tts/audio.speech`.
#[derive(Clone, Debug)]
pub struct IrodoriTtsAudioSpeechResult {
    pub audio: Audio,
    /// The request as run, with defaults and the seed filled in.
    pub request: IrodoriTtsAudioSpeech,
}

impl sealed::Sealed for IrodoriTtsAudioSpeech {}

impl Request for IrodoriTtsAudioSpeech {
    type Result = IrodoriTtsAudioSpeechResult;

    fn encode(&self) -> Result<Value> {
        encode("irodori_tts/audio.speech", self)
    }

    fn decode(mut result: RawResult) -> Result<IrodoriTtsAudioSpeechResult> {
        Ok(IrodoriTtsAudioSpeechResult {
            audio: take(&mut result.outputs, "audio")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `kandinsky_imagesr/image.upscale`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KandinskyImagesrImageUpscale {
    pub inputs: KandinskyImagesrImageUpscaleInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ImageFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: KandinskyImagesrImageUpscaleComponents,
}

/// The inputs of `kandinsky_imagesr/image.upscale`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KandinskyImagesrImageUpscaleInputs {
    #[serde(default)]
    pub images: Vec<Media>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scale: Option<u32>,
}

/// The components of `kandinsky_imagesr/image.upscale`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KandinskyImagesrImageUpscaleComponents {
    #[serde(rename = "diffusionModel", skip_serializing_if = "Option::is_none")]
    pub diffusion_model: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vae: Option<Component>,
}

/// The result of `kandinsky_imagesr/image.upscale`.
#[derive(Clone, Debug)]
pub struct KandinskyImagesrImageUpscaleResult {
    pub image: Image,
    /// The request as run, with defaults and the seed filled in.
    pub request: KandinskyImagesrImageUpscale,
}

impl sealed::Sealed for KandinskyImagesrImageUpscale {}

impl Request for KandinskyImagesrImageUpscale {
    type Result = KandinskyImagesrImageUpscaleResult;

    fn encode(&self) -> Result<Value> {
        encode("kandinsky_imagesr/image.upscale", self)
    }

    fn decode(mut result: RawResult) -> Result<KandinskyImagesrImageUpscaleResult> {
        Ok(KandinskyImagesrImageUpscaleResult {
            image: take(&mut result.outputs, "image")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `krea2/image.generate`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Krea2ImageGenerate {
    pub inputs: Krea2ImageGenerateInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ImageFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Krea2ImageGenerateComponents,
}

/// The inputs of `krea2/image.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Krea2ImageGenerateInputs {
    #[serde(rename = "cfgScale", skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eta: Option<f64>,
    pub height: u32,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampler: Option<Sampler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduler: Option<Scheduler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shift: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
    pub width: u32,
}

/// The components of `krea2/image.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Krea2ImageGenerateComponents {
    #[serde(rename = "diffusionModel", skip_serializing_if = "Option::is_none")]
    pub diffusion_model: Option<ComponentWithLoras>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vae: Option<Component>,
}

/// The result of `krea2/image.generate`.
#[derive(Clone, Debug)]
pub struct Krea2ImageGenerateResult {
    pub image: Image,
    /// The request as run, with defaults and the seed filled in.
    pub request: Krea2ImageGenerate,
}

impl sealed::Sealed for Krea2ImageGenerate {}

impl Request for Krea2ImageGenerate {
    type Result = Krea2ImageGenerateResult;

    fn encode(&self) -> Result<Value> {
        encode("krea2/image.generate", self)
    }

    fn decode(mut result: RawResult) -> Result<Krea2ImageGenerateResult> {
        Ok(Krea2ImageGenerateResult {
            image: take(&mut result.outputs, "image")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `lama/image.inpaint`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LamaImageInpaint {
    pub inputs: LamaImageInpaintInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ImageFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: LamaImageInpaintComponents,
}

/// The inputs of `lama/image.inpaint`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LamaImageInpaintInputs {
    #[serde(rename = "cropPadding", skip_serializing_if = "Option::is_none")]
    pub crop_padding: Option<u32>,
    #[serde(default)]
    pub images: Vec<Media>,
    #[serde(default)]
    pub masks: Vec<Media>,
}

/// The components of `lama/image.inpaint`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LamaImageInpaintComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `lama/image.inpaint`.
#[derive(Clone, Debug)]
pub struct LamaImageInpaintResult {
    pub image: Image,
    /// The request as run, with defaults and the seed filled in.
    pub request: LamaImageInpaint,
}

impl sealed::Sealed for LamaImageInpaint {}

impl Request for LamaImageInpaint {
    type Result = LamaImageInpaintResult;

    fn encode(&self) -> Result<Value> {
        encode("lama/image.inpaint", self)
    }

    fn decode(mut result: RawResult) -> Result<LamaImageInpaintResult> {
        Ok(LamaImageInpaintResult {
            image: take(&mut result.outputs, "image")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `ltx2/video.generate`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ltx2VideoGenerate {
    pub inputs: Ltx2VideoGenerateInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: VideoFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Ltx2VideoGenerateComponents,
}

/// The inputs of `ltx2/video.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ltx2VideoGenerateInputs {
    #[serde(rename = "cfgScale", skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eta: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fps: Option<u32>,
    pub height: u32,
    #[serde(rename = "imageStrength", skip_serializing_if = "Option::is_none")]
    pub image_strength: Option<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub images: Vec<Media>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub length: Option<u32>,
    #[serde(rename = "negativePrompt", skip_serializing_if = "Option::is_none")]
    pub negative_prompt: Option<String>,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampler: Option<Sampler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduler: Option<Ltx2VideoGenerateScheduler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
    pub width: u32,
}

/// The `scheduler` of [`Ltx2VideoGenerateInputs`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Ltx2VideoGenerateScheduler {
    #[serde(rename = "ltx2")]
    Ltx2,
}

/// The components of `ltx2/video.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ltx2VideoGenerateComponents {
    #[serde(rename = "audioVae", skip_serializing_if = "Option::is_none")]
    pub audio_vae: Option<Component>,
    #[serde(rename = "diffusionModel", skip_serializing_if = "Option::is_none")]
    pub diffusion_model: Option<ComponentWithLoras>,
    #[serde(
        rename = "embeddingsConnectors",
        skip_serializing_if = "Option::is_none"
    )]
    pub embeddings_connectors: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vae: Option<Component>,
}

/// The result of `ltx2/video.generate`. It has the outputs of its [`VideoFormats`].
#[derive(Clone, Debug)]
pub struct Ltx2VideoGenerateResult {
    /// With [`VideoFormats::Audio`].
    pub audio: Option<Audio>,
    /// With [`VideoFormats::VideoFrames`] or [`VideoFormats::Frames`].
    pub frames: Option<Images>,
    /// With [`VideoFormats::Frame`].
    pub image: Option<Image>,
    /// With [`VideoFormats::Video`] or [`VideoFormats::VideoFrames`].
    pub video: Option<Video>,
    /// The request as run, with defaults and the seed filled in.
    pub request: Ltx2VideoGenerate,
}

impl sealed::Sealed for Ltx2VideoGenerate {}

impl Request for Ltx2VideoGenerate {
    type Result = Ltx2VideoGenerateResult;

    fn encode(&self) -> Result<Value> {
        encode("ltx2/video.generate", self)
    }

    fn decode(mut result: RawResult) -> Result<Ltx2VideoGenerateResult> {
        Ok(Ltx2VideoGenerateResult {
            audio: take_optional(&mut result.outputs, "audio")?,
            frames: take_optional(&mut result.outputs, "frames")?,
            image: take_optional(&mut result.outputs, "image")?,
            video: take_optional(&mut result.outputs, "video")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `ltx2:base/video.generate`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ltx2BaseVideoGenerate {
    pub inputs: Ltx2BaseVideoGenerateInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: VideoFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Ltx2BaseVideoGenerateComponents,
}

/// The inputs of `ltx2:base/video.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ltx2BaseVideoGenerateInputs {
    #[serde(rename = "cfgScale", skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eta: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fps: Option<u32>,
    pub height: u32,
    #[serde(rename = "imageStrength", skip_serializing_if = "Option::is_none")]
    pub image_strength: Option<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub images: Vec<Media>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub length: Option<u32>,
    #[serde(rename = "negativePrompt", skip_serializing_if = "Option::is_none")]
    pub negative_prompt: Option<String>,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampler: Option<Sampler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduler: Option<Scheduler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shift: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
    pub width: u32,
}

/// The components of `ltx2:base/video.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ltx2BaseVideoGenerateComponents {
    #[serde(rename = "audioVae", skip_serializing_if = "Option::is_none")]
    pub audio_vae: Option<Component>,
    #[serde(rename = "diffusionModel", skip_serializing_if = "Option::is_none")]
    pub diffusion_model: Option<ComponentWithLoras>,
    #[serde(
        rename = "embeddingsConnectors",
        skip_serializing_if = "Option::is_none"
    )]
    pub embeddings_connectors: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vae: Option<Component>,
}

/// The result of `ltx2:base/video.generate`. It has the outputs of its [`VideoFormats`].
#[derive(Clone, Debug)]
pub struct Ltx2BaseVideoGenerateResult {
    /// With [`VideoFormats::Audio`].
    pub audio: Option<Audio>,
    /// With [`VideoFormats::VideoFrames`] or [`VideoFormats::Frames`].
    pub frames: Option<Images>,
    /// With [`VideoFormats::Frame`].
    pub image: Option<Image>,
    /// With [`VideoFormats::Video`] or [`VideoFormats::VideoFrames`].
    pub video: Option<Video>,
    /// The request as run, with defaults and the seed filled in.
    pub request: Ltx2BaseVideoGenerate,
}

impl sealed::Sealed for Ltx2BaseVideoGenerate {}

impl Request for Ltx2BaseVideoGenerate {
    type Result = Ltx2BaseVideoGenerateResult;

    fn encode(&self) -> Result<Value> {
        encode("ltx2:base/video.generate", self)
    }

    fn decode(mut result: RawResult) -> Result<Ltx2BaseVideoGenerateResult> {
        Ok(Ltx2BaseVideoGenerateResult {
            audio: take_optional(&mut result.outputs, "audio")?,
            frames: take_optional(&mut result.outputs, "frames")?,
            image: take_optional(&mut result.outputs, "image")?,
            video: take_optional(&mut result.outputs, "video")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `meanvc2/audio.revoice`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Meanvc2AudioRevoice {
    pub inputs: Meanvc2AudioRevoiceInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: AudioFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Meanvc2AudioRevoiceComponents,
}

/// The inputs of `meanvc2/audio.revoice`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Meanvc2AudioRevoiceInputs {
    #[serde(default)]
    pub audios: Vec<Media>,
    #[serde(default)]
    pub references: Vec<VoiceReference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
}

/// The components of `meanvc2/audio.revoice`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Meanvc2AudioRevoiceComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `meanvc2/audio.revoice`.
#[derive(Clone, Debug)]
pub struct Meanvc2AudioRevoiceResult {
    pub audio: Audio,
    /// The request as run, with defaults and the seed filled in.
    pub request: Meanvc2AudioRevoice,
}

impl sealed::Sealed for Meanvc2AudioRevoice {}

impl Request for Meanvc2AudioRevoice {
    type Result = Meanvc2AudioRevoiceResult;

    fn encode(&self) -> Result<Value> {
        encode("meanvc2/audio.revoice", self)
    }

    fn decode(mut result: RawResult) -> Result<Meanvc2AudioRevoiceResult> {
        Ok(Meanvc2AudioRevoiceResult {
            audio: take(&mut result.outputs, "audio")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `minimax_h3/video.generate`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MinimaxH3VideoGenerate {
    pub inputs: MinimaxH3VideoGenerateInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: VideoFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: MinimaxH3VideoGenerateComponents,
}

/// The inputs of `minimax_h3/video.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MinimaxH3VideoGenerateInputs {
    #[serde(rename = "cfgScale", skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eta: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fps: Option<u32>,
    pub height: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub images: Vec<Media>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub length: Option<u32>,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampler: Option<Sampler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduler: Option<Scheduler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shift: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
    pub width: u32,
}

/// The components of `minimax_h3/video.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MinimaxH3VideoGenerateComponents {
    #[serde(rename = "audioVae", skip_serializing_if = "Option::is_none")]
    pub audio_vae: Option<Component>,
    #[serde(rename = "diffusionModel", skip_serializing_if = "Option::is_none")]
    pub diffusion_model: Option<ComponentWithLoras>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm: Option<ComponentWithLoras>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vae: Option<Component>,
}

/// The result of `minimax_h3/video.generate`. It has the outputs of its [`VideoFormats`].
#[derive(Clone, Debug)]
pub struct MinimaxH3VideoGenerateResult {
    /// With [`VideoFormats::Audio`].
    pub audio: Option<Audio>,
    /// With [`VideoFormats::VideoFrames`] or [`VideoFormats::Frames`].
    pub frames: Option<Images>,
    /// With [`VideoFormats::Frame`].
    pub image: Option<Image>,
    /// With [`VideoFormats::Video`] or [`VideoFormats::VideoFrames`].
    pub video: Option<Video>,
    /// The request as run, with defaults and the seed filled in.
    pub request: MinimaxH3VideoGenerate,
}

impl sealed::Sealed for MinimaxH3VideoGenerate {}

impl Request for MinimaxH3VideoGenerate {
    type Result = MinimaxH3VideoGenerateResult;

    fn encode(&self) -> Result<Value> {
        encode("minimax_h3/video.generate", self)
    }

    fn decode(mut result: RawResult) -> Result<MinimaxH3VideoGenerateResult> {
        Ok(MinimaxH3VideoGenerateResult {
            audio: take_optional(&mut result.outputs, "audio")?,
            frames: take_optional(&mut result.outputs, "frames")?,
            image: take_optional(&mut result.outputs, "image")?,
            video: take_optional(&mut result.outputs, "video")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `minimax_h3:base/video.generate`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MinimaxH3BaseVideoGenerate {
    pub inputs: MinimaxH3BaseVideoGenerateInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: VideoFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: MinimaxH3BaseVideoGenerateComponents,
}

/// The inputs of `minimax_h3:base/video.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MinimaxH3BaseVideoGenerateInputs {
    #[serde(rename = "cfgScale", skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eta: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fps: Option<u32>,
    pub height: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub images: Vec<Media>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub length: Option<u32>,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampler: Option<Sampler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduler: Option<Scheduler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shift: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
    pub width: u32,
}

/// The components of `minimax_h3:base/video.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MinimaxH3BaseVideoGenerateComponents {
    #[serde(rename = "audioVae", skip_serializing_if = "Option::is_none")]
    pub audio_vae: Option<Component>,
    #[serde(rename = "diffusionModel", skip_serializing_if = "Option::is_none")]
    pub diffusion_model: Option<ComponentWithLoras>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm: Option<ComponentWithLoras>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vae: Option<Component>,
}

/// The result of `minimax_h3:base/video.generate`. It has the outputs of its [`VideoFormats`].
#[derive(Clone, Debug)]
pub struct MinimaxH3BaseVideoGenerateResult {
    /// With [`VideoFormats::Audio`].
    pub audio: Option<Audio>,
    /// With [`VideoFormats::VideoFrames`] or [`VideoFormats::Frames`].
    pub frames: Option<Images>,
    /// With [`VideoFormats::Frame`].
    pub image: Option<Image>,
    /// With [`VideoFormats::Video`] or [`VideoFormats::VideoFrames`].
    pub video: Option<Video>,
    /// The request as run, with defaults and the seed filled in.
    pub request: MinimaxH3BaseVideoGenerate,
}

impl sealed::Sealed for MinimaxH3BaseVideoGenerate {}

impl Request for MinimaxH3BaseVideoGenerate {
    type Result = MinimaxH3BaseVideoGenerateResult;

    fn encode(&self) -> Result<Value> {
        encode("minimax_h3:base/video.generate", self)
    }

    fn decode(mut result: RawResult) -> Result<MinimaxH3BaseVideoGenerateResult> {
        Ok(MinimaxH3BaseVideoGenerateResult {
            audio: take_optional(&mut result.outputs, "audio")?,
            frames: take_optional(&mut result.outputs, "frames")?,
            image: take_optional(&mut result.outputs, "image")?,
            video: take_optional(&mut result.outputs, "video")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `minimax_h3:ref2va/video.generate`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MinimaxH3Ref2vaVideoGenerate {
    pub inputs: MinimaxH3Ref2vaVideoGenerateInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: VideoFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: MinimaxH3Ref2vaVideoGenerateComponents,
}

/// The inputs of `minimax_h3:ref2va/video.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MinimaxH3Ref2vaVideoGenerateInputs {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub audios: Vec<Media>,
    #[serde(rename = "cfgScale", skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eta: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fps: Option<u32>,
    #[serde(rename = "guideAudios", default, skip_serializing_if = "Vec::is_empty")]
    pub guide_audios: Vec<GuideMedia>,
    #[serde(rename = "guideImages", default, skip_serializing_if = "Vec::is_empty")]
    pub guide_images: Vec<GuideMedia>,
    pub height: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub images: Vec<Media>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub length: Option<u32>,
    pub prompt: String,
    #[serde(rename = "refImageSize", skip_serializing_if = "Option::is_none")]
    pub ref_image_size: Option<MinimaxH3Ref2vaVideoGenerateRefImageSize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampler: Option<Sampler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduler: Option<Scheduler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shift: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub videos: Vec<VideoInput>,
    pub width: u32,
}

/// The `refImageSize` of [`MinimaxH3Ref2vaVideoGenerateInputs`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MinimaxH3Ref2vaVideoGenerateRefImageSize {
    #[serde(rename = "match")]
    Match,
    #[serde(rename = "max")]
    Max,
}

/// The components of `minimax_h3:ref2va/video.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MinimaxH3Ref2vaVideoGenerateComponents {
    #[serde(rename = "audioVae", skip_serializing_if = "Option::is_none")]
    pub audio_vae: Option<Component>,
    #[serde(rename = "diffusionModel", skip_serializing_if = "Option::is_none")]
    pub diffusion_model: Option<ComponentWithLoras>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm: Option<ComponentWithLoras>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vae: Option<Component>,
}

/// The result of `minimax_h3:ref2va/video.generate`. It has the outputs of its [`VideoFormats`].
#[derive(Clone, Debug)]
pub struct MinimaxH3Ref2vaVideoGenerateResult {
    /// With [`VideoFormats::Audio`].
    pub audio: Option<Audio>,
    /// With [`VideoFormats::VideoFrames`] or [`VideoFormats::Frames`].
    pub frames: Option<Images>,
    /// With [`VideoFormats::Frame`].
    pub image: Option<Image>,
    /// With [`VideoFormats::Video`] or [`VideoFormats::VideoFrames`].
    pub video: Option<Video>,
    /// The request as run, with defaults and the seed filled in.
    pub request: MinimaxH3Ref2vaVideoGenerate,
}

impl sealed::Sealed for MinimaxH3Ref2vaVideoGenerate {}

impl Request for MinimaxH3Ref2vaVideoGenerate {
    type Result = MinimaxH3Ref2vaVideoGenerateResult;

    fn encode(&self) -> Result<Value> {
        encode("minimax_h3:ref2va/video.generate", self)
    }

    fn decode(mut result: RawResult) -> Result<MinimaxH3Ref2vaVideoGenerateResult> {
        Ok(MinimaxH3Ref2vaVideoGenerateResult {
            audio: take_optional(&mut result.outputs, "audio")?,
            frames: take_optional(&mut result.outputs, "frames")?,
            image: take_optional(&mut result.outputs, "image")?,
            video: take_optional(&mut result.outputs, "video")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `minimax_h3:ref2va_base/video.generate`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MinimaxH3Ref2vaBaseVideoGenerate {
    pub inputs: MinimaxH3Ref2vaBaseVideoGenerateInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: VideoFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: MinimaxH3Ref2vaBaseVideoGenerateComponents,
}

/// The inputs of `minimax_h3:ref2va_base/video.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MinimaxH3Ref2vaBaseVideoGenerateInputs {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub audios: Vec<Media>,
    #[serde(rename = "cfgScale", skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eta: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fps: Option<u32>,
    #[serde(rename = "guideAudios", default, skip_serializing_if = "Vec::is_empty")]
    pub guide_audios: Vec<GuideMedia>,
    #[serde(rename = "guideImages", default, skip_serializing_if = "Vec::is_empty")]
    pub guide_images: Vec<GuideMedia>,
    pub height: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub images: Vec<Media>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub length: Option<u32>,
    pub prompt: String,
    #[serde(rename = "refImageSize", skip_serializing_if = "Option::is_none")]
    pub ref_image_size: Option<MinimaxH3Ref2vaBaseVideoGenerateRefImageSize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampler: Option<Sampler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduler: Option<Scheduler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shift: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub videos: Vec<VideoInput>,
    pub width: u32,
}

/// The `refImageSize` of [`MinimaxH3Ref2vaBaseVideoGenerateInputs`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MinimaxH3Ref2vaBaseVideoGenerateRefImageSize {
    #[serde(rename = "match")]
    Match,
    #[serde(rename = "max")]
    Max,
}

/// The components of `minimax_h3:ref2va_base/video.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MinimaxH3Ref2vaBaseVideoGenerateComponents {
    #[serde(rename = "audioVae", skip_serializing_if = "Option::is_none")]
    pub audio_vae: Option<Component>,
    #[serde(rename = "diffusionModel", skip_serializing_if = "Option::is_none")]
    pub diffusion_model: Option<ComponentWithLoras>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm: Option<ComponentWithLoras>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vae: Option<Component>,
}

/// The result of `minimax_h3:ref2va_base/video.generate`. It has the outputs of its [`VideoFormats`].
#[derive(Clone, Debug)]
pub struct MinimaxH3Ref2vaBaseVideoGenerateResult {
    /// With [`VideoFormats::Audio`].
    pub audio: Option<Audio>,
    /// With [`VideoFormats::VideoFrames`] or [`VideoFormats::Frames`].
    pub frames: Option<Images>,
    /// With [`VideoFormats::Frame`].
    pub image: Option<Image>,
    /// With [`VideoFormats::Video`] or [`VideoFormats::VideoFrames`].
    pub video: Option<Video>,
    /// The request as run, with defaults and the seed filled in.
    pub request: MinimaxH3Ref2vaBaseVideoGenerate,
}

impl sealed::Sealed for MinimaxH3Ref2vaBaseVideoGenerate {}

impl Request for MinimaxH3Ref2vaBaseVideoGenerate {
    type Result = MinimaxH3Ref2vaBaseVideoGenerateResult;

    fn encode(&self) -> Result<Value> {
        encode("minimax_h3:ref2va_base/video.generate", self)
    }

    fn decode(mut result: RawResult) -> Result<MinimaxH3Ref2vaBaseVideoGenerateResult> {
        Ok(MinimaxH3Ref2vaBaseVideoGenerateResult {
            audio: take_optional(&mut result.outputs, "audio")?,
            frames: take_optional(&mut result.outputs, "frames")?,
            image: take_optional(&mut result.outputs, "image")?,
            video: take_optional(&mut result.outputs, "video")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `minimax_h3_image/image.edit`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MinimaxH3ImageImageEdit {
    pub inputs: MinimaxH3ImageImageEditInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ImageFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: MinimaxH3ImageImageEditComponents,
}

/// The inputs of `minimax_h3_image/image.edit`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MinimaxH3ImageImageEditInputs {
    #[serde(rename = "cfgScale", skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<f64>,
    pub height: u32,
    #[serde(default)]
    pub images: Vec<Media>,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampler: Option<MinimaxH3ImageImageEditSampler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduler: Option<MinimaxH3ImageImageEditScheduler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
    pub width: u32,
}

/// The `sampler` of [`MinimaxH3ImageImageEditInputs`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MinimaxH3ImageImageEditSampler {
    #[serde(rename = "euler")]
    Euler,
}

/// The `scheduler` of [`MinimaxH3ImageImageEditInputs`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MinimaxH3ImageImageEditScheduler {
    #[serde(rename = "simple")]
    Simple,
}

/// The components of `minimax_h3_image/image.edit`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MinimaxH3ImageImageEditComponents {
    #[serde(rename = "diffusionModel", skip_serializing_if = "Option::is_none")]
    pub diffusion_model: Option<ComponentWithLoras>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vae: Option<Component>,
}

/// The result of `minimax_h3_image/image.edit`.
#[derive(Clone, Debug)]
pub struct MinimaxH3ImageImageEditResult {
    pub image: Image,
    /// The request as run, with defaults and the seed filled in.
    pub request: MinimaxH3ImageImageEdit,
}

impl sealed::Sealed for MinimaxH3ImageImageEdit {}

impl Request for MinimaxH3ImageImageEdit {
    type Result = MinimaxH3ImageImageEditResult;

    fn encode(&self) -> Result<Value> {
        encode("minimax_h3_image/image.edit", self)
    }

    fn decode(mut result: RawResult) -> Result<MinimaxH3ImageImageEditResult> {
        Ok(MinimaxH3ImageImageEditResult {
            image: take(&mut result.outputs, "image")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `minimax_music3/audio.generate`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MinimaxMusic3AudioGenerate {
    pub inputs: MinimaxMusic3AudioGenerateInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: AudioFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: MinimaxMusic3AudioGenerateComponents,
}

/// The inputs of `minimax_music3/audio.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MinimaxMusic3AudioGenerateInputs {
    #[serde(rename = "arCfgScale", skip_serializing_if = "Option::is_none")]
    pub ar_cfg_scale: Option<f64>,
    #[serde(rename = "cfgScale", skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<f64>,
    pub lyrics: String,
    #[serde(rename = "maxDuration", skip_serializing_if = "Option::is_none")]
    pub max_duration: Option<f64>,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
    #[serde(rename = "topK", skip_serializing_if = "Option::is_none")]
    pub top_k: Option<u32>,
}

/// The components of `minimax_music3/audio.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MinimaxMusic3AudioGenerateComponents {
    #[serde(rename = "conditionEncoder", skip_serializing_if = "Option::is_none")]
    pub condition_encoder: Option<Component>,
    #[serde(
        rename = "conditionEncoderConfig",
        skip_serializing_if = "Option::is_none"
    )]
    pub condition_encoder_config: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config: Option<Component>,
    #[serde(
        rename = "languageModelConfig",
        skip_serializing_if = "Option::is_none"
    )]
    pub language_model_config: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
    #[serde(rename = "rvqDepthDecoder", skip_serializing_if = "Option::is_none")]
    pub rvq_depth_decoder: Option<Component>,
    #[serde(
        rename = "rvqDepthDecoderConfig",
        skip_serializing_if = "Option::is_none"
    )]
    pub rvq_depth_decoder_config: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tokenizer: Option<Component>,
    #[serde(rename = "tokenizerConfig", skip_serializing_if = "Option::is_none")]
    pub tokenizer_config: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transformer: Option<Component>,
    #[serde(rename = "transformerConfig", skip_serializing_if = "Option::is_none")]
    pub transformer_config: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vocoder: Option<Component>,
    #[serde(rename = "vocoderConfig", skip_serializing_if = "Option::is_none")]
    pub vocoder_config: Option<Component>,
}

/// The result of `minimax_music3/audio.generate`.
#[derive(Clone, Debug)]
pub struct MinimaxMusic3AudioGenerateResult {
    pub audio: Audio,
    /// The request as run, with defaults and the seed filled in.
    pub request: MinimaxMusic3AudioGenerate,
}

impl sealed::Sealed for MinimaxMusic3AudioGenerate {}

impl Request for MinimaxMusic3AudioGenerate {
    type Result = MinimaxMusic3AudioGenerateResult;

    fn encode(&self) -> Result<Value> {
        encode("minimax_music3/audio.generate", self)
    }

    fn decode(mut result: RawResult) -> Result<MinimaxMusic3AudioGenerateResult> {
        Ok(MinimaxMusic3AudioGenerateResult {
            audio: take(&mut result.outputs, "audio")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `moge2/image.geometry`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Moge2ImageGeometry {
    pub inputs: Moge2ImageGeometryInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: RasterFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Moge2ImageGeometryComponents,
}

/// The inputs of `moge2/image.geometry`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Moge2ImageGeometryInputs {
    #[serde(default)]
    pub images: Vec<Media>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tokens: Option<u32>,
}

/// The components of `moge2/image.geometry`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Moge2ImageGeometryComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `moge2/image.geometry`.
#[derive(Clone, Debug)]
pub struct Moge2ImageGeometryResult {
    pub depth: Raster,
    pub intrinsics: Intrinsics,
    pub mask: Image,
    pub normal: Raster,
    pub points: Raster,
    /// The request as run, with defaults and the seed filled in.
    pub request: Moge2ImageGeometry,
}

impl sealed::Sealed for Moge2ImageGeometry {}

impl Request for Moge2ImageGeometry {
    type Result = Moge2ImageGeometryResult;

    fn encode(&self) -> Result<Value> {
        encode("moge2/image.geometry", self)
    }

    fn decode(mut result: RawResult) -> Result<Moge2ImageGeometryResult> {
        Ok(Moge2ImageGeometryResult {
            depth: take(&mut result.outputs, "depth")?,
            intrinsics: take(&mut result.outputs, "intrinsics")?,
            mask: take(&mut result.outputs, "mask")?,
            normal: take(&mut result.outputs, "normal")?,
            points: take(&mut result.outputs, "points")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `moge3/image.geometry`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Moge3ImageGeometry {
    pub inputs: Moge3ImageGeometryInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: RasterFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Moge3ImageGeometryComponents,
}

/// The inputs of `moge3/image.geometry`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Moge3ImageGeometryInputs {
    #[serde(default)]
    pub images: Vec<Media>,
    #[serde(rename = "refineSteps", skip_serializing_if = "Option::is_none")]
    pub refine_steps: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tokens: Option<u32>,
}

/// The components of `moge3/image.geometry`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Moge3ImageGeometryComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `moge3/image.geometry`.
#[derive(Clone, Debug)]
pub struct Moge3ImageGeometryResult {
    pub depth: Raster,
    pub intrinsics: Intrinsics,
    pub mask: Image,
    pub normal: Raster,
    pub points: Raster,
    /// The request as run, with defaults and the seed filled in.
    pub request: Moge3ImageGeometry,
}

impl sealed::Sealed for Moge3ImageGeometry {}

impl Request for Moge3ImageGeometry {
    type Result = Moge3ImageGeometryResult;

    fn encode(&self) -> Result<Value> {
        encode("moge3/image.geometry", self)
    }

    fn decode(mut result: RawResult) -> Result<Moge3ImageGeometryResult> {
        Ok(Moge3ImageGeometryResult {
            depth: take(&mut result.outputs, "depth")?,
            intrinsics: take(&mut result.outputs, "intrinsics")?,
            mask: take(&mut result.outputs, "mask")?,
            normal: take(&mut result.outputs, "normal")?,
            points: take(&mut result.outputs, "points")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `moss_image/image.generate`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MossImageImageGenerate {
    pub inputs: MossImageImageGenerateInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ImageFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: MossImageImageGenerateComponents,
}

/// The inputs of `moss_image/image.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MossImageImageGenerateInputs {
    #[serde(rename = "cfgScale", skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eta: Option<f64>,
    pub height: u32,
    #[serde(rename = "negativePrompt", skip_serializing_if = "Option::is_none")]
    pub negative_prompt: Option<String>,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampler: Option<Sampler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduler: Option<Scheduler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shift: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
    pub width: u32,
}

/// The components of `moss_image/image.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MossImageImageGenerateComponents {
    #[serde(rename = "diffusionModel", skip_serializing_if = "Option::is_none")]
    pub diffusion_model: Option<ComponentWithLoras>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tokenizer: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vae: Option<Component>,
}

/// The result of `moss_image/image.generate`.
#[derive(Clone, Debug)]
pub struct MossImageImageGenerateResult {
    pub image: Image,
    /// The request as run, with defaults and the seed filled in.
    pub request: MossImageImageGenerate,
}

impl sealed::Sealed for MossImageImageGenerate {}

impl Request for MossImageImageGenerate {
    type Result = MossImageImageGenerateResult;

    fn encode(&self) -> Result<Value> {
        encode("moss_image/image.generate", self)
    }

    fn decode(mut result: RawResult) -> Result<MossImageImageGenerateResult> {
        Ok(MossImageImageGenerateResult {
            image: take(&mut result.outputs, "image")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `moss_soundeffect/audio.generate`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MossSoundeffectAudioGenerate {
    pub inputs: MossSoundeffectAudioGenerateInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: AudioFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: MossSoundeffectAudioGenerateComponents,
}

/// The inputs of `moss_soundeffect/audio.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MossSoundeffectAudioGenerateInputs {
    #[serde(rename = "cfgScale", skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<f64>,
    #[serde(rename = "negativePrompt", skip_serializing_if = "Option::is_none")]
    pub negative_prompt: Option<String>,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shift: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
}

/// The components of `moss_soundeffect/audio.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MossSoundeffectAudioGenerateComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `moss_soundeffect/audio.generate`.
#[derive(Clone, Debug)]
pub struct MossSoundeffectAudioGenerateResult {
    pub audio: Audio,
    /// The request as run, with defaults and the seed filled in.
    pub request: MossSoundeffectAudioGenerate,
}

impl sealed::Sealed for MossSoundeffectAudioGenerate {}

impl Request for MossSoundeffectAudioGenerate {
    type Result = MossSoundeffectAudioGenerateResult;

    fn encode(&self) -> Result<Value> {
        encode("moss_soundeffect/audio.generate", self)
    }

    fn decode(mut result: RawResult) -> Result<MossSoundeffectAudioGenerateResult> {
        Ok(MossSoundeffectAudioGenerateResult {
            audio: take(&mut result.outputs, "audio")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `moss_transcribe_diarize/audio.transcribe`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MossTranscribeDiarizeAudioTranscribe {
    pub inputs: MossTranscribeDiarizeAudioTranscribeInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: TranscriptFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: MossTranscribeDiarizeAudioTranscribeComponents,
}

/// The inputs of `moss_transcribe_diarize/audio.transcribe`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MossTranscribeDiarizeAudioTranscribeInputs {
    #[serde(default)]
    pub audios: Vec<Media>,
    #[serde(rename = "maxTokens", skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
}

/// The components of `moss_transcribe_diarize/audio.transcribe`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MossTranscribeDiarizeAudioTranscribeComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `moss_transcribe_diarize/audio.transcribe`.
#[derive(Clone, Debug)]
pub struct MossTranscribeDiarizeAudioTranscribeResult {
    pub transcript: Transcript,
    /// The request as run, with defaults and the seed filled in.
    pub request: MossTranscribeDiarizeAudioTranscribe,
}

impl sealed::Sealed for MossTranscribeDiarizeAudioTranscribe {}

impl Request for MossTranscribeDiarizeAudioTranscribe {
    type Result = MossTranscribeDiarizeAudioTranscribeResult;

    fn encode(&self) -> Result<Value> {
        encode("moss_transcribe_diarize/audio.transcribe", self)
    }

    fn decode(mut result: RawResult) -> Result<MossTranscribeDiarizeAudioTranscribeResult> {
        Ok(MossTranscribeDiarizeAudioTranscribeResult {
            transcript: take(&mut result.outputs, "transcript")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `nafnet/image.enhance`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NafnetImageEnhance {
    pub inputs: NafnetImageEnhanceInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ImageFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: NafnetImageEnhanceComponents,
}

/// The inputs of `nafnet/image.enhance`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NafnetImageEnhanceInputs {
    #[serde(default)]
    pub images: Vec<Media>,
}

/// The components of `nafnet/image.enhance`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NafnetImageEnhanceComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `nafnet/image.enhance`.
#[derive(Clone, Debug)]
pub struct NafnetImageEnhanceResult {
    pub image: Image,
    /// The request as run, with defaults and the seed filled in.
    pub request: NafnetImageEnhance,
}

impl sealed::Sealed for NafnetImageEnhance {}

impl Request for NafnetImageEnhance {
    type Result = NafnetImageEnhanceResult;

    fn encode(&self) -> Result<Value> {
        encode("nafnet/image.enhance", self)
    }

    fn decode(mut result: RawResult) -> Result<NafnetImageEnhanceResult> {
        Ok(NafnetImageEnhanceResult {
            image: take(&mut result.outputs, "image")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `nafnet:deblur/image.enhance`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NafnetDeblurImageEnhance {
    pub inputs: NafnetDeblurImageEnhanceInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ImageFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: NafnetDeblurImageEnhanceComponents,
}

/// The inputs of `nafnet:deblur/image.enhance`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NafnetDeblurImageEnhanceInputs {
    #[serde(default)]
    pub images: Vec<Media>,
}

/// The components of `nafnet:deblur/image.enhance`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NafnetDeblurImageEnhanceComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `nafnet:deblur/image.enhance`.
#[derive(Clone, Debug)]
pub struct NafnetDeblurImageEnhanceResult {
    pub image: Image,
    /// The request as run, with defaults and the seed filled in.
    pub request: NafnetDeblurImageEnhance,
}

impl sealed::Sealed for NafnetDeblurImageEnhance {}

impl Request for NafnetDeblurImageEnhance {
    type Result = NafnetDeblurImageEnhanceResult;

    fn encode(&self) -> Result<Value> {
        encode("nafnet:deblur/image.enhance", self)
    }

    fn decode(mut result: RawResult) -> Result<NafnetDeblurImageEnhanceResult> {
        Ok(NafnetDeblurImageEnhanceResult {
            image: take(&mut result.outputs, "image")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `qwen3_asr/audio.transcribe`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Qwen3AsrAudioTranscribe {
    pub inputs: Qwen3AsrAudioTranscribeInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: TranscriptFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Qwen3AsrAudioTranscribeComponents,
}

/// The inputs of `qwen3_asr/audio.transcribe`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Qwen3AsrAudioTranscribeInputs {
    #[serde(default)]
    pub audios: Vec<Media>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<Qwen3AsrAudioTranscribeLanguage>,
    #[serde(rename = "maxTokens", skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamps: Option<bool>,
}

/// The `language` of [`Qwen3AsrAudioTranscribeInputs`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Qwen3AsrAudioTranscribeLanguage {
    #[serde(rename = "ar")]
    Ar,
    #[serde(rename = "cs")]
    Cs,
    #[serde(rename = "da")]
    Da,
    #[serde(rename = "de")]
    De,
    #[serde(rename = "el")]
    El,
    #[serde(rename = "en")]
    En,
    #[serde(rename = "es")]
    Es,
    #[serde(rename = "fa")]
    Fa,
    #[serde(rename = "fi")]
    Fi,
    #[serde(rename = "fil")]
    Fil,
    #[serde(rename = "fr")]
    Fr,
    #[serde(rename = "hi")]
    Hi,
    #[serde(rename = "hu")]
    Hu,
    #[serde(rename = "id")]
    Id,
    #[serde(rename = "it")]
    It,
    #[serde(rename = "ja")]
    Ja,
    #[serde(rename = "ko")]
    Ko,
    #[serde(rename = "mk")]
    Mk,
    #[serde(rename = "ms")]
    Ms,
    #[serde(rename = "nl")]
    Nl,
    #[serde(rename = "pl")]
    Pl,
    #[serde(rename = "pt")]
    Pt,
    #[serde(rename = "ro")]
    Ro,
    #[serde(rename = "ru")]
    Ru,
    #[serde(rename = "sv")]
    Sv,
    #[serde(rename = "th")]
    Th,
    #[serde(rename = "tr")]
    Tr,
    #[serde(rename = "vi")]
    Vi,
    #[serde(rename = "yue")]
    Yue,
    #[serde(rename = "zh")]
    Zh,
}

/// The components of `qwen3_asr/audio.transcribe`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Qwen3AsrAudioTranscribeComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aligner: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `qwen3_asr/audio.transcribe`.
#[derive(Clone, Debug)]
pub struct Qwen3AsrAudioTranscribeResult {
    pub transcript: Transcript,
    /// The request as run, with defaults and the seed filled in.
    pub request: Qwen3AsrAudioTranscribe,
}

impl sealed::Sealed for Qwen3AsrAudioTranscribe {}

impl Request for Qwen3AsrAudioTranscribe {
    type Result = Qwen3AsrAudioTranscribeResult;

    fn encode(&self) -> Result<Value> {
        encode("qwen3_asr/audio.transcribe", self)
    }

    fn decode(mut result: RawResult) -> Result<Qwen3AsrAudioTranscribeResult> {
        Ok(Qwen3AsrAudioTranscribeResult {
            transcript: take(&mut result.outputs, "transcript")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `qwen3_tts/audio.speech`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Qwen3TtsAudioSpeech {
    pub inputs: Qwen3TtsAudioSpeechInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: AudioFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Qwen3TtsAudioSpeechComponents,
}

/// The inputs of `qwen3_tts/audio.speech`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Qwen3TtsAudioSpeechInputs {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<Qwen3TtsAudioSpeechLanguage>,
    #[serde(rename = "maxTokens", skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    pub prompt: String,
    #[serde(default)]
    pub references: Vec<VoiceReference>,
    #[serde(rename = "repetitionPenalty", skip_serializing_if = "Option::is_none")]
    pub repetition_penalty: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(
        rename = "subtalkerTemperature",
        skip_serializing_if = "Option::is_none"
    )]
    pub subtalker_temperature: Option<f64>,
    #[serde(rename = "subtalkerTopK", skip_serializing_if = "Option::is_none")]
    pub subtalker_top_k: Option<u32>,
    #[serde(rename = "subtalkerTopP", skip_serializing_if = "Option::is_none")]
    pub subtalker_top_p: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    #[serde(rename = "topK", skip_serializing_if = "Option::is_none")]
    pub top_k: Option<u32>,
    #[serde(rename = "topP", skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f64>,
}

/// The `language` of [`Qwen3TtsAudioSpeechInputs`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Qwen3TtsAudioSpeechLanguage {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "zh")]
    Zh,
    #[serde(rename = "en")]
    En,
    #[serde(rename = "ja")]
    Ja,
    #[serde(rename = "ko")]
    Ko,
    #[serde(rename = "de")]
    De,
    #[serde(rename = "fr")]
    Fr,
    #[serde(rename = "ru")]
    Ru,
    #[serde(rename = "pt")]
    Pt,
    #[serde(rename = "es")]
    Es,
    #[serde(rename = "it")]
    It,
}

/// The components of `qwen3_tts/audio.speech`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Qwen3TtsAudioSpeechComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asr: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `qwen3_tts/audio.speech`.
#[derive(Clone, Debug)]
pub struct Qwen3TtsAudioSpeechResult {
    pub audio: Audio,
    /// The request as run, with defaults and the seed filled in.
    pub request: Qwen3TtsAudioSpeech,
}

impl sealed::Sealed for Qwen3TtsAudioSpeech {}

impl Request for Qwen3TtsAudioSpeech {
    type Result = Qwen3TtsAudioSpeechResult;

    fn encode(&self) -> Result<Value> {
        encode("qwen3_tts/audio.speech", self)
    }

    fn decode(mut result: RawResult) -> Result<Qwen3TtsAudioSpeechResult> {
        Ok(Qwen3TtsAudioSpeechResult {
            audio: take(&mut result.outputs, "audio")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `qwen3_tts:voicedesign/audio.speech`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Qwen3TtsVoicedesignAudioSpeech {
    pub inputs: Qwen3TtsVoicedesignAudioSpeechInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: AudioFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Qwen3TtsVoicedesignAudioSpeechComponents,
}

/// The inputs of `qwen3_tts:voicedesign/audio.speech`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Qwen3TtsVoicedesignAudioSpeechInputs {
    pub instruct: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<Qwen3TtsVoicedesignAudioSpeechLanguage>,
    #[serde(rename = "maxTokens", skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    pub prompt: String,
    #[serde(rename = "repetitionPenalty", skip_serializing_if = "Option::is_none")]
    pub repetition_penalty: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(
        rename = "subtalkerTemperature",
        skip_serializing_if = "Option::is_none"
    )]
    pub subtalker_temperature: Option<f64>,
    #[serde(rename = "subtalkerTopK", skip_serializing_if = "Option::is_none")]
    pub subtalker_top_k: Option<u32>,
    #[serde(rename = "subtalkerTopP", skip_serializing_if = "Option::is_none")]
    pub subtalker_top_p: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    #[serde(rename = "topK", skip_serializing_if = "Option::is_none")]
    pub top_k: Option<u32>,
    #[serde(rename = "topP", skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f64>,
}

/// The `language` of [`Qwen3TtsVoicedesignAudioSpeechInputs`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Qwen3TtsVoicedesignAudioSpeechLanguage {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "zh")]
    Zh,
    #[serde(rename = "en")]
    En,
    #[serde(rename = "ja")]
    Ja,
    #[serde(rename = "ko")]
    Ko,
    #[serde(rename = "de")]
    De,
    #[serde(rename = "fr")]
    Fr,
    #[serde(rename = "ru")]
    Ru,
    #[serde(rename = "pt")]
    Pt,
    #[serde(rename = "es")]
    Es,
    #[serde(rename = "it")]
    It,
}

/// The components of `qwen3_tts:voicedesign/audio.speech`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Qwen3TtsVoicedesignAudioSpeechComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `qwen3_tts:voicedesign/audio.speech`.
#[derive(Clone, Debug)]
pub struct Qwen3TtsVoicedesignAudioSpeechResult {
    pub audio: Audio,
    /// The request as run, with defaults and the seed filled in.
    pub request: Qwen3TtsVoicedesignAudioSpeech,
}

impl sealed::Sealed for Qwen3TtsVoicedesignAudioSpeech {}

impl Request for Qwen3TtsVoicedesignAudioSpeech {
    type Result = Qwen3TtsVoicedesignAudioSpeechResult;

    fn encode(&self) -> Result<Value> {
        encode("qwen3_tts:voicedesign/audio.speech", self)
    }

    fn decode(mut result: RawResult) -> Result<Qwen3TtsVoicedesignAudioSpeechResult> {
        Ok(Qwen3TtsVoicedesignAudioSpeechResult {
            audio: take(&mut result.outputs, "audio")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `qwen_image2_1/image.edit`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct QwenImage21ImageEdit {
    pub inputs: QwenImage21ImageEditInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ImageFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: QwenImage21ImageEditComponents,
}

/// The inputs of `qwen_image2_1/image.edit`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct QwenImage21ImageEditInputs {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alpha: Option<bool>,
    #[serde(rename = "cfgScale", skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eta: Option<f64>,
    pub height: u32,
    #[serde(default)]
    pub images: Vec<Media>,
    #[serde(rename = "negativePrompt", skip_serializing_if = "Option::is_none")]
    pub negative_prompt: Option<String>,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampler: Option<Sampler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduler: Option<Scheduler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shift: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
    pub width: u32,
}

/// The components of `qwen_image2_1/image.edit`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct QwenImage21ImageEditComponents {
    #[serde(rename = "diffusionModel", skip_serializing_if = "Option::is_none")]
    pub diffusion_model: Option<ComponentWithLoras>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vae: Option<Component>,
}

/// The result of `qwen_image2_1/image.edit`.
#[derive(Clone, Debug)]
pub struct QwenImage21ImageEditResult {
    pub image: Image,
    /// The request as run, with defaults and the seed filled in.
    pub request: QwenImage21ImageEdit,
}

impl sealed::Sealed for QwenImage21ImageEdit {}

impl Request for QwenImage21ImageEdit {
    type Result = QwenImage21ImageEditResult;

    fn encode(&self) -> Result<Value> {
        encode("qwen_image2_1/image.edit", self)
    }

    fn decode(mut result: RawResult) -> Result<QwenImage21ImageEditResult> {
        Ok(QwenImage21ImageEditResult {
            image: take(&mut result.outputs, "image")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `qwen_image2_1/image.generate`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct QwenImage21ImageGenerate {
    pub inputs: QwenImage21ImageGenerateInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ImageFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: QwenImage21ImageGenerateComponents,
}

/// The inputs of `qwen_image2_1/image.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct QwenImage21ImageGenerateInputs {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alpha: Option<bool>,
    #[serde(rename = "cfgScale", skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eta: Option<f64>,
    pub height: u32,
    #[serde(rename = "negativePrompt", skip_serializing_if = "Option::is_none")]
    pub negative_prompt: Option<String>,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampler: Option<Sampler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduler: Option<Scheduler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shift: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
    pub width: u32,
}

/// The components of `qwen_image2_1/image.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct QwenImage21ImageGenerateComponents {
    #[serde(rename = "diffusionModel", skip_serializing_if = "Option::is_none")]
    pub diffusion_model: Option<ComponentWithLoras>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vae: Option<Component>,
}

/// The result of `qwen_image2_1/image.generate`.
#[derive(Clone, Debug)]
pub struct QwenImage21ImageGenerateResult {
    pub image: Image,
    /// The request as run, with defaults and the seed filled in.
    pub request: QwenImage21ImageGenerate,
}

impl sealed::Sealed for QwenImage21ImageGenerate {}

impl Request for QwenImage21ImageGenerate {
    type Result = QwenImage21ImageGenerateResult;

    fn encode(&self) -> Result<Value> {
        encode("qwen_image2_1/image.generate", self)
    }

    fn decode(mut result: RawResult) -> Result<QwenImage21ImageGenerateResult> {
        Ok(QwenImage21ImageGenerateResult {
            image: take(&mut result.outputs, "image")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `real_cugan/image.upscale`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RealCuganImageUpscale {
    pub inputs: RealCuganImageUpscaleInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ImageFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: RealCuganImageUpscaleComponents,
}

/// The inputs of `real_cugan/image.upscale`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RealCuganImageUpscaleInputs {
    #[serde(default)]
    pub images: Vec<Media>,
}

/// The components of `real_cugan/image.upscale`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RealCuganImageUpscaleComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `real_cugan/image.upscale`.
#[derive(Clone, Debug)]
pub struct RealCuganImageUpscaleResult {
    pub image: Image,
    /// The request as run, with defaults and the seed filled in.
    pub request: RealCuganImageUpscale,
}

impl sealed::Sealed for RealCuganImageUpscale {}

impl Request for RealCuganImageUpscale {
    type Result = RealCuganImageUpscaleResult;

    fn encode(&self) -> Result<Value> {
        encode("real_cugan/image.upscale", self)
    }

    fn decode(mut result: RawResult) -> Result<RealCuganImageUpscaleResult> {
        Ok(RealCuganImageUpscaleResult {
            image: take(&mut result.outputs, "image")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `realesrgan/image.upscale`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RealesrganImageUpscale {
    pub inputs: RealesrganImageUpscaleInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ImageFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: RealesrganImageUpscaleComponents,
}

/// The inputs of `realesrgan/image.upscale`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RealesrganImageUpscaleInputs {
    #[serde(default)]
    pub images: Vec<Media>,
}

/// The components of `realesrgan/image.upscale`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RealesrganImageUpscaleComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `realesrgan/image.upscale`.
#[derive(Clone, Debug)]
pub struct RealesrganImageUpscaleResult {
    pub image: Image,
    /// The request as run, with defaults and the seed filled in.
    pub request: RealesrganImageUpscale,
}

impl sealed::Sealed for RealesrganImageUpscale {}

impl Request for RealesrganImageUpscale {
    type Result = RealesrganImageUpscaleResult;

    fn encode(&self) -> Result<Value> {
        encode("realesrgan/image.upscale", self)
    }

    fn decode(mut result: RawResult) -> Result<RealesrganImageUpscaleResult> {
        Ok(RealesrganImageUpscaleResult {
            image: take(&mut result.outputs, "image")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `realesrgan:animevideov3/image.upscale`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RealesrganAnimevideov3ImageUpscale {
    pub inputs: RealesrganAnimevideov3ImageUpscaleInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ImageFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: RealesrganAnimevideov3ImageUpscaleComponents,
}

/// The inputs of `realesrgan:animevideov3/image.upscale`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RealesrganAnimevideov3ImageUpscaleInputs {
    #[serde(default)]
    pub images: Vec<Media>,
}

/// The components of `realesrgan:animevideov3/image.upscale`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RealesrganAnimevideov3ImageUpscaleComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `realesrgan:animevideov3/image.upscale`.
#[derive(Clone, Debug)]
pub struct RealesrganAnimevideov3ImageUpscaleResult {
    pub image: Image,
    /// The request as run, with defaults and the seed filled in.
    pub request: RealesrganAnimevideov3ImageUpscale,
}

impl sealed::Sealed for RealesrganAnimevideov3ImageUpscale {}

impl Request for RealesrganAnimevideov3ImageUpscale {
    type Result = RealesrganAnimevideov3ImageUpscaleResult;

    fn encode(&self) -> Result<Value> {
        encode("realesrgan:animevideov3/image.upscale", self)
    }

    fn decode(mut result: RawResult) -> Result<RealesrganAnimevideov3ImageUpscaleResult> {
        Ok(RealesrganAnimevideov3ImageUpscaleResult {
            image: take(&mut result.outputs, "image")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `relay_vsr/video.upscale`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RelayVsrVideoUpscale {
    pub inputs: RelayVsrVideoUpscaleInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: VideoFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: RelayVsrVideoUpscaleComponents,
}

/// The inputs of `relay_vsr/video.upscale`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RelayVsrVideoUpscaleInputs {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scale: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(default)]
    pub videos: Vec<VideoInput>,
    #[serde(rename = "windowSize", skip_serializing_if = "Option::is_none")]
    pub window_size: Option<u32>,
}

/// The components of `relay_vsr/video.upscale`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RelayVsrVideoUpscaleComponents {
    #[serde(rename = "diffusionModel", skip_serializing_if = "Option::is_none")]
    pub diffusion_model: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vae: Option<Component>,
}

/// The result of `relay_vsr/video.upscale`. It has the outputs of its [`VideoFormats`].
#[derive(Clone, Debug)]
pub struct RelayVsrVideoUpscaleResult {
    /// With [`VideoFormats::Audio`] if any.
    pub audio: Option<Audio>,
    /// With [`VideoFormats::VideoFrames`] or [`VideoFormats::Frames`].
    pub frames: Option<Images>,
    /// With [`VideoFormats::Frame`].
    pub image: Option<Image>,
    /// With [`VideoFormats::Video`] or [`VideoFormats::VideoFrames`].
    pub video: Option<Video>,
    /// The request as run, with defaults and the seed filled in.
    pub request: RelayVsrVideoUpscale,
}

impl sealed::Sealed for RelayVsrVideoUpscale {}

impl Request for RelayVsrVideoUpscale {
    type Result = RelayVsrVideoUpscaleResult;

    fn encode(&self) -> Result<Value> {
        encode("relay_vsr/video.upscale", self)
    }

    fn decode(mut result: RawResult) -> Result<RelayVsrVideoUpscaleResult> {
        Ok(RelayVsrVideoUpscaleResult {
            audio: take_optional(&mut result.outputs, "audio")?,
            frames: take_optional(&mut result.outputs, "frames")?,
            image: take_optional(&mut result.outputs, "image")?,
            video: take_optional(&mut result.outputs, "video")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `rf_detr/image.detect`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RfDetrImageDetect {
    pub inputs: RfDetrImageDetectInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: DetectionsFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: RfDetrImageDetectComponents,
}

/// The inputs of `rf_detr/image.detect`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RfDetrImageDetectInputs {
    #[serde(default)]
    pub images: Vec<Media>,
    #[serde(rename = "scoreThreshold", skip_serializing_if = "Option::is_none")]
    pub score_threshold: Option<f64>,
}

/// The components of `rf_detr/image.detect`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RfDetrImageDetectComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `rf_detr/image.detect`.
#[derive(Clone, Debug)]
pub struct RfDetrImageDetectResult {
    pub detections: Detections,
    /// The request as run, with defaults and the seed filled in.
    pub request: RfDetrImageDetect,
}

impl sealed::Sealed for RfDetrImageDetect {}

impl Request for RfDetrImageDetect {
    type Result = RfDetrImageDetectResult;

    fn encode(&self) -> Result<Value> {
        encode("rf_detr/image.detect", self)
    }

    fn decode(mut result: RawResult) -> Result<RfDetrImageDetectResult> {
        Ok(RfDetrImageDetectResult {
            detections: take(&mut result.outputs, "detections")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `rf_detr/video.track`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RfDetrVideoTrack {
    pub inputs: RfDetrVideoTrackInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: TracksFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: RfDetrVideoTrackComponents,
}

/// The inputs of `rf_detr/video.track`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RfDetrVideoTrackInputs {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cuts: Vec<u32>,
    #[serde(rename = "maxLostFrames", skip_serializing_if = "Option::is_none")]
    pub max_lost_frames: Option<u32>,
    #[serde(rename = "scoreThreshold", skip_serializing_if = "Option::is_none")]
    pub score_threshold: Option<f64>,
    #[serde(default)]
    pub videos: Vec<VideoInput>,
}

/// The components of `rf_detr/video.track`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RfDetrVideoTrackComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `rf_detr/video.track`.
#[derive(Clone, Debug)]
pub struct RfDetrVideoTrackResult {
    pub tracks: Tracks,
    /// The request as run, with defaults and the seed filled in.
    pub request: RfDetrVideoTrack,
}

impl sealed::Sealed for RfDetrVideoTrack {}

impl Request for RfDetrVideoTrack {
    type Result = RfDetrVideoTrackResult;

    fn encode(&self) -> Result<Value> {
        encode("rf_detr/video.track", self)
    }

    fn decode(mut result: RawResult) -> Result<RfDetrVideoTrackResult> {
        Ok(RfDetrVideoTrackResult {
            tracks: take(&mut result.outputs, "tracks")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `rife/video.interpolate`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RifeVideoInterpolate {
    pub inputs: RifeVideoInterpolateInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: VideoFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: RifeVideoInterpolateComponents,
}

/// The inputs of `rife/video.interpolate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RifeVideoInterpolateInputs {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cuts: Vec<u32>,
    #[serde(default)]
    pub videos: Vec<VideoInput>,
}

/// The components of `rife/video.interpolate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RifeVideoInterpolateComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `rife/video.interpolate`. It has the outputs of its [`VideoFormats`].
#[derive(Clone, Debug)]
pub struct RifeVideoInterpolateResult {
    /// With [`VideoFormats::Audio`] if any.
    pub audio: Option<Audio>,
    /// With [`VideoFormats::VideoFrames`] or [`VideoFormats::Frames`].
    pub frames: Option<Images>,
    /// With [`VideoFormats::Frame`].
    pub image: Option<Image>,
    /// With [`VideoFormats::Video`] or [`VideoFormats::VideoFrames`].
    pub video: Option<Video>,
    /// The request as run, with defaults and the seed filled in.
    pub request: RifeVideoInterpolate,
}

impl sealed::Sealed for RifeVideoInterpolate {}

impl Request for RifeVideoInterpolate {
    type Result = RifeVideoInterpolateResult;

    fn encode(&self) -> Result<Value> {
        encode("rife/video.interpolate", self)
    }

    fn decode(mut result: RawResult) -> Result<RifeVideoInterpolateResult> {
        Ok(RifeVideoInterpolateResult {
            audio: take_optional(&mut result.outputs, "audio")?,
            frames: take_optional(&mut result.outputs, "frames")?,
            image: take_optional(&mut result.outputs, "image")?,
            video: take_optional(&mut result.outputs, "video")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `rtmw/image.pose`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RtmwImagePose {
    pub inputs: RtmwImagePoseInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: PosesFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: RtmwImagePoseComponents,
}

/// The inputs of `rtmw/image.pose`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RtmwImagePoseInputs {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub boxes: Vec<BoundingBox>,
    #[serde(rename = "drawBody", skip_serializing_if = "Option::is_none")]
    pub draw_body: Option<bool>,
    #[serde(rename = "drawFace", skip_serializing_if = "Option::is_none")]
    pub draw_face: Option<bool>,
    #[serde(rename = "drawHands", skip_serializing_if = "Option::is_none")]
    pub draw_hands: Option<bool>,
    #[serde(default)]
    pub images: Vec<Media>,
    #[serde(rename = "scoreThreshold", skip_serializing_if = "Option::is_none")]
    pub score_threshold: Option<f64>,
}

/// The components of `rtmw/image.pose`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RtmwImagePoseComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `rtmw/image.pose`.
#[derive(Clone, Debug)]
pub struct RtmwImagePoseResult {
    pub image: Image,
    pub poses: Poses,
    /// The request as run, with defaults and the seed filled in.
    pub request: RtmwImagePose,
}

impl sealed::Sealed for RtmwImagePose {}

impl Request for RtmwImagePose {
    type Result = RtmwImagePoseResult;

    fn encode(&self) -> Result<Value> {
        encode("rtmw/image.pose", self)
    }

    fn decode(mut result: RawResult) -> Result<RtmwImagePoseResult> {
        Ok(RtmwImagePoseResult {
            image: take(&mut result.outputs, "image")?,
            poses: take(&mut result.outputs, "poses")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `sam/image.segment`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SamImageSegment {
    pub inputs: SamImageSegmentInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ImageFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: SamImageSegmentComponents,
}

/// The inputs of `sam/image.segment`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SamImageSegmentInputs {
    #[serde(rename = "box", skip_serializing_if = "Option::is_none")]
    pub bounding_box: Option<BoundingBox>,
    #[serde(default)]
    pub images: Vec<Media>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub points: Vec<Point>,
}

/// The components of `sam/image.segment`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SamImageSegmentComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `sam/image.segment`.
#[derive(Clone, Debug)]
pub struct SamImageSegmentResult {
    pub mask: Image,
    /// The request as run, with defaults and the seed filled in.
    pub request: SamImageSegment,
}

impl sealed::Sealed for SamImageSegment {}

impl Request for SamImageSegment {
    type Result = SamImageSegmentResult;

    fn encode(&self) -> Result<Value> {
        encode("sam/image.segment", self)
    }

    fn decode(mut result: RawResult) -> Result<SamImageSegmentResult> {
        Ok(SamImageSegmentResult {
            mask: take(&mut result.outputs, "mask")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `sam2_1/image.segment`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Sam21ImageSegment {
    pub inputs: Sam21ImageSegmentInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ImageFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Sam21ImageSegmentComponents,
}

/// The inputs of `sam2_1/image.segment`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Sam21ImageSegmentInputs {
    #[serde(rename = "box", skip_serializing_if = "Option::is_none")]
    pub bounding_box: Option<BoundingBox>,
    #[serde(default)]
    pub images: Vec<Media>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub points: Vec<Point>,
}

/// The components of `sam2_1/image.segment`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Sam21ImageSegmentComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `sam2_1/image.segment`.
#[derive(Clone, Debug)]
pub struct Sam21ImageSegmentResult {
    pub mask: Image,
    /// The request as run, with defaults and the seed filled in.
    pub request: Sam21ImageSegment,
}

impl sealed::Sealed for Sam21ImageSegment {}

impl Request for Sam21ImageSegment {
    type Result = Sam21ImageSegmentResult;

    fn encode(&self) -> Result<Value> {
        encode("sam2_1/image.segment", self)
    }

    fn decode(mut result: RawResult) -> Result<Sam21ImageSegmentResult> {
        Ok(Sam21ImageSegmentResult {
            mask: take(&mut result.outputs, "mask")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `sam2_1/video.segment`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Sam21VideoSegment {
    pub inputs: Sam21VideoSegmentInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: VideoFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Sam21VideoSegmentComponents,
}

/// The inputs of `sam2_1/video.segment`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Sam21VideoSegmentInputs {
    #[serde(rename = "box", skip_serializing_if = "Option::is_none")]
    pub bounding_box: Option<BoundingBox>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub points: Vec<Point>,
    #[serde(default)]
    pub videos: Vec<VideoInput>,
}

/// The components of `sam2_1/video.segment`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Sam21VideoSegmentComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `sam2_1/video.segment`. It has the outputs of its [`VideoFormats`].
#[derive(Clone, Debug)]
pub struct Sam21VideoSegmentResult {
    /// With [`VideoFormats::VideoFrames`] or [`VideoFormats::Frames`].
    pub frames: Option<Images>,
    /// With [`VideoFormats::Frame`].
    pub image: Option<Image>,
    /// With [`VideoFormats::Video`] or [`VideoFormats::VideoFrames`].
    pub video: Option<Video>,
    /// The request as run, with defaults and the seed filled in.
    pub request: Sam21VideoSegment,
}

impl sealed::Sealed for Sam21VideoSegment {}

impl Request for Sam21VideoSegment {
    type Result = Sam21VideoSegmentResult;

    fn encode(&self) -> Result<Value> {
        encode("sam2_1/video.segment", self)
    }

    fn decode(mut result: RawResult) -> Result<Sam21VideoSegmentResult> {
        Ok(Sam21VideoSegmentResult {
            frames: take_optional(&mut result.outputs, "frames")?,
            image: take_optional(&mut result.outputs, "image")?,
            video: take_optional(&mut result.outputs, "video")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `sam3/image.segment`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Sam3ImageSegment {
    pub inputs: Sam3ImageSegmentInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: DetectionsFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Sam3ImageSegmentComponents,
}

/// The inputs of `sam3/image.segment`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Sam3ImageSegmentInputs {
    #[serde(default)]
    pub images: Vec<Media>,
    pub prompt: String,
    #[serde(rename = "scoreThreshold", skip_serializing_if = "Option::is_none")]
    pub score_threshold: Option<f64>,
}

/// The components of `sam3/image.segment`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Sam3ImageSegmentComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `sam3/image.segment`.
#[derive(Clone, Debug)]
pub struct Sam3ImageSegmentResult {
    pub detections: Detections,
    pub masks: Option<Images>,
    /// The request as run, with defaults and the seed filled in.
    pub request: Sam3ImageSegment,
}

impl sealed::Sealed for Sam3ImageSegment {}

impl Request for Sam3ImageSegment {
    type Result = Sam3ImageSegmentResult;

    fn encode(&self) -> Result<Value> {
        encode("sam3/image.segment", self)
    }

    fn decode(mut result: RawResult) -> Result<Sam3ImageSegmentResult> {
        Ok(Sam3ImageSegmentResult {
            detections: take(&mut result.outputs, "detections")?,
            masks: take_optional(&mut result.outputs, "masks")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `sam3_1/image.segment`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Sam31ImageSegment {
    pub inputs: Sam31ImageSegmentInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: DetectionsFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Sam31ImageSegmentComponents,
}

/// The inputs of `sam3_1/image.segment`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Sam31ImageSegmentInputs {
    #[serde(default)]
    pub images: Vec<Media>,
    pub prompt: String,
    #[serde(rename = "scoreThreshold", skip_serializing_if = "Option::is_none")]
    pub score_threshold: Option<f64>,
}

/// The components of `sam3_1/image.segment`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Sam31ImageSegmentComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `sam3_1/image.segment`.
#[derive(Clone, Debug)]
pub struct Sam31ImageSegmentResult {
    pub detections: Detections,
    pub masks: Option<Images>,
    /// The request as run, with defaults and the seed filled in.
    pub request: Sam31ImageSegment,
}

impl sealed::Sealed for Sam31ImageSegment {}

impl Request for Sam31ImageSegment {
    type Result = Sam31ImageSegmentResult;

    fn encode(&self) -> Result<Value> {
        encode("sam3_1/image.segment", self)
    }

    fn decode(mut result: RawResult) -> Result<Sam31ImageSegmentResult> {
        Ok(Sam31ImageSegmentResult {
            detections: take(&mut result.outputs, "detections")?,
            masks: take_optional(&mut result.outputs, "masks")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `sam3_1/video.segment`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Sam31VideoSegment {
    pub inputs: Sam31VideoSegmentInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: VideoFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Sam31VideoSegmentComponents,
}

/// The inputs of `sam3_1/video.segment`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Sam31VideoSegmentInputs {
    #[serde(rename = "memoryHistory", skip_serializing_if = "Option::is_none")]
    pub memory_history: Option<u32>,
    #[serde(rename = "pointerHistory", skip_serializing_if = "Option::is_none")]
    pub pointer_history: Option<u32>,
    pub prompt: String,
    #[serde(rename = "scoreThreshold", skip_serializing_if = "Option::is_none")]
    pub score_threshold: Option<f64>,
    #[serde(default)]
    pub videos: Vec<VideoInput>,
}

/// The components of `sam3_1/video.segment`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Sam31VideoSegmentComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `sam3_1/video.segment`. It has the outputs of its [`VideoFormats`].
#[derive(Clone, Debug)]
pub struct Sam31VideoSegmentResult {
    /// With [`VideoFormats::VideoFrames`] or [`VideoFormats::Frames`].
    pub frames: Option<Images>,
    /// With [`VideoFormats::Frame`].
    pub image: Option<Image>,
    pub tracks: Tracks,
    /// With [`VideoFormats::Video`] or [`VideoFormats::VideoFrames`].
    pub video: Option<Video>,
    /// The request as run, with defaults and the seed filled in.
    pub request: Sam31VideoSegment,
}

impl sealed::Sealed for Sam31VideoSegment {}

impl Request for Sam31VideoSegment {
    type Result = Sam31VideoSegmentResult;

    fn encode(&self) -> Result<Value> {
        encode("sam3_1/video.segment", self)
    }

    fn decode(mut result: RawResult) -> Result<Sam31VideoSegmentResult> {
        Ok(Sam31VideoSegmentResult {
            frames: take_optional(&mut result.outputs, "frames")?,
            image: take_optional(&mut result.outputs, "image")?,
            tracks: take(&mut result.outputs, "tracks")?,
            video: take_optional(&mut result.outputs, "video")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `seedvr2/video.upscale`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Seedvr2VideoUpscale {
    pub inputs: Seedvr2VideoUpscaleInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: VideoFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Seedvr2VideoUpscaleComponents,
}

/// The inputs of `seedvr2/video.upscale`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Seedvr2VideoUpscaleInputs {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(rename = "temporalChunkSize", skip_serializing_if = "Option::is_none")]
    pub temporal_chunk_size: Option<u32>,
    #[serde(default)]
    pub videos: Vec<VideoInput>,
}

/// The components of `seedvr2/video.upscale`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Seedvr2VideoUpscaleComponents {
    #[serde(rename = "diffusionModel", skip_serializing_if = "Option::is_none")]
    pub diffusion_model: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vae: Option<Component>,
}

/// The result of `seedvr2/video.upscale`. It has the outputs of its [`VideoFormats`].
#[derive(Clone, Debug)]
pub struct Seedvr2VideoUpscaleResult {
    /// With [`VideoFormats::Audio`] if any.
    pub audio: Option<Audio>,
    /// With [`VideoFormats::VideoFrames`] or [`VideoFormats::Frames`].
    pub frames: Option<Images>,
    /// With [`VideoFormats::Frame`].
    pub image: Option<Image>,
    /// With [`VideoFormats::Video`] or [`VideoFormats::VideoFrames`].
    pub video: Option<Video>,
    /// The request as run, with defaults and the seed filled in.
    pub request: Seedvr2VideoUpscale,
}

impl sealed::Sealed for Seedvr2VideoUpscale {}

impl Request for Seedvr2VideoUpscale {
    type Result = Seedvr2VideoUpscaleResult;

    fn encode(&self) -> Result<Value> {
        encode("seedvr2/video.upscale", self)
    }

    fn decode(mut result: RawResult) -> Result<Seedvr2VideoUpscaleResult> {
        Ok(Seedvr2VideoUpscaleResult {
            audio: take_optional(&mut result.outputs, "audio")?,
            frames: take_optional(&mut result.outputs, "frames")?,
            image: take_optional(&mut result.outputs, "image")?,
            video: take_optional(&mut result.outputs, "video")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `sidon/audio.enhance`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SidonAudioEnhance {
    pub inputs: SidonAudioEnhanceInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: AudioFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: SidonAudioEnhanceComponents,
}

/// The inputs of `sidon/audio.enhance`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SidonAudioEnhanceInputs {
    #[serde(default)]
    pub audios: Vec<Media>,
}

/// The components of `sidon/audio.enhance`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SidonAudioEnhanceComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `sidon/audio.enhance`.
#[derive(Clone, Debug)]
pub struct SidonAudioEnhanceResult {
    pub audio: Audio,
    /// The request as run, with defaults and the seed filled in.
    pub request: SidonAudioEnhance,
}

impl sealed::Sealed for SidonAudioEnhance {}

impl Request for SidonAudioEnhance {
    type Result = SidonAudioEnhanceResult;

    fn encode(&self) -> Result<Value> {
        encode("sidon/audio.enhance", self)
    }

    fn decode(mut result: RawResult) -> Result<SidonAudioEnhanceResult> {
        Ok(SidonAudioEnhanceResult {
            audio: take(&mut result.outputs, "audio")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `siglip2/image.embed`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Siglip2ImageEmbed {
    pub inputs: Siglip2ImageEmbedInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: EmbeddingFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Siglip2ImageEmbedComponents,
}

/// The inputs of `siglip2/image.embed`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Siglip2ImageEmbedInputs {
    #[serde(default)]
    pub images: Vec<Media>,
}

/// The components of `siglip2/image.embed`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Siglip2ImageEmbedComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `siglip2/image.embed`.
#[derive(Clone, Debug)]
pub struct Siglip2ImageEmbedResult {
    pub embedding: Embedding,
    /// The request as run, with defaults and the seed filled in.
    pub request: Siglip2ImageEmbed,
}

impl sealed::Sealed for Siglip2ImageEmbed {}

impl Request for Siglip2ImageEmbed {
    type Result = Siglip2ImageEmbedResult;

    fn encode(&self) -> Result<Value> {
        encode("siglip2/image.embed", self)
    }

    fn decode(mut result: RawResult) -> Result<Siglip2ImageEmbedResult> {
        Ok(Siglip2ImageEmbedResult {
            embedding: take(&mut result.outputs, "embedding")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `siglip2/text.embed`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Siglip2TextEmbed {
    pub inputs: Siglip2TextEmbedInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: EmbeddingFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Siglip2TextEmbedComponents,
}

/// The inputs of `siglip2/text.embed`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Siglip2TextEmbedInputs {
    pub prompt: String,
}

/// The components of `siglip2/text.embed`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Siglip2TextEmbedComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `siglip2/text.embed`.
#[derive(Clone, Debug)]
pub struct Siglip2TextEmbedResult {
    pub embedding: Embedding,
    /// The request as run, with defaults and the seed filled in.
    pub request: Siglip2TextEmbed,
}

impl sealed::Sealed for Siglip2TextEmbed {}

impl Request for Siglip2TextEmbed {
    type Result = Siglip2TextEmbedResult;

    fn encode(&self) -> Result<Value> {
        encode("siglip2/text.embed", self)
    }

    fn decode(mut result: RawResult) -> Result<Siglip2TextEmbedResult> {
        Ok(Siglip2TextEmbedResult {
            embedding: take(&mut result.outputs, "embedding")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `stable_audio/audio.generate`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct StableAudioAudioGenerate {
    pub inputs: StableAudioAudioGenerateInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: AudioFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: StableAudioAudioGenerateComponents,
}

/// The inputs of `stable_audio/audio.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct StableAudioAudioGenerateInputs {
    #[serde(rename = "apgScale", skip_serializing_if = "Option::is_none")]
    pub apg_scale: Option<f64>,
    #[serde(rename = "cfgScale", skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<f64>,
    #[serde(rename = "negativePrompt", skip_serializing_if = "Option::is_none")]
    pub negative_prompt: Option<String>,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampler: Option<StableAudioAudioGenerateSampler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
}

/// The `sampler` of [`StableAudioAudioGenerateInputs`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StableAudioAudioGenerateSampler {
    #[serde(rename = "pingpong")]
    Pingpong,
    #[serde(rename = "euler")]
    Euler,
}

/// The components of `stable_audio/audio.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct StableAudioAudioGenerateComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `stable_audio/audio.generate`.
#[derive(Clone, Debug)]
pub struct StableAudioAudioGenerateResult {
    pub audio: Audio,
    /// The request as run, with defaults and the seed filled in.
    pub request: StableAudioAudioGenerate,
}

impl sealed::Sealed for StableAudioAudioGenerate {}

impl Request for StableAudioAudioGenerate {
    type Result = StableAudioAudioGenerateResult;

    fn encode(&self) -> Result<Value> {
        encode("stable_audio/audio.generate", self)
    }

    fn decode(mut result: RawResult) -> Result<StableAudioAudioGenerateResult> {
        Ok(StableAudioAudioGenerateResult {
            audio: take(&mut result.outputs, "audio")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `transnet2/video.shots`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Transnet2VideoShots {
    pub inputs: Transnet2VideoShotsInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ShotsFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Transnet2VideoShotsComponents,
}

/// The inputs of `transnet2/video.shots`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Transnet2VideoShotsInputs {
    #[serde(rename = "scoreThreshold", skip_serializing_if = "Option::is_none")]
    pub score_threshold: Option<f64>,
    #[serde(default)]
    pub videos: Vec<VideoInput>,
}

/// The components of `transnet2/video.shots`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Transnet2VideoShotsComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `transnet2/video.shots`.
#[derive(Clone, Debug)]
pub struct Transnet2VideoShotsResult {
    pub shots: Shots,
    /// The request as run, with defaults and the seed filled in.
    pub request: Transnet2VideoShots,
}

impl sealed::Sealed for Transnet2VideoShots {}

impl Request for Transnet2VideoShots {
    type Result = Transnet2VideoShotsResult;

    fn encode(&self) -> Result<Value> {
        encode("transnet2/video.shots", self)
    }

    fn decode(mut result: RawResult) -> Result<Transnet2VideoShotsResult> {
        Ok(Transnet2VideoShotsResult {
            shots: take(&mut result.outputs, "shots")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `video_depth_anything/video.geometry`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VideoDepthAnythingVideoGeometry {
    pub inputs: VideoDepthAnythingVideoGeometryInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: VideoFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: VideoDepthAnythingVideoGeometryComponents,
}

/// The inputs of `video_depth_anything/video.geometry`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VideoDepthAnythingVideoGeometryInputs {
    #[serde(rename = "inputSize", skip_serializing_if = "Option::is_none")]
    pub input_size: Option<u32>,
    #[serde(default)]
    pub videos: Vec<VideoInput>,
}

/// The components of `video_depth_anything/video.geometry`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VideoDepthAnythingVideoGeometryComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `video_depth_anything/video.geometry`. It has the outputs of its [`VideoFormats`].
#[derive(Clone, Debug)]
pub struct VideoDepthAnythingVideoGeometryResult {
    /// With [`VideoFormats::Raster`].
    pub depth: Option<Raster>,
    /// With [`VideoFormats::VideoFrames`] or [`VideoFormats::Frames`].
    pub frames: Option<Images>,
    /// With [`VideoFormats::Frame`].
    pub image: Option<Image>,
    /// With [`VideoFormats::Video`] or [`VideoFormats::VideoFrames`].
    pub video: Option<Video>,
    /// The request as run, with defaults and the seed filled in.
    pub request: VideoDepthAnythingVideoGeometry,
}

impl sealed::Sealed for VideoDepthAnythingVideoGeometry {}

impl Request for VideoDepthAnythingVideoGeometry {
    type Result = VideoDepthAnythingVideoGeometryResult;

    fn encode(&self) -> Result<Value> {
        encode("video_depth_anything/video.geometry", self)
    }

    fn decode(mut result: RawResult) -> Result<VideoDepthAnythingVideoGeometryResult> {
        Ok(VideoDepthAnythingVideoGeometryResult {
            depth: take_optional(&mut result.outputs, "depth")?,
            frames: take_optional(&mut result.outputs, "frames")?,
            image: take_optional(&mut result.outputs, "image")?,
            video: take_optional(&mut result.outputs, "video")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `video_depth_anything:metric/video.geometry`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VideoDepthAnythingMetricVideoGeometry {
    pub inputs: VideoDepthAnythingMetricVideoGeometryInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: VideoFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: VideoDepthAnythingMetricVideoGeometryComponents,
}

/// The inputs of `video_depth_anything:metric/video.geometry`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VideoDepthAnythingMetricVideoGeometryInputs {
    #[serde(rename = "inputSize", skip_serializing_if = "Option::is_none")]
    pub input_size: Option<u32>,
    #[serde(default)]
    pub videos: Vec<VideoInput>,
}

/// The components of `video_depth_anything:metric/video.geometry`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VideoDepthAnythingMetricVideoGeometryComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `video_depth_anything:metric/video.geometry`. It has the outputs of its [`VideoFormats`].
#[derive(Clone, Debug)]
pub struct VideoDepthAnythingMetricVideoGeometryResult {
    /// With [`VideoFormats::Raster`].
    pub depth: Option<Raster>,
    /// With [`VideoFormats::VideoFrames`] or [`VideoFormats::Frames`].
    pub frames: Option<Images>,
    /// With [`VideoFormats::Frame`].
    pub image: Option<Image>,
    /// With [`VideoFormats::Video`] or [`VideoFormats::VideoFrames`].
    pub video: Option<Video>,
    /// The request as run, with defaults and the seed filled in.
    pub request: VideoDepthAnythingMetricVideoGeometry,
}

impl sealed::Sealed for VideoDepthAnythingMetricVideoGeometry {}

impl Request for VideoDepthAnythingMetricVideoGeometry {
    type Result = VideoDepthAnythingMetricVideoGeometryResult;

    fn encode(&self) -> Result<Value> {
        encode("video_depth_anything:metric/video.geometry", self)
    }

    fn decode(mut result: RawResult) -> Result<VideoDepthAnythingMetricVideoGeometryResult> {
        Ok(VideoDepthAnythingMetricVideoGeometryResult {
            depth: take_optional(&mut result.outputs, "depth")?,
            frames: take_optional(&mut result.outputs, "frames")?,
            image: take_optional(&mut result.outputs, "image")?,
            video: take_optional(&mut result.outputs, "video")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `videomae/video.classify`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VideomaeVideoClassify {
    pub inputs: VideomaeVideoClassifyInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ClassesFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: VideomaeVideoClassifyComponents,
}

/// The inputs of `videomae/video.classify`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VideomaeVideoClassifyInputs {
    #[serde(default)]
    pub videos: Vec<VideoInput>,
}

/// The components of `videomae/video.classify`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VideomaeVideoClassifyComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `videomae/video.classify`.
#[derive(Clone, Debug)]
pub struct VideomaeVideoClassifyResult {
    pub classes: Classes,
    /// The request as run, with defaults and the seed filled in.
    pub request: VideomaeVideoClassify,
}

impl sealed::Sealed for VideomaeVideoClassify {}

impl Request for VideomaeVideoClassify {
    type Result = VideomaeVideoClassifyResult;

    fn encode(&self) -> Result<Value> {
        encode("videomae/video.classify", self)
    }

    fn decode(mut result: RawResult) -> Result<VideomaeVideoClassifyResult> {
        Ok(VideomaeVideoClassifyResult {
            classes: take(&mut result.outputs, "classes")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `videoprism/text.embed`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VideoprismTextEmbed {
    pub inputs: VideoprismTextEmbedInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: EmbeddingFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: VideoprismTextEmbedComponents,
}

/// The inputs of `videoprism/text.embed`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VideoprismTextEmbedInputs {
    pub prompt: String,
}

/// The components of `videoprism/text.embed`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VideoprismTextEmbedComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `videoprism/text.embed`.
#[derive(Clone, Debug)]
pub struct VideoprismTextEmbedResult {
    pub embedding: Embedding,
    /// The request as run, with defaults and the seed filled in.
    pub request: VideoprismTextEmbed,
}

impl sealed::Sealed for VideoprismTextEmbed {}

impl Request for VideoprismTextEmbed {
    type Result = VideoprismTextEmbedResult;

    fn encode(&self) -> Result<Value> {
        encode("videoprism/text.embed", self)
    }

    fn decode(mut result: RawResult) -> Result<VideoprismTextEmbedResult> {
        Ok(VideoprismTextEmbedResult {
            embedding: take(&mut result.outputs, "embedding")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `videoprism/video.embed`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VideoprismVideoEmbed {
    pub inputs: VideoprismVideoEmbedInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: EmbeddingFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: VideoprismVideoEmbedComponents,
}

/// The inputs of `videoprism/video.embed`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VideoprismVideoEmbedInputs {
    #[serde(default)]
    pub videos: Vec<VideoInput>,
}

/// The components of `videoprism/video.embed`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VideoprismVideoEmbedComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `videoprism/video.embed`.
#[derive(Clone, Debug)]
pub struct VideoprismVideoEmbedResult {
    pub embedding: Embedding,
    /// The request as run, with defaults and the seed filled in.
    pub request: VideoprismVideoEmbed,
}

impl sealed::Sealed for VideoprismVideoEmbed {}

impl Request for VideoprismVideoEmbed {
    type Result = VideoprismVideoEmbedResult;

    fn encode(&self) -> Result<Value> {
        encode("videoprism/video.embed", self)
    }

    fn decode(mut result: RawResult) -> Result<VideoprismVideoEmbedResult> {
        Ok(VideoprismVideoEmbedResult {
            embedding: take(&mut result.outputs, "embedding")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `vitmatte/image.matte`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VitmatteImageMatte {
    pub inputs: VitmatteImageMatteInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ImageFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: VitmatteImageMatteComponents,
}

/// The inputs of `vitmatte/image.matte`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VitmatteImageMatteInputs {
    #[serde(default)]
    pub images: Vec<Media>,
    #[serde(rename = "inputSize", skip_serializing_if = "Option::is_none")]
    pub input_size: Option<u32>,
    #[serde(default)]
    pub masks: Vec<Media>,
    #[serde(rename = "trimapRadius", skip_serializing_if = "Option::is_none")]
    pub trimap_radius: Option<u32>,
}

/// The components of `vitmatte/image.matte`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VitmatteImageMatteComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `vitmatte/image.matte`.
#[derive(Clone, Debug)]
pub struct VitmatteImageMatteResult {
    pub image: Image,
    pub mask: Image,
    /// The request as run, with defaults and the seed filled in.
    pub request: VitmatteImageMatte,
}

impl sealed::Sealed for VitmatteImageMatte {}

impl Request for VitmatteImageMatte {
    type Result = VitmatteImageMatteResult;

    fn encode(&self) -> Result<Value> {
        encode("vitmatte/image.matte", self)
    }

    fn decode(mut result: RawResult) -> Result<VitmatteImageMatteResult> {
        Ok(VitmatteImageMatteResult {
            image: take(&mut result.outputs, "image")?,
            mask: take(&mut result.outputs, "mask")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `voice_isolator/audio.enhance`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VoiceIsolatorAudioEnhance {
    pub inputs: VoiceIsolatorAudioEnhanceInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: AudioFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: VoiceIsolatorAudioEnhanceComponents,
}

/// The inputs of `voice_isolator/audio.enhance`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VoiceIsolatorAudioEnhanceInputs {
    #[serde(default)]
    pub audios: Vec<Media>,
}

/// The components of `voice_isolator/audio.enhance`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VoiceIsolatorAudioEnhanceComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `voice_isolator/audio.enhance`.
#[derive(Clone, Debug)]
pub struct VoiceIsolatorAudioEnhanceResult {
    pub audio: Audio,
    /// The request as run, with defaults and the seed filled in.
    pub request: VoiceIsolatorAudioEnhance,
}

impl sealed::Sealed for VoiceIsolatorAudioEnhance {}

impl Request for VoiceIsolatorAudioEnhance {
    type Result = VoiceIsolatorAudioEnhanceResult;

    fn encode(&self) -> Result<Value> {
        encode("voice_isolator/audio.enhance", self)
    }

    fn decode(mut result: RawResult) -> Result<VoiceIsolatorAudioEnhanceResult> {
        Ok(VoiceIsolatorAudioEnhanceResult {
            audio: take(&mut result.outputs, "audio")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `voxcpm2/audio.speech`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Voxcpm2AudioSpeech {
    pub inputs: Voxcpm2AudioSpeechInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: AudioFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Voxcpm2AudioSpeechComponents,
}

/// The inputs of `voxcpm2/audio.speech`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Voxcpm2AudioSpeechInputs {
    #[serde(rename = "cfgScale", skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instruct: Option<String>,
    #[serde(rename = "maxTokens", skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    pub prompt: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub references: Vec<VoiceReference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
}

/// The components of `voxcpm2/audio.speech`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Voxcpm2AudioSpeechComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `voxcpm2/audio.speech`.
#[derive(Clone, Debug)]
pub struct Voxcpm2AudioSpeechResult {
    pub audio: Audio,
    /// The request as run, with defaults and the seed filled in.
    pub request: Voxcpm2AudioSpeech,
}

impl sealed::Sealed for Voxcpm2AudioSpeech {}

impl Request for Voxcpm2AudioSpeech {
    type Result = Voxcpm2AudioSpeechResult;

    fn encode(&self) -> Result<Value> {
        encode("voxcpm2/audio.speech", self)
    }

    fn decode(mut result: RawResult) -> Result<Voxcpm2AudioSpeechResult> {
        Ok(Voxcpm2AudioSpeechResult {
            audio: take(&mut result.outputs, "audio")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `yue2/audio.generate`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Yue2AudioGenerate {
    pub inputs: Yue2AudioGenerateInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: AudioFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Yue2AudioGenerateComponents,
}

/// The inputs of `yue2/audio.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Yue2AudioGenerateInputs {
    #[serde(
        rename = "abcRepetitionPenalty",
        skip_serializing_if = "Option::is_none"
    )]
    pub abc_repetition_penalty: Option<f64>,
    #[serde(rename = "abcTemperature", skip_serializing_if = "Option::is_none")]
    pub abc_temperature: Option<f64>,
    #[serde(rename = "abcTopK", skip_serializing_if = "Option::is_none")]
    pub abc_top_k: Option<u32>,
    #[serde(rename = "abcTopP", skip_serializing_if = "Option::is_none")]
    pub abc_top_p: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bpm: Option<u32>,
    #[serde(rename = "cfgScale", skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<f64>,
    pub lyrics: String,
    #[serde(rename = "lyricsCfgScale", skip_serializing_if = "Option::is_none")]
    pub lyrics_cfg_scale: Option<f64>,
    #[serde(rename = "maxDuration", skip_serializing_if = "Option::is_none")]
    pub max_duration: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<Yue2AudioGenerateMode>,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(
        rename = "semanticRepetitionPenalty",
        skip_serializing_if = "Option::is_none"
    )]
    pub semantic_repetition_penalty: Option<f64>,
    #[serde(
        rename = "semanticTemperature",
        skip_serializing_if = "Option::is_none"
    )]
    pub semantic_temperature: Option<f64>,
    #[serde(rename = "semanticTopK", skip_serializing_if = "Option::is_none")]
    pub semantic_top_k: Option<u32>,
    #[serde(rename = "semanticTopP", skip_serializing_if = "Option::is_none")]
    pub semantic_top_p: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
}

/// The `mode` of [`Yue2AudioGenerateInputs`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Yue2AudioGenerateMode {
    #[serde(rename = "full")]
    Full,
    #[serde(rename = "melody")]
    Melody,
}

/// The components of `yue2/audio.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Yue2AudioGenerateComponents {
    #[serde(rename = "generationConfig", skip_serializing_if = "Option::is_none")]
    pub generation_config: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
    #[serde(rename = "modelConfig", skip_serializing_if = "Option::is_none")]
    pub model_config: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tokenizer: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vae: Option<Component>,
    #[serde(rename = "vaeConfig", skip_serializing_if = "Option::is_none")]
    pub vae_config: Option<Component>,
}

/// The result of `yue2/audio.generate`.
#[derive(Clone, Debug)]
pub struct Yue2AudioGenerateResult {
    pub audio: Audio,
    /// The request as run, with defaults and the seed filled in.
    pub request: Yue2AudioGenerate,
}

impl sealed::Sealed for Yue2AudioGenerate {}

impl Request for Yue2AudioGenerate {
    type Result = Yue2AudioGenerateResult;

    fn encode(&self) -> Result<Value> {
        encode("yue2/audio.generate", self)
    }

    fn decode(mut result: RawResult) -> Result<Yue2AudioGenerateResult> {
        Ok(Yue2AudioGenerateResult {
            audio: take(&mut result.outputs, "audio")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `yunet/image.detect`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct YunetImageDetect {
    pub inputs: YunetImageDetectInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: FacesFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: YunetImageDetectComponents,
}

/// The inputs of `yunet/image.detect`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct YunetImageDetectInputs {
    #[serde(default)]
    pub images: Vec<Media>,
    #[serde(rename = "scoreThreshold", skip_serializing_if = "Option::is_none")]
    pub score_threshold: Option<f64>,
}

/// The components of `yunet/image.detect`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct YunetImageDetectComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
}

/// The result of `yunet/image.detect`.
#[derive(Clone, Debug)]
pub struct YunetImageDetectResult {
    pub faces: Faces,
    /// The request as run, with defaults and the seed filled in.
    pub request: YunetImageDetect,
}

impl sealed::Sealed for YunetImageDetect {}

impl Request for YunetImageDetect {
    type Result = YunetImageDetectResult;

    fn encode(&self) -> Result<Value> {
        encode("yunet/image.detect", self)
    }

    fn decode(mut result: RawResult) -> Result<YunetImageDetectResult> {
        Ok(YunetImageDetectResult {
            faces: take(&mut result.outputs, "faces")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `z_image/image.generate`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ZImageImageGenerate {
    pub inputs: ZImageImageGenerateInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: ImageFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: ZImageImageGenerateComponents,
}

/// The inputs of `z_image/image.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ZImageImageGenerateInputs {
    #[serde(rename = "cfgScale", skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eta: Option<f64>,
    pub height: u32,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampler: Option<Sampler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduler: Option<Scheduler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shift: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
    pub width: u32,
}

/// The components of `z_image/image.generate`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ZImageImageGenerateComponents {
    #[serde(rename = "diffusionModel", skip_serializing_if = "Option::is_none")]
    pub diffusion_model: Option<ComponentWithLoras>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub llm: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vae: Option<Component>,
}

/// The result of `z_image/image.generate`.
#[derive(Clone, Debug)]
pub struct ZImageImageGenerateResult {
    pub image: Image,
    /// The request as run, with defaults and the seed filled in.
    pub request: ZImageImageGenerate,
}

impl sealed::Sealed for ZImageImageGenerate {}

impl Request for ZImageImageGenerate {
    type Result = ZImageImageGenerateResult;

    fn encode(&self) -> Result<Value> {
        encode("z_image/image.generate", self)
    }

    fn decode(mut result: RawResult) -> Result<ZImageImageGenerateResult> {
        Ok(ZImageImageGenerateResult {
            image: take(&mut result.outputs, "image")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `zonos2/audio.speech`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Zonos2AudioSpeech {
    pub inputs: Zonos2AudioSpeechInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: AudioFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Zonos2AudioSpeechComponents,
}

/// The inputs of `zonos2/audio.speech`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Zonos2AudioSpeechInputs {
    #[serde(rename = "accurateMode", skip_serializing_if = "Option::is_none")]
    pub accurate_mode: Option<bool>,
    #[serde(
        rename = "cleanSpeakerBackground",
        skip_serializing_if = "Option::is_none"
    )]
    pub clean_speaker_background: Option<bool>,
    #[serde(rename = "maxTokens", skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    #[serde(rename = "minP", skip_serializing_if = "Option::is_none")]
    pub min_p: Option<f64>,
    pub prompt: String,
    #[serde(default)]
    pub references: Vec<VoiceReference>,
    #[serde(
        rename = "repetitionCodebooks",
        skip_serializing_if = "Option::is_none"
    )]
    pub repetition_codebooks: Option<u32>,
    #[serde(rename = "repetitionPenalty", skip_serializing_if = "Option::is_none")]
    pub repetition_penalty: Option<f64>,
    #[serde(rename = "repetitionWindow", skip_serializing_if = "Option::is_none")]
    pub repetition_window: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(rename = "speakingRateBucket", skip_serializing_if = "Option::is_none")]
    pub speaking_rate_bucket: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    #[serde(rename = "topK", skip_serializing_if = "Option::is_none")]
    pub top_k: Option<u32>,
    #[serde(rename = "topP", skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f64>,
}

/// The components of `zonos2/audio.speech`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Zonos2AudioSpeechComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dac: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
    #[serde(rename = "speakerEncoder", skip_serializing_if = "Option::is_none")]
    pub speaker_encoder: Option<Component>,
}

/// The result of `zonos2/audio.speech`.
#[derive(Clone, Debug)]
pub struct Zonos2AudioSpeechResult {
    pub audio: Audio,
    /// The request as run, with defaults and the seed filled in.
    pub request: Zonos2AudioSpeech,
}

impl sealed::Sealed for Zonos2AudioSpeech {}

impl Request for Zonos2AudioSpeech {
    type Result = Zonos2AudioSpeechResult;

    fn encode(&self) -> Result<Value> {
        encode("zonos2/audio.speech", self)
    }

    fn decode(mut result: RawResult) -> Result<Zonos2AudioSpeechResult> {
        Ok(Zonos2AudioSpeechResult {
            audio: take(&mut result.outputs, "audio")?,
            request: decode_request(result.request)?,
        })
    }
}

/// A request of `zonos3/audio.speech`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Zonos3AudioSpeech {
    pub inputs: Zonos3AudioSpeechInputs,
    #[serde(default, skip_serializing_if = "is_default")]
    pub formats: AudioFormats,
    #[serde(default, skip_serializing_if = "is_default")]
    pub components: Zonos3AudioSpeechComponents,
}

/// The inputs of `zonos3/audio.speech`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Zonos3AudioSpeechInputs {
    #[serde(rename = "cfgScale", skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fmax: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<Zonos3AudioSpeechLanguage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loudness: Option<f64>,
    #[serde(rename = "maxTokens", skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    #[serde(rename = "minP", skip_serializing_if = "Option::is_none")]
    pub min_p: Option<f64>,
    pub prompt: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub references: Vec<VoiceReference>,
    #[serde(
        rename = "repetitionCodebooks",
        skip_serializing_if = "Option::is_none"
    )]
    pub repetition_codebooks: Option<u32>,
    #[serde(rename = "repetitionPenalty", skip_serializing_if = "Option::is_none")]
    pub repetition_penalty: Option<f64>,
    #[serde(rename = "repetitionWindow", skip_serializing_if = "Option::is_none")]
    pub repetition_window: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(rename = "speakingRate", skip_serializing_if = "Option::is_none")]
    pub speaking_rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    #[serde(rename = "topK", skip_serializing_if = "Option::is_none")]
    pub top_k: Option<u32>,
    #[serde(rename = "topP", skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f64>,
}

/// The `language` of [`Zonos3AudioSpeechInputs`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Zonos3AudioSpeechLanguage {
    #[serde(rename = "en_us")]
    EnUs,
    #[serde(rename = "en_gb")]
    EnGb,
    #[serde(rename = "fr_fr")]
    FrFr,
    #[serde(rename = "de")]
    De,
    #[serde(rename = "es")]
    Es,
    #[serde(rename = "it")]
    It,
    #[serde(rename = "pt_br")]
    PtBr,
    #[serde(rename = "ja")]
    Ja,
    #[serde(rename = "cmn")]
    Cmn,
    #[serde(rename = "ko")]
    Ko,
}

/// The components of `zonos3/audio.speech`; `None` takes the default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Zonos3AudioSpeechComponents {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decoder: Option<Component>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Component>,
    #[serde(rename = "speakerEncoder", skip_serializing_if = "Option::is_none")]
    pub speaker_encoder: Option<Component>,
}

/// The result of `zonos3/audio.speech`.
#[derive(Clone, Debug)]
pub struct Zonos3AudioSpeechResult {
    pub audio: Audio,
    /// The request as run, with defaults and the seed filled in.
    pub request: Zonos3AudioSpeech,
}

impl sealed::Sealed for Zonos3AudioSpeech {}

impl Request for Zonos3AudioSpeech {
    type Result = Zonos3AudioSpeechResult;

    fn encode(&self) -> Result<Value> {
        encode("zonos3/audio.speech", self)
    }

    fn decode(mut result: RawResult) -> Result<Zonos3AudioSpeechResult> {
        Ok(Zonos3AudioSpeechResult {
            audio: take(&mut result.outputs, "audio")?,
            request: decode_request(result.request)?,
        })
    }
}

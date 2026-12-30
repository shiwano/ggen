use std::collections::BTreeMap;
use std::path::{self, Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::error::{Code, Error, Result};
use crate::kinds::{Media, VideoInput};
use crate::outputs::RawResult;

pub(crate) mod sealed {
    pub trait Sealed {}
    impl<T: Sealed> Sealed for &T {}
}

/// A job request whose result is [`Request::Result`]: a generated kind such as
/// [`Krea2ImageGenerate`](crate::Krea2ImageGenerate), [`Raw`] or [`FetchRequest`].
pub trait Request: sealed::Sealed + Send {
    type Result: Send;

    #[doc(hidden)]
    fn encode(&self) -> Result<Value>;

    #[doc(hidden)]
    fn decode(result: RawResult) -> Result<Self::Result>;
}

impl<T: Request + Sync> Request for &T {
    type Result = T::Result;

    fn encode(&self) -> Result<Value> {
        (*self).encode()
    }

    fn decode(result: RawResult) -> Result<Self::Result> {
        T::decode(result)
    }
}

pub(crate) fn encode(kind: &str, request: &impl Serialize) -> Result<Value> {
    let mut value = serde_json::to_value(request)
        .map_err(|e| Error::new(Code::InputInvalid, format!("the request: {e}")))?;
    if let Some(field) = not_finite(&value) {
        return Err(
            Error::new(Code::InputInvalid, format!("{field}: not a finite number"))
                .with_field(field),
        );
    }
    if let Value::Object(map) = &mut value {
        map.insert("kind".into(), Value::String(kind.into()));
    }
    Ok(value)
}

/// The first field of a typed request that is null, which is how `serde_json` writes a NaN or an
/// infinity; the request types leave out what is `None`.
fn not_finite(value: &Value) -> Option<String> {
    fn find(path: String, value: &Value) -> Option<String> {
        match value {
            Value::Null => Some(path),
            Value::Array(items) => items
                .iter()
                .enumerate()
                .find_map(|(i, item)| find(format!("{path}[{i}]"), item)),
            Value::Object(map) => map
                .iter()
                .find_map(|(key, item)| find(format!("{path}.{key}"), item)),
            _ => None,
        }
    }
    let fields = value.as_object()?;
    fields
        .iter()
        .find_map(|(key, value)| find(key.clone(), value))
}

pub(crate) fn decode_request<T: DeserializeOwned>(request: Value) -> Result<T> {
    serde_json::from_value(request)
        .map_err(|e| Error::new(Code::Internal, format!("the request of the result: {e}")))
}

/// A request of any kind with the keys of the request JSON. A string in a media input is a file
/// path.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Raw {
    pub kind: String,
    pub inputs: Map<String, Value>,
    pub formats: Option<Map<String, Value>>,
    pub components: Option<Map<String, Value>>,
}

impl Raw {
    pub fn new(kind: impl Into<String>) -> Self {
        Self {
            kind: kind.into(),
            ..Self::default()
        }
    }
}

impl sealed::Sealed for Raw {}

impl Request for Raw {
    type Result = RawResult;

    fn encode(&self) -> Result<Value> {
        let media = crate::kinds::media_inputs(&self.kind);
        let inputs: Map<String, Value> = self
            .inputs
            .iter()
            .map(|(key, value)| {
                let value = if media.contains(&key.as_str()) {
                    media_ref(value.clone())
                } else {
                    value.clone()
                };
                (key.clone(), value)
            })
            .collect();
        let mut request = Map::new();
        request.insert("kind".into(), Value::String(self.kind.clone()));
        request.insert("inputs".into(), Value::Object(inputs));
        if let Some(formats) = &self.formats {
            request.insert("formats".into(), Value::Object(formats.clone()));
        }
        if let Some(components) = &self.components {
            request.insert("components".into(), Value::Object(components.clone()));
        }
        Ok(Value::Object(request))
    }

    fn decode(result: RawResult) -> Result<RawResult> {
        Ok(result)
    }
}

fn media_ref(value: Value) -> Value {
    match value {
        Value::String(path) => serde_json::json!({ "path": path }),
        Value::Array(items) => Value::Array(items.into_iter().map(media_ref).collect()),
        Value::Object(mut object) => {
            if let Some(frames) = object.remove("frames") {
                object.insert("frames".into(), media_ref(frames));
            }
            if let Some(audio) = object.remove("audio") {
                let audio = if audio.is_null() {
                    audio
                } else {
                    media_ref(audio)
                };
                object.insert("audio".into(), audio);
            }
            Value::Object(object)
        }
        value => value,
    }
}

/// Makes each `path` in the media inputs of `request` absolute against the current directory.
pub(crate) fn absolute_paths(request: &mut Value) -> Result<()> {
    let kind = request["kind"].as_str().unwrap_or_default().to_owned();
    let Some(inputs) = request.get_mut("inputs").and_then(Value::as_object_mut) else {
        return Ok(());
    };
    for key in crate::kinds::media_inputs(&kind) {
        if let Some(value) = inputs.get_mut(*key) {
            absolute_path(value)?;
        }
    }
    Ok(())
}

fn absolute_path(value: &mut Value) -> Result<()> {
    match value {
        Value::Array(items) => items.iter_mut().try_for_each(absolute_path),
        Value::Object(object) => {
            for (key, value) in object.iter_mut() {
                match value {
                    Value::String(path) if key == "path" && !path.is_empty() => {
                        let absolute = std::path::absolute(&*path)
                            .map_err(|e| Error::new(Code::InputInvalid, format!("{path}: {e}")))?;
                        *path = normalize(&absolute)
                            .into_os_string()
                            .into_string()
                            .map_err(|p| {
                                Error::new(
                                    Code::InputInvalid,
                                    format!("{}: not UTF-8", p.display()),
                                )
                            })?;
                    }
                    _ => absolute_path(value)?,
                }
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

fn normalize(path: &Path) -> PathBuf {
    let mut normal = PathBuf::new();
    for component in path.components() {
        match component {
            path::Component::CurDir => {}
            path::Component::ParentDir => {
                normal.pop();
            }
            component => normal.push(component),
        }
    }
    normal
}

/// A kind with the components that replace its defaults.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Model {
    pub kind: String,
    pub components: BTreeMap<String, ComponentWithLoras>,
}

impl Model {
    /// Puts `component` in place of the default of `key`.
    pub fn component(
        mut self,
        key: impl Into<String>,
        component: impl Into<ComponentWithLoras>,
    ) -> Self {
        self.components.insert(key.into(), component.into());
        self
    }
}

impl From<&str> for Model {
    fn from(kind: &str) -> Self {
        kind.to_owned().into()
    }
}

impl From<String> for Model {
    fn from(kind: String) -> Self {
        Self {
            kind,
            components: BTreeMap::new(),
        }
    }
}

/// Downloads the components `kind` loads, the defaults with any of `components` in their place.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FetchRequest {
    pub kind: String,
    pub components: BTreeMap<String, ComponentWithLoras>,
    /// Computes the SHA-256 of each weight already in the model dir instead of trusting its
    /// record.
    pub verify: bool,
}

impl FetchRequest {
    /// Puts `component` in place of the default of `key`.
    pub fn component(
        mut self,
        key: impl Into<String>,
        component: impl Into<ComponentWithLoras>,
    ) -> Self {
        self.components.insert(key.into(), component.into());
        self
    }

    /// Computes the SHA-256 of each weight already in the model dir instead of trusting its
    /// record.
    pub fn verify(mut self, verify: bool) -> Self {
        self.verify = verify;
        self
    }
}

impl From<&str> for FetchRequest {
    fn from(kind: &str) -> Self {
        kind.to_owned().into()
    }
}

impl From<String> for FetchRequest {
    fn from(kind: String) -> Self {
        Self {
            kind,
            components: BTreeMap::new(),
            verify: false,
        }
    }
}

impl From<Component> for ComponentWithLoras {
    fn from(c: Component) -> Self {
        Self {
            file: c.file,
            sha256: c.sha256,
            url: c.url,
            loras: None,
        }
    }
}

impl sealed::Sealed for FetchRequest {}

impl Request for FetchRequest {
    type Result = ();

    fn encode(&self) -> Result<Value> {
        #[derive(Serialize)]
        struct Model<'a> {
            kind: &'a str,
            #[serde(skip_serializing_if = "BTreeMap::is_empty")]
            components: &'a BTreeMap<String, ComponentWithLoras>,
        }
        #[derive(Serialize)]
        struct Fetch<'a> {
            model: Model<'a>,
            #[serde(skip_serializing_if = "std::ops::Not::not")]
            verify: bool,
        }
        encode(
            "fetch",
            &Fetch {
                model: Model {
                    kind: &self.kind,
                    components: &self.components,
                },
                verify: self.verify,
            },
        )
    }

    fn decode(_: RawResult) -> Result<()> {
        Ok(())
    }
}

impl<P: AsRef<Path> + ?Sized> From<&P> for Media {
    fn from(path: &P) -> Self {
        path.as_ref().to_path_buf().into()
    }
}

impl From<PathBuf> for Media {
    fn from(path: PathBuf) -> Self {
        Self {
            path: Some(path),
            upload: None,
        }
    }
}

impl From<String> for Media {
    fn from(path: String) -> Self {
        PathBuf::from(path).into()
    }
}

impl From<Media> for VideoInput {
    fn from(file: Media) -> Self {
        Self::File(file)
    }
}

impl<P: AsRef<Path> + ?Sized> From<&P> for VideoInput {
    fn from(path: &P) -> Self {
        Self::File(path.into())
    }
}

impl From<PathBuf> for VideoInput {
    fn from(path: PathBuf) -> Self {
        Self::File(path.into())
    }
}

impl From<String> for VideoInput {
    fn from(path: String) -> Self {
        Self::File(path.into())
    }
}

/// An audio output format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AudioFormat {
    Wav,
    Ogg,
}

/// An image output format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ImageFormat {
    Png,
}

/// A transcript output format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TranscriptFormat {
    Json,
}

/// A beats output format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BeatsFormat {
    Json,
}

/// A raster output format: little-endian float32 values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RasterFormat {
    F32,
}

/// An embedding output format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EmbeddingFormat {
    Json,
}

/// A detections output format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DetectionsFormat {
    Json,
}

/// A shots output format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ShotsFormat {
    Json,
}

/// A tracks output format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TracksFormat {
    Json,
}

/// A poses output format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PosesFormat {
    Json,
}

/// A faces output format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FacesFormat {
    Json,
}

/// A caption output format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CaptionFormat {
    Json,
}

/// A classes output format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClassesFormat {
    Json,
}

/// A trajectories output format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TrajectoriesFormat {
    Json,
}

/// The output formats of an audio operation. `None` is WAV.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioFormats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<AudioFormat>,
}

/// The output formats of an image operation. `None` is PNG.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageFormats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<ImageFormat>,
}

/// The output formats of a transcription. `None` is JSON.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscriptFormats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transcript: Option<TranscriptFormat>,
}

/// The output formats of a beat analysis. `None` is JSON.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BeatsFormats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub beats: Option<BeatsFormat>,
}

/// The output formats of an estimation. `None` is `f32`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RasterFormats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raster: Option<RasterFormat>,
}

/// The output formats of an embedding. `None` is JSON.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmbeddingFormats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub embedding: Option<EmbeddingFormat>,
}

/// The output formats of a detection. `None` is JSON.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DetectionsFormats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detections: Option<DetectionsFormat>,
}

/// The output formats of a shot detection. `None` is JSON.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShotsFormats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shots: Option<ShotsFormat>,
}

/// The output formats of a object tracking. `None` is JSON.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TracksFormats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracks: Option<TracksFormat>,
}

/// The output formats of a pose estimation. `None` is JSON.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PosesFormats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poses: Option<PosesFormat>,
}

/// The output formats of a face detection. `None` is JSON.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FacesFormats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub faces: Option<FacesFormat>,
}

/// The output formats of a captioning. `None` is JSON.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptionFormats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<CaptionFormat>,
}

/// The output formats of a classification. `None` is JSON.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassesFormats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub classes: Option<ClassesFormat>,
}

/// The output formats of a point tracking. `None` is JSON.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrajectoriesFormats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trajectories: Option<TrajectoriesFormat>,
}

/// The output of a video operation.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(into = "VideoFormatsJson", try_from = "VideoFormatsJson")]
pub enum VideoFormats {
    /// `video`: a WebM file with any audio inside; `{"video": "webm"}`.
    #[default]
    Video,
    /// `video`, and `frames`: those 0-based frames of it as PNG, a negative one counting from the
    /// end; `{"video": "webm", "frames": [...]}`.
    VideoFrames(Vec<i32>),
    /// `frames`: every frame as PNG, without audio; `{"images": "png"}`.
    Frames,
    /// `image`: the 0-based frame alone as PNG, a negative one counting from the end;
    /// `{"image": "png", "frame": n}`.
    Frame(i32),
    /// `audio`: the audio alone; `{"audio": ...}`.
    Audio(AudioFormat),
    /// `raster`: the float32 values of every frame; `{"raster": "f32"}`.
    Raster,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum VideoFormat {
    Webm,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct VideoFormatsJson {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    video: Option<VideoFormat>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    frames: Option<Vec<i32>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    images: Option<ImageFormat>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    image: Option<ImageFormat>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    frame: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    audio: Option<AudioFormat>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    raster: Option<RasterFormat>,
}

impl From<VideoFormats> for VideoFormatsJson {
    fn from(formats: VideoFormats) -> Self {
        match formats {
            VideoFormats::Video => Self {
                video: Some(VideoFormat::Webm),
                ..Self::default()
            },
            VideoFormats::VideoFrames(frames) => Self {
                video: Some(VideoFormat::Webm),
                frames: Some(frames),
                ..Self::default()
            },
            VideoFormats::Frames => Self {
                images: Some(ImageFormat::Png),
                ..Self::default()
            },
            VideoFormats::Frame(frame) => Self {
                image: Some(ImageFormat::Png),
                frame: Some(frame),
                ..Self::default()
            },
            VideoFormats::Audio(audio) => Self {
                audio: Some(audio),
                ..Self::default()
            },
            VideoFormats::Raster => Self {
                raster: Some(RasterFormat::F32),
                ..Self::default()
            },
        }
    }
}

impl TryFrom<VideoFormatsJson> for VideoFormats {
    type Error = String;

    fn try_from(json: VideoFormatsJson) -> std::result::Result<Self, String> {
        match json {
            VideoFormatsJson {
                frames,
                images: None,
                image: None,
                frame: None,
                audio: None,
                raster: None,
                ..
            } => Ok(frames.map_or(Self::Video, Self::VideoFrames)),
            VideoFormatsJson {
                video: None,
                frames: None,
                images: Some(ImageFormat::Png),
                image: None,
                frame: None,
                audio: None,
                raster: None,
            } => Ok(Self::Frames),
            VideoFormatsJson {
                video: None,
                frames: None,
                images: None,
                image: Some(ImageFormat::Png),
                frame: Some(frame),
                audio: None,
                raster: None,
            } => Ok(Self::Frame(frame)),
            VideoFormatsJson {
                video: None,
                frames: None,
                images: None,
                image: None,
                frame: None,
                audio: Some(audio),
                raster: None,
            } => Ok(Self::Audio(audio)),
            VideoFormatsJson {
                video: None,
                frames: None,
                images: None,
                image: None,
                frame: None,
                audio: None,
                raster: Some(RasterFormat::F32),
            } => Ok(Self::Raster),
            _ => Err(
                "formats takes one of video with any frames, images, image with a frame, audio, or raster".into(),
            ),
        }
    }
}

/// A model file. Leave `file` empty for the registered default.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Component {
    /// A path relative to a model dir.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// Checked when the file is downloaded from `url`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    /// The HTTP or HTTPS source used when `file` is missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// A [`Component`] with LoRA adapters applied in order.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ComponentWithLoras {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// `None` is the registered default ones; an empty list is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loras: Option<Vec<Lora>>,
}

/// A LoRA adapter. A `strength` of `None` is 1.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Lora {
    pub file: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strength: Option<f64>,
}

pub(crate) fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

#[cfg(test)]
mod tests {
    use super::{ComponentWithLoras, FetchRequest, Lora, Request};
    use crate::Code;
    use serde_json::json;

    #[test]
    fn a_strength_that_is_not_finite_is_refused() {
        for strength in [f64::NAN, f64::INFINITY] {
            let component = ComponentWithLoras {
                loras: Some(vec![Lora {
                    strength: Some(strength),
                    ..Default::default()
                }]),
                ..Default::default()
            };
            let request = FetchRequest::from("krea2/image.generate").component("llm", component);
            let e = request.encode().unwrap_err();
            assert_eq!(e.code, Code::InputInvalid);
            assert_eq!(
                e.field.as_deref(),
                Some("model.components.llm.loras[0].strength")
            );
        }
    }

    #[test]
    fn empty_loras_are_sent() {
        for (loras, expected) in [(None, json!({})), (Some(vec![]), json!({"loras": []}))] {
            let component = ComponentWithLoras {
                loras,
                ..Default::default()
            };
            assert_eq!(serde_json::to_value(&component).unwrap(), expected);
        }
    }
}

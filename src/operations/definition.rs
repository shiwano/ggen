use super::input::Input;
use crate::error::string_enum;
use serde::{Deserialize, Deserializer, Serialize, de::Error as _};
use std::collections::BTreeMap;

/// One operation of `GET /v1/operations`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Operation {
    pub kind: String,
    pub family: String,
    pub variant: Option<String>,
    pub operation: String,
    pub homepage: String,
    pub description: String,
    pub components: BTreeMap<String, Component>,
    pub inputs: BTreeMap<String, Input>,
    /// Inputs of which a request takes at least one.
    #[serde(default)]
    pub require_one_of: Vec<String>,
    pub outputs: BTreeMap<String, Output>,
    pub request_schema: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Component {
    #[serde(default = "yes")]
    pub required: bool,
    pub default: Option<Weights>,
    pub license: Option<License>,
    /// Whether the component takes LoRAs.
    #[serde(default)]
    pub loras: bool,
    /// The name of the file in the package that audio.cpp opens.
    pub package_file: Option<String>,
    pub small_gpu: Option<SmallGpu>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Weights {
    pub file: String,
    pub url: String,
    pub sha256: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub loras: Vec<Lora>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Lora {
    pub file: String,
    pub url: String,
    pub sha256: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct License {
    pub name: String,
    pub url: String,
}

/// The engine's options on a GPU with less memory than `below_gib` in total.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SmallGpu {
    pub below_gib: u64,
    pub session_options: BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Output {
    #[serde(rename = "type")]
    pub kind: OutputType,
    #[serde(default = "yes")]
    pub required: bool,
}

string_enum! { pub enum OutputType {
    Image = "image",
    Images = "image[]",
    Raster = "raster",
    Audio = "audio",
    Transcript = "transcript",
    Beats = "beats",
    Embedding = "embedding",
    Detections = "detections",
    Shots = "shots",
    Tracks = "tracks",
    Poses = "poses",
    Faces = "faces",
    Caption = "caption",
    Classes = "classes",
    Trajectories = "trajectories",
    Intrinsics = "intrinsics",
    Cameras = "cameras",
} }

impl<'de> Deserialize<'de> for OutputType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = String::deserialize(deserializer)?;
        Self::ALL
            .iter()
            .copied()
            .find(|kind| kind.as_str() == name)
            .ok_or_else(|| D::Error::custom(format!("unknown output type {name}")))
    }
}

pub(super) fn yes() -> bool {
    true
}

impl Component {
    /// Whether a request has to name the component.
    pub fn mandatory(&self) -> bool {
        self.required && self.default.is_none()
    }
}

/// The formats an output type is written in, under their key of `formats`.
const FORMATS: [(OutputType, &str, &[&str]); 13] = [
    (OutputType::Raster, "raster", &["f32"]),
    (OutputType::Audio, "audio", &["wav", "ogg"]),
    (OutputType::Transcript, "transcript", &["json"]),
    (OutputType::Beats, "beats", &["json"]),
    (OutputType::Embedding, "embedding", &["json"]),
    (OutputType::Detections, "detections", &["json"]),
    (OutputType::Shots, "shots", &["json"]),
    (OutputType::Tracks, "tracks", &["json"]),
    (OutputType::Poses, "poses", &["json"]),
    (OutputType::Faces, "faces", &["json"]),
    (OutputType::Caption, "caption", &["json"]),
    (OutputType::Classes, "classes", &["json"]),
    (OutputType::Trajectories, "trajectories", &["json"]),
];

impl Operation {
    /// `<family>[:<variant>]`, the kind without its operation.
    pub fn model(&self) -> &str {
        self.kind.split_once('/').unwrap().0
    }

    fn returns(&self, kind: OutputType) -> bool {
        self.outputs.values().any(|output| output.kind == kind)
    }

    /// Whether the output is a video, of which `formats` may take one frame.
    pub fn takes_frame(&self) -> bool {
        self.operation.starts_with("video.") && self.returns(OutputType::Images)
    }

    /// The keys of `formats` with the values each takes, the default first.
    pub fn format_choices(&self) -> Vec<(&'static str, &'static [&'static str])> {
        let video = self.takes_frame();
        let mut choices: Vec<(&str, &[&str])> = Vec::new();
        if video {
            choices.push(("video", &["webm"]));
            choices.push(("images", &["png"]));
        }
        if video
            || (self.returns(OutputType::Image)
                && !self.returns(OutputType::Raster)
                && !self.returns(OutputType::Poses))
        {
            choices.push(("image", &["png"]));
        }
        let written = FORMATS
            .iter()
            .filter(|(kind, ..)| self.returns(*kind) && !(video && *kind == OutputType::Tracks));
        choices.extend(written.map(|(_, key, values)| (*key, *values)));
        choices
    }
}

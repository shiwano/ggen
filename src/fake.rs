use crate::{
    error::Error,
    operations::{OutputType, lookup, rules::frame_multiplier},
    output::{Artifact, OutputWriter, pcm_wav},
    session::Session,
};
use serde_json::{Value, json};
use std::{io::Write, path::Path, time::Duration};

const STEP: Duration = Duration::from_millis(20);
const SAMPLE_RATE: u32 = 24000;

pub struct FakeSession;

fn input_size(request: &Value) -> Option<(u32, u32)> {
    let inputs = &request["inputs"];
    if let (Some(width), Some(height)) = (inputs["width"].as_u64(), inputs["height"].as_u64()) {
        return Some((width as u32, height as u32));
    }
    let path = inputs["images"][0]
        .as_str()
        .or_else(|| inputs["videos"][0]["frames"][0].as_str())?;
    let (width, height, _) = crate::codec::read_png(Path::new(path)).ok()?;
    let scale = match request["kind"].as_str() {
        Some("realesrgan/image.upscale") => 4,
        Some("real_cugan/image.upscale") => 2,
        _ => request["inputs"]["scale"].as_u64().unwrap_or(1) as u32,
    };
    Some((width * scale, height * scale))
}

fn png(width: u32, height: u32, shade: u64) -> Result<Vec<u8>, Error> {
    let mut pixels = Vec::with_capacity((width * height * 3) as usize);
    for y in 0..height {
        for x in 0..width {
            pixels.extend_from_slice(&[
                (shade.wrapping_mul(37) % 256) as u8,
                (x * 255 / width.max(1)) as u8,
                (y * 255 / height.max(1)) as u8,
            ]);
        }
    }
    let mut bytes = Vec::new();
    crate::codec::write_png(&mut bytes, width, height, &pixels)?;
    Ok(bytes)
}

impl Session for FakeSession {
    fn run(
        &mut self,
        request: &Value,
        progress: &mut dyn FnMut(&str, i64, i64) -> bool,
    ) -> Result<Vec<Artifact>, Error> {
        let inputs = &request["inputs"];
        let steps = inputs["steps"].as_i64().unwrap_or(4).max(1);
        for step in 1..=steps {
            std::thread::sleep(STEP);
            if !progress("sample", step, steps) {
                return Err(Error::cancelled());
            }
            if let Some(message) = inputs["prompt"]
                .as_str()
                .and_then(|p| p.strip_prefix("fail:"))
            {
                return Err(Error::internal(message.trim()));
            }
            if let Some(message) = inputs["prompt"]
                .as_str()
                .and_then(|p| p.strip_prefix("reject:"))
            {
                return Err(Error::rejected_after_load(message.trim()).at("inputs.prompt"));
            }
        }
        let operation = lookup(request["kind"].as_str().unwrap_or("")).unwrap();
        let scene = Scene::of(request);
        let mut out = OutputWriter::new()?;
        let mut artifacts = Vec::new();
        for (name, output) in &operation.outputs {
            match output.kind {
                OutputType::Images => {
                    let count = match operation.outputs.get("detections") {
                        Some(_) => scene.found.len(),
                        None => (scene.frames * frame_multiplier(request)) as usize,
                    };
                    artifacts.extend(scene.images(&mut out, name, count)?);
                }
                OutputType::Audio if !output.required && !scene.video["audio"].is_string() => {}
                kind => artifacts.push(scene.artifact(&mut out, name, kind)?),
            }
        }
        Ok(artifacts)
    }
}

/// What the outputs of a request show.
struct Scene<'a> {
    request: &'a Value,
    inputs: &'a Value,
    /// The first of the input videos, or null.
    video: &'a Value,
    width: u32,
    height: u32,
    frames: u64,
    seconds: f64,
    seed: u64,
    threshold: f64,
    /// The objects detected.
    found: Vec<Value>,
}

impl<'a> Scene<'a> {
    fn of(request: &'a Value) -> Self {
        let inputs = &request["inputs"];
        let video = &inputs["videos"][0];
        let (width, height) = input_size(request).unwrap_or((64, 64));
        let frames = inputs["length"]
            .as_u64()
            .or_else(|| video["frames"].as_array().map(|f| f.len() as u64))
            .unwrap_or(2);
        let fps = inputs["fps"]
            .as_f64()
            .or(video["fps"].as_f64())
            .unwrap_or(24.);
        let seconds = inputs["duration"]
            .as_f64()
            .or(inputs["maxDuration"].as_f64())
            .unwrap_or(
                if inputs["videos"].is_array() || inputs["fps"].is_number() {
                    frames as f64 / fps
                } else {
                    1.
                },
            )
            .clamp(0.1, 30.);
        let threshold = inputs["scoreThreshold"].as_f64().unwrap_or(0.);
        let found = [
            (0, width / 2, "cup", 0.75),
            (width / 2, width, "spoon", 0.625),
        ]
        .into_iter()
        .filter(|(x0, x1, _, score)| x0 < x1 && *score > threshold)
        .map(|(x0, x1, label, score)| {
            json!({"box": {"x0": x0, "y0": 0, "x1": x1, "y1": height},
                "label": inputs["prompt"].as_str().unwrap_or(label), "score": score})
        })
        .collect();
        Self {
            request,
            inputs,
            video,
            width,
            height,
            frames,
            seconds,
            seed: inputs["seed"].as_u64().unwrap_or(0),
            threshold,
            found,
        }
    }

    fn artifact(
        &self,
        out: &mut OutputWriter,
        name: &str,
        kind: OutputType,
    ) -> Result<Artifact, Error> {
        let fps = &self.video["fps"];
        match kind {
            OutputType::Image => {
                let bytes = png(self.width, self.height, self.seed)?;
                Ok(out.image(name.to_owned(), |f| f.write_all(&bytes))?)
            }
            OutputType::Images => unreachable!("written by Scene::images"),
            OutputType::Audio => self.audio(out, name),
            OutputType::Raster => self.raster(out, name),
            OutputType::Transcript => out.transcript(&self.transcript()),
            OutputType::Beats => out.beats(&json!({
                "beats": [0.5, 1.0, 1.5, 2.0, 2.5],
                "downbeats": [0.5, 2.5],
            })),
            OutputType::Embedding => out.embedding(name, &json!({"vector": [0.6, 0.0, 0.8]})),
            OutputType::Detections => out.detections(name, &json!({"detections": self.found})),
            OutputType::Shots => out.shots(name, &json!({"fps": fps, "shots": self.shots()})),
            OutputType::Tracks => out.tracks(name, &json!({"fps": fps, "tracks": self.tracks()})),
            OutputType::Poses => out.poses(name, &json!({"poses": self.poses()})),
            OutputType::Faces => out.faces(name, &json!({"faces": self.faces()})),
            OutputType::Caption => out.caption(name, &json!({"text": "a cup and a spoon"})),
            OutputType::Classes => out.classes(
                name,
                &json!({"classes": [
                    {"label": "stirring", "score": 0.75},
                    {"label": "pouring", "score": 0.25},
                ]}),
            ),
            OutputType::Trajectories => out.trajectories(
                name,
                &json!({"fps": fps, "trajectories": self.trajectories()}),
            ),
            OutputType::Intrinsics => out.intrinsics(name, &json!({"matrix": self.matrix()})),
            OutputType::Cameras => {
                out.cameras(name, &json!({"fps": fps, "cameras": self.cameras()}))
            }
        }
    }

    fn images(
        &self,
        out: &mut OutputWriter,
        name: &str,
        count: usize,
    ) -> Result<Vec<Artifact>, Error> {
        let stills = self.request["formats"]["frames"].as_array();
        let mut artifacts = Vec::new();
        for index in 0..count {
            let bytes = png(self.width, self.height, self.seed + index as u64)?;
            let still = stills.is_some_and(|stills| stills.contains(&json!(index)));
            for name in std::iter::once(name).chain(still.then_some(crate::output::STILLS)) {
                artifacts.push(out.image_item(name, index, |f| f.write_all(&bytes))?);
            }
        }
        Ok(artifacts)
    }

    fn audio(&self, out: &mut OutputWriter, name: &str) -> Result<Artifact, Error> {
        let count = (self.seconds * f64::from(SAMPLE_RATE)) as usize;
        let pitch = 220. * (1 + self.seed % 4) as f32;
        let samples: Vec<f32> = (0..count)
            .map(|i| {
                let t = i as f32 / SAMPLE_RATE as f32;
                0.25 * (std::f32::consts::TAU * pitch * t).sin()
            })
            .collect();
        pcm_wav(out, name, 1, SAMPLE_RATE, &samples)
    }

    fn raster(&self, out: &mut OutputWriter, name: &str) -> Result<Artifact, Error> {
        let (width, height) = (self.width, self.height);
        let channels = match name {
            "depth" | "confidence" => 1,
            _ => 3,
        };
        let values: Vec<f32> = (0..width * height * channels)
            .map(|i| (i % 7) as f32 * 0.5)
            .collect();
        if !self.inputs["videos"].is_array() {
            return out.raster(name, width, height, channels, &values);
        }
        let frames = vec![&values[..]; self.frames as usize];
        out.raster_frames(
            name,
            (width, height, channels),
            &self.video["fps"],
            frames.into_iter(),
        )
    }

    fn transcript(&self) -> Value {
        let diarized = self.request["kind"]
            .as_str()
            .is_some_and(|kind| kind.starts_with("moss_transcribe_diarize/"));
        let speaker = |name: &str| diarized.then(|| name.to_owned());
        let spans = if self.inputs["timestamps"] == false {
            json!([])
        } else {
            json!([
                {"text": "Good", "start": 0.0, "end": 0.4, "speaker": speaker("S01")},
                {"text": "morning.", "start": 0.4, "end": 1.0, "speaker": speaker("S02")},
            ])
        };
        json!({
            "text": "Good morning.",
            "language": self.inputs["language"].as_str().unwrap_or("en"),
            "spans": spans,
        })
    }

    fn shots(&self) -> Value {
        let cut = self.frames / 2;
        if cut > 0 && 0.75 > self.threshold {
            json!([{"start": 0, "end": cut}, {"start": cut, "end": self.frames}])
        } else {
            json!([{"start": 0, "end": self.frames}])
        }
    }

    /// A track of each object in each of the shots between the cuts.
    fn tracks(&self) -> Vec<Value> {
        let cuts = self.inputs["cuts"].as_array().into_iter().flatten();
        let mut edges: Vec<u64> = cuts.filter_map(Value::as_u64).collect();
        edges.extend([0, self.frames]);
        edges.sort_unstable();
        edges.dedup();
        let mut tracks = Vec::new();
        for shot in edges.windows(2) {
            for object in &self.found {
                let boxes: Vec<_> = (shot[0]..shot[1])
                    .map(|frame| {
                        json!({"frame": frame, "score": object["score"], "box": object["box"]})
                    })
                    .collect();
                tracks.push(json!({
                    "id": tracks.len() + 1, "label": object["label"], "boxes": boxes,
                }));
            }
        }
        tracks
    }

    fn poses(&self) -> Vec<Value> {
        let whole = [json!({"x0": 0, "y0": 0, "x1": self.width, "y1": self.height})];
        let boxes = self.inputs["boxes"]
            .as_array()
            .map_or(&whole[..], Vec::as_slice);
        boxes
            .iter()
            .map(|region| {
                let edge = |key: &str| region[key].as_f64().unwrap();
                let (x, y) = (edge("x0"), edge("y0"));
                json!({"keypoints": [
                    {"x": (x + edge("x1")) / 2., "y": (y + edge("y1")) / 2., "score": 0.75},
                    {"x": x, "y": y, "score": 0.625},
                ]})
            })
            .collect()
    }

    fn faces(&self) -> Vec<Value> {
        self.found
            .iter()
            .map(|object| {
                let edge = |key: &str| object["box"][key].as_f64().unwrap();
                let point = |x: f64, y: f64| {
                    json!({
                        "x": edge("x0") + (edge("x1") - edge("x0")) * x,
                        "y": edge("y0") + (edge("y1") - edge("y0")) * y,
                    })
                };
                json!({"box": object["box"], "score": object["score"], "landmarks": [
                    point(0.25, 0.25), point(0.75, 0.25), point(0.5, 0.5),
                    point(0.25, 0.75), point(0.75, 0.75),
                ]})
            })
            .collect()
    }

    fn trajectories(&self) -> Vec<Value> {
        let points = self.inputs["points"].as_array().into_iter().flatten();
        points
            .map(|point| {
                let x = point["x"].as_u64().unwrap();
                let positions: Vec<_> = (0..self.frames)
                    .map(|frame| json!({"x": x + frame, "y": point["y"], "visible": frame == 0}))
                    .collect();
                json!({"positions": positions})
            })
            .collect()
    }

    /// The camera's intrinsic matrix.
    fn matrix(&self) -> Value {
        let (w, h) = (f64::from(self.width), f64::from(self.height));
        json!([[w, 0.0, w / 2.0], [0.0, w, h / 2.0], [0.0, 0.0, 1.0]])
    }

    fn cameras(&self) -> Vec<Value> {
        (0..self.frames)
            .map(|frame| {
                json!({
                    "intrinsics": self.matrix(),
                    "extrinsics": [
                        [1.0, 0.0, 0.0, frame as f64],
                        [0.0, 1.0, 0.0, 0.0],
                        [0.0, 0.0, 1.0, 0.0],
                    ],
                })
            })
            .collect()
    }
}

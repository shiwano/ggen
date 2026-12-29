use crate::{
    error::Error,
    operations::{lookup, rules::frame_multiplier},
    output::{Artifact, OutputWriter, pcm_wav},
    session::Session,
};
use serde_json::{Value, json};
use std::{path::Path, time::Duration};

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
        _ => request["params"]["scale"].as_u64().unwrap_or(1) as u32,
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
        let (inputs, params) = (&request["inputs"], &request["params"]);
        let steps = params["steps"].as_i64().unwrap_or(4).max(1);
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
        let seed = params["seed"].as_u64().unwrap_or(0);
        let (width, height) = input_size(request).unwrap_or((64, 64));
        let video = &inputs["videos"][0];
        let frames = params["length"]
            .as_u64()
            .or_else(|| video["frames"].as_array().map(|f| f.len() as u64))
            .unwrap_or(2);
        let fps = params["fps"]
            .as_f64()
            .or(video["fps"].as_f64())
            .unwrap_or(24.);
        let seconds = params["duration"]
            .as_f64()
            .or(params["maxDuration"].as_f64())
            .unwrap_or(
                if inputs["videos"].is_array() || params["fps"].is_number() {
                    frames as f64 / fps
                } else {
                    1.
                },
            )
            .clamp(0.1, 30.);
        let threshold = params["scoreThreshold"].as_f64().unwrap_or(0.);
        let found: Vec<Value> = [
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
        let operation = lookup(request["kind"].as_str().unwrap_or("")).unwrap();
        let mut out = OutputWriter::new()?;
        let mut artifacts = Vec::new();
        for (name, output) in operation["outputs"].as_object().unwrap() {
            match output["type"].as_str().unwrap() {
                "image" => {
                    let bytes = png(width, height, seed)?;
                    artifacts
                        .push(out.image(name.clone(), |f| std::io::Write::write_all(f, &bytes))?);
                }
                "image[]" => {
                    let count = match operation["outputs"].get("detections") {
                        Some(_) => found.len(),
                        None => (frames * frame_multiplier(request)) as usize,
                    };
                    for index in 0..count {
                        let bytes = png(width, height, seed + index as u64)?;
                        let still = request["formats"]["frames"]
                            .as_array()
                            .is_some_and(|frames| frames.contains(&json!(index)));
                        for name in std::iter::once(name.as_str())
                            .chain(still.then_some(crate::output::STILLS))
                        {
                            artifacts.push(out.image_item(name, index, |f| {
                                std::io::Write::write_all(f, &bytes)
                            })?);
                        }
                    }
                }
                "audio" if output["required"] != false || video["audio"].is_string() => {
                    let count = (seconds * f64::from(SAMPLE_RATE)) as usize;
                    let pitch = 220. * (1 + seed % 4) as f32;
                    let samples: Vec<f32> = (0..count)
                        .map(|i| {
                            let t = i as f32 / SAMPLE_RATE as f32;
                            0.25 * (std::f32::consts::TAU * pitch * t).sin()
                        })
                        .collect();
                    artifacts.push(
                        pcm_wav(&mut out, name, 1, SAMPLE_RATE, &samples)
                            .map_err(|e| Error::internal(e.to_string()))?,
                    );
                }
                "transcript" => {
                    let speakers = if request["kind"]
                        .as_str()
                        .is_some_and(|k| k.starts_with("moss_transcribe_diarize/"))
                    {
                        [json!("S01"), json!("S02")]
                    } else {
                        [Value::Null, Value::Null]
                    };
                    let spans = if params["timestamps"] == false {
                        json!([])
                    } else {
                        json!([
                            {"text": "Good", "start": 0.0, "end": 0.4, "speaker": speakers[0]},
                            {"text": "morning.", "start": 0.4, "end": 1.0, "speaker": speakers[1]},
                        ])
                    };
                    artifacts.push(out.transcript(&json!({
                        "text": "Good morning.",
                        "language": params["language"].as_str().unwrap_or("en"),
                        "spans": spans,
                    }))?);
                }
                "raster" => {
                    let channels = match name.as_str() {
                        "depth" | "confidence" => 1,
                        _ => 3,
                    };
                    let values: Vec<f32> = (0..width * height * channels)
                        .map(|i| (i % 7) as f32 * 0.5)
                        .collect();
                    if inputs["videos"].is_array() {
                        let frames = vec![&values[..]; frames as usize];
                        artifacts.push(out.raster_frames(
                            name,
                            (width, height, channels),
                            &video["fps"],
                            frames.into_iter(),
                        )?);
                        continue;
                    }
                    artifacts.push(out.raster(name, width, height, channels, &values)?);
                }
                "intrinsics" => {
                    let (w, h) = (f64::from(width), f64::from(height));
                    artifacts.push(out.intrinsics(
                        name,
                        &json!({"matrix": [[w, 0.0, w / 2.0], [0.0, w, h / 2.0], [0.0, 0.0, 1.0]]}),
                    )?);
                }
                "embedding" => {
                    artifacts.push(out.embedding(name, &json!({"vector": [0.6, 0.0, 0.8]}))?);
                }
                "detections" => {
                    artifacts.push(out.detections(name, &json!({"detections": found}))?);
                }
                "shots" => {
                    let cut = frames / 2;
                    let shots = if cut > 0 && 0.75 > threshold {
                        json!([{"start": 0, "end": cut}, {"start": cut, "end": frames}])
                    } else {
                        json!([{"start": 0, "end": frames}])
                    };
                    artifacts.push(out.shots(name, &json!({"fps": video["fps"], "shots": shots}))?);
                }
                "tracks" => {
                    let cuts = params["cuts"].as_array().into_iter().flatten();
                    let mut edges: Vec<u64> = cuts.filter_map(Value::as_u64).collect();
                    edges.extend([0, frames]);
                    edges.sort_unstable();
                    edges.dedup();
                    let mut tracks = Vec::new();
                    for shot in edges.windows(2) {
                        for object in &found {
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
                    artifacts
                        .push(out.tracks(name, &json!({"fps": video["fps"], "tracks": tracks}))?);
                }
                "cameras" => {
                    let (w, h) = (f64::from(width), f64::from(height));
                    let cameras: Vec<_> = (0..frames)
                        .map(|frame| {
                            json!({
                                "intrinsics": [[w, 0.0, w / 2.0], [0.0, w, h / 2.0], [0.0, 0.0, 1.0]],
                                "extrinsics": [
                                    [1.0, 0.0, 0.0, frame as f64],
                                    [0.0, 1.0, 0.0, 0.0],
                                    [0.0, 0.0, 1.0, 0.0],
                                ],
                            })
                        })
                        .collect();
                    artifacts.push(
                        out.cameras(name, &json!({"fps": video["fps"], "cameras": cameras}))?,
                    );
                }
                "trajectories" => {
                    let trajectories: Vec<_> = inputs["points"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .map(|point| {
                            let x = point["x"].as_u64().unwrap();
                            let positions: Vec<_> = (0..frames)
                                .map(|frame| {
                                    json!({"x": x + frame, "y": point["y"], "visible": frame == 0})
                                })
                                .collect();
                            json!({"positions": positions})
                        })
                        .collect();
                    artifacts.push(out.trajectories(
                        name,
                        &json!({"fps": video["fps"], "trajectories": trajectories}),
                    )?);
                }
                "classes" => {
                    let classes = json!([
                        {"label": "stirring", "score": 0.75},
                        {"label": "pouring", "score": 0.25},
                    ]);
                    artifacts.push(out.classes(name, &json!({"classes": classes}))?);
                }
                "caption" => {
                    artifacts.push(out.caption(name, &json!({"text": "a cup and a spoon"}))?);
                }
                "faces" => {
                    let faces: Vec<_> = found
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
                        .collect();
                    artifacts.push(out.faces(name, &json!({"faces": faces}))?);
                }
                "poses" => {
                    let whole = [json!({"x0": 0, "y0": 0, "x1": width, "y1": height})];
                    let boxes = params["boxes"].as_array().map_or(&whole[..], Vec::as_slice);
                    let poses: Vec<_> = boxes
                        .iter()
                        .map(|region| {
                            let edge = |key: &str| region[key].as_f64().unwrap();
                            let (x, y) = (edge("x0"), edge("y0"));
                            json!({"keypoints": [
                                {"x": (x + edge("x1")) / 2., "y": (y + edge("y1")) / 2., "score": 0.75},
                                {"x": x, "y": y, "score": 0.625},
                            ]})
                        })
                        .collect();
                    artifacts.push(out.poses(name, &json!({"poses": poses}))?);
                }
                "beats" => {
                    artifacts.push(out.beats(&json!({
                        "beats": [0.5, 1.0, 1.5, 2.0, 2.5],
                        "downbeats": [0.5, 2.5],
                    }))?);
                }
                _ => {}
            }
        }
        Ok(artifacts)
    }
}

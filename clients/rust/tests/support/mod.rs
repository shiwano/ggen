#![allow(dead_code)]

use std::path::{Path, PathBuf};

use ggen_rs::{Builder, Code, Error, GGen, Output, RawResult};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use tempfile::TempDir;

pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn media(name: &str) -> PathBuf {
    root().join("tests/conformance/media").join(name)
}

pub fn test_binary() -> PathBuf {
    match std::env::var_os("GGEN_BIN") {
        Some(bin) if !bin.is_empty() => PathBuf::from(bin),
        _ => root()
            .join("target/debug")
            .join(if cfg!(windows) { "ggen.exe" } else { "ggen" }),
    }
}

pub fn platform() -> String {
    let os = match std::env::consts::OS {
        "macos" => "darwin",
        os => os,
    };
    let arch = match std::env::consts::ARCH {
        "aarch64" => "arm64",
        arch => arch,
    };
    format!("{os}-{arch}")
}

pub fn executable(binary_dir: &Path, backend: &str) -> PathBuf {
    binary_dir
        .join(ggen_rs::SERVER_VERSION)
        .join(format!("{}-{backend}", platform()))
        .join("bin")
        .join(if cfg!(windows) { "ggen.exe" } else { "ggen" })
}

/// Temporary directories that live as long as the test that made them.
/// Writes an executable script from another process, so that a fork of a concurrent test does not
/// hold it open for writing when it runs.
#[cfg(unix)]
pub fn write_script(path: &Path, script: &str) {
    let mut cp = std::process::Command::new("sh")
        .args(["-c", "cat > \"$0\" && chmod 755 \"$0\""])
        .arg(path)
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    std::io::Write::write_all(&mut cp.stdin.take().unwrap(), script.as_bytes()).unwrap();
    assert!(cp.wait().unwrap().success());
}

#[derive(Default)]
pub struct Dirs(Vec<TempDir>);

impl Dirs {
    pub fn new_dir(&mut self) -> PathBuf {
        let dir = TempDir::new().unwrap();
        let path = dir.path().to_path_buf();
        self.0.push(dir);
        path
    }

    /// A binaryDir whose cpu backend, and metal on Apple silicon, link to the binary under test.
    pub fn binary_dir(&mut self) -> PathBuf {
        let dir = self.new_dir();
        for backend in ["cpu", "metal"] {
            if backend == "metal" && platform() != "darwin-arm64" {
                continue;
            }
            let exe = executable(&dir, backend);
            std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
            link(&test_binary(), &exe);
        }
        dir
    }

    /// The options of a session of the fake engine on the binary under test.
    pub fn fake(&mut self) -> Builder {
        GGen::builder()
            .binary_dir(self.binary_dir())
            .model_dir(self.new_dir())
            .backend(ggen_rs::Backend::Cpu)
            .engine("fake")
    }
}

#[cfg(unix)]
fn link(from: &Path, to: &Path) {
    std::os::unix::fs::symlink(from, to).unwrap();
}

#[cfg(windows)]
fn link(from: &Path, to: &Path) {
    std::fs::copy(from, to).unwrap();
}

pub fn code(result: Result<impl std::fmt::Debug, Error>, code: Code) -> Error {
    match result {
        Err(e) if e.code == code => e,
        other => panic!("want {code}, got {other:?}"),
    }
}

pub fn view(output: &Output) -> Value {
    match output {
        Output::Image(o) => json!({
            "type": "image", "mediaType": o.media_type, "width": o.width, "height": o.height,
        }),
        Output::Audio(o) => json!({
            "type": "audio", "mediaType": o.media_type, "sampleRate": o.sample_rate,
            "channels": o.channels,
        }),
        Output::Video(o) => json!({
            "type": "video", "mediaType": o.media_type, "width": o.width, "height": o.height,
            "fps": o.fps, "count": o.count,
            "audio": o.audio.map(|a| json!({ "sampleRate": a.sample_rate, "channels": a.channels })),
        }),
        Output::Images(o) => json!({
            "type": "images", "mediaType": o.media_type, "count": o.count, "width": o.width,
            "height": o.height, "fps": o.fps,
        }),
        Output::Transcript(o) => json!({ "type": "transcript", "mediaType": o.media_type }),
        Output::Beats(o) => json!({ "type": "beats", "mediaType": o.media_type }),
        Output::Raster(o) => json!({
            "type": "raster", "mediaType": o.media_type, "width": o.width, "height": o.height,
            "channels": o.channels, "dtype": o.dtype, "byteOrder": o.byte_order,
            "layout": o.layout, "count": o.count, "fps": o.fps,
        }),
        Output::Intrinsics(o) => json!({ "type": "intrinsics", "mediaType": o.media_type }),
        Output::Embedding(o) => json!({ "type": "embedding", "mediaType": o.media_type }),
        Output::Detections(o) => json!({ "type": "detections", "mediaType": o.media_type }),
        Output::Shots(o) => json!({ "type": "shots", "mediaType": o.media_type }),
        Output::Tracks(o) => json!({ "type": "tracks", "mediaType": o.media_type }),
        Output::Poses(o) => json!({ "type": "poses", "mediaType": o.media_type }),
        Output::Faces(o) => json!({ "type": "faces", "mediaType": o.media_type }),
        Output::Caption(o) => json!({ "type": "caption", "mediaType": o.media_type }),
        Output::Classes(o) => json!({ "type": "classes", "mediaType": o.media_type }),
        Output::Trajectories(o) => json!({ "type": "trajectories", "mediaType": o.media_type }),
        Output::Cameras(o) => json!({ "type": "cameras", "mediaType": o.media_type }),
    }
}

/// What `read` of `output` gives, as JSON.
pub async fn contents(output: &Output) -> std::io::Result<Value> {
    Ok(match output {
        Output::Transcript(o) => {
            let t = o.read().await?;
            json!({
                "text": t.text, "language": t.language,
                "spans": t.spans.iter().map(|s| json!({
                    "text": s.text, "start": s.start, "end": s.end, "speaker": s.speaker,
                })).collect::<Vec<_>>(),
            })
        }
        Output::Beats(o) => {
            let b = o.read().await?;
            json!({ "beats": b.beats, "downbeats": b.downbeats })
        }
        Output::Intrinsics(o) => {
            let i = o.read().await?;
            json!({ "matrix": i.matrix })
        }
        Output::Embedding(o) => {
            let e = o.read().await?;
            json!({ "vector": e.vector })
        }
        Output::Detections(o) => {
            let d = o.read().await?;
            json!({
                "detections": d.detections.iter().map(|d| json!({
                    "box": d.bounding_box, "label": d.label, "score": d.score,
                })).collect::<Vec<_>>(),
            })
        }
        Output::Shots(o) => {
            let s = o.read().await?;
            json!({
                "fps": s.fps,
                "shots": s.shots.iter().map(|s| json!({
                    "start": s.start, "end": s.end,
                })).collect::<Vec<_>>(),
            })
        }
        Output::Tracks(o) => {
            let t = o.read().await?;
            json!({
                "fps": t.fps,
                "tracks": t.tracks.iter().map(|t| json!({
                    "id": t.id, "label": t.label,
                    "boxes": t.boxes.iter().map(|b| json!({
                        "frame": b.frame, "score": b.score, "box": b.bounding_box,
                    })).collect::<Vec<_>>(),
                })).collect::<Vec<_>>(),
            })
        }
        Output::Poses(o) => {
            let content = o.read().await?;
            json!({"poses": content.poses.iter().map(|a| json!({"keypoints": a.keypoints.iter().map(|b| json!({"x": b.x, "y": b.y, "score": b.score})).collect::<Vec<_>>()})).collect::<Vec<_>>()})
        }
        Output::Faces(o) => {
            let content = o.read().await?;
            json!({"faces": content.faces.iter().map(|a| json!({"box": a.bounding_box, "landmarks": a.landmarks.iter().map(|b| json!({"x": b.x, "y": b.y})).collect::<Vec<_>>(), "score": a.score})).collect::<Vec<_>>()})
        }
        Output::Caption(o) => {
            let content = o.read().await?;
            json!({"text": content.text})
        }
        Output::Classes(o) => {
            let content = o.read().await?;
            json!({"classes": content.classes.iter().map(|a| json!({"label": a.label, "score": a.score})).collect::<Vec<_>>()})
        }
        Output::Trajectories(o) => {
            let content = o.read().await?;
            json!({"fps": content.fps, "trajectories": content.trajectories.iter().map(|a| json!({"positions": a.positions.iter().map(|b| json!({"x": b.x, "y": b.y, "visible": b.visible})).collect::<Vec<_>>()})).collect::<Vec<_>>()})
        }
        Output::Cameras(o) => {
            let content = o.read().await?;
            json!({"fps": content.fps, "cameras": content.cameras.iter().map(|a| json!({"intrinsics": a.intrinsics, "extrinsics": a.extrinsics})).collect::<Vec<_>>()})
        }
        other => panic!("{other:?} has no contents to read"),
    })
}

/// Checks that `result` holds exactly the outputs `expected` and that each file is whole.
pub async fn check_outputs(
    failures: &mut Vec<String>,
    result: &RawResult,
    expected: &Map<String, Value>,
) {
    let got: Vec<&String> = result.outputs.keys().collect();
    let want: Vec<&String> = expected.keys().collect();
    if got != want {
        return failures.push(format!("outputs: want {want:?}, got {got:?}"));
    }
    for (name, metadata) in expected {
        let output = &result.outputs[name];
        contains(failures, name, &view(output), metadata);
        for file in files(output) {
            check_file(failures, file).await;
        }
    }
}

pub fn files(output: &Output) -> Vec<&ggen_rs::File> {
    match output {
        Output::Image(o) => vec![&o.file],
        Output::Audio(o) => vec![&o.file],
        Output::Video(o) => vec![&o.file],
        Output::Transcript(o) => vec![&o.file],
        Output::Beats(o) => vec![&o.file],
        Output::Raster(o) => vec![&o.file],
        Output::Intrinsics(o) => vec![&o.file],
        Output::Embedding(o) => vec![&o.file],
        Output::Detections(o) => vec![&o.file],
        Output::Shots(o) => vec![&o.file],
        Output::Tracks(o) => vec![&o.file],
        Output::Poses(o) => vec![&o.file],
        Output::Faces(o) => vec![&o.file],
        Output::Caption(o) => vec![&o.file],
        Output::Classes(o) => vec![&o.file],
        Output::Trajectories(o) => vec![&o.file],
        Output::Cameras(o) => vec![&o.file],
        Output::Images(o) => o.items.iter().map(|i| &i.file).collect(),
    }
}

async fn check_file(failures: &mut Vec<String>, file: &ggen_rs::File) {
    let data = match file.bytes().await {
        Ok(data) => data,
        Err(e) => return failures.push(format!("{}: {e}", file.name)),
    };
    if data.len() as u64 != file.size {
        failures.push(format!(
            "{}: size {}, want {}",
            file.name,
            data.len(),
            file.size
        ));
    }
    let digest: String = Sha256::digest(&data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    if digest != file.sha256 {
        failures.push(format!("{}: sha256 mismatch", file.name));
    }
}

/// Whether `actual` equals `expected`, numbers by value.
fn same(actual: &Value, expected: &Value) -> bool {
    match (actual, expected) {
        (Value::Array(a), Value::Array(e)) => {
            a.len() == e.len() && a.iter().zip(e).all(|(a, e)| same(a, e))
        }
        (Value::Object(a), Value::Object(e)) => {
            a.len() == e.len() && e.iter().all(|(k, e)| a.get(k).is_some_and(|a| same(a, e)))
        }
        _ => match (actual.as_f64(), expected.as_f64()) {
            (Some(a), Some(e)) => a == e,
            _ => actual == expected,
        },
    }
}

/// Checks that `actual` holds the expected values; `{"$type": "integer"}` matches any integer and
/// `{"$type": "number"}` any number, `{"$suffix": [...]}` an array that ends with these items.
pub fn contains(failures: &mut Vec<String>, path: &str, actual: &Value, expected: &Value) {
    let Some(want) = expected.as_object() else {
        if !same(actual, expected) {
            failures.push(format!("{path}: want {expected}, got {actual}"));
        }
        return;
    };
    if want.get("$type") == Some(&json!("integer")) {
        if !actual.is_u64() && !actual.is_i64() {
            failures.push(format!("{path}: want an integer, got {actual}"));
        }
        return;
    }
    if want.get("$type") == Some(&json!("number")) {
        if !actual.is_number() {
            failures.push(format!("{path}: want a number, got {actual}"));
        }
        return;
    }
    if let Some(suffix) = want.get("$suffix").and_then(Value::as_array) {
        let ends = actual
            .as_array()
            .is_some_and(|items| items.len() >= suffix.len() && items.ends_with(suffix));
        if !ends {
            failures.push(format!(
                "{path}: want an array ending with {suffix:?}, got {actual}"
            ));
        }
        return;
    }
    if !actual.is_object() {
        failures.push(format!("{path}: want an object, got {actual}"));
        return;
    }
    for (key, value) in want {
        contains(failures, &format!("{path}.{key}"), &actual[key], value);
    }
}

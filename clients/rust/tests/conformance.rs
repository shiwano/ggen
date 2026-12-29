mod support;

use std::sync::{Arc, Mutex};

use ggen_rs::{GGen, LogRecord, Output, Progress, Raw};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use support::{contains, view};
use tokio::sync::Notify;

#[tokio::test(flavor = "multi_thread")]
async fn conformance() {
    let file: Value = serde_json::from_slice(
        &std::fs::read(support::root().join("tests/conformance/cases.json")).unwrap(),
    )
    .unwrap();
    let mut dirs = support::Dirs::default();
    let ggen = Arc::new(dirs.fake().open().await.unwrap());
    let (in_dir, cases): (Vec<_>, Vec<_>) = file["cases"]
        .as_array()
        .unwrap()
        .iter()
        .cloned()
        .partition(|case| case.get("cwd").is_some());
    let mut failures = Vec::new();
    for case in in_dir {
        let cwd = std::env::current_dir().unwrap();
        let dir = support::root()
            .join("tests/conformance")
            .join(case["cwd"].as_str().unwrap());
        std::env::set_current_dir(dir).unwrap();
        let result = run_case(&ggen, &case).await;
        std::env::set_current_dir(cwd).unwrap();
        if let Err(f) = result {
            failures.push(format!(
                "{}: {}",
                case["name"].as_str().unwrap(),
                f.join("; ")
            ));
        }
    }
    let runs: Vec<_> = cases
        .into_iter()
        .map(|case| {
            let ggen = ggen.clone();
            tokio::spawn(async move {
                let name = case["name"].as_str().unwrap().to_owned();
                run_case(&ggen, &case)
                    .await
                    .map_err(|failures| format!("{name}: {}", failures.join("; ")))
            })
        })
        .collect();
    for run in runs {
        if let Err(failure) = run.await.unwrap() {
            failures.push(failure);
        }
    }
    ggen.close().await;
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn resolve_media(value: &Value) -> Value {
    match value {
        Value::Array(items) => items.iter().map(resolve_media).collect(),
        Value::Object(object) if object.contains_key("$nested") => {
            let depth = object["$nested"].as_u64().unwrap();
            (1..depth).fold(json!([]), |inner, _| json!([inner]))
        }
        Value::Object(object) if object.contains_key("$relative") => object["$relative"].clone(),
        Value::Object(object) => match object.get("$media").and_then(Value::as_str) {
            Some(name) => json!(support::media(name)),
            None => object
                .iter()
                .map(|(k, v)| (k.clone(), resolve_media(v)))
                .collect::<Map<_, _>>()
                .into(),
        },
        value => value.clone(),
    }
}

fn object(value: &Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap_or_default()
}

async fn run_case(ggen: &GGen, case: &Value) -> Result<(), Vec<String>> {
    let progress = Arc::new(Mutex::new(Vec::<Progress>::new()));
    let logged = Arc::new(Mutex::new(Vec::<LogRecord>::new()));
    let cancel = Arc::new(Notify::new());
    let on_cancel = case["cancel"] == "onProgress";
    let (seen, log, signal) = (progress.clone(), logged.clone(), cancel.clone());
    let on_progress = move |p: &Progress| {
        seen.lock().unwrap().push(p.clone());
        if on_cancel && p.fraction.is_some() {
            signal.notify_one();
        }
    };
    let on_log = move |r: &LogRecord| log.lock().unwrap().push(r.clone());

    let run = async {
        if let Some(kind) = case["fetch"].as_str() {
            let components =
                serde_json::from_value(case.get("components").cloned().unwrap_or(json!({})))
                    .unwrap();
            ggen.fetch(ggen_rs::FetchRequest {
                kind: kind.into(),
                components,
                verify: case["verify"] == true,
            })
            .on_progress(on_progress)
            .on_log(on_log)
            .await
            .map(|()| None)
        } else {
            let raw = Raw {
                kind: case["kind"].as_str().unwrap().into(),
                inputs: object(&resolve_media(&case["inputs"])),
                params: object(&case["params"]),
                formats: case["formats"].as_object().cloned(),
                components: None,
            };
            let mut job = ggen.run(raw).on_progress(on_progress).on_log(on_log);
            if let Some(id) = case["id"].as_str() {
                job = job.id(id);
            }
            job.await.map(Some)
        }
    };
    let result = tokio::select! {
        biased;
        result = run => Some(result),
        () = cancel.notified() => None,
    };

    let expect = &case["expect"];
    let mut failures = Vec::new();
    if expect["cancelled"] == true {
        if let Some(result) = result {
            failures.push(format!("want a cancellation, got {result:?}"));
        }
        return finish(failures);
    }
    let Some(result) = result else {
        return Err(vec!["cancelled".into()]);
    };
    if let Some(want) = expect["error"].as_object() {
        let e = match result {
            Err(e) => e,
            Ok(result) => return Err(vec![format!("want an error, got {result:?}")]),
        };
        if want["code"] != e.code.as_str() {
            return Err(vec![format!("code: want {}, got {e}", want["code"])]);
        }
        if let Some(field) = want.get("field")
            && *field != json!(e.field)
        {
            failures.push(format!("field: want {field}, got {:?}", e.field));
        }
        if let Some(message) = want.get("message")
            && *message != e.message
        {
            failures.push(format!("message: want {message}, got {}", e.message));
        }
        if want.get("log") == Some(&json!(true)) {
            if e.log.is_empty() {
                failures.push("log: empty".into());
            }
            if e.log != *logged.lock().unwrap() {
                failures.push(format!("log: {:?}, notified {:?}", e.log, logged));
            }
        }
        return finish(failures);
    }
    let result = match result {
        Ok(Some(result)) => result,
        Ok(None) => return Ok(()),
        Err(e) => return Err(vec![e.to_string()]),
    };
    if let Some(outputs) = expect["outputs"].as_object() {
        let got: Vec<&String> = result.outputs.keys().collect();
        let want: Vec<&String> = outputs.keys().collect();
        if got != want {
            return Err(vec![format!("outputs: want {want:?}, got {got:?}")]);
        }
        for (name, metadata) in outputs {
            let output = &result.outputs[name];
            contains(&mut failures, name, &view(output), metadata);
            for file in files(output) {
                check_file(&mut failures, file).await;
            }
        }
    }
    if expect["transcript"].is_object() {
        match result.outputs.get("transcript") {
            Some(Output::Transcript(o)) => match o.read().await {
                Ok(t) => {
                    let view = json!({
                        "text": t.text, "language": t.language,
                        "spans": t.spans.iter().map(|s| json!({
                            "text": s.text, "start": s.start, "end": s.end, "speaker": s.speaker,
                        })).collect::<Vec<_>>(),
                    });
                    contains(&mut failures, "transcript", &view, &expect["transcript"]);
                }
                Err(e) => failures.push(format!("transcript: {e}")),
            },
            other => failures.push(format!("transcript: want a transcript, got {other:?}")),
        }
    }
    if expect["beats"].is_object() {
        match result.outputs.get("beats") {
            Some(Output::Beats(o)) => match o.read().await {
                Ok(b) => {
                    let view = json!({ "beats": b.beats, "downbeats": b.downbeats });
                    contains(&mut failures, "beats", &view, &expect["beats"]);
                }
                Err(e) => failures.push(format!("beats: {e}")),
            },
            other => failures.push(format!("beats: want beats, got {other:?}")),
        }
    }
    if expect["intrinsics"].is_object() {
        match result.outputs.get("intrinsics") {
            Some(Output::Intrinsics(o)) => match o.read().await {
                Ok(i) => {
                    let view = json!({ "matrix": i.matrix });
                    contains(&mut failures, "intrinsics", &view, &expect["intrinsics"]);
                }
                Err(e) => failures.push(format!("intrinsics: {e}")),
            },
            other => failures.push(format!("intrinsics: want intrinsics, got {other:?}")),
        }
    }
    if expect["embedding"].is_object() {
        match result.outputs.get("embedding") {
            Some(Output::Embedding(o)) => match o.read().await {
                Ok(e) => {
                    let view = json!({ "vector": e.vector });
                    contains(&mut failures, "embedding", &view, &expect["embedding"]);
                }
                Err(e) => failures.push(format!("embedding: {e}")),
            },
            other => failures.push(format!("embedding: want an embedding, got {other:?}")),
        }
    }
    if expect["detections"].is_object() {
        match result.outputs.get("detections") {
            Some(Output::Detections(o)) => match o.read().await {
                Ok(d) => {
                    let view = json!({
                        "detections": d.detections.iter().map(|d| json!({
                            "box": d.bounding_box, "label": d.label, "score": d.score,
                        })).collect::<Vec<_>>(),
                    });
                    contains(&mut failures, "detections", &view, &expect["detections"]);
                }
                Err(e) => failures.push(format!("detections: {e}")),
            },
            other => failures.push(format!("detections: want detections, got {other:?}")),
        }
    }
    if expect["shots"].is_object() {
        match result.outputs.get("shots") {
            Some(Output::Shots(o)) => match o.read().await {
                Ok(s) => {
                    let view = json!({
                        "fps": s.fps,
                        "shots": s.shots.iter().map(|s| json!({
                            "start": s.start, "end": s.end,
                        })).collect::<Vec<_>>(),
                    });
                    contains(&mut failures, "shots", &view, &expect["shots"]);
                }
                Err(e) => failures.push(format!("shots: {e}")),
            },
            other => failures.push(format!("shots: want shots, got {other:?}")),
        }
    }
    if expect["tracks"].is_object() {
        match result.outputs.get("tracks") {
            Some(Output::Tracks(o)) => match o.read().await {
                Ok(t) => {
                    let view = json!({
                        "fps": t.fps,
                        "tracks": t.tracks.iter().map(|t| json!({
                            "id": t.id, "label": t.label,
                            "boxes": t.boxes.iter().map(|b| json!({
                                "frame": b.frame, "score": b.score, "box": b.bounding_box,
                            })).collect::<Vec<_>>(),
                        })).collect::<Vec<_>>(),
                    });
                    contains(&mut failures, "tracks", &view, &expect["tracks"]);
                }
                Err(e) => failures.push(format!("tracks: {e}")),
            },
            other => failures.push(format!("tracks: want tracks, got {other:?}")),
        }
    }
    if expect["poses"].is_object() {
        match result.outputs.get("poses") {
            Some(Output::Poses(o)) => match o.read().await {
                Ok(content) => {
                    let view = json!({"poses": content.poses.iter().map(|a| json!({"keypoints": a.keypoints.iter().map(|b| json!({"x": b.x, "y": b.y, "score": b.score})).collect::<Vec<_>>()})).collect::<Vec<_>>()});
                    contains(&mut failures, "poses", &view, &expect["poses"]);
                }
                Err(e) => failures.push(format!("poses: {e}")),
            },
            other => failures.push(format!("poses: want poses, got {other:?}")),
        }
    }
    if expect["faces"].is_object() {
        match result.outputs.get("faces") {
            Some(Output::Faces(o)) => match o.read().await {
                Ok(content) => {
                    let view = json!({"faces": content.faces.iter().map(|a| json!({"box": a.bounding_box, "landmarks": a.landmarks.iter().map(|b| json!({"x": b.x, "y": b.y})).collect::<Vec<_>>(), "score": a.score})).collect::<Vec<_>>()});
                    contains(&mut failures, "faces", &view, &expect["faces"]);
                }
                Err(e) => failures.push(format!("faces: {e}")),
            },
            other => failures.push(format!("faces: want faces, got {other:?}")),
        }
    }
    if expect["caption"].is_object() {
        match result.outputs.get("caption") {
            Some(Output::Caption(o)) => match o.read().await {
                Ok(content) => {
                    let view = json!({"text": content.text});
                    contains(&mut failures, "caption", &view, &expect["caption"]);
                }
                Err(e) => failures.push(format!("caption: {e}")),
            },
            other => failures.push(format!("caption: want caption, got {other:?}")),
        }
    }
    if expect["classes"].is_object() {
        match result.outputs.get("classes") {
            Some(Output::Classes(o)) => match o.read().await {
                Ok(content) => {
                    let view = json!({"classes": content.classes.iter().map(|a| json!({"label": a.label, "score": a.score})).collect::<Vec<_>>()});
                    contains(&mut failures, "classes", &view, &expect["classes"]);
                }
                Err(e) => failures.push(format!("classes: {e}")),
            },
            other => failures.push(format!("classes: want classes, got {other:?}")),
        }
    }
    if expect["trajectories"].is_object() {
        match result.outputs.get("trajectories") {
            Some(Output::Trajectories(o)) => match o.read().await {
                Ok(content) => {
                    let view = json!({"fps": content.fps, "trajectories": content.trajectories.iter().map(|a| json!({"positions": a.positions.iter().map(|b| json!({"x": b.x, "y": b.y, "visible": b.visible})).collect::<Vec<_>>()})).collect::<Vec<_>>()});
                    contains(
                        &mut failures,
                        "trajectories",
                        &view,
                        &expect["trajectories"],
                    );
                }
                Err(e) => failures.push(format!("trajectories: {e}")),
            },
            other => failures.push(format!("trajectories: want trajectories, got {other:?}")),
        }
    }
    if expect["cameras"].is_object() {
        match result.outputs.get("cameras") {
            Some(Output::Cameras(o)) => match o.read().await {
                Ok(content) => {
                    let view = json!({"fps": content.fps, "cameras": content.cameras.iter().map(|a| json!({"intrinsics": a.intrinsics, "extrinsics": a.extrinsics})).collect::<Vec<_>>()});
                    contains(&mut failures, "cameras", &view, &expect["cameras"]);
                }
                Err(e) => failures.push(format!("cameras: {e}")),
            },
            other => failures.push(format!("cameras: want cameras, got {other:?}")),
        }
    }
    if expect["request"].is_object() {
        contains(
            &mut failures,
            "request",
            &result.request,
            &expect["request"],
        );
    }
    if let Some(want) = expect["progress"].as_object() {
        let seen = progress.lock().unwrap();
        let matched = seen.iter().any(|p| {
            let view = json!({
                "status": p.status, "queuePosition": p.queue_position, "fraction": p.fraction,
            });
            let mut mismatches = Vec::new();
            contains(&mut mismatches, "progress", &view, &expect["progress"]);
            mismatches.is_empty()
        });
        if !matched {
            failures.push(format!("no progress matches {want:?} in {seen:?}"));
        }
    }
    finish(failures)
}

fn finish(failures: Vec<String>) -> Result<(), Vec<String>> {
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures)
    }
}

fn files(output: &Output) -> Vec<&ggen_rs::File> {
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

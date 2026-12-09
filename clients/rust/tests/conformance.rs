mod support;

use std::sync::{Arc, Mutex};

use ggen_rs::{GGen, LogRecord, Output, Progress, Raw};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use tokio::sync::Notify;

#[tokio::test(flavor = "multi_thread")]
async fn conformance() {
    let file: Value = serde_json::from_slice(
        &std::fs::read(support::root().join("tests/conformance/cases.json")).unwrap(),
    )
    .unwrap();
    let mut dirs = support::Dirs::default();
    let ggen = Arc::new(dirs.fake().open().await.unwrap());
    let runs: Vec<_> = file["cases"]
        .as_array()
        .unwrap()
        .iter()
        .cloned()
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
    let mut failures = Vec::new();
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
            ggen.generate(raw)
                .on_progress(on_progress)
                .on_log(on_log)
                .await
                .map(Some)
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

fn view(output: &Output) -> Value {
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
    }
}

fn files(output: &Output) -> Vec<&ggen_rs::File> {
    match output {
        Output::Image(o) => vec![&o.file],
        Output::Audio(o) => vec![&o.file],
        Output::Video(o) => vec![&o.file],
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
    match (actual.as_f64(), expected.as_f64()) {
        (Some(a), Some(e)) => a == e,
        _ => actual == expected,
    }
}

/// Checks that `actual` holds the expected values; `{"$type": "integer"}` matches any integer and
/// `{"$type": "number"}` any number.
fn contains(failures: &mut Vec<String>, path: &str, actual: &Value, expected: &Value) {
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
    if !actual.is_object() {
        failures.push(format!("{path}: want an object, got {actual}"));
        return;
    }
    for (key, value) in want {
        contains(failures, &format!("{path}.{key}"), &actual[key], value);
    }
}

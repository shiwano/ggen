mod support;

use std::sync::{Arc, Mutex};

use ggen_rs::{GGen, Krea2ImageGenerate, LogRecord, Progress, Raw};
use serde_json::{Map, Value, json};
use support::{check_outputs, contains, contents};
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
        // A `String` is always UTF-8.
        .filter(|case| case["id"]["$notUtf8"] != true)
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
        } else if case["inputs"]["cfgScale"]["$notFinite"] == true {
            // `Raw` holds JSON values, which cannot be such a number; a typed request can.
            assert_eq!(case["kind"], "krea2/image.generate");
            let mut inputs = case["inputs"].clone();
            inputs.as_object_mut().unwrap().remove("cfgScale");
            let mut request: Krea2ImageGenerate =
                serde_json::from_value(json!({ "inputs": inputs })).unwrap();
            request.inputs.cfg_scale = Some(f64::NAN);
            ggen.run(request).await.map(|_| None)
        } else {
            let raw = Raw {
                kind: case["kind"].as_str().unwrap().into(),
                inputs: object(&resolve_media(&case["inputs"])),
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
        check_outputs(&mut failures, &result, outputs).await;
    }
    for (name, want) in expect["contents"].as_object().into_iter().flatten() {
        match result.outputs.get(name) {
            Some(output) => match contents(output).await {
                Ok(got) => contains(&mut failures, name, &got, want),
                Err(e) => failures.push(format!("{name}: {e}")),
            },
            None => failures.push(format!("{name}: no output")),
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
